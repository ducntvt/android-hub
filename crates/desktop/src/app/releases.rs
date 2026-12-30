//! Stable GitHub releases. Use the release ZIP for eligible installations and DMG elsewhere.
use super::{Hub, Message, Task};
use crate::updater::{self, Pending, Target};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
use std::{
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tempfile::NamedTempFile;

const LATEST: &str = "https://api.github.com/repos/ducntvt/android-hub/releases/latest";
const MAX_ASSET: u64 = 512 * 1024 * 1024;

#[derive(Deserialize)]
struct Metadata {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
}

#[derive(Clone, Debug)]
pub(super) struct Release {
    pub version: Version,
    pub target: Option<Target>,
    name: String,
    digest: String,
    pub size: u64,
}

fn latest(json: &[u8], current: &str) -> Option<State> {
    let data: Metadata = serde_json::from_slice(json).ok()?;
    let version = Version::parse(data.tag_name.strip_prefix('v')?).ok()?;
    if data.draft || data.prerelease || !version.pre.is_empty() || !version.build.is_empty() {
        return None;
    }
    if version <= Version::parse(current).ok()? {
        return Some(State::Current);
    }
    let target = Target::current().ok();
    #[cfg(unix)]
    let extension = if target.is_some() { "app.zip" } else { "dmg" };
    #[cfg(windows)]
    let name = if cfg!(target_arch = "aarch64") {
        format!("Android-Hub-v{version}-windows-arm64.exe")
    } else {
        format!("Android-Hub-v{version}-windows.exe")
    };
    #[cfg(unix)]
    let name = format!("Android-Hub-v{version}-macos-arm64.{extension}");
    let asset = data.assets.into_iter().find(|a| a.name == name)?;
    let digest = asset.digest?.strip_prefix("sha256:")?.to_owned();
    if digest.len() != 64
        || !digest.bytes().all(|b| b.is_ascii_hexdigit())
        || !(1..=MAX_ASSET).contains(&asset.size)
    {
        return None;
    }
    Some(State::Available(Release {
        version,
        target,
        name,
        size: asset.size,
        digest,
    }))
}

fn curl(url: &str, limit: u64, seconds: &str) -> io::Result<Command> {
    let mut cmd = android_hub_infrastructure::curl().map_err(io::Error::other)?;
    cmd.args([
        "-q",
        "--fail",
        "--silent",
        "--location",
        "--max-redirs",
        "5",
        "--proto",
        "=https",
        "--connect-timeout",
        "8",
        "--max-time",
        seconds,
        "--max-filesize",
        &limit.to_string(),
        "--user-agent",
        concat!("Android-Hub/", env!("CARGO_PKG_VERSION")),
        url,
    ]);
    Ok(cmd)
}

fn check(current: &str) -> Option<State> {
    let output = curl(LATEST, 1024 * 1024, "15").ok()?.output().ok()?;
    if !output.status.success() {
        return None;
    }
    latest(&output.stdout, current)
}

impl Release {
    fn verified(&self, path: &Path) -> io::Result<bool> {
        let mut file = std::fs::File::open(path)?;
        if file.metadata()?.len() != self.size {
            return Ok(false);
        }
        let mut hash = Sha256::new();
        let mut buf = [0; 65536];
        loop {
            let count = file.read(&mut buf)?;
            if count == 0 {
                break;
            }
            hash.update(&buf[..count]);
        }
        let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        Ok(digest.eq_ignore_ascii_case(&self.digest))
    }

    fn download(&self, directory: &Path, progress: &AtomicU64) -> io::Result<PathBuf> {
        let destination = directory.join(&self.name);
        if destination.try_exists()? {
            if destination.symlink_metadata()?.is_file() && self.verified(&destination)? {
                return Ok(destination);
            }
            return Err(io::Error::other("Conflicting file in Downloads"));
        }
        let mut tmp = NamedTempFile::new_in(directory)?;
        let url = format!(
            "https://github.com/ducntvt/android-hub/releases/download/v{}/{}",
            self.version, self.name
        );
        let mut child = curl(&url, self.size, "300")?
            .stdout(Stdio::piped())
            .spawn()?;
        let transfer = (|| -> io::Result<()> {
            let mut stream = child.stdout.take().unwrap();
            let mut bytes = 0;
            let mut buf = [0; 65536];
            loop {
                let n = stream.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                bytes += n as u64;
                if bytes > self.size {
                    return Err(io::Error::other("Oversized update"));
                }
                tmp.write_all(&buf[..n])?;
                progress.store(bytes, Ordering::Relaxed);
            }
            Ok(())
        })();
        if transfer.is_err() {
            let _ = child.kill();
        }
        let status = child.wait()?;
        transfer?;
        if !status.success() || !self.verified(tmp.path())? {
            return Err(io::Error::other("Download or verification failed"));
        }
        updater::quarantine(tmp.path())?;
        tmp.persist_noclobber(&destination)?;
        Ok(destination)
    }
}

#[derive(Clone, Debug)]
pub(super) enum State {
    Checking,
    Current,
    CheckFailed,
    Available(Release),
    Downloading(Arc<AtomicU64>, u64),
    Prepared(Arc<Pending>),
    Installing(Arc<Pending>),
    InstallFailed,
    RolledBack,
    DownloadFailed(Release),
    Ready(Release, PathBuf),
    Opening,
    Opened,
    OpenFailed,
}

impl Release {
    fn fetch(&self, progress: &AtomicU64) -> io::Result<State> {
        if let Some(target) = &self.target {
            let stage = target.staging()?;
            let zip = self.download(stage.path(), progress)?;
            #[cfg(windows)]
            let pending = target.prepare(stage, &zip, &self.digest)?;
            #[cfg(unix)]
            let pending = target.prepare(stage, &zip, &self.version)?;
            Ok(State::Prepared(Arc::new(pending)))
        } else {
            let home = PathBuf::from(std::env::var_os("HOME").ok_or(io::ErrorKind::NotFound)?);
            Ok(State::Ready(
                self.clone(),
                self.download(&home.join("Downloads"), progress)?,
            ))
        }
    }
}

impl State {
    pub fn check() -> Task<Message> {
        Task::perform(
            async {
                match tokio::task::spawn_blocking(|| check(env!("CARGO_PKG_VERSION"))).await {
                    Ok(Some(state)) => state,
                    _ => Self::CheckFailed,
                }
            },
            Message::ReleaseFinished,
        )
    }
}

impl Hub {
    pub(super) fn release_action(&mut self) -> Task<Message> {
        match &self.release {
            State::Checking | State::Downloading(..) | State::Installing(_) | State::Opening => {
                Task::none()
            }
            State::Available(r) | State::DownloadFailed(r) => {
                let release = r.clone();
                self.release_hidden = false;
                let progress = Arc::new(AtomicU64::new(0));
                self.release = State::Downloading(progress.clone(), release.size);
                Task::perform(
                    async move {
                        let worker = release.clone();
                        match tokio::task::spawn_blocking(move || worker.fetch(&progress)).await {
                            Ok(Ok(state)) => state,
                            Ok(Err(error)) => {
                                eprintln!("Update: {error}");
                                State::DownloadFailed(release)
                            }
                            Err(_) => State::DownloadFailed(release),
                        }
                    },
                    Message::ReleaseFinished,
                )
            }
            State::Prepared(pending) => {
                if self.busy
                    || self.quit_requested
                    || self.modal_open()
                    || self.has_unsaved_settings()
                {
                    return Task::none();
                }
                self.release = State::Installing(pending.clone());
                self.update(Message::RequestQuit)
            }
            State::Ready(release, path) => {
                let (release, path) = (release.clone(), path.clone());
                self.release = State::Opening;
                Task::perform(
                    async move {
                        let opened = tokio::task::spawn_blocking(move || {
                            path.symlink_metadata().is_ok_and(|m| m.is_file())
                                && release.verified(&path).unwrap_or(false)
                                && Command::new("/usr/bin/open")
                                    .arg(path)
                                    .status()
                                    .is_ok_and(|s| s.success())
                        })
                        .await
                        .unwrap_or(false);
                        if opened {
                            State::Opened
                        } else {
                            State::OpenFailed
                        }
                    },
                    Message::ReleaseFinished,
                )
            }
            _ => {
                self.release = State::Checking;
                State::check()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn metadata() -> serde_json::Value {
        json!({"tag_name":"v0.10.0", "draft":false, "prerelease":false, "assets":[{
            "name":"Android-Hub-v0.10.0-macos-arm64.dmg", "size":3,
            "digest":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        }]})
    }

    #[test]
    fn numeric_version_order_and_no_downgrade() {
        let data = metadata().to_string();
        assert!(matches!(
            latest(data.as_bytes(), "0.9.9"),
            Some(State::Available(_))
        ));
        for current in ["0.10.0", "1.0.0"] {
            assert!(matches!(
                latest(data.as_bytes(), current),
                Some(State::Current)
            ));
        }
    }

    #[test]
    fn rejects_untrusted_tags_and_missing_or_incompatible_assets() {
        for (key, value) in [
            ("tag_name", json!("v0.10.0/../other")),
            ("tag_name", json!("v0.10.0-rc.1")),
            ("draft", json!(true)),
            ("prerelease", json!(true)),
            ("assets", json!([])),
        ] {
            let mut data = metadata();
            data[key] = value;
            assert!(latest(data.to_string().as_bytes(), "0.9.0").is_none());
        }
        for (key, value) in [
            ("digest", json!(null)),
            ("digest", json!("sha256:abc")),
            ("size", json!(MAX_ASSET + 1)),
            ("name", json!("Android-Hub-v0.10.0-macos-x64.dmg")),
        ] {
            let mut data = metadata();
            data["assets"][0][key] = value;
            assert!(latest(data.to_string().as_bytes(), "0.9.0").is_none());
        }
    }

    #[test]
    fn reuses_only_verified_files_and_never_overwrites() {
        let Some(State::Available(release)) = latest(metadata().to_string().as_bytes(), "0.9.0")
        else {
            panic!()
        };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(&release.name);
        std::fs::write(&path, b"abc").unwrap();
        assert_eq!(
            release.download(dir.path(), &AtomicU64::new(0)).unwrap(),
            path
        );
        for bytes in [b"bad".as_slice(), b"ab"] {
            std::fs::write(&path, bytes).unwrap();
            assert!(release.download(dir.path(), &AtomicU64::new(0)).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
        }
    }

    #[test]
    fn dismiss_keeps_update_in_preferences_and_download_is_single_flight() {
        let (mut hub, _) = Hub::new();
        let state = latest(metadata().to_string().as_bytes(), "0.9.0").unwrap();
        let _ = hub.update(Message::ReleaseFinished(state));
        let _ = hub.update(Message::DismissRelease);
        assert!(hub.release_hidden);
        assert!(matches!(hub.release, State::Available(_)));
        hub.preferences_open = true;
        for language in [crate::i18n::Language::Vi, crate::i18n::Language::En] {
            hub.language = language;
            let _ = crate::app::ui::view(&hub);
        }
        let _ = hub.update(Message::ReleaseAction);
        assert!(matches!(hub.release, State::Downloading(..)));
        let _ = hub.update(Message::ReleaseAction);
        assert!(matches!(hub.release, State::Downloading(..)));
    }

    #[test]
    #[ignore = "downloads the public release into a temporary directory, without opening it"]
    fn live_release_download() {
        let Some(State::Available(release)) = check("0.0.0") else {
            panic!("no release")
        };
        let dir = tempfile::tempdir().unwrap();
        let path = release.download(dir.path(), &AtomicU64::new(0)).unwrap();
        assert!(release.verified(&path).unwrap());
        assert!(
            Command::new("/usr/bin/xattr")
                .args(["-p", "com.apple.quarantine"])
                .arg(path)
                .status()
                .unwrap()
                .success()
        );
    }
}
