//! Decode Annex B packets off the UI thread. Keep only the latest image.
use android_hub_infrastructure::mirror::{Failure, Packet};
use iced::widget::image::Handle;
use openh264::{decoder::Decoder, formats::YUVSource};
use std::sync::{Arc, Mutex};

#[derive(Debug, Default)]
pub(in crate::app) struct Surface(Mutex<Option<Handle>>);
impl Surface {
    pub fn image(&self) -> Option<Handle> {
        self.0.lock().ok()?.clone()
    }
    pub fn place(&self, _: iced::Rectangle) {} // The Iced canvas owns layout and clipping.
}
pub(super) struct Player {
    pub surface: Arc<Surface>,
    decoder: Decoder,
    needs_key: bool,
}
impl Player {
    pub fn new() -> Result<Self, Failure> {
        Ok(Self {
            surface: Arc::default(),
            decoder: Decoder::new().map_err(|_| Failure::Decoder)?,
            needs_key: true,
        })
    }
    pub async fn submit(&mut self, packet: Packet<'_>) -> Result<bool, Failure> {
        let bytes = match packet {
            Packet::Size(..) => {
                self.needs_key = true;
                return Ok(false);
            }
            Packet::Config(data) => {
                self.needs_key = true;
                data
            }
            Packet::Frame { key, bytes } => {
                if self.needs_key && !key {
                    return Ok(false);
                }
                self.needs_key = false;
                bytes
            }
        };
        let Some(frame) = self.decoder.decode(bytes).map_err(|_| Failure::Decoder)? else {
            return Ok(false);
        };
        let (w, h) = frame.dimensions();
        if w == 0 || h == 0 || w > 4096 || h > 4096 {
            return Err(Failure::Video);
        }
        let mut rgba = vec![0; w * h * 4];
        frame.write_rgba8(&mut rgba);
        crate::app::rgba::round_corners(
            &mut rgba,
            w,
            h,
            crate::app::screen::radius(w as f32, h as f32),
        );
        *self.surface.0.lock().map_err(|_| Failure::Decoder)? =
            Some(Handle::from_rgba(w as u32, h as u32, rgba));
        Ok(true)
    }
}
