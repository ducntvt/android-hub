//! Transport selection and shared monitoring. Never authorize an operation from a cached device list.
mod shell;
use crate::{Backend, scroll::transport_identity};
use futures_util::StreamExt;
use radb::{
    AdbClient,
    beans::{DeviceLong, DeviceState},
};
pub(crate) use shell::Shell;
use std::{
    sync::{Arc, Mutex, Weak},
    time::Duration,
};
use tokio::sync::watch;

const LIMIT: Duration = Duration::from_secs(3);
const FAILED: &str = "Chưa đọc được trạng thái Android";
const TIMEOUT: &str = "Kiểm tra Android quá thời gian";

pub(crate) fn client() -> Option<AdbClient> {
    // The console query and subsequent CLI operations must use the same server.
    if std::env::var("ANDROID_HUB_ADB").as_deref() == Ok("cli")
        || [
            "ADB_SERVER_SOCKET",
            "ANDROID_ADB_SERVER_ADDRESS",
            "ANDROID_ADB_SERVER_PORT",
        ]
        .iter()
        .any(|key| std::env::var_os(key).is_some())
    {
        return None;
    }
    Some(AdbClient::default())
}

pub(crate) fn online(devices: &[DeviceLong], serial: &str) -> Result<u64, String> {
    let mut matches = devices.iter().filter(|d| d.serial == serial);
    let id = matches
        .next()
        .filter(|d| d.state == DeviceState::Device)
        .and_then(|d| d.transport_id)
        .filter(|id| *id > 0)
        .ok_or("Không xác định được transport Android")?;
    if matches.next().is_some() {
        return Err("Transport Android không duy nhất".into());
    }
    Ok(id)
}

async fn read_shell(client: &AdbClient, id: u64, command: &str) -> Result<String, String> {
    let session = client
        .device_by_transport_id(id)
        .shell_v2_session(command)
        .await
        .map_err(|_| FAILED)?;
    Shell::Native(session).collect(8192).await
}

type DeviceList = watch::Receiver<Option<Vec<DeviceLong>>>;

// Concurrent boot retries share one socket. The last waiter dropping closes
// the stream, and a disconnected stream is replaced on the next retry.
#[derive(Default)]
struct Monitor(Mutex<Weak<DeviceList>>);
impl Monitor {
    fn subscribe(&self, client: AdbClient) -> Arc<DeviceList> {
        let mut slot = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(current) = slot.upgrade()
            && current.has_changed().is_ok()
        {
            return current;
        }
        let (tx, rx) = watch::channel(None);
        let rx = Arc::new(rx);
        *slot = Arc::downgrade(&rx);
        tokio::spawn(async move {
            let track = async {
                let Ok(updates) = client.track_devices_long().await else {
                    return;
                };
                tokio::pin!(updates);
                while let Some(Ok(snapshot)) = updates.next().await {
                    if tx.send(Some(snapshot)).is_err() {
                        break;
                    }
                }
            };
            tokio::select! { _=tx.closed()=>(), _=track=>() }
        });
        rx
    }
}

// An already-online device may have failed a different probe. Retain its backoff.
async fn became_online(shared: Arc<DeviceList>, serial: &str) -> Option<()> {
    let mut rx = shared.as_ref().clone();
    let mut offline = false;
    loop {
        if let Some(snapshot) = rx.borrow_and_update().as_ref() {
            if online(snapshot, serial).is_ok() {
                return offline.then_some(());
            }
            offline = true;
        }
        rx.changed().await.ok()?;
    }
}

impl Backend {
    pub async fn wait_for_boot_retry(&self, port: u16, delay: Duration) {
        let deadline = tokio::time::Instant::now() + delay;
        if let Some(client) = client() {
            let serial = format!("emulator-{port}");
            static MONITOR: Monitor = Monitor(Mutex::new(Weak::new()));
            match tokio::time::timeout_at(
                deadline,
                became_online(MONITOR.subscribe(client), &serial),
            )
            .await
            {
                Ok(None) => (),
                _ => return,
            }
        }
        tokio::time::sleep_until(deadline).await;
    }

    pub(crate) async fn boot_device(&self, serial: &str) -> Result<String, String> {
        if let Some(client) = client() {
            match tokio::time::timeout(LIMIT, client.devices_long()).await {
                Ok(Ok(devices)) => return online(&devices, serial).map(|id| id.to_string()),
                Err(_) => return Err(TIMEOUT.into()),
                // The SDK client can start the server on first use.
                Ok(Err(radb::AdbError::Io(e)))
                    if e.kind() == std::io::ErrorKind::ConnectionRefused => {}
                // A live server rejected or interrupted this query. Do not
                // silently retry on a potentially different server session.
                Ok(Err(_)) => return Err(FAILED.into()),
            }
        }
        transport_identity(&self.boot_adb(&["devices", "-l"]).await?, serial)
    }

    pub(crate) async fn boot_shell(
        &self,
        transport: &str,
        command: &str,
    ) -> Result<String, String> {
        self.shell_with_timeout(transport, command, LIMIT).await
    }
    pub(crate) async fn shell_with_timeout(
        &self,
        transport: &str,
        command: &str,
        timeout: Duration,
    ) -> Result<String, String> {
        if let Some(client) = client() {
            let id = transport.parse().map_err(|_| FAILED)?;
            return tokio::time::timeout(timeout, read_shell(&client, id, command))
                .await
                .map_err(|_| TIMEOUT.to_owned())?;
        }
        let mut cmd = tokio::process::Command::new(self.sdk.join("platform-tools/adb"));
        cmd.args(["-t", transport, "shell", command]);
        crate::lifecycle::output_bounded(cmd, timeout).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::{TcpListener, TcpStream},
    };

    const SERIAL: &str = "emulator-5584";
    const ONLINE: &str = "emulator-5584 device transport_id:4294967297\n";

    async fn server() -> (AdbClient, TcpListener) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        (AdbClient::new(listener.local_addr().unwrap()), listener)
    }

    async fn accept_command(socket: &mut TcpStream, expected: &str) {
        let mut command = vec![0; expected.len() + 4];
        socket.read_exact(&mut command).await.unwrap();
        assert_eq!(
            command,
            format!("{:04x}{expected}", expected.len()).as_bytes()
        );
        socket.write_all(b"OKAY").await.unwrap();
    }

    async fn snapshot(socket: &mut TcpStream, text: &str) {
        socket
            .write_all(format!("{:04x}{text}", text.len()).as_bytes())
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn list_requires_one_online_device_with_positive_transport() {
        for (entries, expected) in [
            (
                format!("emulator-5554 device transport_id:1\n{ONLINE}"),
                Some(4294967297),
            ),
            (format!("{ONLINE}{ONLINE}"), None),
            ("emulator-5584 offline transport_id:1\n".into(), None),
            ("emulator-5584 device transport_id:0\n".into(), None),
            ("emulator-5584 device\n".into(), None),
        ] {
            let (client, listener) = server().await;
            let serve = async {
                let (mut socket, _) = listener.accept().await.unwrap();
                accept_command(&mut socket, "host:devices-l").await;
                snapshot(&mut socket, &entries).await;
            };
            let (_, devices) = tokio::join!(serve, client.devices_long());
            assert_eq!(online(&devices.unwrap(), SERIAL).ok(), expected);
        }
    }

    #[tokio::test]
    async fn monitor_requires_transition_and_handles_disconnect() {
        let offline = "emulator-5584 offline transport_id:2\n";
        let (client, listener) = server().await;
        let monitor = Monitor::default();
        let shared = monitor.subscribe(client.clone());
        assert!(Arc::ptr_eq(&shared, &monitor.subscribe(client)));
        let (mut socket, _) = listener.accept().await.unwrap();
        accept_command(&mut socket, "host:track-devices-l").await;
        let mut witness = shared.as_ref().clone();
        snapshot(&mut socket, offline).await;
        witness.changed().await.unwrap();
        let wait = became_online(shared.clone(), SERIAL);
        tokio::pin!(wait);
        assert!(futures_util::poll!(&mut wait).is_pending());
        snapshot(&mut socket, ONLINE).await;
        assert_eq!(tokio::time::timeout(LIMIT, wait).await.unwrap(), Some(()));
        assert_eq!(became_online(shared.clone(), SERIAL).await, None);
        let other = became_online(shared, "emulator-5586");
        drop(socket);
        assert_eq!(tokio::time::timeout(LIMIT, other).await.unwrap(), None);
    }

    #[tokio::test]
    async fn monitor_recovers_from_server_restart_and_releases_last_socket() {
        tokio::time::timeout(Duration::from_secs(10), async {
            let (client, listener) = server().await;
            let monitor = Monitor::default();
            let previous = monitor.subscribe(client.clone());
            let (mut first, _) = listener.accept().await.unwrap();
            accept_command(&mut first, "host:track-devices-l").await;
            snapshot(&mut first, ONLINE).await;
            let mut witness = previous.as_ref().clone();
            witness.changed().await.unwrap();
            drop(first);
            assert!(witness.changed().await.is_err());
            // The same endpoint can return the same serial with a different ID.
            // Retaining an old receiver must not prevent a fresh subscription.
            let current = monitor.subscribe(client);
            assert!(!Arc::ptr_eq(&previous, &current));
            let (mut socket, _) = listener.accept().await.unwrap();
            accept_command(&mut socket, "host:track-devices-l").await;
            snapshot(&mut socket, "emulator-5584 device transport_id:9\n").await;
            let mut fresh = current.as_ref().clone();
            fresh.changed().await.unwrap();
            assert_eq!(online(fresh.borrow().as_ref().unwrap(), SERIAL), Ok(9));
            drop(fresh);
            drop(current);
            assert_eq!(socket.read(&mut [0]).await.unwrap(), 0);
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn one_monitor_serves_many_guests_without_waking_unrelated_ports() {
        tokio::time::timeout(Duration::from_secs(10), async {
            for count in [1, 5, 10] {
                let (client, listener) = server().await;
                let monitor = Monitor::default();
                let ports: Vec<_> = (0..count)
                    .map(|i| format!("emulator-{}", 5584 + 2 * i))
                    .collect();
                let mut waits = Vec::new();
                for port in &ports {
                    waits.push(Box::pin(became_online(
                        monitor.subscribe(client.clone()),
                        port.as_str(),
                    )));
                }
                let (mut socket, _) = listener.accept().await.unwrap();
                accept_command(&mut socket, "host:track-devices-l").await;
                let shared = monitor.subscribe(client.clone());
                let mut witness = shared.as_ref().clone();
                snapshot(&mut socket, "").await;
                witness.changed().await.unwrap();
                for wait in &mut waits {
                    assert!(futures_util::poll!(wait.as_mut()).is_pending());
                }
                for (i, port) in ports.iter().enumerate() {
                    snapshot(
                        &mut socket,
                        &format!("{port} device transport_id:{}\n", i + 1),
                    )
                    .await;
                    witness.changed().await.unwrap();
                    assert_eq!(waits[i].as_mut().await, Some(()));
                    for wait in &mut waits[i + 1..] {
                        assert!(futures_util::poll!(wait.as_mut()).is_pending());
                    }
                }
                drop(waits);
                drop(witness);
                drop(shared);
                assert_eq!(socket.read(&mut [0]).await.unwrap(), 0);
            }
        })
        .await
        .unwrap();
    }

    // Return the server's observed transport as stdout. This detects accidental
    // selection by serial or cross-talk between concurrent shell requests.
    #[tokio::test]
    async fn concurrent_shells_stay_pinned_when_replies_arrive_out_of_order() {
        tokio::time::timeout(Duration::from_secs(15), async {
            for count in [1, 5, 10] {
                let (client, listener) = server().await;
                for _ in 0..10 {
                    let mut requests = tokio::task::JoinSet::new();
                    for id in 10..10 + count {
                        let client = client.clone();
                        requests.spawn(async move {
                            let reply = read_shell(&client, id, "getprop sys.boot_completed")
                                .await
                                .unwrap();
                            assert_eq!(reply, id.to_string());
                        });
                    }
                    let mut pending = Vec::new();
                    for _ in 0..count {
                        let (mut socket, _) = listener.accept().await.unwrap();
                        let mut command = [0; 24];
                        socket.read_exact(&mut command).await.unwrap();
                        let id = command
                            .strip_prefix(b"0014host:transport-id:")
                            .unwrap()
                            .to_vec();
                        socket.write_all(b"OKAY").await.unwrap();
                        accept_command(&mut socket, "shell,v2,raw:getprop sys.boot_completed")
                            .await;
                        pending.push((socket, id));
                    }
                    while let Some((mut socket, id)) = pending.pop() {
                        let mut frames = vec![1, 2, 0, 0, 0];
                        frames.extend(id);
                        frames.extend([3, 1, 0, 0, 0, 0]);
                        socket.write_all(&frames).await.unwrap();
                    }
                    while let Some(result) = requests.join_next().await {
                        result.unwrap()
                    }
                }
            }
        })
        .await
        .unwrap();
    }

    async fn shell_request(listener: TcpListener) -> TcpStream {
        let (mut socket, _) = listener.accept().await.unwrap();
        accept_command(&mut socket, "host:transport-id:4294967297").await;
        accept_command(&mut socket, "shell,v2,raw:getprop sys.boot_completed").await;
        socket
    }

    #[tokio::test]
    async fn shell_is_pinned_bounded_and_requires_successful_exit() {
        for (size, code, success) in [
            (2, Some(0), true),
            (8193, Some(0), false),
            (2, Some(1), false),
            (2, None, false),
        ] {
            let (client, listener) = server().await;
            let serve = async {
                let mut socket = shell_request(listener).await;
                let mut frames = vec![1];
                frames.extend((size as u32).to_le_bytes());
                frames.extend(vec![b'1'; size]);
                if let Some(code) = code {
                    frames.extend([3, 1, 0, 0, 0, code]);
                }
                socket.write_all(&frames).await.unwrap();
            };
            let (_, result) = tokio::join!(
                serve,
                read_shell(&client, 4294967297, "getprop sys.boot_completed")
            );
            assert_eq!(result.is_ok(), success);
        }
    }

    #[tokio::test]
    async fn cancelling_shell_closes_socket() {
        let (client, listener) = server().await;
        let task = tokio::spawn(async move {
            read_shell(&client, 4294967297, "getprop sys.boot_completed").await
        });
        let mut socket = tokio::time::timeout(LIMIT, shell_request(listener))
            .await
            .unwrap();
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
        // macOS can reset instead of sending FIN if OKAY is still unread.
        let closed = tokio::time::timeout(LIMIT, socket.read(&mut [0]))
            .await
            .unwrap();
        match closed {
            Ok(n) => assert_eq!(n, 0),
            Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::ConnectionReset),
        }
    }
}
