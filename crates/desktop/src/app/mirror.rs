//! One explicitly selected, read-only phone. Video never traverses Iced's message queue.
mod player;
use super::{Hub, Message};
use android_hub_infrastructure::mirror::{Failure, Phone, Status};
use iced::{Subscription, futures::SinkExt};
use std::time::Duration;

#[derive(Debug, Clone)]
pub(super) enum Event {
    Devices(Option<Vec<Phone>>),
    Start(u64),
    Stop,
    Live(u64),
    End(u64, Result<(), Failure>),
    Help,
}

#[derive(Default)]
pub(super) struct State {
    pub devices: Option<Vec<Phone>>,
    pub active: Option<Phone>,
    pub live: bool,
    pub help: bool,
    pub error: Option<Failure>,
    epoch: u64,
}

impl State {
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
                self.devices = list;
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
                    self.error = None;
                    self.help = false;
                }
            }
            Event::Stop => {
                self.active = None;
                self.live = false;
                self.error = None
            }
            Event::Live(epoch) if epoch == self.epoch && self.active.is_some() => self.live = true,
            Event::End(epoch, result) if epoch == self.epoch && self.active.is_some() => {
                self.apply(Event::Stop);
                self.error = result.err();
            }
            Event::Help => self.help = !self.help,
            _ => (),
        }
    }
}
impl Hub {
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
        let video = Subscription::run_with_id(
            ("usb-video", epoch),
            iced::stream::channel(1, move |mut output| async move {
                let result = play(phone, || {
                    output.try_send(Message::Mirror(Event::Live(epoch))).is_ok()
                })
                .await;
                let _ = output
                    .send(Message::Mirror(Event::End(epoch, result)))
                    .await;
            }),
        );
        Subscription::batch([monitor, video])
    }
}

async fn play(phone: Phone, mut live: impl FnMut() -> bool) -> Result<(), Failure> {
    let mut stream = phone.connect().await?;
    let mut player = player::Player::new()?;
    let mut started = false;
    let deadline = tokio::time::sleep(Duration::from_secs(8));
    tokio::pin!(deadline);
    let mut check = tokio::time::interval(Duration::from_millis(150));
    loop {
        // A partial header must survive the close check, including on a static screen.
        let read = stream.next_packet();
        tokio::pin!(read);
        let packet = loop {
            tokio::select! {
                biased;
                _ = &mut deadline, if !started => return Err(Failure::Timeout),
                _ = check.tick() => if player.closed() { return Ok(()) },
                result = &mut read => break result?,
            }
        };
        if player.submit(packet).await? && !started {
            if !live() {
                return Ok(());
            }
            started = true;
        }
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
        s.apply(Event::Live(epoch));
        assert!(s.live);
        s.apply(Event::Devices(Some(vec![phone(2, Status::Ready)])));
        assert!(!s.live && s.active.is_none());
        s.apply(Event::Start(1));
        assert!(s.active.is_none());
        s.apply(Event::Start(2));
        s.apply(Event::Live(epoch));
        s.apply(Event::End(epoch, Err(Failure::Device)));
        assert!(!s.live && s.error.is_none());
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
        s.apply(Event::Live(s.epoch));
        assert!(s.active.is_none() && !s.live);
    }
}
