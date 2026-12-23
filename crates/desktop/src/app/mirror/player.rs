use android_hub_infrastructure::mirror::{Failure, Packet};
use std::{ffi::c_void, ptr::NonNull, sync::Arc};

unsafe extern "C" {
    fn hub_player_new() -> *mut c_void;
    fn hub_player_drop(p: *mut c_void);
    fn hub_player_place(p: *mut c_void, x: f64, y: f64, width: f64, height: f64);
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
    pub surface: Arc<Surface>,
    avcc: Vec<u8>,
    needs_key: bool,
}
#[derive(Debug)]
pub(in crate::app) struct Surface(NonNull<c_void>);
// SAFETY: the UI can only request placement, serialized on the main queue.
// Only the owning Player writes the AVFoundation sample queue and format.
// Each dispatched block retains the Objective-C object until completion.
unsafe impl Send for Surface {}
unsafe impl Sync for Surface {}
impl Surface {
    pub fn place(&self, r: iced::Rectangle) {
        // SAFETY: the Arc owns a live retained object throughout this call.
        unsafe {
            hub_player_place(
                self.0.as_ptr(),
                r.x.into(),
                r.y.into(),
                r.width.into(),
                r.height.into(),
            )
        }
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: balances the single retained reference from hub_player_new.
        unsafe { hub_player_drop(self.0.as_ptr()) }
    }
}
impl Player {
    pub fn new() -> Result<Self, Failure> {
        // SAFETY: returns a retained opaque object, consumed exactly once in Drop.
        let ptr = NonNull::new(unsafe { hub_player_new() }).ok_or(Failure::Decoder)?;
        Ok(Self {
            surface: Arc::new(Surface(ptr)),
            avcc: Vec::new(),
            needs_key: true,
        })
    }
    pub async fn submit(&mut self, packet: Packet<'_>) -> Result<bool, Failure> {
        match packet {
            Packet::Size(..) => self.needs_key = true,
            Packet::Config(bytes) => {
                let sps = nals(bytes).find(|n| n[0] & 31 == 7).ok_or(Failure::Video)?;
                let pps = nals(bytes).find(|n| n[0] & 31 == 8).ok_or(Failure::Video)?;
                // SAFETY: CoreMedia consumes the two borrowed parameter sets synchronously.
                if !unsafe {
                    hub_player_format(
                        self.surface.0.as_ptr(),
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
                        hub_player_frame(
                            self.surface.0.as_ptr(),
                            self.avcc.as_ptr(),
                            self.avcc.len(),
                        )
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
