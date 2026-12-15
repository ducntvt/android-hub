//! Local authenticated display transport. Tokens and guest pixels are never logged.
use crate::{Backend, scroll::ScrollBridge};
use android_hub_domain::Profile;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::{
    sync::{Notify, mpsc},
    task::JoinHandle,
};
use tonic::{Request, metadata::MetadataValue, transport::Endpoint};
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
    edge: u32,
    pixels: usize,
}
impl FrameBounds {
    fn for_profile(profile: &Profile) -> Self {
        Self {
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
    frame: Option<Frame>,
    error: Option<String>,
    feedback: Option<String>,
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
                let _ = tokio::time::timeout(Duration::from_secs(1), input.send(Input::Disconnect))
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
        let shared = Arc::new(Mutex::new(Latest::default()));
        let output = shared.clone();
        let updates = Arc::new(Notify::new());
        let changed = updates.clone();
        let (input, mut events) = mpsc::channel(64);
        let gate = Arc::new(Mutex::new(InputGate::default()));
        let connection = gate.clone();
        let task = runtime().spawn(async move {
            let opened = Instant::now();
            let mut starting = true;
            let mut failures = 0;
            loop {
                let result = run(
                    &backend,
                    &mut target,
                    &output,
                    &changed,
                    &mut events,
                    &connection,
                )
                .await;
                starting &= !connection.lock().unwrap().ready;
                let disconnected = suspend_input(&connection, &mut events);
                if result.is_ok() || disconnected {
                    break;
                }
                if let Err(error) = result {
                    let mut state = output.lock().unwrap();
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
    pub fn take_frame(&self) -> (Option<Frame>, Option<String>, Option<String>) {
        let mut state = self.shared.lock().unwrap();
        (
            state.frame.take(),
            state.error.clone(),
            state.feedback.take(),
        )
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
}
struct InputSender {
    sender: mpsc::Sender<Input>,
    gate: Arc<Mutex<InputGate>>,
}
fn suspend_input(gate: &Mutex<InputGate>, events: &mut mpsc::Receiver<Input>) -> bool {
    let mut state = gate.lock().unwrap();
    state.ready = false;
    state.releasing = false;
    state.generation = state.generation.wrapping_add(1);
    let mut disconnected = false;
    while let Ok(input) = events.try_recv() {
        disconnected |= matches!(input, Input::Disconnect);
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
        match self.sender.try_send(input) {
            Ok(()) => Ok(()),
            Err(mpsc::error::TrySendError::Full(input @ Input::Mouse { down: false, .. })) => {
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
                            permit.send(input);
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
#[allow(clippy::result_large_err)] // tonic interceptor requires its concrete Status type.
async fn run(
    backend: &Backend,
    target: &mut DisplayTarget,
    shared: &Arc<Mutex<Latest>>,
    changed: &Notify,
    events: &mut mpsc::Receiver<Input>,
    gate: &Mutex<InputGate>,
) -> Result<(), String> {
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
    let bounds = FrameBounds::for_profile(p);
    let mut stream = establish_input(&mut client, bounds, timeout).await?;
    gate.lock().unwrap().ready = true;
    // Poll frames independently: guest input setup/ack must never stall rendering.
    let frames = async {
        loop {
            let image = stream
                .message()
                .await
                .map_err(|_| "Stream màn hình bị ngắt")?
                .ok_or("Engine đã đóng stream")?;
            let fmt = image.format.ok_or("Thiếu định dạng frame")?;
            if fmt.width == 0 || fmt.height == 0 {
                continue;
            }
            if !bounds.accepts(&fmt, image.image.len()) {
                return Err::<(), String>("Frame không hợp lệ".into());
            }
            let mut state = shared.lock().unwrap();
            state.error = None;
            state.frame = Some(Frame {
                width: fmt.width,
                height: fmt.height,
                rotation: fmt.rotation.map_or(0, |r| r.rotation.rem_euclid(4) as u8),
                pixels: image.image,
            });
            changed.notify_one();
        }
    };
    let inputs = async {
        let mut scroll = None;
        while let Some(input) = events.recv().await {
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
            tokio::time::timeout(Duration::from_secs(2), send)
                .await
                .map_err(|_| "Input quá thời gian")??;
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
async fn establish_input<T>(
    client: &mut EmulatorControllerClient<T>,
    bounds: FrameBounds,
    stream_timeout: Duration,
) -> Result<tonic::Streaming<proto::Image>, String>
where
    T: tonic::client::GrpcService<tonic::body::BoxBody>,
    T::Error: Into<tonic::codegen::StdError>,
    T::ResponseBody: tonic::codegen::Body<Data = tonic::codegen::Bytes> + Send + 'static,
    <T::ResponseBody as tonic::codegen::Body>::Error: Into<tonic::codegen::StdError> + Send,
{
    let mut request = Request::new(ImageFormat {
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
        assert!(matches!(events.try_recv(), Ok(Input::Key(key)) if key == "new"));
        input.sender.try_send(Input::Disconnect).unwrap();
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
        assert!(matches!(events.try_recv(), Ok(Input::Clipboard(text)) if text == "before"));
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
        assert!(matches!(events.try_recv(), Ok(Input::Clipboard(text)) if text == "fresh"));
    }

    #[test]
    fn clipboard_limits_utf8_bytes_without_rejecting_unicode() {
        assert!(validate_clipboard("Tiếng Việt 🙂").is_ok());
        assert!(validate_clipboard("").is_err());
        assert!(validate_clipboard(&"a".repeat(65536)).is_ok());
        assert!(validate_clipboard(&"🙂".repeat(16385)).is_err());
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
                matches!(events.recv().await, Some(Input::Mouse { x, down: true, .. }) if x == expected as i32)
            );
        }
        assert!(matches!(
            tokio::time::timeout(Duration::from_secs(2), events.recv())
                .await
                .unwrap(),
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
            events.recv().await,
            Some(Input::Mouse {
                x: 3,
                down: true,
                ..
            })
        ));
    }
}
