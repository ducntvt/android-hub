//! The updater runs as a second process of the existing executable.
use super::*;
use std::{ffi::CString, os::unix::ffi::OsStrExt, thread::sleep, time::Duration};

fn pid_path(pid: i32) -> Option<PathBuf> {
    let mut bytes = [0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: the buffer is writable for precisely the advertised byte count.
    let n = unsafe { libc::proc_pidpath(pid, bytes.as_mut_ptr().cast(), bytes.len() as u32) };
    (n > 0).then(|| PathBuf::from(std::ffi::OsStr::from_bytes(&bytes[..n as usize])))
}
fn running(app: &Path) -> io::Result<bool> {
    let mut pids = vec![0i32; 65536];
    // SAFETY: proc_listallpids takes the capacity in bytes and returns a PID count.
    let count = unsafe {
        libc::proc_listallpids(
            pids.as_mut_ptr().cast(),
            std::mem::size_of_val(pids.as_slice()) as i32,
        )
    };
    require(count > 0 && (count as usize) < pids.len())?;
    let exe = app.join(BIN);
    Ok(pids[..count as usize].iter().any(|&pid| {
        pid > 0 && pid as u32 != std::process::id() && pid_path(pid).as_ref() == Some(&exe)
    }))
}

fn exchange(a: &Path, b: &Path) -> io::Result<()> {
    let a = CString::new(a.as_os_str().as_bytes())?;
    let b = CString::new(b.as_os_str().as_bytes())?;
    // SAFETY: both C strings live through the syscall. RENAME_SWAP either
    // exchanges both directories on this filesystem or leaves both intact.
    if unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), libc::RENAME_SWAP) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn launch(path: &Path, restored: bool) -> io::Result<()> {
    let mut command = Command::new("/usr/bin/open");
    command.arg("-n").arg(path);
    if restored {
        command.args(["--args", "--update-rolled-back"]);
    }
    let mut opener = command.spawn()?;
    // LaunchServices can block waiting for a Gatekeeper decision.
    for _ in 0..120 {
        if let Some(status) = opener.try_wait()? {
            require(status.success())?;
            break;
        }
        sleep(Duration::from_millis(250));
    }
    if opener.try_wait()?.is_none() {
        let _ = opener.kill();
        let _ = opener.wait();
        if !running(path)? {
            return Err(io::Error::other("Launch timed out"));
        }
    }
    // Accept older versions without requiring a new startup protocol.
    for _ in 0..80 {
        if running(path)? {
            sleep(Duration::from_secs(4));
            return require(running(path)?);
        }
        sleep(Duration::from_millis(250));
    }
    Err(io::Error::other("Updated Hub did not start"))
}

fn replace(
    app: &Path,
    candidate: &Path,
    launch: impl Fn(&Path, bool) -> io::Result<()>,
) -> io::Result<()> {
    require(!running(app)?)?;
    let original = app.metadata()?;
    let replacement = candidate.metadata()?;
    exchange(app, candidate)?;
    if let Err(error) = launch(app, false) {
        // Never undo a replacement made by another installer or a running app.
        require(
            !running(app)?
                && app.symlink_metadata()?.ino() == replacement.ino()
                && candidate.symlink_metadata()?.ino() == original.ino(),
        )?;
        exchange(app, candidate)?;
        let _ = launch(app, true);
        return Err(error);
    }
    Ok(())
}

pub fn helper() -> io::Result<()> {
    let target = Target::current()?;
    let app = &target.path;
    // SAFETY: getppid has no arguments or memory preconditions.
    let parent = unsafe { libc::getppid() };
    require(pid_path(parent) == Some(app.join(BIN)))?;
    let stage = PathBuf::from(env::args_os().nth(2).ok_or(io::ErrorKind::InvalidInput)?);
    let version = env::args().nth(3).ok_or(io::ErrorKind::InvalidInput)?;
    require(
        stage.parent() == app.parent()
            && stage.canonicalize()? == stage
            && stage
                .file_name()
                .unwrap()
                .as_encoded_bytes()
                .starts_with(PREFIX.as_bytes()),
    )?;
    let candidate = stage.join(APP);
    let staged = candidate.symlink_metadata()?;
    require(staged.is_dir() && staged.dev() == target.device)?;
    let valid = || -> io::Result<()> {
        let original = app.symlink_metadata()?;
        require(
            original.ino() == target.inode
                && original.dev() == target.device
                && candidate.symlink_metadata()?.ino() == staged.ino()
                && plist(&candidate, "CFBundleIdentifier")? == plist(app, "CFBundleIdentifier")?
                && plist(&candidate, "CFBundleExecutable")? == plist(app, "CFBundleExecutable")?
                && plist(&candidate, "CFBundleShortVersionString")? == version,
        )?;
        verify(&candidate)
    };
    valid()?;
    io::stdout().write_all(&[1])?;
    io::stdout().flush()?;
    let mut commit = [0];
    if io::stdin().read_exact(&mut commit).is_err() || commit != [1] {
        return Ok(());
    }
    for _ in 0..300 {
        if pid_path(parent).is_none() {
            break;
        }
        sleep(Duration::from_millis(100));
    }
    require(pid_path(parent).is_none())?;
    valid()?;
    let result = replace(app, &candidate, launch);
    // If rollback itself failed, preserve the backup for manual recovery.
    if result.is_ok() || app.symlink_metadata()?.ino() == target.inode {
        fs::remove_dir_all(&candidate)?;
        fs::remove_dir(&stage)?;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swaps_and_restores_original_after_launch_failure() {
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path().join("test.app");
        let candidate = dir.path().join("new.app");
        for (path, bytes) in [(&app, "old"), (&candidate, "new")] {
            fs::create_dir(path).unwrap();
            fs::write(path.join("version"), bytes).unwrap();
        }
        assert!(
            replace(&app, &candidate, |_, _| Err(io::Error::other(
                "launch failed"
            )))
            .is_err()
        );
        assert_eq!(fs::read(app.join("version")).unwrap(), b"old");
        replace(&app, &candidate, |_, _| Ok(())).unwrap();
        assert_eq!(fs::read(app.join("version")).unwrap(), b"new");
        assert_eq!(fs::read(candidate.join("version")).unwrap(), b"old");
    }
}
