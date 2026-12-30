//! A single fitted rectangle is shared by AppKit video and Iced input.
use super::{Action, Event, Message, State};
use android_hub_infrastructure::mirror::Point;
use iced::{
    Element, Length, Rectangle, Renderer, Theme, keyboard, mouse,
    widget::canvas::{self, Geometry, Program},
};

pub(in crate::app) fn screen(state: &State) -> Element<'_, Message> {
    iced::widget::canvas(Video(state))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
struct Video<'a>(&'a State);
#[derive(Default)]
struct Gesture {
    epoch: u64,
    held: bool,
    focus: bool,
}
fn fit(bounds: Rectangle, (w, h): (u32, u32)) -> Rectangle {
    let scale = (bounds.width / w as f32).min(bounds.height / h as f32);
    let (width, height) = (w as f32 * scale, h as f32 * scale);
    Rectangle {
        x: bounds.x + (bounds.width - width) / 2.,
        y: bounds.y + (bounds.height - height) / 2.,
        width,
        height,
    }
}
fn point(r: Rectangle, (w, h): (u32, u32), p: iced::Point) -> Point {
    let (x, y) = crate::app::screen::position(p, r, w, h);
    Point {
        x: x as u32,
        y: y as u32,
        width: w as u16,
        height: h as u16,
    }
}
fn key(key: keyboard::Key, text: Option<&str>) -> Option<Action> {
    use keyboard::key::Named::*;
    let code = match key {
        keyboard::Key::Named(named) => match named {
            Escape => 4,
            Backspace => 67,
            Delete => 112,
            Space => 62,
            Enter => 66,
            Tab => 61,
            ArrowUp => 19,
            ArrowDown => 20,
            ArrowLeft => 21,
            ArrowRight => 22,
            Home => 122,
            End => 123,
            _ => return None,
        },
        _ => {
            return text
                .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_graphic() || c == ' '))
                .map(|s| Action::Text(s.to_string()));
        }
    };
    Some(Action::Key(code))
}
impl Program<Message> for Video<'_> {
    type State = Gesture;
    fn draw(
        &self,
        _: &Gesture,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        if let (Some(surface), Some(size)) = (&self.0.surface, self.0.size) {
            #[cfg(unix)]
            {
                let _ = renderer;
                surface.place(fit(bounds, size));
            }
            #[cfg(windows)]
            if let Some(image) = surface.image() {
                let mut frame = canvas::Frame::new(renderer, bounds.size());
                frame.draw_image(
                    fit(Rectangle::with_size(bounds.size()), size),
                    iced::advanced::image::Image::new(image),
                );
                return vec![frame.into_geometry()];
            }
        }
        Vec::new()
    }
    fn update(
        &self,
        g: &mut Gesture,
        event: canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<Message>) {
        use canvas::event::Status::{Captured, Ignored};
        let Some(size) = self.0.size else {
            return (Ignored, None);
        };
        let epoch = self.0.input_epoch;
        if g.epoch != epoch {
            *g = Gesture {
                epoch,
                ..Default::default()
            }
        }
        let r = fit(bounds, size);
        let pos = cursor.position_over(r).map(|p| point(r, size, p));
        let action = match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                g.focus = pos.is_some();
                g.held = g.focus;
                pos.map(Action::Down)
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { position }) if g.held => {
                Some(Action::Move(point(r, size, position)))
            }
            canvas::Event::Mouse(
                mouse::Event::ButtonReleased(mouse::Button::Left) | mouse::Event::CursorLeft,
            ) if g.held => {
                g.held = false;
                Some(Action::Release)
            }
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))
                if pos.is_some() =>
            {
                Some(Action::Key(4))
            }
            canvas::Event::Mouse(mouse::Event::WheelScrolled { delta }) if !g.held => {
                // scrcpy sends signed fixed-point fractions of 16 scroll units.
                let (x, y) = match delta {
                    mouse::ScrollDelta::Lines { x, y } => (x, y),
                    mouse::ScrollDelta::Pixels { x, y } => (x / 40., y / 40.),
                };
                pos.map(|p| Action::Scroll(p, (x * 2048.) as i16, (y * 2048.) as i16))
            }
            canvas::Event::Keyboard(keyboard::Event::KeyPressed {
                key: k,
                text,
                modifiers,
                ..
            }) if g.focus && !modifiers.command() && !modifiers.control() && !modifiers.alt() => {
                key(k, text.as_deref())
            }
            _ => None,
        };
        match action {
            Some(a) => (Captured, Some(Message::Mirror(Event::Send(epoch, a)))),
            None => (Ignored, None),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_starts_only_on_video_and_releases_outside_it() {
        let state = State {
            size: Some((1080, 2400)),
            input_epoch: 7,
            ..State::default()
        };
        let video = Video(&state);
        let bounds = Rectangle::with_size(iced::Size::new(1000., 600.));
        let margin = iced::Point::new(8., 300.);
        let mut gesture = Gesture::default();
        let mut send = |event, pos| {
            video
                .update(
                    &mut gesture,
                    canvas::Event::Mouse(event),
                    bounds,
                    mouse::Cursor::Available(pos),
                )
                .1
        };
        let press = mouse::Event::ButtonPressed(mouse::Button::Left);
        assert!(send(press, margin).is_none());
        assert!(matches!(
            send(press, bounds.center()),
            Some(Message::Mirror(Event::Send(
                7,
                Action::Down(Point {
                    x: 540,
                    y: 1200,
                    ..
                })
            )))
        ));
        assert!(matches!(
            send(mouse::Event::CursorMoved { position: margin }, margin),
            Some(Message::Mirror(Event::Send(
                7,
                Action::Move(Point { x: 0, .. })
            )))
        ));
        assert!(matches!(
            send(mouse::Event::ButtonReleased(mouse::Button::Left), margin),
            Some(Message::Mirror(Event::Send(7, Action::Release)))
        ));
    }

    #[test]
    fn fit_and_touch_share_the_same_letterbox() {
        let bounds = Rectangle {
            x: 20.,
            y: 80.,
            width: 1000.,
            height: 600.,
        };
        for size in [(1080, 2400), (864, 1920), (2400, 1080)] {
            let r = fit(bounds, size);
            assert!((r.width / r.height - size.0 as f32 / size.1 as f32).abs() < 0.0001);
            let mid = point(r, size, bounds.center());
            assert_eq!((mid.x, mid.y), (size.0 / 2, size.1 / 2));
            let far = point(r, size, iced::Point::new(2500., 3000.));
            assert_eq!((far.x, far.y), (size.0 - 1, size.1 - 1));
        }
    }
}
