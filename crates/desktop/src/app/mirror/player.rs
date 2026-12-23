use android_hub_infrastructure::mirror::{Failure, Packet};
use std::{ffi::c_void, ptr::NonNull};

unsafe extern "C" {
    fn hub_player_new() -> *mut c_void;
    fn hub_player_closed(p: *mut c_void) -> bool;
    fn hub_player_drop(p: *mut c_void);
    fn hub_player_size(p: *mut c_void, w: u32, h: u32);
    fn hub_player_format(
        p: *mut c_void,
        sps: *const u8,
        ns: usize,
        pps: *const u8,
        np: usize,
    ) -> bool;
    fn hub_player_frame(p: *mut c_void, data: *const u8, len: usize) -> i32;
}

pub(super) struct Player {
    ptr: NonNull<c_void>,
    avcc: Vec<u8>,
    needs_key: bool,
}
// SAFETY: one exclusive stream task owns the retained object. It may migrate between
// polls. AppKit operations are dispatched to main, which only shares the atomic close flag.
unsafe impl Send for Player {}
impl Drop for Player {
    fn drop(&mut self) {
        // SAFETY: balances the single retained reference from hub_player_new.
        unsafe { hub_player_drop(self.ptr.as_ptr()) }
    }
}
impl Player {
    pub fn new() -> Result<Self, Failure> {
        // SAFETY: returns a retained opaque object, consumed exactly once in Drop.
        let ptr = NonNull::new(unsafe { hub_player_new() }).ok_or(Failure::Decoder)?;
        Ok(Self {
            ptr,
            avcc: Vec::new(),
            needs_key: true,
        })
    }
    pub fn closed(&self) -> bool {
        // SAFETY: reference is live for the synchronous atomic read.
        unsafe { hub_player_closed(self.ptr.as_ptr()) }
    }
    pub async fn submit(&mut self, packet: Packet<'_>) -> Result<bool, Failure> {
        match packet {
            Packet::Size(w, h) => {
                self.needs_key = true;
                // SAFETY: validated nonzero dimensions, dispatch block retains its own reference.
                unsafe { hub_player_size(self.ptr.as_ptr(), w, h) };
            }
            Packet::Config(bytes) => {
                let sps = nals(bytes).find(|n| n[0] & 31 == 7).ok_or(Failure::Video)?;
                let pps = nals(bytes).find(|n| n[0] & 31 == 8).ok_or(Failure::Video)?;
                // SAFETY: CoreMedia consumes the two borrowed parameter sets synchronously.
                if !unsafe {
                    hub_player_format(
                        self.ptr.as_ptr(),
                        sps.as_ptr(),
                        sps.len(),
                        pps.as_ptr(),
                        pps.len(),
                    )
                } {
                    return Err(Failure::Decoder);
                }
                self.needs_key = true;
            }
            Packet::Frame { key, bytes } => {
                if self.needs_key && !key {
                    return Ok(false);
                }
                convert(bytes, &mut self.avcc)?;
                for _ in 0..16 {
                    // SAFETY: the shim copies this compressed access unit into a CMBlockBuffer
                    // before returning. No pointer to the Vec escapes.
                    match unsafe {
                        hub_player_frame(self.ptr.as_ptr(), self.avcc.as_ptr(), self.avcc.len())
                    } {
                        1 => {
                            self.needs_key = false;
                            return Ok(true);
                        }
                        2 => tokio::time::sleep(std::time::Duration::from_millis(2)).await,
                        _ => return Err(Failure::Decoder),
                    }
                }
                // Reference pictures are interdependent. Never resume on a delta frame.
                self.needs_key = true;
            }
        }
        Ok(false)
    }
}

// MediaCodec outputs Annex B (both 3- and 4-byte prefixes). CoreMedia wants
// big-endian length-prefixed NALs for each access unit.
fn nals(mut bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    std::iter::from_fn(move || {
        loop {
            let start = bytes.windows(3).position(|s| s == [0, 0, 1])? + 3;
            let tail = &bytes[start..];
            let end = tail
                .windows(3)
                .position(|s| s == [0, 0, 1])
                .unwrap_or(tail.len());
            bytes = &tail[end..];
            let mut nal = &tail[..end];
            while let Some(rest) = nal.strip_suffix(&[0]) {
                nal = rest
            }
            if !nal.is_empty() {
                return Some(nal);
            }
        }
    })
}
fn convert(bytes: &[u8], out: &mut Vec<u8>) -> Result<(), Failure> {
    out.clear();
    for nal in nals(bytes) {
        out.extend_from_slice(&(nal.len() as u32).to_be_bytes());
        out.extend_from_slice(nal);
    }
    if out.is_empty() {
        Err(Failure::Video)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn annex_b_multi_slice_and_emulation_prevention() {
        let mut out = vec![];
        convert(&[0, 0, 1, 0x65, 0, 0, 3, 1, 0, 0, 0, 1, 0x41, 7], &mut out).unwrap();
        assert_eq!(out, [0, 0, 0, 5, 0x65, 0, 0, 3, 1, 0, 0, 0, 2, 0x41, 7]);
        assert_eq!(convert(&[0, 0, 1], &mut out), Err(Failure::Video));
        assert!(out.is_empty());
    }
}
