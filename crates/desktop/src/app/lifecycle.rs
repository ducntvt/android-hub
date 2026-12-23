use super::*;
use android_hub_infrastructure::BootObservation;
use iced::futures::StreamExt;
use std::time::Instant;

pub(super) struct BootCheck {
    pub pid: u32,
    pub epoch: u64,
    pub since: Instant,
    pub result: Option<Result<BootObservation, String>>,
    pub finished: bool,
    pub compact_on_ready: bool,
}
impl BootCheck {
    fn new(pid: u32) -> Self {
        Self {
            pid,
            epoch: 0,
            since: Instant::now(),
            result: None,
            finished: false,
            compact_on_ready: false,
        }
    }
    pub fn retry(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
        self.since = Instant::now();
        self.result = None;
        self.finished = false;
    }
    /// ADB can be unavailable during boot. Only exhausted observation needs
    /// user intervention; intermediate failures keep retrying automatically.
    pub fn failure(&self) -> Option<&str> {
        if !self.finished {
            return None;
        }
        self.result.as_ref()?.as_ref().err().map(String::as_str)
    }
}
pub(super) struct Action {
    pub id: String,
    pub starting: bool,
    pub since: Instant,
}

impl Hub {
    pub(super) fn reconcile_boot_checks(&mut self) {
        let Some(state) = &self.state else {
            return;
        };
        self.boot_checks
            .retain(|id, check| state.runtime.get(id).and_then(|r| r.pid) == Some(check.pid));
        for (id, runtime) in &state.runtime {
            if let Some(pid) = runtime.pid {
                self.boot_checks
                    .entry(id.clone())
                    .or_insert_with(|| BootCheck::new(pid));
            }
        }
    }
    pub(super) fn device_phase(&self, id: &str) -> String {
        self.device_attention(id)
            .unwrap_or_else(|| self.language.tr("Sẵn sàng điều khiển").into())
    }

    /// The workspace only needs status text when the device is not ready.
    pub(super) fn device_attention(&self, id: &str) -> Option<String> {
        let lang = self.language;
        if let Some(action) = &self.lifecycle_action
            && action.id == id
        {
            return Some(format!(
                "{} · {}s",
                lang.tr(if action.starting {
                    "Đang mở engine…"
                } else {
                    "Đang dừng máy…"
                }),
                action.since.elapsed().as_secs()
            ));
        }
        if self.lifecycle_errors.contains_key(id) {
            return Some(lang.tr("Cần kiểm tra máy").into());
        }
        let Some(check) = self.boot_checks.get(id) else {
            return Some(
                lang.tr(if self.stale {
                    "Đang xác minh trạng thái thiết bị"
                } else {
                    "Đã dừng"
                })
                .into(),
            );
        };
        // A reconnect rechecks boot identity. That probe must not hide the
        // display failure that triggered it, even while ADB is unavailable.
        if self
            .displays
            .get(id)
            .is_some_and(|d| d.received_frame && d.error.is_some())
        {
            return Some(lang.tr("Mất kết nối màn hình · Đang kết nối lại…").into());
        }
        let elapsed = check.since.elapsed().as_secs();
        if check.result.is_none() {
            return Some(format!(
                "{} · {}s",
                lang.tr("Đang kiểm tra Android…"),
                elapsed
            ));
        }
        if check.failure().is_some() {
            return Some(format!(
                "{} · {}s",
                lang.tr("Chưa xác minh được Android"),
                elapsed
            ));
        }
        if !check
            .result
            .as_ref()
            .is_some_and(|r| r.as_ref().is_ok_and(|v| v.completed))
        {
            return Some(format!(
                "{} · {}s",
                lang.tr("Android đang khởi động…"),
                elapsed
            ));
        }
        match self.displays.get(id) {
            Some(d) if d.image.is_some() && d.session.input_generation().is_some() => None,
            Some(_) => Some(lang.tr("Đang kết nối màn hình…").into()),
            None => Some(lang.tr("Android đã khởi động").into()),
        }
    }
}

fn next_boot_delay(elapsed: Duration, observed: bool) -> Duration {
    if observed {
        Duration::from_millis(500)
    } else if elapsed < Duration::from_secs(30) {
        // ADB often comes online between the first few probes. Avoid sleeping
        // through the rest of a normal cold boot after an offline response.
        Duration::from_secs(2)
    } else {
        Duration::from_secs(5)
    }
}

/// Subscription cancellation drops observe_boot and closes the socket or kills the child.
/// No readiness polling remains after success or the two-minute observation cap.
pub(super) fn boot_updates(
    backend: Backend,
    profile: Profile,
    pid: u32,
    epoch: u64,
    compact_on_ready: bool,
) -> impl iced::futures::Stream<Item = Message> {
    iced::futures::stream::unfold(
        (
            backend,
            profile,
            Instant::now(),
            Duration::ZERO,
            false,
            false,
        ),
        move |(backend, profile, since, delay, finished, retry)| async move {
            if finished {
                return None;
            }
            if retry {
                backend.wait_for_boot_retry(profile.port, delay).await;
            } else if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
            let result = backend.observe_boot(&profile, pid).await;
            let retry = result.is_err();
            let delay = next_boot_delay(since.elapsed(), result.is_ok());
            let complete = result.as_ref().is_ok_and(|v| v.completed);
            let expired = since.elapsed() >= Duration::from_secs(120);
            let result = if expired && !complete {
                Err("Android chưa sẵn sàng sau thời gian chờ; có thể kiểm tra lại.".into())
            } else {
                result
            };
            let message = if compact_on_ready && complete {
                let observation = result.unwrap();
                let applied = backend
                    .apply_compact_display(&profile, pid, &observation.boot_id)
                    .await;
                Message::BootPrepared(profile.id.clone(), pid, epoch, observation, applied)
            } else {
                Message::BootObserved(profile.id.clone(), pid, epoch, complete || expired, result)
            };
            Some((
                message,
                (backend, profile, since, delay, complete || expired, retry),
            ))
        },
    )
}

pub(super) fn shutdown_updates(backend: Backend) -> impl iced::futures::Stream<Item = Message> {
    iced::futures::stream::once(async move {
        let (events, receiver) = tokio::sync::mpsc::unbounded_channel();
        let finished = events.clone();
        tokio::spawn(async move {
            let result = tokio::task::spawn_blocking(move || {
                backend.stop_all_with_progress(|event| {
                    let _ = events.send(Message::ShutdownProgress(event));
                })
            })
            .await
            .map_err(|error| format!("Shutdown worker: {error}"))
            .and_then(|result| result);
            let _ = finished.send(Message::ShutdownFinished(result));
        });
        receiver
    })
    .flat_map(|receiver| {
        iced::futures::stream::unfold(receiver, |mut receiver| async move {
            receiver.recv().await.map(|message| (message, receiver))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boot_polling_backs_off_offline_and_recovers_on_observation() {
        for (elapsed, offline) in [(0, 2), (29, 2), (30, 5), (90, 5)] {
            let elapsed = Duration::from_secs(elapsed);
            assert_eq!(
                next_boot_delay(elapsed, false),
                Duration::from_secs(offline)
            );
            assert_eq!(next_boot_delay(elapsed, true), Duration::from_millis(500));
        }
    }

    fn observation() -> BootObservation {
        BootObservation {
            boot_id: "12345678-1234-1234-1234-123456789abc".into(),
            completed: true,
        }
    }
    #[test]
    fn compact_defaults_are_once_per_explicit_start_and_ignore_stale_results() {
        let (mut hub, _) = Hub::new();
        let id = "hub-test".to_owned();
        let mut state = android_hub_infrastructure::Snapshot {
            profiles: vec![Profile::standard(id.clone(), "A".into(), 5584)],
            runtime: Default::default(),
            android_versions: Default::default(),
        };
        state.runtime.insert(
            id.clone(),
            android_hub_domain::Runtime {
                pid: Some(42),
                cpu_percent: None,
                rss_kib: None,
            },
        );
        let _ = hub.update(Message::Loaded(Ok(state.clone()), Work::Initialize));
        assert!(!hub.boot_checks[&id].compact_on_ready);
        let _ = hub.update(Message::Loaded(Ok(state), Work::Start(id.clone())));
        let epoch = hub.boot_checks[&id].epoch;
        assert!(hub.boot_checks[&id].compact_on_ready);
        let _ = hub.update(Message::BootPrepared(
            id.clone(),
            41,
            epoch,
            observation(),
            Err("stale".into()),
        ));
        assert!(hub.boot_checks[&id].compact_on_ready);
        assert!(hub.feedback.persistent.is_empty());
        let _ = hub.update(Message::BootPrepared(
            id.clone(),
            42,
            epoch,
            observation(),
            Ok(()),
        ));
        assert!(!hub.boot_checks[&id].compact_on_ready);
        assert!(hub.boot_checks[&id].finished);
        let _ = hub.update(Message::RetryBoot(id.clone()));
        assert!(
            !hub.boot_checks[&id].compact_on_ready,
            "reconnect must not overwrite a later manual choice"
        );
    }

    #[test]
    fn compact_setting_failure_is_visible_without_claiming_boot_failed() {
        let (mut hub, _) = Hub::new();
        let mut check = BootCheck::new(42);
        check.compact_on_ready = true;
        hub.boot_checks.insert("hub-test".into(), check);
        let _ = hub.update(Message::BootPrepared(
            "hub-test".into(),
            42,
            0,
            observation(),
            Err("write rejected".into()),
        ));
        assert!(hub.boot_checks["hub-test"].failure().is_none());
        assert!(!hub.boot_checks["hub-test"].compact_on_ready);
        assert_eq!(
            hub.feedback.persistent.back().unwrap().details.as_deref(),
            Some("write rejected")
        );
    }
    #[test]
    fn late_readiness_cannot_cross_pid_or_retry_epoch() {
        let (mut hub, _) = Hub::new();
        hub.language = Language::Vi;
        hub.boot_checks
            .insert("hub-test".into(), BootCheck::new(42));
        let _ = hub.update(Message::BootObserved(
            "hub-test".into(),
            41,
            0,
            true,
            Ok(observation()),
        ));
        assert!(hub.boot_checks["hub-test"].result.is_none());
        let _ = hub.update(Message::RetryBoot("hub-test".into()));
        let _ = hub.update(Message::BootObserved(
            "hub-test".into(),
            42,
            0,
            true,
            Ok(observation()),
        ));
        assert!(hub.boot_checks["hub-test"].result.is_none());
        let _ = hub.update(Message::BootObserved(
            "hub-test".into(),
            42,
            1,
            true,
            Ok(observation()),
        ));
        assert!(hub.boot_checks["hub-test"].finished);
        assert_eq!(hub.device_phase("hub-test"), "Android đã khởi động");
        hub.boot_checks.clear();
        let _ = hub.update(Message::BootObserved(
            "hub-test".into(),
            42,
            1,
            true,
            Ok(observation()),
        ));
        assert!(hub.boot_checks.is_empty());
    }
    #[test]
    fn transient_probe_failure_keeps_waiting_until_observation_finishes() {
        let (mut hub, _) = Hub::new();
        hub.language = Language::Vi;
        hub.boot_checks
            .insert("hub-test".into(), BootCheck::new(42));
        let _ = hub.update(Message::BootObserved(
            "hub-test".into(),
            42,
            0,
            false,
            Err("Không xác định được transport Android".into()),
        ));
        assert!(hub.boot_checks["hub-test"].failure().is_none());
        assert!(!hub.boot_checks["hub-test"].finished);
        assert!(
            hub.device_phase("hub-test")
                .starts_with("Android đang khởi động")
        );
        // An automatic subsequent probe can recover without a manual retry.
        let _ = hub.update(Message::BootObserved(
            "hub-test".into(),
            42,
            0,
            true,
            Ok(observation()),
        ));
        assert!(hub.boot_checks["hub-test"].failure().is_none());
        assert_eq!(hub.device_phase("hub-test"), "Android đã khởi động");
        let _ = hub.update(Message::RetryBoot("hub-test".into()));
        let _ = hub.update(Message::BootObserved(
            "hub-test".into(),
            42,
            1,
            true,
            Err("timeout".into()),
        ));
        assert_eq!(hub.boot_checks["hub-test"].failure(), Some("timeout"));
        assert!(
            hub.device_phase("hub-test")
                .starts_with("Chưa xác minh được Android")
        );
        let _ = hub.update(Message::RetryBoot("hub-test".into()));
        assert!(!hub.boot_checks["hub-test"].finished);
        assert!(hub.boot_checks["hub-test"].result.is_none());
        assert!(hub.boot_checks["hub-test"].failure().is_none());
    }
    #[test]
    fn display_failure_stays_visible_during_boot_revalidation() {
        let (mut hub, _) = Hub::new();
        hub.language = Language::Vi;
        let profile = Profile::standard("hub-test".into(), "QA".into(), 5584);
        // No registry or guest exists here; the session cannot connect to a
        // user's engine. Only presentation state is exercised by this test.
        let backend = Backend {
            root: PathBuf::from("/nonexistent/android-hub-display-label-test"),
            sdk: PathBuf::from("/nonexistent/android-sdk"),
        };
        hub.displays.insert(
            profile.id.clone(),
            DisplayState {
                pid: 42,
                session: Session::open(backend, profile, 42),
                image: None,
                received_frame: true,
                size: (480, 854),
                rotation: 0,
                error: Some("Input quá thời gian".into()),
                input_generation: None,
            },
        );
        hub.boot_checks
            .insert("hub-test".into(), BootCheck::new(42));
        for result in [
            None,
            Some(Err("ADB unavailable".into())),
            Some(Ok(observation())),
        ] {
            hub.boot_checks.get_mut("hub-test").unwrap().result = result;
            assert_eq!(
                hub.device_phase("hub-test"),
                "Mất kết nối màn hình · Đang kết nối lại…"
            );
        }
        hub.language = Language::En;
        assert_eq!(
            hub.device_phase("hub-test"),
            "Display disconnected · Reconnecting…"
        );
        hub.displays.get_mut("hub-test").unwrap().error = None;
        assert_eq!(hub.device_phase("hub-test"), "Connecting display…");
    }
    #[test]
    fn shutdown_progress_retains_other_devices_after_a_failure() {
        use android_hub_infrastructure::{ShutdownProgress, ShutdownStatus};
        let (mut hub, _) = Hub::new();
        hub.language = Language::Vi;
        hub.quitting = true;
        hub.quit_requested = true;
        for (id, status) in [
            ("a", ShutdownStatus::Waiting),
            ("b", ShutdownStatus::Waiting),
            ("a", ShutdownStatus::Failed("refused".into())),
            ("b", ShutdownStatus::Stopped),
        ] {
            let _ = hub.update(Message::ShutdownProgress(ShutdownProgress {
                id: id.into(),
                name: id.into(),
                status,
            }));
        }
        let _ = hub.update(Message::ShutdownFinished(Err("a remains running".into())));
        assert!(hub.quit_requested && !hub.quitting);
        assert_eq!(hub.shutdown_progress.len(), 2);
        assert!(matches!(
            hub.shutdown_progress[0].status,
            ShutdownStatus::Failed(_)
        ));
        assert_eq!(hub.shutdown_progress[1].status, ShutdownStatus::Stopped);
    }
}
