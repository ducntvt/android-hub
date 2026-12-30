//! Four pinned 20 ms PCM buffers. No callback into Rust from the driver.
use windows_sys::Win32::Media::Audio::*;
pub const BLOCK: usize = 960 * 4;
#[derive(Default)]
struct Slot {
    header: Box<WAVEHDR>,
    data: Vec<u8>,
    queued: bool,
}
pub struct Output {
    device: HWAVEOUT,
    slots: [Slot; 4],
    index: usize,
}
const SIZE: u32 = size_of::<WAVEHDR>() as u32;
fn check(code: u32) -> Result<(), String> {
    if code == 0 {
        Ok(())
    } else {
        Err(format!("Windows audio error {code}"))
    }
}
impl Output {
    pub fn new() -> Result<Self, String> {
        let mut device = std::ptr::null_mut();
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 2,
            nSamplesPerSec: 48000,
            nAvgBytesPerSec: 192000,
            nBlockAlign: 4,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        // SAFETY: valid format and output pointer, no callback or retained format.
        check(unsafe { waveOutOpen(&mut device, WAVE_MAPPER, &format, 0, 0, CALLBACK_NULL) })?;
        Ok(Self {
            device,
            slots: Default::default(),
            index: 0,
        })
    }
    pub async fn write(&mut self, pcm: &[u8; BLOCK]) -> Result<(), String> {
        let slot = &mut self.slots[self.index];
        while slot.queued {
            // SAFETY: the boxed header and sample allocation stay live until unprepared.
            let result =
                unsafe { waveOutUnprepareHeader(self.device, &raw mut *slot.header, SIZE) };
            if result == WAVERR_STILLPLAYING {
                tokio::time::sleep(std::time::Duration::from_millis(2)).await;
                continue;
            }
            check(result)?;
            slot.queued = false;
        }
        slot.data.clear();
        slot.data.extend_from_slice(pcm);
        *slot.header = WAVEHDR {
            lpData: slot.data.as_mut_ptr(),
            dwBufferLength: BLOCK as u32,
            ..Default::default()
        };
        // SAFETY: no mutation of either buffer until the driver releases the header.
        unsafe {
            check(waveOutPrepareHeader(
                self.device,
                &raw mut *slot.header,
                SIZE,
            ))?;
            slot.queued = true;
            check(waveOutWrite(self.device, &raw mut *slot.header, SIZE))?;
        }
        self.index = (self.index + 1) % self.slots.len();
        Ok(())
    }
}
impl Drop for Output {
    fn drop(&mut self) {
        // SAFETY: reset returns pending audio. If a broken driver retains a
        // header, leave that allocation alive rather than freeing it prematurely.
        unsafe {
            waveOutReset(self.device);
            for s in &mut self.slots {
                if s.queued && waveOutUnprepareHeader(self.device, &raw mut *s.header, SIZE) != 0 {
                    std::mem::forget(std::mem::take(s))
                }
            }
            waveOutClose(self.device);
        }
    }
}
