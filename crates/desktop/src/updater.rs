//! Same-volume macOS bundle updates. Never elevate or follow an Applications link.
use semver::Version;
use std::os::unix::process::CommandExt;
use std::{
    env,
    fs::{self, File},
    io::{self, Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::Mutex,
};
use tempfile::TempDir;
mod swap;
pub use swap::helper;

const BIN: &str = "Contents/MacOS/android-hub";
const QA: &str = "Android Hub Update QA.app";
const APP: &str = "Android Hub.app";
const PREFIX: &str = ".android-hub-update-";

fn require(ok: bool) -> io::Result<()> {
    if ok {
        Ok(())
    } else {
        Err(io::Error::other("Update validation failed"))
    }
}
fn run(cmd: &mut Command) -> io::Result<()> {
    require(cmd.status()?.success())
}
fn plist(app: &Path, key: &str) -> io::Result<String> {
    let output = Command::new("/usr/bin/plutil")
        .args(["-extract", key, "raw", "-o", "-"])
        .arg(app.join("Contents/Info.plist"))
        .output()?;
    require(output.status.success())?;
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
fn verify(app: &Path) -> io::Result<()> {
    run(Command::new("/usr/bin/codesign")
        .args(["--verify", "--deep", "--strict"])
        .arg(app))
}

#[derive(Debug, Clone)]
pub(crate) struct Target {
    path: PathBuf,
    qa: bool,
    inode: u64,
    device: u64,
}
impl Target {
    pub fn current() -> io::Result<Self> {
        let exe = env::current_exe()?.canonicalize()?;
        let app = exe
            .ancestors()
            .nth(3)
            .ok_or_else(|| io::Error::other("Not a bundle"))?;
        require(app.join(BIN) == exe)?;
        let home = PathBuf::from(env::var_os("HOME").ok_or(io::ErrorKind::NotFound)?);
        let qa = app.ends_with(QA)
            && app.starts_with("/private/tmp")
            && app.parent().is_some_and(|dir| {
                dir.ends_with("Preview")
                    && dir.parent().and_then(Path::file_name).is_some_and(|name| {
                        name.as_encoded_bytes().starts_with(b"Android-Hub-Update-")
                    })
            });
        if qa {
            require(
                env::var_os("ANDROID_HUB_ROOT").map(PathBuf::from)
                    == Some(app.parent().unwrap().join("data"))
                    && plist(app, "CFBundleIdentifier")?.starts_with("local.androidhub.qa")
                    && plist(app, "CFBundleExecutable")? == "qa",
            )?;
        } else {
            require(
                (app == Path::new("/Applications").join(APP)
                    || app == home.join("Applications").join(APP))
                    && env::var_os("ANDROID_HUB_ROOT").is_none()
                    && plist(app, "CFBundleIdentifier")? == "local.androidhub.desktop"
                    && plist(app, "CFBundleExecutable")? == "android-hub",
            )?;
        }
        let meta = app.symlink_metadata()?;
        Ok(Self {
            path: app.to_owned(),
            qa,
            inode: meta.ino(),
            device: meta.dev(),
        })
    }

    pub fn staging(&self) -> io::Result<TempDir> {
        tempfile::Builder::new()
            .prefix(PREFIX)
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in(self.path.parent().unwrap())
    }

    pub fn prepare(&self, stage: TempDir, zip: &Path, version: &Version) -> io::Result<Pending> {
        require(*version > Version::parse(env!("CARGO_PKG_VERSION")).unwrap())?;
        verify(&self.path)?;
        let candidate = extract(zip, stage.path(), version)?;
        if self.qa {
            // Keep the isolated launcher and bundle identity, never launch a production
            // executable with the user's default data root from a QA installation.
            fs::copy(
                self.path.join("Contents/MacOS/qa"),
                candidate.join("Contents/MacOS/qa"),
            )?;
            fs::copy(
                self.path.join("Contents/Info.plist"),
                candidate.join("Contents/Info.plist"),
            )?;
            for key in [
                "CFBundleShortVersionString",
                "CFBundleVersion",
                "AndroidHubQAVersion",
            ] {
                run(Command::new("/usr/bin/plutil")
                    .args(["-replace", key, "-string", &version.to_string()])
                    .arg(candidate.join("Contents/Info.plist")))?;
            }
            // In QA the release executable is nested code instead of the bundle
            // entry point. Sign it standalone so it no longer seals the production plist.
            let standalone = stage.path().join("android-hub");
            fs::rename(candidate.join(BIN), &standalone)?;
            run(Command::new("/usr/bin/codesign")
                .args(["--force", "--sign", "-"])
                .arg(&standalone))?;
            fs::rename(standalone, candidate.join(BIN))?;
            run(Command::new("/usr/bin/codesign")
                .args(["--force", "--sign", "-"])
                .arg(&candidate))?;
            verify(&candidate)?;
        }
        quarantine(&candidate)?;
        fs::remove_file(zip)?;
        // The helper authenticates the parent while it is alive, then waits for
        // an explicit commit byte after the Android shutdown has succeeded.
        let mut child = Command::new(self.path.join(BIN))
            .process_group(0)
            .arg("--internal-update")
            .arg(stage.path())
            .arg(version.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut ack = [0];
        if child.stdout.take().unwrap().read_exact(&mut ack).is_err() || ack != [1] {
            let _ = child.wait();
            return Err(io::Error::other("Updater not ready"));
        }
        Ok(Pending(Mutex::new(Some((child, stage)))))
    }
}

#[derive(Debug)]
pub(crate) struct Pending(Mutex<Option<(Child, TempDir)>>);
impl Pending {
    pub fn commit(&self) -> io::Result<()> {
        let (mut child, stage) = self
            .0
            .lock()
            .unwrap()
            .take()
            .ok_or(io::ErrorKind::BrokenPipe)?;
        child.stdin.take().unwrap().write_all(&[1])?;
        let _ = stage.keep();
        Ok(())
    }
}
impl Drop for Pending {
    fn drop(&mut self) {
        if let Some((mut child, _stage)) = self.0.get_mut().unwrap().take() {
            drop(child.stdin.take());
            let _ = child.wait();
        }
    }
}

pub(crate) fn quarantine(path: &Path) -> io::Result<()> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    run(Command::new("/usr/bin/xattr")
        .args([
            "-w",
            "com.apple.quarantine",
            &format!("0083;{stamp:x};Android Hub;"),
        ])
        .arg(path))
}

// Extract only the files produced by package-release.sh. Never unpack links,
// arbitrary archive paths or extra executables.
fn extract(zip: &Path, dir: &Path, version: &Version) -> io::Result<PathBuf> {
    let mut archive = zip::ZipArchive::new(File::open(zip)?)?;
    require(!archive.has_duplicate_names() && archive.len() < 128)?;
    let app = dir.join(APP);
    fs::create_dir(&app)?;
    let mut remaining = 512 * 1024 * 1024u64;
    for name in [
        BIN,
        "Contents/Info.plist",
        "Contents/Resources/AndroidHub.icns",
        "Contents/Resources/THIRD-PARTY-NOTICES.txt",
        "Contents/_CodeSignature/CodeResources",
    ] {
        let mut entry = archive.by_name(&format!("{APP}/{name}"))?;
        let path = app.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        let mut file = File::options()
            .write(true)
            .create_new(true)
            .mode(if name == BIN { 0o755 } else { 0o644 })
            .open(&path)?;
        let size = entry.size();
        require(size <= remaining && size > 0 && !entry.is_symlink())?;
        require(io::copy(&mut entry.by_ref().take(size + 1), &mut file)? == size)?;
        remaining -= size;
    }
    require(
        plist(&app, "CFBundleIdentifier")? == "local.androidhub.desktop"
            && plist(&app, "CFBundleExecutable")? == "android-hub"
            && plist(&app, "CFBundleShortVersionString")? == version.to_string()
            && plist(&app, "CFBundleVersion")? == version.to_string(),
    )?;
    verify(&app)?;
    Ok(app)
}
