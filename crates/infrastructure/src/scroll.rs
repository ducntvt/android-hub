//! Framework scroll events over one guest-bound adb channel, never shell-per-wheel.
#[cfg(windows)]
use crate::windows_fs::PrivateMode;
use crate::{Backend, adb::Shell, err};
use android_hub_domain::Profile;
use futures_util::StreamExt;
use sha2::{Digest, Sha256};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::{fs, io::Write, path::Path, time::Duration};
use tokio::process::Command;

const DEX: &[u8] = include_bytes!("../android/scroll-bridge.dex");
const DEADLINE: Duration = Duration::from_secs(8);

pub(crate) struct ScrollBridge {
    shell: Shell,
    sequence: u64,
}
async fn adb(adb: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new(adb);
    #[cfg(windows)]
    cmd.creation_flags(0x08000000);
    let output = tokio::time::timeout(DEADLINE, cmd.args(args).kill_on_drop(true).output())
        .await
        .map_err(|_| "Thiết lập cuộn quá thời gian")?
        .map_err(err)?;
    if !output.status.success() {
        return Err("Không thiết lập được kênh cuộn Android".into());
    }
    String::from_utf8(output.stdout).map_err(err)
}
pub(crate) fn transport_identity(devices: &str, serial: &str) -> Result<String, String> {
    let mut matches = devices.lines().filter_map(|line| {
        let mut fields = line.split_whitespace();
        if fields.next()? != serial || fields.next()? != "device" {
            return None;
        }
        fields.find_map(|field| field.strip_prefix("transport_id:"))
    });
    let id = matches
        .next()
        .and_then(|id| id.parse::<u64>().ok())
        .filter(|id| *id > 0)
        .ok_or("Không xác định được transport Android")?;
    if matches.next().is_some() {
        return Err("Transport Android không duy nhất".into());
    }
    Ok(id.to_string())
}
pub(crate) fn boot_identity(value: &str) -> Result<&str, String> {
    let value = value.trim();
    if value.len() != 36 || !value.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-') {
        return Err("Không xác định được phiên boot Android".into());
    }
    Ok(value)
}
fn cache_dex(backend: &Backend, hash: &str) -> Result<std::path::PathBuf, String> {
    let directory = backend.runtime().join("scroll-bridge");
    fs::create_dir_all(&directory).map_err(err)?;
    let path = directory.join(format!("{hash}.dex"));
    match fs::symlink_metadata(&path) {
        Ok(meta) if !meta.is_file() => return Err("Cache hỗ trợ cuộn không hợp lệ".into()),
        Ok(_) if fs::read(&path).map_err(err)? == DEX => return Ok(path),
        Ok(_) => {} // A partial cache from an interrupted older build is replaceable.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(err(e)),
    }
    publish_cache(&path, |file| file.write_all(DEX)).map_err(err)?;
    Ok(path)
}

// Publish only complete bytes: another session must never observe a partial DEX.
// Writers use separate staging paths and may atomically replace the same hash
// with identical content. No global lock blocks the display runtime.
fn publish_cache(
    path: &Path,
    write: impl FnOnce(&mut fs::File) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let temporary = path.with_extension(format!("part-{}", staging_suffix()?));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temporary)?;
    let result = (|| {
        write(&mut file)?;
        file.sync_all()?;
        fs::rename(&temporary, path)
    })();
    // This path was exclusively created above. Never remove someone else's file
    // when create_new fails, and leave the previous published cache on failure.
    let _ = fs::remove_file(&temporary);
    result
}

fn staging_suffix() -> std::io::Result<String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(std::io::Error::other)?
        .as_nanos();
    Ok(format!(
        "{}-{stamp}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

async fn same_engine(backend: &Backend, id: &str, pid: u32) -> Result<(), String> {
    let backend = backend.clone();
    let id = id.to_owned();
    let valid = tokio::task::spawn_blocking(move || {
        backend
            .snapshot()
            .map(|s| s.runtime.get(&id).and_then(|r| r.pid) == Some(pid))
    })
    .await
    .map_err(err)??;
    if valid {
        Ok(())
    } else {
        Err("Phiên Android đã thay đổi".into())
    }
}
async fn matches_helper(device: &radb::AdbDevice, remote: &str) -> Result<bool, String> {
    let chunks = device.iter_content(remote).await.map_err(err)?;
    tokio::pin!(chunks);
    let mut remaining = DEX;
    while let Some(chunk) = chunks.next().await {
        let chunk = chunk.map_err(err)?;
        let Some(rest) = remaining.strip_prefix(chunk.as_slice()) else {
            return Ok(false);
        };
        remaining = rest;
    }
    Ok(remaining.is_empty())
}

impl ScrollBridge {
    pub(crate) async fn open(
        backend: &Backend,
        profile: &Profile,
        pid: u32,
    ) -> Result<Self, String> {
        // boot_transport already validates the PID before setup. Recheck the
        // registered engine after READY, before accepting any input.
        let adb_path = backend.sdk.join(crate::ADB);
        let transport = backend.boot_transport(profile, pid).await?;
        let boot = backend
            .boot_shell(&transport, "cat /proc/sys/kernel/random/boot_id")
            .await?;
        let boot = boot_identity(&boot)?;
        let hash: String = Sha256::digest(DEX)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let remote = format!("/data/local/tmp/android-hub-scroll-{hash}.dex");
        let native = crate::adb::client()
            .map(|client| {
                transport
                    .parse()
                    .map(|id| client.device_by_transport_id(id))
            })
            .transpose()
            .map_err(err)?;
        let cached = if let Some(device) = &native {
            // Bounded sync:RECV. Compare the small DEX in memory without creating a host file.
            matches_helper(device, &remote).await.unwrap_or(false)
        } else {
            backend
                .boot_shell(&transport, &format!("sha256sum {remote}"))
                .await
                .is_ok_and(|s| s.split_whitespace().next() == Some(hash.as_str()))
        };
        if !cached {
            // A cancelled upload may leave a read-only staging file. Never reuse
            // its pathname on retry, even within the same Hub process.
            let temporary = format!("{remote}.{}.tmp", staging_suffix().map_err(err)?);
            if let Some(device) = &native {
                let sent = device
                    .push_reader(DEX, &temporary, 0o600)
                    .await
                    .map_err(|_| "Không tải được hỗ trợ cuộn")?;
                if sent != DEX.len() {
                    return Err("Thiếu dữ liệu hỗ trợ cuộn".into());
                }
            } else {
                let local = cache_dex(backend, &hash)?;
                let local = local.to_str().ok_or("Đường dẫn hỗ trợ cuộn không hợp lệ")?;
                adb(&adb_path, &["-t", &transport, "push", local, &temporary]).await?;
            }
            // Check the session and content before publishing the staged helper.
            let publish = format!(
                "[ \"$(cat /proc/sys/kernel/random/boot_id)\" = '{boot}' ] && set -- $(sha256sum {temporary}) && [ \"$1\" = '{hash}' ] && chmod 444 {temporary} && mv {temporary} {remote}"
            );
            backend.boot_shell(&transport, &publish).await?;
        }
        let launch =
            format!("CLASSPATH={remote} app_process / local.androidhub.ScrollBridge {boot}");
        let mut bridge = Self {
            shell: Shell::open(backend, &transport, &launch).await?,
            sequence: 0,
        };
        let ready = tokio::time::timeout(DEADLINE, bridge.line())
            .await
            .map_err(|_| "Android chưa sẵn sàng nhận cuộn")??;
        if ready != "READY 1" {
            return Err("Giao thức cuộn Android không phù hợp".into());
        }
        same_engine(backend, &profile.id, pid).await?;
        Ok(bridge)
    }
    async fn line(&mut self) -> Result<String, String> {
        // Exactly one outstanding request. A second line would be an
        // unsolicited ACK and must never authorize a later wheel event.
        let mut line = Vec::new();
        while let Some(bytes) = self.shell.next().await? {
            if line.len() + bytes.len() > 80 {
                break;
            }
            line.extend(bytes);
            if let Some(end) = line.iter().position(|b| *b == b'\n') {
                if end + 1 != line.len() {
                    break;
                }
                return std::str::from_utf8(&line)
                    .map(|v| v.trim_end().to_owned())
                    .map_err(err);
            }
        }
        Err("Kênh cuộn Android đã đóng hoặc phản hồi sai".into())
    }

    pub(crate) async fn send(&mut self, x: i32, y: i32, dx: i32, dy: i32) -> Result<(), String> {
        self.sequence = self.sequence.checked_add(1).ok_or("Hết số thứ tự cuộn")?;
        let message = scroll_message(self.sequence, x, y, dx, dy)?;
        self.shell.write(message.as_bytes()).await?;
        if self.line().await? != format!("OK {}", self.sequence) {
            return Err("Phản hồi cuộn không đúng thứ tự".into());
        }
        Ok(())
    }
}
fn scroll_message(sequence: u64, x: i32, y: i32, dx: i32, dy: i32) -> Result<String, String> {
    if !(0..=16384).contains(&x)
        || !(0..=16384).contains(&y)
        || dx.abs_diff(0) > 1200
        || dy.abs_diff(0) > 1200
    {
        return Err("Tọa độ hoặc độ cuộn không hợp lệ".into());
    }
    Ok(format!(
        "{sequence} {x} {y} {:.6} {:.6}\n",
        dx as f64 / 120.,
        dy as f64 / 120.
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn cache_backend(label: &str) -> Backend {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        Backend {
            root: std::env::temp_dir().join(format!(
                "hub-scroll-cache-{}-{stamp}-{label}",
                std::process::id()
            )),
            sdk: "/unused".into(),
        }
    }
    #[test]
    fn failed_cache_write_preserves_published_file_and_cleans_staging() {
        let backend = cache_backend("failure");
        fs::create_dir_all(&backend.root).unwrap();
        let path = backend.root.join("cache.dex");
        fs::write(&path, b"previous").unwrap();
        let result = publish_cache(&path, |file| {
            file.write_all(b"partial")?;
            assert_eq!(fs::read(&path).unwrap(), b"previous");
            Err(std::io::Error::other("injected write failure"))
        });
        assert!(result.is_err());
        assert_eq!(fs::read(&path).unwrap(), b"previous");
        assert_eq!(fs::read_dir(&backend.root).unwrap().count(), 1);
        fs::remove_dir_all(&backend.root).unwrap();
    }
    #[test]
    fn concurrent_cache_creation_and_partial_cache_repair() {
        let backend = cache_backend("concurrent");
        let gate = std::sync::Barrier::new(8);
        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..8)
                .map(|_| {
                    scope.spawn(|| {
                        gate.wait();
                        let path = cache_dex(&backend, "test-hash").unwrap();
                        assert_eq!(fs::read(path).unwrap(), DEX);
                    })
                })
                .collect();
            for handle in handles {
                handle.join().unwrap();
            }
        });
        let path = cache_dex(&backend, "test-hash").unwrap();
        fs::write(&path, b"partial").unwrap();
        assert_eq!(
            fs::read(cache_dex(&backend, "test-hash").unwrap()).unwrap(),
            DEX
        );
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
        fs::remove_file(&path).unwrap();
        let outside = backend.root.join("outside");
        fs::write(&outside, b"preserve").unwrap();
        std::os::unix::fs::symlink(&outside, &path).unwrap();
        assert!(cache_dex(&backend, "test-hash").is_err());
        assert_eq!(fs::read(outside).unwrap(), b"preserve");
        fs::remove_dir_all(&backend.root).unwrap();
    }
    fn fixture(script: &str) -> ScrollBridge {
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", script]);
        ScrollBridge {
            shell: Shell::spawn(cmd).unwrap(),
            sequence: 0,
        }
    }
    #[tokio::test]
    async fn replies_require_a_complete_line_and_matching_sequence() {
        let mut bridge = fixture(
            "printf 'READY 1\\n'; read -r x; printf 'OK 1\\n'; read -r x; printf 'OK 1\\n'",
        );
        assert_eq!(bridge.line().await.unwrap(), "READY 1");
        bridge.send(1, 2, 0, 120).await.unwrap();
        assert!(bridge.send(1, 2, 0, 120).await.is_err());
        for script in [
            "printf 'OK 1'",
            "printf '\\377\\n'",
            "printf 'OK 1\\nOK 2\\n'",
        ] {
            assert!(fixture(script).line().await.is_err());
        }
    }
    #[tokio::test]
    async fn overlong_reply_fails_without_waiting_for_newline_or_eof() {
        let mut bridge = fixture("head -c 81 /dev/zero; exec sleep 30");
        assert!(
            tokio::time::timeout(Duration::from_secs(2), bridge.line())
                .await
                .unwrap()
                .is_err()
        );
    }
    #[test]
    fn selects_only_online_exact_serial_transport() {
        let list = "List of devices attached\nemulator-5586 device transport_id:4\nemulator-5588 device model:test transport_id:59\n";
        assert_eq!(transport_identity(list, "emulator-5588").unwrap(), "59");
        assert!(transport_identity(list, "emulator-558").is_err());
        assert!(
            transport_identity("emulator-5588 offline transport_id:59", "emulator-5588").is_err()
        );
        assert!(
            transport_identity("emulator-5588 device transport_id:0", "emulator-5588").is_err()
        );
        assert!(
            transport_identity(
                "emulator-5588 device transport_id:1\nemulator-5588 device transport_id:2",
                "emulator-5588"
            )
            .is_err()
        );
    }
    #[test]
    fn preserves_coordinates_axes_and_fractional_scroll() {
        assert_eq!(
            scroll_message(7, 250, 800, 60, -120).unwrap(),
            "7 250 800 0.500000 -1.000000\n"
        );
        assert!(scroll_message(1, -1, 0, 0, 1).is_err());
        assert!(scroll_message(1, 0, 0, i32::MIN, 0).is_err());
        assert!(scroll_message(1, 0, 0, 0, 1201).is_err());
    }
    #[test]
    fn refuses_boot_identity_with_shell_metacharacters() {
        assert!(boot_identity("$(touch /tmp/no)").is_err());
        assert!(boot_identity("12345678-1234-1234-1234-123456789abc\n").is_ok());
    }
}
