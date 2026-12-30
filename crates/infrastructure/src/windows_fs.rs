//! File identity must come from an open handle, including for directories.
//! Reject junctions and other reparse points before walking an owned tree.
pub(crate) use std::fs::*;
use std::{
    io,
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::Path,
};
use windows_sys::Win32::Storage::FileSystem::*;

#[derive(Debug)]
pub(crate) struct Metadata {
    inner: std::fs::Metadata,
    volume: u64,
    index: u64,
    links: u64,
    allocated: u64,
    changed: u64,
}
impl std::ops::Deref for Metadata {
    type Target = std::fs::Metadata;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
impl Metadata {
    pub fn mtime(&self) -> u64 {
        self.inner.last_write_time() / 10000000
    }
    pub fn mtime_nsec(&self) -> u64 {
        self.inner.last_write_time() % 10000000 * 100
    }
    pub fn ctime(&self) -> u64 {
        self.changed / 10000000
    }
    pub fn ctime_nsec(&self) -> u64 {
        self.changed % 10000000 * 100
    }
    pub fn dev(&self) -> u64 {
        self.volume
    }
    pub fn ino(&self) -> u64 {
        self.index
    }
    pub fn nlink(&self) -> u64 {
        self.links
    }
    pub fn blocks(&self) -> u64 {
        self.allocated.div_ceil(512)
    }
}
pub(crate) fn opened_metadata(file: &File) -> io::Result<Metadata> {
    let inner = file.metadata()?;
    if inner.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::other("Unexpected Windows reparse point"));
    }
    let mut id = BY_HANDLE_FILE_INFORMATION::default();
    let mut basic = FILE_BASIC_INFO::default();
    let mut size = FILE_STANDARD_INFO::default();
    // SAFETY: file owns the handle throughout both calls. Each output buffer
    // matches the queried information class and is read only after success.
    unsafe {
        if GetFileInformationByHandle(file.as_raw_handle(), &mut id) == 0
            || GetFileInformationByHandleEx(
                file.as_raw_handle(),
                FileBasicInfo,
                (&raw mut basic).cast(),
                size_of::<FILE_BASIC_INFO>() as u32,
            ) == 0
            || GetFileInformationByHandleEx(
                file.as_raw_handle(),
                FileStandardInfo,
                (&raw mut size).cast(),
                size_of::<FILE_STANDARD_INFO>() as u32,
            ) == 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(Metadata {
        inner,
        volume: id.dwVolumeSerialNumber.into(),
        index: (u64::from(id.nFileIndexHigh) << 32) | u64::from(id.nFileIndexLow),
        links: id.nNumberOfLinks.into(),
        allocated: size.AllocationSize.max(0) as u64,
        changed: basic.ChangeTime as u64,
    })
}
pub(crate) fn symlink_metadata(path: impl AsRef<Path>) -> io::Result<Metadata> {
    let f = OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    opened_metadata(&f)
}
pub(crate) use symlink_metadata as metadata;

// New files inherit the ACL of the per-user LocalAppData directory.
pub(crate) trait PrivateMode {
    fn mode(&mut self, mode: u32) -> &mut Self;
}
impl PrivateMode for OpenOptions {
    fn mode(&mut self, _: u32) -> &mut Self {
        self.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
    }
}
impl PrivateMode for DirBuilder {
    fn mode(&mut self, _: u32) -> &mut Self {
        self
    }
}

pub(crate) fn checksum(path: &Path, sha1: bool) -> Result<String, String> {
    use sha2::Digest;
    use std::io::Read;
    fn digest<D: Digest>(mut file: File, mut hash: D) -> io::Result<String> {
        let mut buf = vec![0; 1024 * 1024];
        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hash.update(&buf[..n]);
        }
        Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
    }
    let f = File::open(path).map_err(crate::err)?;
    if sha1 {
        digest(f, sha1::Sha1::new())
    } else {
        digest(f, sha2::Sha256::new())
    }
    .map_err(crate::err)
}

pub(crate) fn copy_tree(src: &Path, dst: &Path) -> Result<(), String> {
    use crate::err;
    if !symlink_metadata(src).map_err(err)?.is_dir() {
        return Err("Expected AVD directory".into());
    }
    create_dir(dst).map_err(err)?;
    for entry in read_dir(src).map_err(err)? {
        let entry = entry.map_err(err)?;
        let path = entry.path();
        let to = dst.join(entry.file_name());
        let meta = symlink_metadata(&path).map_err(err)?;
        if meta.is_dir() {
            copy_tree(&path, &to)?
        } else if meta.is_file() {
            let mut input = OpenOptions::new()
                .read(true)
                .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
                .open(path)
                .map_err(err)?;
            let current = opened_metadata(&input).map_err(err)?;
            if (meta.dev(), meta.ino()) != (current.dev(), current.ino()) {
                return Err("Source changed".into());
            }
            let mut output = File::create_new(to).map_err(err)?;
            io::copy(&mut input, &mut output).map_err(err)?;
            output.sync_all().map_err(err)?;
        } else {
            return Err("Unsupported AVD file".into());
        }
    }
    Ok(())
}
