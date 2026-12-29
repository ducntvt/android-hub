//! USB display/input and opt-in emulator audio. No host forwards or default device.
mod control;
use crate::{Backend, adb};
pub use control::{Action, Controller, Point};
use futures_util::StreamExt;
use radb::{
    AdbDevice,
    beans::{DeviceLong, DeviceState},
    protocols::tokio_async::AdbProtocol,
};
use std::{hash::BuildHasher, time::Duration};
use tokio::sync::mpsc;
use tokio::{
    io::AsyncReadExt,
    net::TcpStream,
    time::{sleep, timeout},
};

const SERVER: &[u8] = include_bytes!("../assets/scrcpy/scrcpy-server-v5.2");
const MAX_PACKET: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Ready,
    Unauthorized,
    Offline,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Phone {
    pub serial: String,
    pub id: u64,
    pub label: String,
    pub status: Status,
}
impl std::fmt::Debug for Phone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Phone")
            .field("id", &self.id)
            .field("status", &self.status)
            .finish()
    }
}
fn phones(devices: Vec<DeviceLong>) -> Vec<Phone> {
    devices
        .into_iter()
        .filter_map(|d| {
            // libusb may omit usb: on macOS. Exclude TCP, mDNS wireless debugging and AVDs.
            if d.serial.is_empty()
                || d.serial.contains(':')
                || d.serial.contains("._adb")
                || d.serial.starts_with("emulator-")
                || d.serial.starts_with("localfilesystem")
            {
                return None;
            }
            let id = d.transport_id.filter(|id| *id != 0)?;
            let status = match d.state {
                DeviceState::Device => Status::Ready,
                DeviceState::Unauthorized => Status::Unauthorized,
                _ => Status::Offline,
            };
            let label = d
                .model
                .filter(|m| !m.is_empty())
                .map(|m| m.replace('_', " ").chars().take(32).collect())
                .unwrap_or_else(|| "Android".to_owned());
            Some(Phone {
                serial: d.serial,
                id,
                label,
                status,
            })
        })
        .collect()
}

impl Backend {
    /// Reconnect only when the track socket goes away. Idle devices need no polling.
    pub async fn monitor_phones(&self, out: mpsc::Sender<Option<Vec<Phone>>>) {
        let Some(client) = adb::client() else {
            let _ = out.send(None).await;
            return;
        };
        loop {
            if let Ok(Ok(stream)) =
                timeout(Duration::from_secs(4), client.track_devices_long()).await
            {
                tokio::pin!(stream);
                while let Some(Ok(snapshot)) = stream.next().await {
                    if out.send(Some(phones(snapshot))).await.is_err() {
                        return;
                    }
                }
            }
            if out.send(None).await.is_err() {
                return;
            }
            if self.sdk.join("platform-tools/adb").is_file() {
                let _ = self.boot_adb(&["start-server"]).await;
            }
            sleep(Duration::from_secs(3)).await;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Device,
    Server,
    Video,
    Timeout,
    Decoder,
}

pub struct Stream {
    video: TcpStream,
    controller: Option<Controller>,
    // Closing the shell and video socket ends our server. scrcpy unlinks its own jar.
    _shell: TcpStream,
    packet: Vec<u8>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoOptions {
    pub native: bool,
    pub fps: u8,
    pub mbps: u8,
    pub stay_awake: bool,
}
impl Default for VideoOptions {
    fn default() -> Self {
        Self {
            native: true,
            fps: 60,
            mbps: 12,
            stay_awake: false,
        }
    }
}

impl Phone {
    pub fn name(&self) -> &str {
        match self.label.as_str() {
            "SM G996B" | "SM-G996B" => "Galaxy S21+ 5G",
            _ => &self.label,
        }
    }

    async fn verified(&self) -> Result<AdbDevice, Failure> {
        let client = adb::client().ok_or(Failure::Device)?;
        let current = phones(client.devices_long().await.map_err(|_| Failure::Device)?);
        if self.status != Status::Ready || !current.contains(self) {
            return Err(Failure::Device);
        }
        Ok(client.device_by_transport_id(self.id))
    }

    pub async fn android_version(&self) -> Option<String> {
        timeout(Duration::from_secs(3), async {
            let v = self
                .verified()
                .await
                .ok()?
                .shell_trim("getprop ro.build.version.release")
                .await
                .ok()?;
            (!v.is_empty() && v.len() <= 12 && v.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
                .then_some(v)
        })
        .await
        .ok()
        .flatten()
    }

    pub async fn screenshot(&self) -> Result<Vec<u8>, Failure> {
        timeout(Duration::from_secs(12), async {
            capture(self.verified().await?).await
        })
        .await
        .map_err(|_| Failure::Timeout)?
    }

    pub async fn install_apk(&self, path: &std::path::Path) -> Result<(), Failure> {
        let device = timeout(Duration::from_secs(5), self.verified())
            .await
            .map_err(|_| Failure::Timeout)??;
        let nonce = std::collections::hash_map::RandomState::new().hash_one(self.id);
        let tmp = format!("/data/local/tmp/hub-{nonce:016x}.apk");
        let result = timeout(Duration::from_secs(180), async {
            device.push(path, &tmp).await.map_err(|_| Failure::Device)?;
            let reply = device
                .shell(["pm", "install", "-R", tmp.as_str()])
                .await
                .map_err(|_| Failure::Device)?;
            if reply.lines().any(|l| l.trim() == "Success") {
                Ok(())
            } else {
                Err(Failure::Server)
            }
        })
        .await;
        let _ = timeout(
            Duration::from_secs(3),
            device.shell(["rm", "-f", tmp.as_str()]),
        )
        .await;
        result.map_err(|_| Failure::Timeout)?
    }

    pub async fn connect(&self) -> Result<Stream, Failure> {
        self.connect_with_limit(false).await
    }
    pub async fn connect_with_limit(&self, native: bool) -> Result<Stream, Failure> {
        self.connect_with_options(VideoOptions {
            native,
            ..Default::default()
        })
        .await
    }
    pub async fn connect_with_options(&self, options: VideoOptions) -> Result<Stream, Failure> {
        timeout(Duration::from_secs(12), async {
            start(&self.verified().await?, options).await
        })
        .await
        .map_err(|_| Failure::Timeout)?
    }
}

async fn capture(device: AdbDevice) -> Result<Vec<u8>, Failure> {
    let mut bytes = Vec::new();
    let stream = device
        .exec_stream("screencap -p")
        .await
        .map_err(|_| Failure::Device)?;
    stream
        .take(32 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .await
        .map_err(|_| Failure::Video)?;
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") && bytes.ends_with(b"IEND\xaeB`\x82") {
        Ok(bytes)
    } else {
        Err(Failure::Video)
    }
}

pub async fn emulator_screenshot(port: u16) -> Result<Vec<u8>, Failure> {
    timeout(Duration::from_secs(12), async {
        let client = adb::client().ok_or(Failure::Device)?;
        let devices = client.devices_long().await.map_err(|_| Failure::Device)?;
        let id = adb::online(&devices, &format!("emulator-{port}")).map_err(|_| Failure::Device)?;
        capture(client.device_by_transport_id(id)).await
    })
    .await
    .map_err(|_| Failure::Timeout)?
}

// Samsung SM-G996B (Android 15) aborts in CCodec::customConfigVideoEncoder
// with the longer command line. scrcpy 5.2 defaults to control=true and H.264.
fn server_command(id: u32, options: VideoOptions) -> String {
    let VideoOptions {
        native,
        fps,
        mbps,
        stay_awake,
    } = options;
    let fps = fps.clamp(1, 60);
    let bitrate = u32::from(mbps.clamp(1, 32)) * 1_000_000;
    let extra = if stay_awake {
        "stay_awake=true"
    } else {
        "video_codec_options=i-frame-interval=1"
    };
    let max_size = if native { 0 } else { 1920 };
    format!(
        "app_process / com.genymobile.scrcpy.Server 5.2 scid={id:08x} tunnel_forward=true audio=false clipboard_autosync=false power_on=false send_device_meta=false max_size={max_size} max_fps={fps} video_bit_rate={bitrate} {extra}"
    )
}

// Audio-only raw mode has one socket, no dummy byte and no codec header.
fn audio_command(id: u32) -> String {
    format!(
        "app_process / com.genymobile.scrcpy.Server 5.2 scid={id:08x} tunnel_forward=true video=false audio=true audio_codec=raw audio_source=output control=false raw_stream=true power_on=false cleanup=true"
    )
}

pub struct EmulatorAudio {
    pub pcm: TcpStream,
    _shell: TcpStream,
}

impl Backend {
    /// Open raw stereo signed 16-bit little-endian PCM at 48 kHz for a running Hub guest.
    pub async fn emulator_audio(&self, port: u16) -> Result<EmulatorAudio, String> {
        let state = self.snapshot()?;
        let profile = state
            .profiles
            .iter()
            .find(|p| p.port == port)
            .ok_or("No registered Hub emulator on that port")?;
        let pid = state
            .runtime
            .get(&profile.id)
            .and_then(|r| r.pid)
            .ok_or("Hub emulator is not running")?;
        let client = adb::client().ok_or("Audio requires the local ADB server")?;
        let transport = self.boot_transport(profile, pid).await?;
        let device =
            client.device_by_transport_id(transport.parse().map_err(|_| "Invalid ADB transport")?);
        let (pcm, shell, _) = timeout(Duration::from_secs(12), open_server(&device, audio_command))
            .await
            .map_err(|_| "Audio server timed out")?
            .map_err(|e| format!("Cannot open emulator audio: {e:?}"))?;
        Ok(EmulatorAudio { pcm, _shell: shell })
    }
}

async fn open_server(
    device: &AdbDevice,
    command: impl FnOnce(u32) -> String,
) -> Result<(TcpStream, TcpStream, String), Failure> {
    let random = std::collections::hash_map::RandomState::new();
    let id = random.hash_one(std::process::id()) & 0x7fff_ffff;
    let path = format!("/data/local/tmp/hub-{id:08x}.jar");
    let count = device
        .push_reader(SERVER, &path, 0o400)
        .await
        .map_err(|_| Failure::Server)?;
    if count != SERVER.len() {
        return Err(Failure::Server);
    }
    let script = format!("CLASSPATH={path} exec {}", command(id as u32));
    let mut shell = device
        .shell_stream(script)
        .await
        .map_err(|_| Failure::Server)?;
    let service = format!("localabstract:scrcpy_{id:08x}");
    let stream = loop {
        let mut socket = device
            .open_transport(None)
            .await
            .map_err(|_| Failure::Device)?;
        if socket.send_cmd_then_check_okay(&service).await.is_ok() {
            break socket;
        }
        let mut buf = [0; 512];
        tokio::select! {
            _ = sleep(Duration::from_millis(50)) => (),
            result = shell.read(&mut buf) => {
                if !matches!(result, Ok(1..)) { return Err(Failure::Server) }
            }
        }
    };
    Ok((stream, shell, service))
}

async fn start(device: &AdbDevice, options: VideoOptions) -> Result<Stream, Failure> {
    let (mut video, shell, service) = open_server(device, |id| server_command(id, options)).await?;
    // In forward mode the server sends a dummy byte, then blocks until the
    // second socket connects. Waiting for the codec before control deadlocks.
    if video.read_u8().await.map_err(|_| Failure::Server)? != 0 {
        return Err(Failure::Video);
    }
    let mut control = device
        .open_transport(None)
        .await
        .map_err(|_| Failure::Device)?;
    control
        .send_cmd_then_check_okay(&service)
        .await
        .map_err(|_| Failure::Server)?;
    control.set_nodelay(true).map_err(|_| Failure::Device)?;
    let mut magic = [0; 4];
    video
        .read_exact(&mut magic)
        .await
        .map_err(|_| Failure::Server)?;
    if &magic != b"h264" {
        return Err(Failure::Video);
    }
    Ok(Stream {
        video,
        controller: Some(Controller::new(control)),
        _shell: shell,
        packet: Vec::new(),
    })
}

#[derive(Debug, PartialEq, Eq)]
pub enum Packet<'a> {
    Size(u32, u32),
    Config(&'a [u8]),
    Frame { key: bool, bytes: &'a [u8] },
}
impl Stream {
    pub fn take_controller(&mut self) -> Option<Controller> {
        self.controller.take()
    }
    pub async fn next_packet(&mut self) -> Result<Packet<'_>, Failure> {
        read_packet(&mut self.video, &mut self.packet).await
    }
}
// scrcpy 5.2 uses a session record on every rotation, then config and coded frames.
async fn read_packet<'a>(
    reader: &mut (impl tokio::io::AsyncRead + Unpin),
    data: &'a mut Vec<u8>,
) -> Result<Packet<'a>, Failure> {
    let flags = reader.read_u32().await.map_err(|_| Failure::Device)?;
    let middle = reader.read_u32().await.map_err(|_| Failure::Video)?;
    let last = reader.read_u32().await.map_err(|_| Failure::Video)?;
    if flags & 0x80000000 != 0 {
        if !(1..=4096).contains(&middle) || !(1..=4096).contains(&last) {
            return Err(Failure::Video);
        }
        return Ok(Packet::Size(middle, last));
    }
    if !(1..=MAX_PACKET).contains(&(last as usize)) {
        return Err(Failure::Video);
    }
    data.resize(last as usize, 0);
    reader.read_exact(data).await.map_err(|_| Failure::Video)?;
    if flags & 0x40000000 != 0 {
        Ok(Packet::Config(data))
    } else {
        Ok(Packet::Frame {
            key: flags & 0x20000000 != 0,
            bytes: data,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emulator_uses_output_only_with_no_packet_headers() {
        let command = audio_command(42);
        for option in [
            "scid=0000002a",
            "video=false",
            "audio=true",
            "audio_codec=raw",
            "audio_source=output",
            "control=false",
            "raw_stream=true",
            "cleanup=true",
        ] {
            assert!(command.split_ascii_whitespace().any(|arg| arg == option));
        }
    }

    #[test]
    fn samsung_encoder_uses_short_command_for_both_resolutions() {
        for (native, size) in [(true, "max_size=0"), (false, "max_size=1920")] {
            let command = server_command(
                0x7fff_ffff,
                VideoOptions {
                    native,
                    ..Default::default()
                },
            );
            // Keep argv within the longest known working invocation on this phone.
            assert!(command.len() <= 243);
            for option in [
                size,
                "clipboard_autosync=false",
                "power_on=false",
                "audio=false",
            ] {
                assert!(command.split_whitespace().any(|arg| arg == option));
            }
        }
    }

    #[test]
    fn usb_custom_quality_stays_within_samsung_command_budget() {
        for stay_awake in [false, true] {
            let command = server_command(
                0x7fffffff,
                VideoOptions {
                    native: false,
                    fps: 45,
                    mbps: 24,
                    stay_awake,
                },
            );
            assert!(command.len() <= 243);
            assert!(command.contains("max_fps=45 video_bit_rate=24000000"));
            assert_eq!(command.contains("stay_awake=true"), stay_awake);
        }
    }

    fn device(serial: &str, state: DeviceState, id: u64) -> DeviceLong {
        DeviceLong {
            serial: serial.into(),
            state,
            usb: None,
            product: None,
            model: Some("SM_S928B".into()),
            device: None,
            transport_id: Some(id),
        }
    }

    #[test]
    fn isolates_usb_phones_and_hides_serials() {
        let list = phones(vec![
            device("emulator-5584", DeviceState::Device, 1),
            device("192.168.1.8:5555", DeviceState::Device, 2),
            device("adb-name._adb-tls-connect._tcp", DeviceState::Device, 3),
            device("R0001", DeviceState::Device, 0),
            device("R0002", DeviceState::Unauthorized, 4),
            device("R0003", DeviceState::Device, 5),
            device("R0004", DeviceState::Offline, 6),
        ]);
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].status, Status::Unauthorized);
        assert_eq!(list[1].label, "SM S928B");
        assert_eq!(list[1].status, Status::Ready);
        assert_eq!(list[2].status, Status::Offline);
        assert!(!format!("{list:?}").contains("R000"));
        assert!(!list.contains(&phones(vec![device("R0003", DeviceState::Device, 7)])[0]));
    }

    #[test]
    fn server_matches_upstream_release() {
        assert_eq!(
            crate::images::digest(SERVER),
            "24c077cb675b72adfa759e9d46a561585201a999fba172e196de85c71aae7e56"
        );
    }

    fn header(flags: u32, middle: u32, last: u32) -> Vec<u8> {
        [flags, middle, last]
            .into_iter()
            .flat_map(u32::to_be_bytes)
            .collect()
    }

    #[tokio::test]
    async fn v52_rotation_config_key_and_delta() {
        let mut data = vec![];
        let bytes = [
            header(0x80000000, 720, 1280),
            header(0x40000000, 0, 1),
            vec![7],
            header(0x20000000, 99, 2),
            vec![1, 2],
            header(0, 110, 1),
            vec![3],
            header(0x80000001, 1280, 720),
        ]
        .concat();
        let mut src = &bytes[..];
        for expected in [
            Packet::Size(720, 1280),
            Packet::Config(&[7]),
            Packet::Frame {
                key: true,
                bytes: &[1, 2],
            },
            Packet::Frame {
                key: false,
                bytes: &[3],
            },
            Packet::Size(1280, 720),
        ] {
            assert_eq!(read_packet(&mut src, &mut data).await.unwrap(), expected);
        }
        assert_eq!(read_packet(&mut src, &mut data).await, Err(Failure::Device));
    }

    #[tokio::test]
    async fn reject_bad_lengths_and_truncation() {
        for bytes in [
            header(0x80000000, 0, 1280),
            header(0x80000000, 8192, 720),
            header(0, 0, u32::MAX),
            header(0, 0, 0),
            header(0, 0, 1),
        ] {
            let mut out = vec![];
            assert_eq!(
                read_packet(&mut &bytes[..], &mut out).await,
                Err(Failure::Video)
            );
            assert!(out.len() <= 1);
        }
    }
}
