//! A private POSIX shared-memory object for one emulator screenshot stream.
use std::{ffi::CString, fs::File, os::fd::FromRawFd, ptr::NonNull};

pub(super) struct Region {
    name: CString,
    address: NonNull<libc::c_void>,
    len: usize,
    linked: bool,
}

// SAFETY: The mapping belongs to this stream, has no thread affinity, and moves
// with the receiving task. We never lend a slice into externally written memory.
unsafe impl Send for Region {}

impl Region {
    pub(super) fn new(len: usize) -> Option<Self> {
        if !(1..=super::MAX_FRAME_MESSAGE_BYTES).contains(&len) {
            return None;
        }
        let mut nonce = 0u64;
        // SAFETY: The output is one initialized u64 with exactly eight writable bytes.
        unsafe { libc::arc4random_buf((&raw mut nonce).cast(), size_of::<u64>()) };
        let name = CString::new(format!("/hub{nonce:016x}")).ok()?;
        // SAFETY: NUL-terminated name, exclusive creation, permissions only for
        // this user. File takes sole ownership of the returned descriptor.
        let fd = unsafe {
            libc::shm_open(
                name.as_ptr(),
                libc::O_CREAT | libc::O_EXCL | libc::O_RDWR,
                0o600 as libc::c_uint,
            )
        };
        if fd < 0 {
            return None;
        }
        // SAFETY: fd is valid and owned, len is bounded above. Map read-only
        // only after sizing the object. Closing fd keeps a successful mapping alive.
        unsafe {
            let _file = File::from_raw_fd(fd);
            if libc::ftruncate(fd, len as libc::off_t) != 0 {
                libc::shm_unlink(name.as_ptr());
                return None;
            }
            let ptr = libc::mmap(
                std::ptr::null_mut(),
                len,
                libc::PROT_READ,
                libc::MAP_SHARED,
                fd,
                0,
            );
            if ptr == libc::MAP_FAILED || ptr.is_null() {
                if ptr.is_null() {
                    libc::munmap(ptr, len);
                }
                libc::shm_unlink(name.as_ptr());
                return None;
            }
            Some(Self {
                name,
                address: NonNull::new(ptr)?,
                len,
                linked: true,
            })
        }
    }

    pub(super) fn handle(&self) -> String {
        self.name.to_string_lossy().into_owned()
    }

    fn unlink(&mut self) {
        // SAFETY: Only unlink our own name, once. Both processes retain their
        // mappings until the stream ends, including when the RPC is cancelled.
        if self.linked && unsafe { libc::shm_unlink(self.name.as_ptr()) } == 0 {
            self.linked = false;
        }
    }

    pub(super) fn snapshot(&mut self, len: usize) -> Option<Vec<u8>> {
        if len == 0 || len > self.len {
            return None;
        }
        self.unlink();
        let mut pixels = Vec::<u8>::with_capacity(len);
        // SAFETY: The source mapping covers len bytes and is live for this call.
        // The destination is a separate allocation. Copy before publishing to
        // the UI. The emulator may already be writing the next frame (tearing).
        unsafe {
            libc::memcpy(pixels.as_mut_ptr().cast(), self.address.as_ptr(), len);
            pixels.set_len(len);
        }
        Some(pixels)
    }
}

impl Drop for Region {
    fn drop(&mut self) {
        self.unlink();
        // SAFETY: This is the sole owner of this mapping and its original length.
        unsafe {
            libc::munmap(self.address.as_ptr(), self.len);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_mapping_is_bounded_and_unlinked_after_first_snapshot() {
        assert!(Region::new(0).is_none());
        assert!(Region::new(super::super::MAX_FRAME_MESSAGE_BYTES + 1).is_none());
        let mut region = Region::new(4096).unwrap();
        let name = region.name.clone();
        let other = Region::new(4096).unwrap();
        assert_ne!(name, other.name);
        assert!(region.snapshot(4097).is_none());
        // SAFETY: Simulate a producer opening the published name before unlink.
        unsafe {
            let fd = libc::shm_open(name.as_ptr(), libc::O_RDWR, 0);
            assert!(fd >= 0);
            let _writer = File::from_raw_fd(fd);
            let ptr = libc::mmap(
                std::ptr::null_mut(),
                4096,
                libc::PROT_WRITE,
                libc::MAP_SHARED,
                fd,
                0,
            );
            assert_ne!(ptr, libc::MAP_FAILED);
            libc::memset(ptr, 42, 4096);
            let first = region.snapshot(4096).unwrap();
            assert_eq!(libc::shm_open(name.as_ptr(), libc::O_RDONLY, 0), -1);
            libc::memset(ptr, 7, 4096);
            assert_eq!(first, vec![42; 4096]);
            assert_eq!(region.snapshot(4).unwrap(), vec![7; 4]);
            libc::munmap(ptr, 4096);
        }
    }
}
