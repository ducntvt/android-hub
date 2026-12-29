//! AudioToolbox output queue. The callback only returns a completed buffer index.
use std::{ffi::c_void, ptr, time::Duration};
use tokio::{sync::mpsc, time::timeout};

const FRAMES: usize = 960;
pub const BLOCK: usize = FRAMES * 4; // 20 ms of stereo s16le at 48 kHz
const COUNT: usize = 6;
type Queue = *mut c_void;
type Sender = mpsc::Sender<usize>;

// AudioStreamBasicDescription and the prefix of AudioQueueBuffer from the macOS SDK.
// Buffers are always allocated and freed by AudioToolbox.
#[repr(C)]
struct Format {
    rate: f64,
    id: u32,
    flags: u32,
    packet_bytes: u32,
    packet_frames: u32,
    frame_bytes: u32,
    channels: u32,
    bits: u32,
    reserved: u32,
}
const PCM: Format = Format {
    rate: 48_000.0,
    id: u32::from_be_bytes(*b"lpcm"),
    flags: (1 << 2) | (1 << 3), // signed integer, packed
    packet_bytes: 4,
    packet_frames: 1,
    frame_bytes: 4,
    channels: 2,
    bits: 16,
    reserved: 0,
};
#[repr(C)]
struct Buffer {
    capacity: u32,
    data: *mut u8,
    size: u32,
    tag: *mut c_void,
}

#[link(name = "AudioToolbox", kind = "framework")]
unsafe extern "C" {
    fn AudioQueueNewOutput(
        format: *const Format,
        callback: unsafe extern "C" fn(*mut c_void, Queue, *mut Buffer),
        context: *mut c_void,
        run_loop: *const c_void,
        mode: *const c_void,
        flags: u32,
        queue: *mut Queue,
    ) -> i32;
    fn AudioQueueAllocateBuffer(queue: Queue, size: u32, buffer: *mut *mut Buffer) -> i32;
    fn AudioQueueEnqueueBuffer(
        queue: Queue,
        buffer: *mut Buffer,
        count: u32,
        packets: *const c_void,
    ) -> i32;
    fn AudioQueueStart(queue: Queue, time: *const c_void) -> i32;
    fn AudioQueueDispose(queue: Queue, immediate: u8) -> i32;
}

unsafe extern "C" fn completed(context: *mut c_void, _: Queue, buffer: *mut Buffer) {
    // SAFETY: AudioQueue supplies a buffer previously enqueued below. The sender
    // remains live until synchronous disposal. No Rust pointer is stored in tag.
    unsafe {
        let _ = (*context.cast::<Sender>()).try_send((*buffer).tag.addr());
    }
}

fn check(status: i32) -> Result<(), String> {
    if status == 0 {
        Ok(())
    } else {
        Err(format!("AudioToolbox error {status}"))
    }
}

pub struct Output {
    queue: Queue,
    sender: *mut Sender,
    buffers: [*mut Buffer; COUNT],
    free: mpsc::Receiver<usize>,
    priming: usize,
}

impl Output {
    pub fn new() -> Result<Self, String> {
        let (tx, free) = mpsc::channel(COUNT);
        let mut out = Self {
            queue: ptr::null_mut(),
            sender: Box::into_raw(Box::new(tx)),
            buffers: [ptr::null_mut(); COUNT],
            free,
            priming: 3,
        };
        // SAFETY: The format and out pointers are valid for each call. AudioQueue
        // retains only the boxed sender, never a pointer into the movable Output.
        unsafe {
            check(AudioQueueNewOutput(
                &PCM,
                completed,
                out.sender.cast(),
                ptr::null(),
                ptr::null(),
                0,
                &mut out.queue,
            ))?;
            for (i, slot) in out.buffers.iter_mut().enumerate() {
                check(AudioQueueAllocateBuffer(out.queue, BLOCK as u32, slot))?;
                (**slot).tag = ptr::without_provenance_mut(i);
                (*out.sender)
                    .try_send(i)
                    .map_err(|_| "Audio buffer setup failed")?;
            }
        }
        Ok(out)
    }

    pub async fn write(&mut self, pcm: &[u8; BLOCK]) -> Result<(), String> {
        let index = timeout(Duration::from_secs(2), self.free.recv())
            .await
            .map_err(|_| "Audio output stalled")?
            .ok_or("Audio queue closed")?;
        let buffer = self.buffers[index];
        // SAFETY: A buffer is available once at allocation and then only after
        // AudioToolbox has finished with it. Each allocation holds BLOCK bytes.
        unsafe {
            ptr::copy_nonoverlapping(pcm.as_ptr(), (*buffer).data, BLOCK);
            (*buffer).size = BLOCK as u32;
            check(AudioQueueEnqueueBuffer(self.queue, buffer, 0, ptr::null()))?;
            if self.priming > 0 {
                self.priming -= 1;
                if self.priming == 0 {
                    check(AudioQueueStart(self.queue, ptr::null()))?;
                }
            }
        }
        Ok(())
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        // SAFETY: Immediate disposal waits for callbacks and releases queue buffers.
        // On disposal failure keep the sender alive for possible late callbacks.
        unsafe {
            if self.queue.is_null() || AudioQueueDispose(self.queue, 1) == 0 {
                drop(Box::from_raw(self.sender));
            }
        }
    }
}
