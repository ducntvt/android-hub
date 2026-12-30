//! Start the verified per-user installer only after Hub has stopped its engines.
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::TempDir;

#[derive(Clone, Debug)]
pub(crate) struct Target;
impl Target {
    pub fn current() -> io::Result<Self> {
        Ok(Self)
    }
    pub fn staging(&self) -> io::Result<TempDir> {
        tempfile::Builder::new()
            .prefix("AndroidHub-update-")
            .tempdir()
    }
    pub fn prepare(&self, stage: TempDir, path: &Path, digest: &str) -> io::Result<Pending> {
        if path.parent() != Some(stage.path()) || path.extension().is_none_or(|e| e != "exe") {
            return Err(io::Error::other("Invalid installer"));
        }
        Ok(Pending {
            stage,
            path: path.to_owned(),
            digest: digest.into(),
        })
    }
}
#[derive(Debug)]
pub(crate) struct Pending {
    stage: TempDir,
    path: PathBuf,
    digest: String,
}
impl Pending {
    pub fn commit(&self) -> io::Result<()> {
        use std::os::windows::fs::OpenOptionsExt;
        // Deny writes and deletes until the OS has mapped the same verified file.
        let mut f = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&self.path)?;
        if !self.path.symlink_metadata()?.is_file() || self.path.parent() != Some(self.stage.path())
        {
            return Err(io::Error::other("Installer changed"));
        }
        let mut hash = Sha256::new();
        use std::io::Read;
        let mut buf = [0u8; 65536];
        loop {
            let n = f.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hash.update(&buf[..n]);
        }
        let actual: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if !actual.eq_ignore_ascii_case(&self.digest) {
            return Err(io::Error::other("Checksum mismatch"));
        }
        Command::new(&self.path).spawn()?;
        Ok(())
    }
}
pub(crate) fn quarantine(path: &Path) -> io::Result<()> {
    let mut ads = path.as_os_str().to_owned();
    ads.push(":Zone.Identifier");
    fs::write(ads, b"[ZoneTransfer]\r\nZoneId=3\r\n")
}
