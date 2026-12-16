//! Guide a first-time user without storing consent or losing the device draft.
use super::*;
use android_hub_infrastructure::{EnvironmentPlan, SdkSetupControl};
use std::{collections::BTreeSet, sync::Arc};

#[derive(Default)]
pub(super) struct Wizard {
    pub plan: Option<Arc<EnvironmentPlan>>,
    pub reviewing: Option<usize>,
    pub accepted: BTreeSet<String>,
    pub error: Option<String>,
    pub canceling: bool,
    pub details: bool,
}

#[derive(Debug, Clone)]
pub(super) enum Action {
    FirstRun(u64, bool),
    Open,
    Detected(u64, Result<Arc<EnvironmentPlan>, String>),
    Details,
    Review(usize),
    Back,
    Accept(bool),
    Install,
    Cancel,
    Finished(u64, Result<(PathBuf, PathBuf), String>),
}

impl Hub {
    pub(super) fn check_first_run(&self) -> Task<Message> {
        let backend = self.backend.clone();
        let epoch = self.creation_epoch;
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || backend.environment_ready())
                    .await
                    .unwrap_or(false)
            },
            move |ready| Message::Wizard(Action::FirstRun(epoch, ready)),
        )
    }

    pub(super) fn update_wizard(&mut self, action: Action) -> Task<Message> {
        use Action::*;
        if let FirstRun(epoch, ready) = action {
            if ready
                || epoch != self.creation_epoch
                || self.busy
                || self.stale
                || self.modal_open()
                || self.settings_open
                || self.sdk_open
                || !self.state.as_ref().is_some_and(|s| s.profiles.is_empty())
            {
                return Task::none();
            }
            self.prepare_creation();
            return self.update_wizard(Open);
        }
        if let Finished(epoch, result) = action {
            if self.command_epoch != epoch
                || self.sdk_setup.is_none()
                || (self.wizard.is_none() && !self.quit_requested)
            {
                return Task::none();
            }
            self.sdk_setup = None;
            self.busy = false;
            if self.quit_requested {
                return Task::none();
            }
            match result {
                Ok((sdk, java)) => {
                    self.backend.sdk = sdk;
                    self.sdk_draft = self.backend.sdk.to_string_lossy().into_owned();
                    self.java_draft = java.to_string_lossy().into_owned();
                    self.images_epoch = self.images_epoch.wrapping_add(1);
                    self.images_loading = false;
                    self.images = Ok(vec![]);
                    self.wizard = None;
                    self.notice = "Sẵn sàng".into();
                    return Task::batch([
                        self.probe_creation(),
                        iced::widget::text_input::focus("creation-name"),
                    ]);
                }
                Err(e) => {
                    if let Some(w) = self.wizard.as_mut() {
                        w.error = Some(e);
                    }
                }
            }
            return Task::none();
        }
        if self.creation.is_none() || self.creation_image_review() {
            return Task::none();
        }
        if matches!(action, Open) && !self.busy {
            self.wizard = Some(Wizard::default());
            self.creation_epoch = self.creation_epoch.wrapping_add(1);
            let epoch = self.creation_epoch;
            let backend = self.backend.clone();
            return Task::perform(
                async move {
                    tokio::task::spawn_blocking(move || backend.environment_plan().map(Arc::new))
                        .await
                        .unwrap_or_else(|e| Err(e.to_string()))
                },
                move |result| Message::Wizard(Detected(epoch, result)),
            );
        }
        let Some(w) = &mut self.wizard else {
            return Task::none();
        };
        if self.busy {
            if matches!(action, Cancel)
                && let Some(control) = &self.sdk_setup
            {
                control.cancel();
                w.canceling = true;
            }
            return Task::none();
        }
        match action {
            Detected(epoch, result) if epoch == self.creation_epoch => match result {
                Ok(p) => w.plan = Some(p),
                Err(e) => w.error = Some(e),
            },
            Review(i) if w.plan.as_ref().is_some_and(|p| i < p.licenses().len()) => {
                w.reviewing = Some(i)
            }
            Details => w.details = !w.details,
            Back => w.reviewing = None,
            Accept(yes) => {
                if let Some(i) = w.reviewing
                    && let Some(l) = w.plan.as_ref().and_then(|p| p.licenses().get(i))
                {
                    if yes {
                        w.accepted.insert(l.sha256.clone());
                    } else {
                        w.accepted.remove(&l.sha256);
                    }
                }
            }
            Install if w.reviewing.is_none() && w.error.is_none() && !self.stale => {
                let Some(plan) = w.plan.clone().filter(|p| p.approved(&w.accepted)) else {
                    return Task::none();
                };
                let accepted = w.accepted.clone();
                let backend = self.backend.clone();
                let control = SdkSetupControl::default();
                self.sdk_setup = Some(control.clone());
                self.busy = true;
                self.command_epoch = self.command_epoch.wrapping_add(1);
                let epoch = self.command_epoch;
                return Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            backend.install_environment(&plan, &accepted, &control)
                        })
                        .await
                        .unwrap_or_else(|e| Err(e.to_string()))
                    },
                    move |result| Message::Wizard(Finished(epoch, result)),
                );
            }
            _ => {}
        }
        Task::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first_run() -> Hub {
        let (mut hub, _) = Hub::new();
        hub.location_notice = None;
        hub.backend.sdk = PathBuf::from("/missing-sdk-fixture");
        let _ = hub.update(Message::Loaded(
            Ok(Snapshot {
                android_versions: Default::default(),
                profiles: vec![],
                runtime: Default::default(),
            }),
            Work::Initialize,
        ));
        let _ = hub.update(Message::Wizard(Action::FirstRun(hub.creation_epoch, true)));
        assert!(hub.wizard.is_none());
        let _ = hub.update(Message::Wizard(Action::FirstRun(hub.creation_epoch, false)));
        assert!(hub.wizard.is_some());
        hub
    }

    #[test]
    fn setup_ignores_late_detection_and_cannot_install_without_a_plan() {
        let mut hub = first_run();
        let epoch = hub.creation_epoch;
        let _ = hub.update(Message::Wizard(Action::Open));
        let _ = hub.update(Message::Wizard(Action::Detected(
            epoch,
            Err("stale".into()),
        )));
        assert!(hub.wizard.as_ref().unwrap().error.is_none());
        let _ = hub.update(Message::Wizard(Action::Install));
        assert!(hub.sdk_setup.is_none() && !hub.busy);
        let _ = hub.update(Message::CancelModal);
        assert!(hub.wizard.is_none() && hub.creation.is_none());
    }

    #[test]
    fn setup_keeps_device_draft_and_rechecks_environment_on_success() {
        let mut hub = first_run();
        hub.creation.as_mut().unwrap().request.name = "Test phone".into();
        hub.busy = true;
        hub.sdk_setup = Some(SdkSetupControl::default());
        let epoch = hub.command_epoch;
        let _ = hub.update(Message::Wizard(Action::Finished(
            epoch.wrapping_sub(1),
            Err("old".into()),
        )));
        assert!(hub.busy);
        let _ = hub.update(Message::Wizard(Action::Finished(
            epoch,
            Ok(("/sdk".into(), "/java".into())),
        )));
        assert!(hub.wizard.is_none() && !hub.busy && hub.sdk_setup.is_none());
        let editor = hub.creation.unwrap();
        assert_eq!(editor.request.name, "Test phone");
        assert!(editor.environment.is_none());
        assert_eq!(hub.sdk_draft, "/sdk");
        assert_eq!(hub.java_draft, "/java");
    }

    #[test]
    fn closing_during_install_waits_for_cancellation() {
        let mut hub = first_run();
        hub.busy = true;
        hub.sdk_setup = Some(SdkSetupControl::default());
        let _ = hub.update(Message::CancelModal);
        assert!(hub.wizard.is_some());
        let _ = hub.update(Message::RequestQuit);
        assert!(hub.quit_requested && !hub.quitting);
        let _ = hub.update(Message::Wizard(Action::Finished(
            hub.command_epoch,
            Err("canceled".into()),
        )));
        assert!(hub.quitting && !hub.busy);
    }
}
