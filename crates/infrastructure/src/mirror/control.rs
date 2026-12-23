//! Binary control protocol for the bundled scrcpy 5.2 server. No clipboard sync.
use super::Failure;
use std::time::Duration;
use tokio::{io::AsyncWriteExt, net::TcpStream, sync::mpsc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: u32,
    pub y: u32,
    pub width: u16,
    pub height: u16,
}

#[derive(Clone)]
pub enum Action {
    Down(Point),
    Move(Point),
    Release,
    Scroll(Point, i16, i16),
    Key(u32),
    Rotate,
    DisplayPower(bool),
    Clipboard(String),
    Text(String),
}

impl std::fmt::Debug for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("USB input")
    }
}

fn position(data: &mut Vec<u8>, p: Point) {
    data.extend(p.x.to_be_bytes());
    data.extend(p.y.to_be_bytes());
    data.extend(p.width.to_be_bytes());
    data.extend(p.height.to_be_bytes());
}

fn touch(action: u8, p: Point) -> Vec<u8> {
    let mut data = vec![2, action];
    data.extend((-2i64).to_be_bytes()); // generic finger
    position(&mut data, p);
    data.extend(if action == 1 { 0u16 } else { u16::MAX }.to_be_bytes());
    data.extend([0; 8]); // no mouse buttons
    data
}

#[derive(Default)]
struct Pointer(Option<Point>);
impl Pointer {
    fn encode(&mut self, action: Action) -> Option<Vec<u8>> {
        match action {
            Action::Down(p) if self.0.is_none() => {
                self.0 = Some(p);
                Some(touch(0, p))
            }
            Action::Move(p)
                if self
                    .0
                    .is_some_and(|q| (p.width, p.height) == (q.width, q.height)) =>
            {
                self.0 = Some(p);
                Some(touch(2, p))
            }
            Action::Release => self.0.take().map(|p| touch(1, p)),
            Action::Scroll(p, x, y) if self.0.is_none() => {
                let mut data = vec![3];
                position(&mut data, p);
                data.extend(x.to_be_bytes());
                data.extend(y.to_be_bytes());
                data.extend([0; 4]);
                Some(data)
            }
            Action::Rotate => Some(vec![11]),
            Action::DisplayPower(on) => Some(vec![10, u8::from(on)]),
            Action::Clipboard(text) if (1..=131_058).contains(&text.len()) => {
                let mut data = vec![9];
                data.extend(0u64.to_be_bytes());
                data.push(0); // Manual copy only, never synthesize Paste.
                data.extend((text.len() as u32).to_be_bytes());
                data.extend(text.as_bytes());
                Some(data)
            }
            Action::Key(code) => {
                let mut data = Vec::with_capacity(28);
                for action in [0, 1] {
                    data.extend([0, action]);
                    data.extend(code.to_be_bytes());
                    data.extend([0; 8]);
                }
                Some(data)
            }
            Action::Text(text) if (1..=300).contains(&text.len()) => {
                let mut data = vec![1];
                data.extend((text.len() as u32).to_be_bytes());
                data.extend(text.as_bytes());
                Some(data)
            }
            _ => None,
        }
    }
}

pub struct Controller {
    socket: TcpStream,
    pointer: Pointer,
}
impl Controller {
    pub(super) fn new(socket: TcpStream) -> Self {
        Self {
            socket,
            pointer: Pointer::default(),
        }
    }
    pub async fn run(mut self, mut input: mpsc::Receiver<Action>) -> Result<(), Failure> {
        while let Some(action) = input.recv().await {
            if let Some(bytes) = self.pointer.encode(action) {
                tokio::time::timeout(Duration::from_secs(1), self.socket.write_all(&bytes))
                    .await
                    .map_err(|_| Failure::Timeout)?
                    .map_err(|_| Failure::Device)?;
            }
        }
        Ok(())
    }
}
impl Drop for Controller {
    fn drop(&mut self) {
        if let Some(up) = self.pointer.encode(Action::Release) {
            let _ = self.socket.try_write(&up);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const P: Point = Point {
        x: 1079,
        y: 2399,
        width: 1080,
        height: 2400,
    };
    #[test]
    fn usb_tools_use_scrcpy_52_and_do_not_auto_paste() {
        let mut state = Pointer::default();
        assert_eq!(state.encode(Action::Rotate).unwrap(), [11]);
        assert_eq!(state.encode(Action::DisplayPower(false)).unwrap(), [10, 0]);
        let data = state.encode(Action::Clipboard("Việt".into())).unwrap();
        assert_eq!(data[0], 9);
        assert_eq!(&data[1..10], &[0; 9]);
        assert_eq!(&data[10..14], &6u32.to_be_bytes());
        assert_eq!(&data[14..], "Việt".as_bytes());
        assert!(
            state
                .encode(Action::Clipboard("a".repeat(131059)))
                .is_none()
        );
    }

    #[test]
    fn touch_coordinates_pressure_and_release_follow_scrcpy_52() {
        let mut state = Pointer::default();
        assert!(state.encode(Action::Move(P)).is_none());
        let down = state.encode(Action::Down(P)).unwrap();
        assert_eq!(down.len(), 32);
        assert_eq!(&down[..2], &[2, 0]);
        assert_eq!(
            &down[10..24],
            &[0, 0, 4, 55, 0, 0, 9, 95, 4, 56, 9, 96, 255, 255]
        );
        let drag = state.encode(Action::Move(Point { x: 12, ..P })).unwrap();
        assert_eq!(drag[1], 2);
        let up = state.encode(Action::Release).unwrap();
        assert_eq!((up[1], up[13], up[22], up[23]), (1, 12, 0, 0));
        assert!(state.encode(Action::Release).is_none());
    }
    #[test]
    fn scroll_text_and_navigation_are_big_endian() {
        let mut state = Pointer::default();
        let scroll = state.encode(Action::Scroll(P, 0, -2048)).unwrap();
        assert_eq!(scroll.len(), 21);
        assert_eq!(&scroll[13..17], &[0, 0, 248, 0]);
        let key = state.encode(Action::Key(187)).unwrap();
        assert_eq!(key.len(), 28);
        assert_eq!(&key[14..20], &[0, 1, 0, 0, 0, 187]);
        assert_eq!(
            state.encode(Action::Text("a".into())).unwrap(),
            [1, 0, 0, 0, 1, 97]
        );
    }
}
