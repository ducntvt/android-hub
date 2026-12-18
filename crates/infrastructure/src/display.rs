//! Local authenticated display transport. Tokens and guest pixels are never logged.
use crate::{Backend, scroll::ScrollBridge};
use android_hub_domain::Profile;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::{
    sync::{Notify, mpsc, watch},
    task::JoinHandle,
};
use tonic::{Request, metadata::MetadataValue, transport::Endpoint};
mod metrics;
#[cfg(target_os = "macos")]
mod region;
#[allow(clippy::all)]
mod proto {
    tonic::include_proto!("android.emulation.control");
}
use proto::{
    ClipData, ImageFormat, KeyboardEvent, Touch, TouchEvent,
    emulator_controller_client::EmulatorControllerClient,
};
const MAX_FRAME_MESSAGE_BYTES: usize = 16 * 1024 * 1024;
#[derive(Clone, Copy, Debug)]
pub enum VolumeKey {
    Down,
    Up,
    ToggleMute,
}

impl VolumeKey {
    fn android_key(self) -> &'static str {
        match self {
            Self::Down => "KEYCODE_VOLUME_DOWN",
            Self::Up => "KEYCODE_VOLUME_UP",
            Self::ToggleMute => "KEYCODE_VOLUME_MUTE",
        }
    }
}

#[derive(Clone, Debug)]
pub enum Input {
    Disconnect,
    Mouse {
        x: i32,
        y: i32,
        down: bool,
    },
    /// Movement while held. A new press must always use Mouse.
    Drag {
        x: i32,
        y: i32,
    },
    Key(String),
    Volume(VolumeKey),
    /// Advance the physical device orientation by one quarter turn.
    Rotate,
    Clipboard(String),
    Wheel {
        x: i32,
        y: i32,
        dx: i32,
        dy: i32,
    },
}
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rotation: u8,
    pub pixels: Vec<u8>,
}
// A square request preserves native resolution across guest rotations. Bound
// the returned pixel count separately so a square frame cannot inflate memory.
#[derive(Clone, Copy)]
struct FrameBounds {
    mmap: bool,
    edge: u32,
    pixels: usize,
}
impl FrameBounds {
    fn for_profile(profile: &Profile) -> Self {
        Self {
            mmap: false,
            edge: profile.width.max(profile.height),
            pixels: profile.width as usize * profile.height as usize,
        }
    }
    fn accepts(self, format: &ImageFormat, bytes: usize) -> bool {
        let pixels = u64::from(format.width) * u64::from(format.height);
        format.format == 1
            && format.width > 0
            && format.height > 0
            && format.width <= self.edge
            && format.height <= self.edge
            && pixels <= self.pixels as u64
            && pixels * 4 == bytes as u64
    }
}
#[derive(Default)]
struct Latest {
    visibility: Option<watch::Sender<bool>>,
    metrics: Option<Box<metrics::Metrics>>,
    minimized: bool,
    ready: bool,
    frame: Option<Frame>,
    error: Option<String>,
    feedback: Option<String>,
}
impl Latest {
    fn publish(&mut self, frame: Frame) -> bool {
        let recovery = self.error.take().is_some();
        if let Some(m) = &mut self.metrics {
            m.receive(frame.pixels.len(), recovery);
        }
        self.frame = Some(frame);
        // Boot and reconnect must still observe the first valid frame.
        let wake = !self.minimized || !self.ready || recovery;
        self.ready = true;
        wake
    }
    fn take(&mut self) -> (Option<Frame>, Option<String>, Option<String>) {
        if let Some(m) = &mut self.metrics {
            m.take();
        }
        (self.frame.take(), self.error.clone(), self.feedback.take())
    }

    fn set_minimized(&mut self, minimized: bool) -> bool {
        if self.minimized == minimized {
            return false;
        }
        self.minimized = minimized;
        if let Some(m) = &mut self.metrics {
            m.visibility(minimized);
        }
        if let Some(visibility) = &self.visibility {
            visibility.send_replace(minimized);
        }
        !minimized && self.frame.is_some()
    }
}

pub struct Session {
    shared: Arc<Mutex<Latest>>,
    input: InputSender,
    updates: Arc<Notify>,
    task: Option<JoinHandle<()>>,
}
fn runtime() -> &'static tokio::runtime::Runtime {
    static RUNTIME: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();
    RUNTIME.get_or_init(|| tokio::runtime::Runtime::new().expect("display runtime"))
}
impl Drop for Session {
    fn drop(&mut self) {
        let input = self.input.sender.clone();
        if let Some(mut task) = self.task.take() {
            runtime().spawn(async move {
                let _ =
                    tokio::time::timeout(Duration::from_secs(1), input.send(Packet::disconnect()))
                        .await;
                if tokio::time::timeout(Duration::from_secs(2), &mut task)
                    .await
                    .is_err()
                {
                    task.abort();
                }
            });
        }
    }
}
const STARTUP_WINDOW: Duration = Duration::from_secs(20);
const STREAM_TIMEOUT: Duration = Duration::from_secs(8);

struct DisplayTarget {
    profile: Profile,
    pid: u32,
    boot_deadline: Option<Instant>,
}

impl DisplayTarget {
    // Android may not send stream headers until it draws its first surface.
    // Discovery retries share one startup window, never a new one per attempt.
    fn take_stream_timeout(&mut self, now: Instant) -> Duration {
        self.boot_deadline
            .take()
            .map(|end| end.saturating_duration_since(now))
            .unwrap_or_default()
            .max(STREAM_TIMEOUT)
    }
}

// During startup the discovery file may not exist yet, or the first stream
// may time out just before Android draws. Keep normal reconnects conservative.
fn display_retry_delay(starting: bool, elapsed: Duration, failures: u32) -> Duration {
    if starting && elapsed < STARTUP_WINDOW {
        Duration::from_millis((100 << failures.min(3)).min(500))
    } else {
        Duration::from_secs(2)
    }
}

impl Session {
    pub fn open(backend: Backend, profile: Profile, pid: u32) -> Self {
        Self::connect(
            backend,
            DisplayTarget {
                profile,
                pid,
                boot_deadline: None,
            },
        )
    }

    /// Only for the first display requested by a successful explicit Start.
    pub fn open_after_start(backend: Backend, profile: Profile, pid: u32) -> Self {
        Self::connect(
            backend,
            DisplayTarget {
                profile,
                pid,
                boot_deadline: Some(Instant::now() + STARTUP_WINDOW),
            },
        )
    }

    fn connect(backend: Backend, mut target: DisplayTarget) -> Self {
        let suspend_stream = cfg!(debug_assertions)
            && std::env::var("ANDROID_HUB_SUSPEND_STREAM").as_deref() == Ok("1");
        let shared = Arc::new(Mutex::new(Latest {
            visibility: suspend_stream.then(|| watch::Sender::new(false)),
            ..Latest::default()
        }));
        let measuring = metrics::start(&shared, target.pid);
        let output = shared.clone();
        let updates = Arc::new(Notify::new());
        let changed = updates.clone();
        let (input, mut events) = mpsc::channel(64);
        let gate = Arc::new(Mutex::new(InputGate {
            measuring,
            coalesce: cfg!(debug_assertions)
                && std::env::var("ANDROID_HUB_COALESCE_DRAG").as_deref() == Ok("1"),
            ..Default::default()
        }));
        let connection = gate.clone();
        let task = runtime().spawn(async move {
            let opened = Instant::now();
            let mut starting = true;
            let mut failures = 0;
            let mut try_mmap = cfg!(all(target_os = "macos", debug_assertions))
                && std::env::var("ANDROID_HUB_MMAP").as_deref() == Ok("1");
            loop {
                let result = run(
                    &backend,
                    &mut target,
                    &output,
                    &changed,
                    &mut events,
                    &connection,
                    &mut try_mmap,
                )
                .await;
                starting &= !connection.lock().unwrap().ready;
                let disconnected = suspend_input(&connection, &mut events);
                if result.is_ok() || disconnected {
                    break;
                }
                if let Err(error) = result {
                    let mut state = output.lock().unwrap();
                    if let Some(m) = &mut state.metrics {
                        m.error();
                    }
                    state.frame = None;
                    state.feedback = None;
                    state.error = Some(error);
                    changed.notify_one();
                }
                let delay = display_retry_delay(starting, opened.elapsed(), failures);
                failures += 1;
                tokio::time::sleep(delay).await;
            }
        });
        Self {
            shared,
            updates,
            input: InputSender {
                sender: input,
                gate,
            },
            task: Some(task),
        }
    }
    /// Coalesced wakeups: pixels stay in the single latest-frame slot.
    pub fn updates(&self) -> Arc<Notify> {
        self.updates.clone()
    }
    /// Coalesce UI wakeups and signal the optional QA stream suspension policy.
    pub fn set_minimized(&self, minimized: bool) {
        if self.shared.lock().unwrap().set_minimized(minimized) {
            self.updates.notify_one();
        }
    }
    pub fn take_frame(&self) -> (Option<Frame>, Option<String>, Option<String>) {
        let mut state = self.shared.lock().unwrap();
        state.take()
    }
    pub fn send(&self, input: Input) -> Result<(), String> {
        self.input.send(input)
    }
    /// Identifies the input connection, even when reconnecting to the same PID.
    pub fn input_generation(&self) -> Option<u64> {
        let gate = self.input.gate.lock().unwrap();
        gate.ready.then_some(gate.generation)
    }
    pub fn send_in_generation(&self, input: Input, generation: u64) -> Result<(), String> {
        self.input.send_checked(input, Some(generation))
    }
}
#[derive(Default)]
struct InputGate {
    ready: bool,
    releasing: bool,
    generation: u64,
    pressed: bool,
    measuring: bool,
    coalesce: bool,
    tail: Option<DragSlot>,
}

struct Queued {
    input: Input,
    queued_at: Option<Instant>,
    merged: u64,
}

// Only an unconsumed drag at the very end of this session's FIFO is replaceable.
// The worker takes ownership before sending. No waiting for a frame or a timer.
type DragSlot = Arc<Mutex<Option<Queued>>>;
enum Packet {
    Single(Queued),
    Drag(DragSlot),
}

impl Packet {
    fn disconnect() -> Self {
        Self::Single(Queued {
            input: Input::Disconnect,
            queued_at: None,
            merged: 0,
        })
    }

    fn take(self) -> Queued {
        match self {
            Self::Single(event) => event,
            Self::Drag(slot) => slot
                .lock()
                .unwrap()
                .take()
                .expect("one receiver per drag slot"),
        }
    }
}

struct InputSender {
    sender: mpsc::Sender<Packet>,
    gate: Arc<Mutex<InputGate>>,
}
fn suspend_input(gate: &Mutex<InputGate>, events: &mut mpsc::Receiver<Packet>) -> bool {
    let mut state = gate.lock().unwrap();
    state.ready = false;
    state.releasing = false;
    state.pressed = false;
    state.tail = None;
    state.generation = state.generation.wrapping_add(1);
    let mut disconnected = false;
    while let Ok(input) = events.try_recv() {
        disconnected |= matches!(input.take().input, Input::Disconnect);
    }
    disconnected
}
impl InputSender {
    fn send(&self, input: Input) -> Result<(), String> {
        self.send_checked(input, None)
    }
    fn send_checked(&self, input: Input, generation: Option<u64>) -> Result<(), String> {
        if let Input::Clipboard(text) = &input {
            validate_clipboard(text)?;
        }
        let mut gate = self.gate.lock().unwrap();
        if generation.is_some_and(|expected| expected != gate.generation) {
            return Err("Phiên input đã thay đổi; hãy thao tác lại".into());
        }
        if !gate.ready {
            return Err("Màn hình đang kết nối lại; hãy thử lại sau".into());
        }
        if gate.releasing {
            // One pointer: repeated releases are redundant. Do not allow a new
            // press/key to overtake the release waiting for queue capacity.
            return if matches!(input, Input::Mouse { down: false, .. }) {
                Ok(())
            } else {
                Err("Input đang bận; hãy thử lại".into())
            };
        }
        let drag = matches!(input, Input::Drag { .. });
        if drag && !gate.pressed {
            // The press may have been rejected, released or invalidated by rotation.
            return Ok(());
        }
        let mut event = Queued {
            input,
            queued_at: gate.measuring.then(Instant::now),
            merged: 0,
        };
        if drag && let Some(slot) = &gate.tail {
            let mut pending = slot.lock().unwrap();
            if let Some(previous) = pending.as_ref() {
                event.merged = previous.merged + 1;
                *pending = Some(event);
                return Ok(());
            }
        }
        gate.tail = None;
        match self.sender.try_reserve() {
            Ok(permit) => {
                match event.input {
                    Input::Mouse { down, .. } => gate.pressed = down,
                    Input::Rotate => gate.pressed = false,
                    _ => {}
                }
                if drag && gate.coalesce {
                    let slot = Arc::new(Mutex::new(Some(event)));
                    gate.tail = Some(slot.clone());
                    permit.send(Packet::Drag(slot));
                } else {
                    permit.send(Packet::Single(event));
                }
                Ok(())
            }
            Err(mpsc::error::TrySendError::Full(_))
                if matches!(event.input, Input::Mouse { down: false, .. }) =>
            {
                gate.pressed = false;
                gate.releasing = true;
                let generation = gate.generation;
                let sender = self.sender.clone();
                let pending = self.gate.clone();
                runtime().spawn(async move {
                    let permit = sender.reserve_owned().await;
                    let mut gate = pending.lock().unwrap();
                    if gate.generation == generation {
                        if gate.ready
                            && let Ok(permit) = permit
                        {
                            permit.send(Packet::Single(event));
                        }
                        gate.releasing = false;
                    }
                });
                Ok(())
            }
            Err(_) => Err("Input đang bận; hãy thử lại".into()),
        }
    }
}

fn validate_clipboard(text: &str) -> Result<(), String> {
    if text.is_empty() {
        return Err("Clipboard không có văn bản".into());
    }
    if text.len() > 64 * 1024 {
        return Err("Văn bản clipboard vượt giới hạn 64 KiB".into());
    }
    Ok(())
}
fn discovery(pid: u32) -> Result<(u16, String), String> {
    let home = std::env::var_os("HOME").ok_or("Thiếu HOME")?;
    let file = PathBuf::from(home).join(format!(
        "Library/Caches/TemporaryItems/avd/running/pid_{pid}.ini"
    ));
    let content =
        std::fs::read_to_string(file).map_err(|_| "Đang chờ cổng màn hình của emulator…")?;
    let value = |key: &str| {
        content
            .lines()
            .filter_map(|l| l.split_once('='))
            .find(|(k, _)| k.trim() == key)
            .map(|(_, v)| v.trim().to_string())
    };
    let port = value("grpc.port")
        .and_then(|p| p.parse().ok())
        .ok_or("Thiếu cổng màn hình")?;
    let token = value("grpc.token")
        .filter(|s| !s.is_empty())
        .ok_or("Máy mở bằng phiên bản cũ. Dừng rồi mở lại máy để dùng màn hình trong Hub.")?;
    Ok((port, token))
}
async fn verified_endpoint(
    backend: &Backend,
    target: &DisplayTarget,
) -> Result<(u16, String), String> {
    let pid = target.pid;
    // Reject discovery files for a process no longer belonging to this profile.
    let b = backend.clone();
    let id = target.profile.id.clone();
    let valid = tokio::task::spawn_blocking(move || {
        b.snapshot()
            .map(|s| s.runtime.get(&id).and_then(|r| r.pid) == Some(pid))
    })
    .await
    .map_err(|_| "Không đọc được engine")??;
    if !valid {
        return Err("Engine đã dừng hoặc thay đổi".into());
    }
    let (port, token) = discovery(pid)?;
    if port != target.profile.port + 3000 {
        return Err("Cổng màn hình không thuộc phiên Hub này; mở lại máy từ Hub".into());
    }
    Ok((port, token))
}

struct ImageStream {
    rpc: tonic::Streaming<proto::Image>,
    #[cfg(target_os = "macos")]
    region: Option<region::Region>,
}

async fn next_frame(stream: &mut ImageStream, bounds: FrameBounds) -> Result<Frame, String> {
    loop {
        let image = stream
            .rpc
            .message()
            .await
            .map_err(|_| "Stream màn hình bị ngắt")?
            .ok_or("Engine đã đóng stream")?;
        let fmt = image.format.ok_or("Thiếu định dạng frame")?;
        if fmt.width == 0 || fmt.height == 0 {
            continue;
        }
        let pixels = image.image;
        #[cfg(target_os = "macos")]
        let pixels = if pixels.is_empty()
            && let Some(region) = stream.region.as_mut()
        {
            let len = (fmt.width as usize)
                .checked_mul(fmt.height as usize)
                .and_then(|n| n.checked_mul(4))
                .filter(|n| bounds.accepts(&fmt, *n))
                .ok_or("Frame không hợp lệ")?;
            region.snapshot(len).ok_or("Frame không hợp lệ")?
        } else {
            // Some emulator versions may accept the request but send inline data.
            stream.region = None;
            pixels
        };
        if !bounds.accepts(&fmt, pixels.len()) {
            return Err("Frame không hợp lệ".into());
        }
        return Ok(Frame {
            width: fmt.width,
            height: fmt.height,
            rotation: fmt.rotation.map_or(0, |r| r.rotation.rem_euclid(4) as u8),
            pixels,
        });
    }
}

// A static stream costs little and reopening it delays the first touch.
// Count only frames received during one uninterrupted stay in the Dock.
#[derive(Default)]
struct HiddenTraffic {
    start: Option<Instant>,
    frames: u32,
}

impl HiddenTraffic {
    fn should_suspend(&mut self, hidden: &mut watch::Receiver<bool>, now: Instant) -> bool {
        let hidden = hidden.borrow_and_update();
        if hidden.has_changed() {
            *self = Self::default();
        }
        if !*hidden {
            return false;
        }
        if self
            .start
            .is_none_or(|start| now.duration_since(start) > Duration::from_millis(250))
        {
            self.start = Some(now);
            self.frames = 0;
        }
        self.frames += 1;
        self.frames >= 6
    }
}

// The input gate is closed until a validated frame arrives, so the only
// packet that can be queued during this wait is Session::drop's disconnect.
async fn first_frame(
    frame: impl Future<Output = Result<Frame, String>>,
    deadline: tokio::time::Instant,
    events: &mut mpsc::Receiver<Packet>,
    gate: &Mutex<InputGate>,
) -> Result<Option<Frame>, String> {
    tokio::select! {
        biased;
        _ = events.recv() => Ok(None),
        result = tokio::time::timeout_at(deadline, frame) => {
            let frame = result.map_err(|_| "Chờ khung hình đầu tiên quá thời gian")??;
            gate.lock().unwrap().ready = true;
            Ok(Some(frame))
        }
    }
}

#[allow(clippy::result_large_err)] // tonic interceptor requires its concrete Status type.
async fn run(
    backend: &Backend,
    target: &mut DisplayTarget,
    shared: &Arc<Mutex<Latest>>,
    changed: &Notify,
    events: &mut mpsc::Receiver<Packet>,
    gate: &Mutex<InputGate>,
    try_mmap: &mut bool,
) -> Result<(), String> {
    let pid = target.pid;
    let (port, token) = verified_endpoint(backend, target).await?;
    let channel = Endpoint::from_shared(format!("http://127.0.0.1:{port}"))
        .map_err(|_| "Cổng không hợp lệ")?
        .connect_timeout(Duration::from_secs(2))
        .connect()
        .await
        .map_err(|_| "Đang kết nối màn hình…")?;
    let auth: MetadataValue<_> = format!("Bearer {token}")
        .parse()
        .map_err(|_| "Token không hợp lệ")?;
    let mut client =
        EmulatorControllerClient::with_interceptor(channel, move |mut req: Request<()>| {
            req.metadata_mut().insert("authorization", auth.clone());
            Ok(req)
        })
        .max_decoding_message_size(MAX_FRAME_MESSAGE_BYTES);
    let timeout = target.take_stream_timeout(Instant::now());
    let p = &target.profile;
    let mut bounds = FrameBounds::for_profile(p);
    // After any failed MMAP connection the normal authenticated reconnect
    // uses inline RGBA for the rest of this session, including subsequent resumes.
    bounds.mmap = std::mem::take(try_mmap);
    // Headers, pointer release and the first usable pixels share the startup budget.
    let deadline = tokio::time::Instant::now() + timeout;
    let mut stream = establish_input(&mut client, bounds, timeout).await?;
    let Some(mut frame) =
        first_frame(next_frame(&mut stream, bounds), deadline, events, gate).await?
    else {
        return Ok(());
    };
    // Poll frames independently: guest input setup/ack must never stall rendering.
    let mut visibility = shared
        .lock()
        .unwrap()
        .visibility
        .as_ref()
        .map(watch::Sender::subscribe);
    let mut screen = client.clone();
    let frames = async {
        let mut traffic = HiddenTraffic::default();
        loop {
            if shared.lock().unwrap().publish(frame) {
                changed.notify_one();
            }
            let Some(hidden) = &mut visibility else {
                frame = next_frame(&mut stream, bounds).await?;
                continue;
            };
            if !traffic.should_suspend(hidden, Instant::now()) {
                frame = next_frame(&mut stream, bounds).await?;
                continue;
            }
            drop(stream);
            traffic = HiddenTraffic::default();
            hidden
                .wait_for(|v| !*v)
                .await
                .map_err(|_| "Phiên hiển thị đã đóng")?;
            // Preserve the input channel. Replaying the initial pointer release here
            // could cancel a real touch that arrived during restore.
            (stream, frame) = tokio::time::timeout(STREAM_TIMEOUT, async {
                let (current_port, current_token) = verified_endpoint(backend, target).await?;
                if current_port != port || current_token != token {
                    return Err("Phiên màn hình đã thay đổi".to_string());
                }
                let mut resumed = open_stream(&mut screen, bounds, STREAM_TIMEOUT).await?;
                let first = next_frame(&mut resumed, bounds).await?;
                Ok((resumed, first))
            })
            .await
            .map_err(|_| "Khôi phục màn hình quá thời gian")??;
        }
    };
    let inputs = async {
        let mut scroll = None;
        while let Some(packet) = events.recv().await {
            let Queued {
                input,
                queued_at,
                merged,
            } = packet.take();
            let wait = queued_at.map(|t| t.elapsed());
            if matches!(input, Input::Disconnect) {
                let _ = tokio::time::timeout(
                    Duration::from_secs(1),
                    client.send_touch(touch(0, 0, false)),
                )
                .await;
                return Ok(());
            }
            if matches!(input, Input::Wheel { .. }) && scroll.is_none() {
                scroll = Some(
                    tokio::time::timeout(
                        Duration::from_secs(8),
                        ScrollBridge::open(backend, p, pid),
                    )
                    .await
                    .map_err(|_| "Thiết lập cuộn quá thời gian")??,
                );
            }
            let clipboard = matches!(&input, Input::Clipboard(_));
            let send = async {
                let result = match input {
                    Input::Disconnect => unreachable!(),
                    Input::Clipboard(text) => {
                        client.set_clipboard(ClipData { text }).await.map(|_| ())
                    }
                    Input::Volume(key) => {
                        // The emulator may acknowledge AudioVolume* over gRPC without
                        // delivering a key. Pin the Android keyevent to this guest.
                        let transport = backend.boot_transport(p, pid).await?;
                        return backend
                            .boot_adb(&[
                                "-t",
                                &transport,
                                "shell",
                                "input",
                                "keyevent",
                                key.android_key(),
                            ])
                            .await
                            .map(|_| ());
                    }
                    Input::Rotate => {
                        // Release a pending gesture before changing the coordinate space.
                        client
                            .send_touch(touch(0, 0, false))
                            .await
                            .map_err(|_| "Input bị ngắt".to_string())?;
                        let current = client
                            .get_physical_model(rotation_query())
                            .await
                            .map_err(|_| "Không đọc được hướng thiết bị".to_string())?
                            .into_inner();
                        let next = next_rotation(current)?;
                        client.set_physical_model(next).await.map(|_| ())
                    }
                    Input::Drag { x, y } => client.send_touch(touch(x, y, true)).await.map(|_| ()),
                    Input::Mouse { x, y, down } => {
                        client.send_touch(touch(x, y, down)).await.map(|_| ())
                    }
                    Input::Wheel { x, y, dx, dy } => {
                        return scroll
                            .as_mut()
                            .ok_or("Chưa kết nối cuộn")?
                            .send(x, y, dx, dy)
                            .await;
                    }
                    Input::Key(key) => client
                        .send_key(KeyboardEvent {
                            key,
                            event_type: 2,
                            ..Default::default()
                        })
                        .await
                        .map(|_| ()),
                };
                result.map_err(|_| "Input bị ngắt".to_string())
            };
            let started = wait.map(|_| Instant::now());
            tokio::time::timeout(Duration::from_secs(2), send)
                .await
                .map_err(|_| "Input quá thời gian")??;
            if let (Some(wait), Some(start)) = (wait, started) {
                let ack = Instant::now();
                shared
                    .lock()
                    .unwrap()
                    .metrics
                    .as_mut()
                    .unwrap()
                    .ack(wait, ack - start, merged);
            }
            if clipboard {
                shared.lock().unwrap().feedback =
                    Some("Đã chép. Nhấn giữ trong Android để dán.".into());
                changed.notify_one();
            }
        }
        Ok(())
    };
    tokio::select! {
        result = frames => result,
        result = inputs => result,
    }
}

fn rotation_query() -> proto::PhysicalModelValue {
    proto::PhysicalModelValue {
        target: proto::physical_model_value::PhysicalType::Rotation as i32,
        ..Default::default()
    }
}

fn next_rotation(current: proto::PhysicalModelValue) -> Result<proto::PhysicalModelValue, String> {
    if current.status != proto::physical_model_value::State::Ok as i32 {
        return Err("Cảm biến xoay thiết bị không khả dụng".into());
    }
    let data = current.value.ok_or("Không đọc được hướng thiết bị")?.data;
    if data.len() != 3 || data.iter().any(|v| !v.is_finite()) {
        return Err("Không đọc được hướng thiết bị".into());
    }
    // Query the physical model rather than the last screenshot: apps may lock
    // their orientation, and queued clicks must still advance sequentially.
    let z = ((data[2] / 90.).round() * 90. + 90.).rem_euclid(360.);
    Ok(proto::PhysicalModelValue {
        value: Some(proto::ParameterValue {
            data: vec![0., 0., z],
        }),
        interpolation: proto::physical_model_value::Interpolation::Step as i32,
        ..rotation_query()
    })
}

// Kept separate so the actual generated RPC client can be tested against a
// transport that accepts requests but never returns response headers.
async fn open_stream<T>(
    client: &mut EmulatorControllerClient<T>,
    bounds: FrameBounds,
    stream_timeout: Duration,
) -> Result<ImageStream, String>
where
    T: tonic::client::GrpcService<tonic::body::BoxBody>,
    T::Error: Into<tonic::codegen::StdError>,
    T::ResponseBody: tonic::codegen::Body<Data = tonic::codegen::Bytes> + Send + 'static,
    <T::ResponseBody as tonic::codegen::Body>::Error: Into<tonic::codegen::StdError> + Send,
{
    #[cfg(target_os = "macos")]
    let region = if bounds.mmap {
        bounds.pixels.checked_mul(4).and_then(region::Region::new)
    } else {
        None
    };
    let mut request = Request::new(ImageFormat {
        #[cfg(target_os = "macos")]
        transport: region.as_ref().map(|r| proto::ImageTransport {
            channel: proto::image_transport::TransportChannel::Mmap as i32,
            handle: r.handle(),
        }),
        format: 1,
        width: bounds.edge,
        height: bounds.edge,
        ..Default::default()
    });
    request.set_timeout(Duration::from_secs(24 * 60 * 60));
    // Bound establishment, not the lifetime of the long-running image stream.
    let stream = tokio::time::timeout(stream_timeout, client.stream_screenshot(request))
        .await
        .map_err(|_| "Mở stream màn hình quá thời gian")?
        .map_err(|_| "Không mở được stream màn hình")?
        .into_inner();
    Ok(ImageStream {
        rpc: stream,
        #[cfg(target_os = "macos")]
        region,
    })
}

async fn establish_input<T>(
    client: &mut EmulatorControllerClient<T>,
    bounds: FrameBounds,
    stream_timeout: Duration,
) -> Result<ImageStream, String>
where
    T: tonic::client::GrpcService<tonic::body::BoxBody>,
    T::Error: Into<tonic::codegen::StdError>,
    T::ResponseBody: tonic::codegen::Body<Data = tonic::codegen::Bytes> + Send + 'static,
    <T::ResponseBody as tonic::codegen::Body>::Error: Into<tonic::codegen::StdError> + Send,
{
    let stream = open_stream(client, bounds, stream_timeout).await?;
    // Release any pointer left down when the previous client disconnected.
    tokio::time::timeout(
        Duration::from_secs(2),
        client.send_touch(touch(0, 0, false)),
    )
    .await
    .map_err(|_| "Kết nối input quá thời gian")?
    .map_err(|_| "Không kết nối được input")?;
    Ok(stream)
}

fn touch(x: i32, y: i32, down: bool) -> TouchEvent {
    TouchEvent {
        touches: vec![Touch {
            x,
            y,
            identifier: 0,
            touch_major: 8,
            touch_minor: 8,
            pressure: if down { 1024 } else { 0 },
            ..Default::default()
        }],
        display: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stream_visibility_tracks_state_even_before_subscription() {
        let mut latest = Latest {
            visibility: Some(watch::Sender::new(false)),
            ..Latest::default()
        };
        latest.set_minimized(true);
        let mut hidden = latest.visibility.as_ref().unwrap().subscribe();
        assert!(*hidden.borrow_and_update());
        latest.set_minimized(true);
        assert!(!hidden.has_changed().unwrap());
        latest.set_minimized(false);
        latest.set_minimized(true);
        latest.set_minimized(false);
        assert!(hidden.has_changed().unwrap());
        assert!(!*hidden.borrow_and_update());
    }

    #[test]
    fn sparse_frames_and_separate_minimizations_do_not_trigger_suspension() {
        let (tx, mut rx) = watch::channel(false);
        let mut traffic = HiddenTraffic::default();
        let now = Instant::now();
        for _ in 0..10 {
            assert!(!traffic.should_suspend(&mut rx, now));
        }
        tx.send_replace(true);
        for i in 0..10 {
            assert!(!traffic.should_suspend(&mut rx, now + Duration::from_secs(i)));
        }
        let later = now + Duration::from_secs(10);
        for _ in 0..5 {
            assert!(!traffic.should_suspend(&mut rx, later));
        }
        tx.send_replace(false);
        tx.send_replace(true);
        for i in 0..6 {
            assert_eq!(
                traffic.should_suspend(&mut rx, later + Duration::from_millis(i * 20)),
                i == 5
            );
        }
    }

    fn pixel(value: u8) -> Frame {
        Frame {
            width: 1,
            height: 1,
            rotation: 0,
            pixels: vec![value; 4],
        }
    }

    #[test]
    fn minimized_keeps_only_latest_and_wakes_once_even_for_static_restore() {
        let mut latest = Latest::default();
        assert!(latest.publish(pixel(1)));
        latest.take();
        assert!(!latest.set_minimized(true));
        assert!(!latest.publish(pixel(2)));
        assert!(!latest.publish(pixel(3)));
        assert!(!latest.set_minimized(true));
        assert!(latest.set_minimized(false));
        assert!(!latest.set_minimized(false));
        assert_eq!(latest.take().0.unwrap().pixels, vec![3; 4]);
        assert!(latest.publish(pixel(4)));
    }

    #[test]
    fn minimize_does_not_hide_boot_recovery_or_clipboard_feedback() {
        let mut latest = Latest::default();
        latest.set_minimized(true);
        assert!(latest.publish(pixel(1)));
        latest.take();
        latest.error = Some("offline".into());
        assert_eq!(latest.take().1.as_deref(), Some("offline"));
        assert!(latest.publish(pixel(2)));
        assert!(latest.take().1.is_none());
        latest.feedback = Some("ok".into());
        assert_eq!(latest.take().2.as_deref(), Some("ok"));
        assert!(latest.take().2.is_none());
        assert!(!latest.set_minimized(false));
    }

    #[test]
    fn native_frames_allow_rotation_and_reject_oversized_or_malformed_payloads() {
        let mut profile = Profile::standard("hub-display".into(), "Display".into(), 5584);
        for (width, height) in [
            (480, 854),
            (720, 1280),
            (1080, 1920),
            (1280, 800),
            (2560, 1600),
        ] {
            profile.width = width;
            profile.height = height;
            let bounds = FrameBounds::for_profile(&profile);
            for (width, height) in [(width, height), (height, width)] {
                let mut format = ImageFormat {
                    format: 1,
                    width,
                    height,
                    ..Default::default()
                };
                let bytes = width as usize * height as usize * 4;
                assert!(bounds.accepts(&format, bytes));
                assert!(!bounds.accepts(&format, bytes - 1));
                assert!(bytes + 65536 < MAX_FRAME_MESSAGE_BYTES);
                format.format = 0;
                assert!(!bounds.accepts(&format, bytes));
            }
            for (width, height) in [
                (bounds.edge + 1, 1),
                (1, bounds.edge + 1),
                (0, 0),
                (u32::MAX, u32::MAX),
            ] {
                assert!(!bounds.accepts(
                    &ImageFormat {
                        format: 1,
                        width,
                        height,
                        ..Default::default()
                    },
                    0,
                ));
            }
            assert!(!bounds.accepts(
                &ImageFormat {
                    format: 1,
                    width: bounds.edge,
                    height: bounds.edge,
                    ..Default::default()
                },
                bounds.edge as usize * bounds.edge as usize * 4,
            ));
        }
    }
    #[test]
    fn rotation_advances_four_quarter_turns_and_rejects_bad_sensor_state() {
        let mut current = proto::PhysicalModelValue {
            value: Some(proto::ParameterValue {
                data: vec![0., 0., 0.],
            }),
            ..rotation_query()
        };
        for z in [90., 180., 270., 0.] {
            current = next_rotation(current).unwrap();
            assert_eq!(current.value.as_ref().unwrap().data, vec![0., 0., z]);
            assert_eq!(
                current.interpolation,
                proto::physical_model_value::Interpolation::Step as i32
            );
        }
        for data in [vec![], vec![0., 90.], vec![0., 0., f32::NAN]] {
            assert!(
                next_rotation(proto::PhysicalModelValue {
                    value: Some(proto::ParameterValue { data }),
                    ..rotation_query()
                })
                .is_err()
            );
        }
        current.status = proto::physical_model_value::State::Disabled as i32;
        assert!(next_rotation(current).is_err());
    }
    #[derive(Clone)]
    struct SilentRpc {
        stall_stream: bool,
        calls: Arc<Mutex<Vec<String>>>,
        requested_sizes: Arc<Mutex<Vec<(u32, u32)>>>,
    }
    impl tonic::codegen::Service<tonic::codegen::http::Request<tonic::body::BoxBody>> for SilentRpc {
        type Response = tonic::codegen::http::Response<tonic::body::BoxBody>;
        type Error = tonic::Status;
        type Future = tonic::codegen::BoxFuture<Self::Response, Self::Error>;

        fn poll_ready(
            &mut self,
            _: &mut std::task::Context<'_>,
        ) -> std::task::Poll<Result<(), Self::Error>> {
            std::task::Poll::Ready(Ok(()))
        }

        fn call(
            &mut self,
            request: tonic::codegen::http::Request<tonic::body::BoxBody>,
        ) -> Self::Future {
            let path = request.uri().path().to_owned();
            self.calls.lock().unwrap().push(path.clone());
            let stall = self.stall_stream || path.ends_with("/sendTouch");
            let requested_sizes = self.requested_sizes.clone();
            Box::pin(async move {
                if path.ends_with("/streamScreenshot") {
                    use prost::Message;
                    use tonic::codegen::Body;
                    let mut body = request.into_body();
                    let mut bytes = Vec::new();
                    while let Some(frame) =
                        std::future::poll_fn(|cx| std::pin::Pin::new(&mut body).poll_frame(cx))
                            .await
                    {
                        if let Ok(data) = frame?.into_data() {
                            bytes.extend_from_slice(&data);
                        }
                    }
                    let format = ImageFormat::decode(&bytes[5..]).unwrap();
                    requested_sizes
                        .lock()
                        .unwrap()
                        .push((format.width, format.height));
                }
                if stall {
                    std::future::pending().await
                } else {
                    Ok(tonic::codegen::http::Response::builder()
                        .header("content-type", "application/grpc")
                        .body(tonic::body::empty_body())
                        .unwrap())
                }
            })
        }
    }

    #[test]
    fn only_first_start_stream_can_use_remaining_boot_time() {
        let now = Instant::now();
        let mut target = DisplayTarget {
            profile: Profile::standard("hub-test".into(), "Test".into(), 5584),
            pid: 42,
            boot_deadline: None,
        };
        assert_eq!(target.take_stream_timeout(now), STREAM_TIMEOUT);
        target.boot_deadline = Some(now + STARTUP_WINDOW);
        assert_eq!(
            target.take_stream_timeout(now + Duration::from_secs(3)),
            Duration::from_secs(17)
        );
        assert_eq!(
            target.take_stream_timeout(now + Duration::from_secs(4)),
            STREAM_TIMEOUT
        );
        for seconds in [18, 25] {
            target.boot_deadline = Some(now + STARTUP_WINDOW);
            assert_eq!(
                target.take_stream_timeout(now + Duration::from_secs(seconds)),
                STREAM_TIMEOUT
            );
        }
    }

    #[test]
    fn fast_retries_are_limited_to_initial_display_setup() {
        for (failures, ms) in [100, 200, 400, 500, 500].into_iter().enumerate() {
            assert_eq!(
                display_retry_delay(true, Duration::from_secs(10), failures as u32),
                Duration::from_millis(ms)
            );
        }
        for (starting, elapsed) in [(true, 20), (false, 1), (false, 30)] {
            assert_eq!(
                display_retry_delay(starting, Duration::from_secs(elapsed), 0),
                Duration::from_secs(2)
            );
        }
    }

    #[tokio::test]
    async fn reopening_only_the_image_stream_never_releases_a_new_touch() {
        let bounds = FrameBounds {
            mmap: false,
            edge: 1280,
            pixels: 720 * 1280,
        };
        let calls = Arc::new(Mutex::new(Vec::new()));
        let mut client = EmulatorControllerClient::new(SilentRpc {
            stall_stream: false,
            calls: calls.clone(),
            requested_sizes: Arc::default(),
        });
        let mut stream = open_stream(&mut client, bounds, Duration::from_secs(1))
            .await
            .unwrap();
        // The fixture sends headers but no usable pixels. Return to the normal
        // reconnect path instead of treating the old frame as a successful resume.
        assert!(next_frame(&mut stream, bounds).await.is_err());
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert!(calls[0].ends_with("/streamScreenshot"));
    }

    #[tokio::test]
    async fn resume_times_out_when_the_engine_no_longer_answers() {
        let mut client = EmulatorControllerClient::new(SilentRpc {
            stall_stream: true,
            calls: Arc::default(),
            requested_sizes: Arc::default(),
        });
        let bounds = FrameBounds {
            mmap: false,
            edge: 1280,
            pixels: 720 * 1280,
        };
        let result = open_stream(&mut client, bounds, Duration::from_millis(50)).await;
        assert_eq!(
            result.err().as_deref(),
            Some("Mở stream màn hình quá thời gian")
        );
    }

    #[tokio::test]
    async fn silent_rpc_headers_cannot_stall_display_handshake_forever() {
        for (stall_stream, expected, call_count) in [
            (true, "Mở stream màn hình quá thời gian", 1),
            (false, "Kết nối input quá thời gian", 2),
        ] {
            let calls = Arc::new(Mutex::new(Vec::new()));
            let requested_sizes = Arc::new(Mutex::new(Vec::new()));
            let mut client = EmulatorControllerClient::new(SilentRpc {
                stall_stream,
                calls: calls.clone(),
                requested_sizes: requested_sizes.clone(),
            });
            let result = tokio::time::timeout(
                Duration::from_secs(12),
                establish_input(
                    &mut client,
                    FrameBounds {
                        mmap: false,
                        edge: 2560,
                        pixels: 2560 * 1600,
                    },
                    STREAM_TIMEOUT,
                ),
            )
            .await
            .expect("handshake exceeded its local deadline");
            assert_eq!(result.err().as_deref(), Some(expected));
            assert_eq!(*requested_sizes.lock().unwrap(), vec![(2560, 2560)]);
            let calls = calls.lock().unwrap();
            assert_eq!(calls.len(), call_count);
            assert!(calls[0].ends_with("/streamScreenshot"));
            if !stall_stream {
                assert!(calls[1].ends_with("/sendTouch"));
            }
        }
    }

    #[tokio::test]
    async fn first_frame_must_arrive_before_input_is_ready_and_disconnect_can_cancel() {
        let (sender, mut events) = mpsc::channel(1);
        let gate = Mutex::new(InputGate::default());
        let expired = tokio::time::Instant::now();
        let timeout = first_frame(std::future::pending(), expired, &mut events, &gate).await;
        assert_eq!(
            timeout.err().as_deref(),
            Some("Chờ khung hình đầu tiên quá thời gian")
        );
        assert!(!gate.lock().unwrap().ready);
        let deadline = tokio::time::Instant::now() + STREAM_TIMEOUT;
        let invalid = first_frame(
            async { Err("Frame không hợp lệ".into()) },
            deadline,
            &mut events,
            &gate,
        )
        .await;
        assert!(invalid.is_err());
        assert!(!gate.lock().unwrap().ready);
        sender.send(Packet::disconnect()).await.unwrap();
        let disconnected = first_frame(std::future::pending(), deadline, &mut events, &gate)
            .await
            .unwrap();
        assert!(disconnected.is_none());
        assert!(!gate.lock().unwrap().ready);
        let valid = async {
            Ok(Frame {
                width: 1,
                height: 1,
                rotation: 0,
                pixels: vec![0; 4],
            })
        };
        assert!(
            first_frame(valid, deadline, &mut events, &gate)
                .await
                .unwrap()
                .is_some()
        );
        assert!(gate.lock().unwrap().ready);
    }

    #[test]
    fn reconnect_discards_old_clipboard_and_blocks_new_inputs_until_ready() {
        let (sender, mut events) = mpsc::channel(4);
        let input = InputSender {
            sender,
            gate: Arc::new(Mutex::new(InputGate {
                ready: true,
                ..Default::default()
            })),
        };
        input.send(Input::Clipboard("old text".into())).unwrap();
        input.send(Input::Key("a".into())).unwrap();
        assert!(!suspend_input(&input.gate, &mut events));
        assert!(events.try_recv().is_err());
        assert!(
            input
                .send(Input::Clipboard("during reconnect".into()))
                .is_err()
        );
        assert!(events.try_recv().is_err());
        input.gate.lock().unwrap().ready = true;
        input.send(Input::Key("new".into())).unwrap();
        assert!(
            matches!(events.try_recv().map(|p|p.take().input), Ok(Input::Key(key)) if key == "new")
        );
        assert!(input.sender.try_send(Packet::disconnect()).is_ok());
        assert!(suspend_input(&input.gate, &mut events));
    }
    #[test]
    fn delayed_clipboard_cannot_cross_reconnect_after_input_is_ready_again() {
        let (sender, mut events) = mpsc::channel(4);
        let input = InputSender {
            sender,
            gate: Arc::new(Mutex::new(InputGate {
                ready: true,
                ..Default::default()
            })),
        };
        let old_generation = input.gate.lock().unwrap().generation;
        input
            .send_checked(Input::Clipboard("before".into()), Some(old_generation))
            .unwrap();
        assert!(
            matches!(events.try_recv().map(|p|p.take().input), Ok(Input::Clipboard(text)) if text == "before")
        );
        assert!(!suspend_input(&input.gate, &mut events));
        input.gate.lock().unwrap().ready = true;
        assert!(
            input
                .send_checked(Input::Clipboard("late".into()), Some(old_generation))
                .is_err()
        );
        assert!(events.try_recv().is_err());
        for stale in [
            Input::Mouse {
                x: 4,
                y: 5,
                down: true,
            },
            Input::Mouse {
                x: 4,
                y: 5,
                down: false,
            },
            Input::Key("GoHome".into()),
            Input::Rotate,
            Input::Volume(VolumeKey::ToggleMute),
            Input::Wheel {
                x: 4,
                y: 5,
                dx: 0,
                dy: 120,
            },
        ] {
            assert!(input.send_checked(stale, Some(old_generation)).is_err());
        }
        assert!(events.try_recv().is_err());
        let current = input.gate.lock().unwrap().generation;
        input
            .send_checked(Input::Clipboard("fresh".into()), Some(current))
            .unwrap();
        assert!(
            matches!(events.try_recv().map(|p|p.take().input), Ok(Input::Clipboard(text)) if text == "fresh")
        );
    }

    #[test]
    fn clipboard_limits_utf8_bytes_without_rejecting_unicode() {
        assert!(validate_clipboard("Tiếng Việt 🙂").is_ok());
        assert!(validate_clipboard("").is_err());
        assert!(validate_clipboard(&"a".repeat(65536)).is_ok());
        assert!(validate_clipboard(&"🙂".repeat(16385)).is_err());
    }
    fn drag_queue(capacity: usize) -> (InputSender, mpsc::Receiver<Packet>) {
        let (sender, events) = mpsc::channel(capacity);
        (
            InputSender {
                sender,
                gate: Arc::new(Mutex::new(InputGate {
                    ready: true,
                    coalesce: true,
                    measuring: true,
                    ..Default::default()
                })),
            },
            events,
        )
    }

    fn press(down: bool) -> Input {
        Input::Mouse { x: 1, y: 1, down }
    }

    #[test]
    fn coalescing_only_replaces_adjacent_unconsumed_moves() {
        let (sender, mut rx) = drag_queue(16);
        sender.send(press(true)).unwrap();
        for x in 1..=1000 {
            sender.send(Input::Drag { x, y: 1 }).unwrap();
        }
        sender.send(Input::Key("a".into())).unwrap();
        sender.send(Input::Drag { x: 8, y: 1 }).unwrap();
        sender
            .send(Input::Wheel {
                x: 1,
                y: 1,
                dx: 1,
                dy: 0,
            })
            .unwrap();
        sender.send(Input::Drag { x: 9, y: 1 }).unwrap();
        sender.send(press(false)).unwrap();
        sender.send(Input::Drag { x: 10, y: 1 }).unwrap();
        let mut pop = || rx.try_recv().unwrap().take();
        assert!(matches!(pop().input, Input::Mouse { down: true, .. }));
        let last = pop();
        assert_eq!(last.merged, 999);
        assert!(last.queued_at.is_some());
        assert!(matches!(last.input, Input::Drag { x: 1000, .. }));
        assert!(matches!(pop().input, Input::Key(_)));
        assert!(matches!(pop().input, Input::Drag { x: 8, .. }));
        assert!(matches!(pop().input, Input::Wheel { .. }));
        assert!(matches!(pop().input, Input::Drag { x: 9, .. }));
        assert!(matches!(pop().input, Input::Mouse { down: false, .. }));
        assert!(rx.is_empty());
    }

    #[test]
    fn a_taken_move_is_immutable_and_rotation_or_reconnect_ends_the_drag() {
        let (sender, mut rx) = drag_queue(4);
        sender.send(press(true)).unwrap();
        rx.try_recv().unwrap();
        sender.send(Input::Drag { x: 2, y: 1 }).unwrap();
        let sent = rx.try_recv().unwrap().take();
        sender.send(Input::Drag { x: 3, y: 1 }).unwrap();
        sender.send(Input::Rotate).unwrap();
        sender.send(Input::Drag { x: 4, y: 1 }).unwrap();
        assert!(matches!(sent.input, Input::Drag { x: 2, .. }));
        assert!(matches!(
            rx.try_recv().unwrap().take().input,
            Input::Drag { x: 3, .. }
        ));
        assert!(matches!(rx.try_recv().unwrap().take().input, Input::Rotate));
        assert!(rx.is_empty());
        sender.send(press(true)).unwrap();
        sender.send(Input::Drag { x: 5, y: 1 }).unwrap();
        assert!(!suspend_input(&sender.gate, &mut rx));
        sender.gate.lock().unwrap().ready = true;
        assert!(
            sender
                .send_checked(Input::Drag { x: 6, y: 1 }, Some(0))
                .is_err()
        );
        sender.send(Input::Drag { x: 7, y: 1 }).unwrap();
        assert!(rx.is_empty());
    }

    #[tokio::test]
    async fn a_full_queue_still_delivers_the_latest_move_before_release() {
        let (sender, mut rx) = drag_queue(2);
        sender.send(press(true)).unwrap();
        for x in 1..=80 {
            sender.send(Input::Drag { x, y: 1 }).unwrap();
        }
        sender.send(press(false)).unwrap();
        assert!(sender.send(press(true)).is_err());
        assert!(matches!(
            rx.try_recv().unwrap().take().input,
            Input::Mouse { down: true, .. }
        ));
        assert!(matches!(
            rx.try_recv().unwrap().take().input,
            Input::Drag { x: 80, .. }
        ));
        let up = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .unwrap()
            .unwrap()
            .take();
        assert!(matches!(up.input, Input::Mouse { down: false, .. }));
        assert!(rx.is_empty());
    }

    #[tokio::test]
    async fn full_queue_release_cannot_be_overtaken_or_spawn_unbounded_waiters() {
        for capacity in [1, 64] {
            assert_full_queue_release(capacity).await;
        }
    }
    async fn assert_full_queue_release(capacity: usize) {
        let (sender, mut events) = mpsc::channel(capacity);
        let input = InputSender {
            sender,
            gate: Arc::new(Mutex::new(InputGate {
                ready: true,
                ..Default::default()
            })),
        };
        for x in 0..capacity {
            input
                .send(Input::Mouse {
                    x: x as i32,
                    y: 1,
                    down: true,
                })
                .unwrap();
        }
        input
            .send(Input::Mouse {
                x: 2,
                y: 2,
                down: false,
            })
            .unwrap();
        for _ in 0..100 {
            input
                .send(Input::Mouse {
                    x: 9,
                    y: 9,
                    down: false,
                })
                .unwrap();
            assert!(
                input
                    .send(Input::Mouse {
                        x: 3,
                        y: 3,
                        down: true
                    })
                    .is_err()
            );
        }
        assert!(input.send(Input::Key("Home".into())).is_err());
        assert!(
            input
                .send(Input::Wheel {
                    x: 1,
                    y: 1,
                    dx: 120,
                    dy: 0
                })
                .is_err()
        );
        for expected in 0..capacity {
            assert!(
                matches!(events.recv().await.map(|p|p.take().input), Some(Input::Mouse { x, down: true, .. }) if x == expected as i32)
            );
        }
        assert!(matches!(
            tokio::time::timeout(Duration::from_secs(2), events.recv())
                .await
                .unwrap()
                .map(|p| p.take().input),
            Some(Input::Mouse {
                x: 2,
                y: 2,
                down: false
            })
        ));
        // Wait for the sender to finish clearing its pending-release gate.
        tokio::time::timeout(Duration::from_secs(2), async {
            loop {
                if !input.gate.lock().unwrap().releasing {
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        assert!(events.try_recv().is_err());
        input
            .send(Input::Mouse {
                x: 3,
                y: 3,
                down: true,
            })
            .unwrap();
        assert!(matches!(
            events.recv().await.map(|p| p.take().input),
            Some(Input::Mouse {
                x: 3,
                down: true,
                ..
            })
        ));
    }
}
