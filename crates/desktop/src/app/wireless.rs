//! Wi-Fi setup drafts and cancellation are scoped to this Hub window, not ADB.
use super::*;
use android_hub_infrastructure::physical::wireless::{
    self, Endpoint, Error, PairingCode, Service, ServiceKind,
};
use tokio::sync::watch;

#[derive(Clone, Default)]
pub(super) struct Secret(pub String);
impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[pairing code redacted]")
    }
}
#[derive(Clone, Debug)]
pub(super) enum Event {
    Open,
    Close,
    Refresh,
    Pair,
    Connect,
    Cancel,
    PairAddress(String),
    ConnectAddress(String),
    Code(Secret),
    Select(Service),
    Finished(u64, Result<Outcome, Error>),
}
#[derive(Clone, Debug)]
pub(super) enum Outcome {
    Services(Vec<Service>),
    Paired,
    Connected,
}
struct Pending {
    id: u64,
    mutation: bool,
    cancel: watch::Sender<bool>,
}
#[derive(Default)]
pub(super) struct State {
    pub open: bool,
    pub pair_address: String,
    pub connect_address: String,
    pub code: Secret,
    pub services: Vec<Service>,
    pub result: Option<Result<Outcome, Error>>,
    pending: Option<Pending>,
    sequence: u64,
}
impl State {
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }
    pub fn close(&mut self) {
        self.cancel();
        self.open = false;
    }
    fn cancel(&mut self) {
        self.code = Secret::default();
        if let Some(pending) = self.pending.take() {
            let _ = pending.cancel.send(true);
            self.result = Some(Err(if pending.mutation {
                Error::OutcomeUnknown
            } else {
                Error::Canceled
            }));
        }
    }
    fn begin(&mut self, mutation: bool) -> (u64, watch::Receiver<bool>) {
        self.sequence = self
            .sequence
            .checked_add(1)
            .expect("wireless operation generation exhausted");
        let (cancel, receiver) = watch::channel(false);
        self.pending = Some(Pending {
            id: self.sequence,
            mutation,
            cancel,
        });
        self.result = None;
        (self.sequence, receiver)
    }
    pub fn handle(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Open => {
                self.open = true;
                return self.handle(Event::Refresh);
            }
            Event::Close => self.close(),
            Event::Cancel => self.cancel(),
            Event::Finished(id, result) => {
                if self.pending.as_ref().is_some_and(|p| p.id == id) {
                    self.pending = None;
                    if let Ok(Outcome::Services(services)) = &result {
                        self.services = services.clone();
                    }
                    self.result = Some(result);
                }
            }
            _ if !self.open || self.busy() => {}
            Event::PairAddress(value) if value.len() <= 256 => self.pair_address = value,
            Event::ConnectAddress(value) if value.len() <= 256 => self.connect_address = value,
            Event::Code(value)
                if value.0.len() <= 6 && value.0.bytes().all(|b| b.is_ascii_digit()) =>
            {
                self.code = value
            }
            Event::Select(service) => {
                if self.services.contains(&service) {
                    match service.kind {
                        ServiceKind::Pairing => self.pair_address = service.endpoint.to_string(),
                        ServiceKind::Connect => self.connect_address = service.endpoint.to_string(),
                    }
                }
            }
            Event::Refresh => {
                self.services.clear();
                let (id, cancel) = self.begin(false);
                return Task::perform(
                    async move { wireless::discover(cancel).await.map(Outcome::Services) },
                    move |r| Message::Wireless(Event::Finished(id, r)),
                );
            }
            Event::Pair => {
                let endpoint = Endpoint::parse(&self.pair_address);
                let code = PairingCode::parse(std::mem::take(&mut self.code.0));
                let (endpoint, code) = match endpoint.and_then(|e| code.map(|c| (e, c))) {
                    Ok(value) => value,
                    Err(error) => {
                        self.result = Some(Err(error));
                        return Task::none();
                    }
                };
                let (id, cancel) = self.begin(true);
                return Task::perform(
                    async move {
                        wireless::pair(endpoint, code, cancel)
                            .await
                            .map(|_| Outcome::Paired)
                    },
                    move |r| Message::Wireless(Event::Finished(id, r)),
                );
            }
            Event::Connect => {
                let endpoint = match Endpoint::parse(&self.connect_address) {
                    Ok(endpoint) => endpoint,
                    Err(error) => {
                        self.result = Some(Err(error));
                        return Task::none();
                    }
                };
                let (id, cancel) = self.begin(true);
                return Task::perform(
                    async move {
                        wireless::connect(endpoint, cancel)
                            .await
                            .map(|_| Outcome::Connected)
                    },
                    move |r| Message::Wireless(Event::Finished(id, r)),
                );
            }
            _ => {}
        }
        Task::none()
    }
}
impl Drop for State {
    fn drop(&mut self) {
        self.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canceled_and_replaced_jobs_cannot_publish_stale_success() {
        let mut state = State::default();
        let _ = state.handle(Event::Open);
        let _ = state.handle(Event::Cancel);
        let (old, receiver) = state.begin(true);
        state.code = Secret("123456".into());
        let _ = state.handle(Event::Cancel);
        assert!(*receiver.borrow());
        assert!(state.code.0.is_empty());
        let (new, _receiver) = state.begin(false);
        let _ = state.handle(Event::Finished(old, Ok(Outcome::Connected)));
        assert!(state.result.is_none());
        assert!(state.busy());
        let _ = state.handle(Event::Finished(new, Ok(Outcome::Services(vec![]))));
        assert!(!state.busy());
    }
    #[test]
    fn pairing_code_is_redacted_and_cleared_even_on_invalid_destination() {
        let event = Event::Code(Secret("123456".into()));
        assert!(!format!("{event:?}").contains("123456"));
        let mut state = State::default();
        let _ = state.handle(Event::Open);
        let _ = state.handle(Event::Cancel);
        let _ = state.handle(event);
        let _ = state.handle(Event::Pair);
        assert!(state.code.0.is_empty());
        assert!(matches!(state.result, Some(Err(Error::Address))));
        let _ = state.handle(Event::Code(Secret("123456".into())));
        state.close();
        assert!(state.code.0.is_empty());
        assert!(!state.open);
    }
}
