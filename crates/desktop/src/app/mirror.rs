//! One explicitly selected, USB phone. Video never traverses Iced's message queue.
mod canvas;
#[cfg_attr(windows, path = "mirror/windows_player.rs")]
mod player;
mod tools;
use super::{Hub, Message};
use android_hub_infrastructure::mirror::{Action, Packet, VideoOptions};
use android_hub_infrastructure::mirror::{Failure, Phone, Status};
pub(super) use canvas::screen;
use iced::{Subscription, futures::SinkExt};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
pub(super) use tools::Tool;

#[derive(Debug, Clone)]
pub(super) enum Event {
    Devices(Option<Vec<Phone>>),
    Start(u64),
    Stop,
    Connected(u64, Arc<player::Surface>, mpsc::Sender<Action>),
    Live(u64, (u32, u32)),
    #[cfg(windows)]
    Redraw,
    Send(u64, Action),
    Select(u64),
    Menu(u64),
    Leave,
    Version(Phone, Option<String>),
    Options(VideoOptions, bool),
    Power(bool),
    End(u64, Result<(), Failure>),
    Help,
}

#[derive(Default)]
pub(super) struct State {
    pub devices: Option<Vec<Phone>>,
    pub active: Option<Phone>,
    pub size: Option<(u32, u32)>,
    pub selected: Option<u64>,
    pub menu: Option<u64>,
    pub versions: std::collections::HashMap<u64, String>,
    pub options: VideoOptions,
    pub auto: bool,
    pub screen_off: bool,
    pub focused: bool,
    pub installing: bool,
    pub input_epoch: u64,
    surface: Option<Arc<player::Surface>>,
    input: Option<mpsc::Sender<Action>>,
    pub help: bool,
    pub error: Option<Failure>,
    epoch: u64,
}

impl State {
    pub fn phone(&self, id: u64) -> Option<&Phone> {
        self.devices.as_ref()?.iter().find(|p| p.id == id)
    }

    pub fn release(&mut self) {
        self.focused = false;
        self.input_epoch = self.input_epoch.wrapping_add(1);
        if let Some(sender) = &self.input {
            let _ = sender.try_send(Action::Release);
        }
    }

    pub fn hide(&self) {
        if let Some(s) = &self.surface {
            s.place(iced::Rectangle::default());
        }
    }

    pub fn apply(&mut self, event: Event) {
        match event {
            Event::Devices(list) => {
                if self
                    .active
                    .as_ref()
                    .is_some_and(|p| !list.as_ref().is_some_and(|v| v.contains(p)))
                {
                    self.apply(Event::Stop);
                }
                if self.devices != list {
                    self.error = None
                }
                let old = &self.devices;
                self.versions.retain(|id, _| {
                    list.iter()
                        .flatten()
                        .any(|p| p.id == *id && old.iter().flatten().any(|q| p == q))
                });
                self.devices = list;
                if self.selected.is_some_and(|id| self.phone(id).is_none()) {
                    self.selected = None;
                }
                if self.menu.is_some_and(|id| self.phone(id).is_none()) {
                    self.menu = None;
                }
            }
            Event::Version(p, Some(v)) if self.phone(p.id) == Some(&p) => {
                self.versions.insert(p.id, v);
            }
            Event::Menu(id) => self.menu = (self.menu != Some(id)).then_some(id),
            Event::Leave => {
                self.apply(Event::Stop);
                self.selected = None;
                self.menu = None;
            }
            Event::Select(id) if self.phone(id).is_some() => {
                if self.selected != Some(id) {
                    self.apply(Event::Stop);
                }
                self.selected = Some(id);
                self.menu = None;
            }
            Event::Start(id) if self.active.is_none() => {
                if let Some(p) = self
                    .devices
                    .iter()
                    .flatten()
                    .find(|p| p.id == id && p.status == Status::Ready)
                {
                    self.epoch = self.epoch.wrapping_add(1);
                    self.active = Some(p.clone());
                    self.selected = Some(id);
                    self.menu = None;
                    self.error = None;
                    self.help = false;
                }
            }
            Event::Stop => {
                self.active = None;
                self.screen_off = false;
                self.menu = None;
                self.release();
                self.hide();
                self.size = None;
                self.surface = None;
                self.input = None;
                self.error = None
            }
            Event::Connected(epoch, surface, input)
                if epoch == self.epoch && self.active.is_some() =>
            {
                self.surface = Some(surface);
                self.input = Some(input);
            }
            Event::Live(epoch, size) if epoch == self.epoch && self.active.is_some() => {
                self.release();
                self.size = Some(size);
            }
            Event::Power(on) if self.size.is_some() => {
                self.screen_off = !on;
                self.apply(Event::Send(self.input_epoch, Action::DisplayPower(on)));
            }
            Event::Options(options, auto) if self.options != options || self.auto != auto => {
                self.auto = auto;
                self.options = options;
                if let Some(id) = self.active.as_ref().map(|p| p.id) {
                    self.apply(Event::Stop);
                    self.apply(Event::Start(id));
                }
            }
            Event::Send(generation, action)
                if generation == self.input_epoch && self.size.is_some() =>
            {
                if matches!(action, Action::Down(_)) {
                    self.focused = true;
                }
                if let Some(sender) = &self.input {
                    // Leave room for a release if a fast trackpad floods the socket.
                    if sender.capacity() <= 2
                        && matches!(action, Action::Move(_) | Action::Scroll(..))
                    {
                        return;
                    }
                    if sender.try_send(action).is_err() {
                        self.apply(Event::End(self.epoch, Err(Failure::Device)));
                    }
                }
            }
            Event::End(epoch, result) if epoch == self.epoch && self.active.is_some() => {
                if self.auto
                    && self.options.native
                    && self.size.is_none()
                    && matches!(
                        result,
                        Err(Failure::Server | Failure::Decoder | Failure::Video | Failure::Timeout)
                    )
                {
                    self.apply(Event::Options(
                        VideoOptions {
                            native: false,
                            ..self.options
                        },
                        true,
                    ));
                } else {
                    self.apply(Event::Stop);
                    self.error = result.err();
                }
            }
            Event::Help => self.help = !self.help,
            _ => (),
        }
    }
}
impl Hub {
    pub(super) fn usb_phone(&self) -> Option<&Phone> {
        let state = &self.mirror;
        if let Some(id) = state.selected {
            return state.phone(id);
        }
        if self.state.as_ref().is_some_and(|s| !s.profiles.is_empty()) {
            return None;
        }
        state
            .devices
            .as_ref()?
            .iter()
            .min_by_key(|p| p.status != Status::Ready)
    }

    pub(super) fn mirror_subscription(&self) -> Subscription<Message> {
        if self.quit_requested {
            return Subscription::none();
        }
        let backend = self.backend.clone();
        let monitor = Subscription::run_with_id(
            ("phones", backend.sdk.clone()),
            iced::stream::channel(1, move |mut output| async move {
                let (tx, mut rx) = tokio::sync::mpsc::channel(1);
                let watch = backend.monitor_phones(tx);
                tokio::pin!(watch);
                loop {
                    let list = tokio::select! {
                        biased;
                        Some(list) = rx.recv() => list,
                        _ = &mut watch => break,
                    };
                    if output
                        .send(Message::Mirror(Event::Devices(list)))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
            }),
        );
        let Some(phone) = self.mirror.active.clone() else {
            return monitor;
        };
        let epoch = self.mirror.epoch;
        let options = self.mirror.options;
        let video = Subscription::run_with_id(
            ("usb-video", epoch),
            iced::stream::channel(1, move |mut output| async move {
                let result = play(
                    phone,
                    options,
                    |event| output.try_send(Message::Mirror(event)).is_ok(),
                    epoch,
                )
                .await;
                let _ = output
                    .send(Message::Mirror(Event::End(epoch, result)))
                    .await;
            }),
        );
        Subscription::batch([monitor, video])
    }
}

async fn play(
    phone: Phone,
    options: VideoOptions,
    mut notify: impl FnMut(Event) -> bool,
    epoch: u64,
) -> Result<(), Failure> {
    let mut stream = phone.connect_with_options(options).await?;
    let control = stream.take_controller().ok_or(Failure::Server)?;
    let mut player = player::Player::new()?;
    let (tx, rx) = mpsc::channel(64);
    if !notify(Event::Connected(epoch, player.surface.clone(), tx)) {
        return Ok(());
    }
    let video = async {
        let mut pending = None;
        let mut first = true;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(8);
        loop {
            let packet = if first {
                tokio::time::timeout_at(deadline, stream.next_packet())
                    .await
                    .map_err(|_| Failure::Timeout)??
            } else {
                stream.next_packet().await?
            };
            if let Packet::Size(w, h) = packet {
                pending = Some((w, h));
            }
            let presented = player.submit(packet).await?;
            #[cfg(windows)]
            if presented && pending.is_none() {
                let _ = notify(Event::Redraw);
            }
            if presented && let Some(size) = pending.take() {
                if !notify(Event::Live(epoch, size)) {
                    return Ok(());
                }
                first = false;
            }
        }
    };
    tokio::select! {
        result = video => result,
        result = control.run(rx) => result,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phone(id: u64, status: Status) -> Phone {
        Phone {
            serial: "R-test".into(),
            id,
            label: "Samsung".into(),
            status,
        }
    }

    #[test]
    fn quality_switch_and_rotation_discard_stale_input() {
        let mut s = State::default();
        s.apply(Event::Devices(Some(vec![phone(1, Status::Ready)])));
        s.apply(Event::Start(1));
        let original = s.epoch;
        s.apply(Event::Live(original, (1080, 2400)));
        let first = s.input_epoch;
        s.apply(Event::Options(
            VideoOptions {
                native: false,
                ..Default::default()
            },
            false,
        ));
        assert!(s.size.is_none() && s.active.is_some());
        s.apply(Event::End(original, Err(Failure::Device)));
        s.apply(Event::Live(s.epoch, (864, 1920)));
        let portrait = s.input_epoch;
        s.apply(Event::Live(s.epoch, (1920, 864)));
        let (tx, mut rx) = mpsc::channel(8);
        s.input = Some(tx);
        for generation in [first, portrait, s.input_epoch] {
            s.apply(Event::Send(generation, Action::Key(4)));
        }
        assert!(matches!(rx.try_recv(), Ok(Action::Key(4))));
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn auto_falls_back_only_once_and_never_on_unplug() {
        let mut s = State::default();
        s.apply(Event::Devices(Some(vec![phone(1, Status::Ready)])));
        s.apply(Event::Options(VideoOptions::default(), true));
        s.apply(Event::Start(1));
        let epoch = s.epoch;
        s.apply(Event::End(epoch, Err(Failure::Server)));
        assert!(s.active.is_some() && !s.options.native && s.epoch != epoch);
        s.apply(Event::End(s.epoch, Err(Failure::Server)));
        assert!(s.active.is_none());
        s.apply(Event::Options(VideoOptions::default(), true));
        s.apply(Event::Start(1));
        s.apply(Event::End(s.epoch, Err(Failure::Device)));
        assert!(s.active.is_none() && s.options.native);
    }

    #[test]
    fn authorization_and_replug_require_an_explicit_start() {
        let mut s = State::default();
        s.apply(Event::Devices(Some(vec![phone(1, Status::Unauthorized)])));
        s.apply(Event::Start(1));
        assert!(s.active.is_none());
        s.apply(Event::Devices(Some(vec![phone(1, Status::Ready)])));
        assert!(s.active.is_none());
        s.apply(Event::Start(1));
        let epoch = s.epoch;
        s.apply(Event::Start(1));
        assert_eq!(s.epoch, epoch);
        s.apply(Event::Live(epoch, (1080, 2400)));
        assert!(s.size.is_some());
        s.apply(Event::Devices(Some(vec![phone(2, Status::Ready)])));
        assert!(s.size.is_none() && s.active.is_none());
        s.apply(Event::Start(1));
        assert!(s.active.is_none());
        s.apply(Event::Start(2));
        s.apply(Event::Live(epoch, (1080, 2400)));
        s.apply(Event::End(epoch, Err(Failure::Device)));
        assert!(s.size.is_none() && s.error.is_none());
        assert_eq!(s.active.as_ref().unwrap().id, 2);
        s.apply(Event::Devices(None));
        assert!(s.active.is_none());
    }

    #[test]
    fn close_failure_and_retry_do_not_reactivate_a_stale_stream() {
        let mut s = State::default();
        s.apply(Event::Devices(Some(vec![phone(1, Status::Ready)])));
        s.apply(Event::Start(1));
        s.apply(Event::End(s.epoch, Err(Failure::Timeout)));
        assert_eq!(s.error, Some(Failure::Timeout));
        s.apply(Event::Start(1));
        assert!(s.error.is_none());
        s.apply(Event::Stop);
        s.apply(Event::Live(s.epoch, (1080, 2400)));
        assert!(s.active.is_none() && s.size.is_none());
    }
}
