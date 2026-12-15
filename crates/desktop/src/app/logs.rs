use super::*;
use android_hub_infrastructure::LogSource;
use iced::Subscription;

#[derive(Default)]
pub(super) struct Panel {
    pub open: bool,
    pub source: LogSource,
    pub paused: bool,
    pub epoch: u64,
    pub content: Option<String>,
    pub failed: bool,
    target: Option<(String, Option<u32>)>,
}

impl Panel {
    pub fn reset(&mut self) {
        self.epoch += 1;
        self.content = None;
        self.paused = false;
        self.failed = false;
    }
}

impl Hub {
    pub(super) fn reconcile_logs(&mut self) {
        let target = self.selected.as_ref().filter(|_| self.logs.open).map(|id| {
            let pid = self
                .state
                .as_ref()
                .and_then(|s| s.runtime.get(id))
                .and_then(|r| r.pid);
            (id.as_str(), pid)
        });
        if self
            .logs
            .target
            .as_ref()
            .map(|(id, pid)| (id.as_str(), *pid))
            != target
        {
            self.logs.target = target.map(|(id, pid)| (id.to_owned(), pid));
            self.logs.reset();
        }
    }

    pub(super) fn log_subscription(&self) -> Subscription<Message> {
        let panel = &self.logs;
        let Some((id, pid)) = &panel.target else {
            return Subscription::none();
        };
        let source = panel.source;
        if !panel.open
            || self.workspace_focus
            || panel.paused
            || self.quit_requested
            || (source != LogSource::Engine && pid.is_none())
        {
            return Subscription::none();
        }
        let Some(profile) = self
            .state
            .as_ref()
            .and_then(|s| s.profiles.iter().find(|p| &p.id == id))
        else {
            return Subscription::none();
        };
        let epoch = panel.epoch;
        let pid = *pid;
        // One read at a time. Changing source or closing the panel drops the ADB future.
        Subscription::run_with_id(
            ("device-logs", epoch),
            iced::futures::stream::unfold(
                (self.backend.clone(), profile.clone(), false),
                move |(backend, profile, wait)| async move {
                    if wait {
                        tokio::time::sleep(Duration::from_secs(3)).await;
                    }
                    let value = backend.device_log(&profile, pid, source).await.ok();
                    Some((Message::LogsLoaded(epoch, value), (backend, profile, true)))
                },
            ),
        )
    }
}
