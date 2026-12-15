//! Read bounded device logs and rotate engine logs under the lifecycle lock.
use crate::{Backend, err};
use android_hub_domain::Profile;
use std::{fs, os::unix::fs::MetadataExt, path::Path};
const ROTATE_AT: u64 = 8 * 1024 * 1024;

fn regular_log(path: &Path) -> Result<Option<fs::Metadata>, String> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() && meta.nlink() == 1 => {
            Ok(Some(meta))
        }
        Ok(_) => Err(format!(
            "Log không phải file thường độc lập; không sửa: {}",
            path.display()
        )),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(err(e)),
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LogSource {
    #[default]
    Engine,
    Crash,
    Logcat,
}

const MAX_BYTES: usize = 64 * 1024;
const MAX_LINES: usize = 200;

fn tail(bytes: &[u8]) -> String {
    let bytes = &bytes[bytes.len().saturating_sub(MAX_BYTES)..];
    let value = String::from_utf8_lossy(bytes);
    let mut lines: Vec<_> = value.lines().rev().take(MAX_LINES).collect();
    lines.reverse();
    lines.join("\n")
}

impl Backend {
    fn engine_tail(&self, profile: &Profile) -> Result<String, String> {
        use std::{
            io::{Read, Seek, SeekFrom},
            os::unix::fs::OpenOptionsExt,
        };
        profile.validate()?;
        let path = self.runtime().join(format!("{}.log", profile.id));
        let Some(meta) = regular_log(&path)? else {
            return Ok(String::new());
        };
        let mut file = fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path)
            .map_err(err)?;
        let opened = file.metadata().map_err(err)?;
        if !opened.is_file()
            || opened.nlink() != 1
            || opened.dev() != meta.dev()
            || opened.ino() != meta.ino()
        {
            return Err("Engine log changed".into());
        }
        file.seek(SeekFrom::Start(
            opened.len().saturating_sub(MAX_BYTES as u64),
        ))
        .map_err(err)?;
        let mut bytes = Vec::new();
        file.take(MAX_BYTES as u64)
            .read_to_end(&mut bytes)
            .map_err(err)?;
        Ok(tail(&bytes))
    }

    pub async fn device_log(
        &self,
        profile: &Profile,
        pid: Option<u32>,
        source: LogSource,
    ) -> Result<String, String> {
        use tokio::io::AsyncReadExt;
        if source == LogSource::Engine {
            let backend = self.clone();
            let profile = profile.clone();
            return tokio::task::spawn_blocking(move || backend.engine_tail(&profile))
                .await
                .map_err(err)?;
        }
        let pid = pid.ok_or("Device stopped")?;
        tokio::time::timeout(std::time::Duration::from_secs(8), async {
            let transport = self.boot_transport(profile, pid).await?;
            let buffer = if source == LogSource::Crash {
                "crash"
            } else {
                "default"
            };
            let mut child = tokio::process::Command::new(self.sdk.join("platform-tools/adb"))
                .args([
                    "-t",
                    &transport,
                    "shell",
                    "-T",
                    "logcat",
                    "-b",
                    buffer,
                    "-v",
                    "threadtime",
                    "-t",
                    &MAX_LINES.to_string(),
                ])
                .stdin(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .stdout(std::process::Stdio::piped())
                .kill_on_drop(true)
                .spawn()
                .map_err(err)?;
            let mut stdout = child.stdout.take().ok_or("No logcat output")?;
            let mut bytes = Vec::new();
            let mut chunk = [0; 8192];
            loop {
                let n = stdout.read(&mut chunk).await.map_err(err)?;
                if n == 0 {
                    break;
                }
                bytes.extend_from_slice(&chunk[..n]);
                if bytes.len() > MAX_BYTES * 2 {
                    bytes.drain(..bytes.len() - MAX_BYTES);
                }
            }
            if !child.wait().await.map_err(err)?.success() {
                return Err("Logcat unavailable".into());
            }
            self.probe_engine(profile, pid).await?;
            Ok(tail(&bytes))
        })
        .await
        .map_err(|_| "Logcat timeout".to_owned())?
    }
}

impl Backend {
    pub(super) fn rotate_engine_log(&self, profile: &Profile) -> Result<(), String> {
        profile.validate()?;
        let current = self.runtime().join(format!("{}.log", profile.id));
        let Some(meta) = regular_log(&current)? else {
            return Ok(());
        };
        if meta.len() < ROTATE_AT {
            return Ok(());
        }
        let archives: Vec<_> = (1..=3)
            .map(|i| self.runtime().join(format!("{}.log.{i}", profile.id)))
            .collect();
        // Validate every destination before deleting/moving any managed log.
        let present = archives
            .iter()
            .map(|path| regular_log(path).map(|meta| meta.is_some()))
            .collect::<Result<Vec<_>, _>>()?;
        if present[2] {
            fs::remove_file(&archives[2]).map_err(err)?;
        }
        for i in (0..2).rev() {
            if present[i] {
                fs::rename(&archives[i], &archives[i + 1]).map_err(err)?;
            }
        }
        fs::rename(current, &archives[0]).map_err(err)?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (Backend, Profile) {
        let root = std::env::temp_dir().join(format!(
            "hub-logs-{}-{}",
            std::process::id(),
            crate::SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let backend = Backend {
            sdk: root.join("sdk"),
            root,
        };
        fs::create_dir_all(backend.runtime()).unwrap();
        (
            backend,
            Profile::standard("hub-log".into(), "Log".into(), 5584),
        )
    }
    #[test]
    fn reads_only_recent_lines_from_a_private_regular_engine_log() {
        let (b, p) = fixture();
        assert_eq!(b.engine_tail(&p).unwrap(), "");
        let path = b.runtime().join("hub-log.log");
        let lines = (0..250).map(|i| format!("{i}\n")).collect::<String>();
        fs::write(&path, format!("{}{lines}", "x".repeat(MAX_BYTES))).unwrap();
        let result = b.engine_tail(&p).unwrap();
        assert_eq!(result.lines().count(), MAX_LINES);
        assert!(result.starts_with("50\n") && result.ends_with("249"));
        fs::hard_link(&path, b.root.join("other")).unwrap();
        assert!(b.engine_tail(&p).is_err());
        fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink(b.root.join("other"), &path).unwrap();
        assert!(b.engine_tail(&p).is_err());
        fs::remove_dir_all(b.root).unwrap();
    }
    #[test]
    fn rotates_only_at_threshold_retains_three_and_preserves_other_guests() {
        let (b, p) = fixture();
        let current = b.runtime().join("hub-log.log");
        b.rotate_engine_log(&p).unwrap();
        fs::write(&current, "small").unwrap();
        b.rotate_engine_log(&p).unwrap();
        assert_eq!(fs::read_to_string(&current).unwrap(), "small");
        fs::OpenOptions::new()
            .write(true)
            .open(&current)
            .unwrap()
            .set_len(ROTATE_AT)
            .unwrap();
        for i in 1..=3 {
            fs::write(
                b.runtime().join(format!("hub-log.log.{i}")),
                format!("old-{i}"),
            )
            .unwrap();
        }
        let other = b.runtime().join("hub-other.log");
        fs::write(&other, "other guest").unwrap();
        b.rotate_engine_log(&p).unwrap();
        assert!(!current.exists());
        assert_eq!(
            fs::metadata(b.runtime().join("hub-log.log.1"))
                .unwrap()
                .len(),
            ROTATE_AT
        );
        assert_eq!(
            fs::read_to_string(b.runtime().join("hub-log.log.2")).unwrap(),
            "old-1"
        );
        assert_eq!(
            fs::read_to_string(b.runtime().join("hub-log.log.3")).unwrap(),
            "old-2"
        );
        assert_eq!(fs::read_to_string(other).unwrap(), "other guest");
        b.rotate_engine_log(&p).unwrap();
        fs::remove_dir_all(b.root).unwrap();
    }
    #[test]
    fn unsafe_paths_are_rejected_before_any_rotation() {
        for archive in [false, true] {
            let (b, p) = fixture();
            let current = b.runtime().join("hub-log.log");
            let source = b.root.join("unrelated");
            fs::write(&source, "keep").unwrap();
            if archive {
                fs::File::create(&current)
                    .unwrap()
                    .set_len(ROTATE_AT)
                    .unwrap();
                fs::write(b.runtime().join("hub-log.log.3"), "oldest").unwrap();
                std::os::unix::fs::symlink(&source, b.runtime().join("hub-log.log.1")).unwrap();
            } else {
                fs::hard_link(&source, &current).unwrap();
            }
            assert!(b.rotate_engine_log(&p).is_err());
            assert_eq!(fs::read_to_string(source).unwrap(), "keep");
            if archive {
                assert_eq!(
                    fs::read_to_string(b.runtime().join("hub-log.log.3")).unwrap(),
                    "oldest"
                );
            }
            fs::remove_dir_all(b.root).unwrap();
        }
    }
}
