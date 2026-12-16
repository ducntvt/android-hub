//! Form lifetime and a single explicit creation submission.
use super::*;
use android_hub_domain::{AndroidVersion, CreateRequest, ImageIdentity};
use android_hub_infrastructure::{CreatedDevice, CreationEnvironment, CreationFailure};

pub(super) struct Editor {
    pub request: CreateRequest,
    pub image_review: bool,
    pub create_after_image: bool,
    pub advanced: bool,
    pub start_after: bool,
    pub environment: Option<CreationEnvironment>,
    pub error: Option<String>,
    pub retained: Option<Profile>,
    pub retry_blocked: bool,
}

#[derive(Clone, Debug)]
pub(super) enum Edit {
    Version(AndroidVersion),
    Name(String),
    Ram(u32),
    Cpus(u32),
    Fps(u32),
    Tablet(bool),
    Resolution(Resolution),
    Orientation(Orientation),
    Advanced,
    StartAfter(bool),
}
impl Editor {
    pub fn edit(&mut self, edit: Edit) {
        if self.retry_blocked {
            return;
        }
        match edit {
            Edit::Version(value) => self.request.android_version = value,
            Edit::Name(value) => self.request.name = value,
            Edit::Ram(value) => self.request.ram_mb = value,
            Edit::Cpus(value) => self.request.cpus = value,
            Edit::Fps(value) => self.request.fps = value,
            Edit::Tablet(tablet) => {
                let current = Resolution::from_dimensions(self.request.width, self.request.height);
                if current.is_tablet() == tablet {
                    return;
                }
                (self.request.width, self.request.height) = if tablet {
                    Resolution::TabletHiDpi.dimensions(true)
                } else {
                    Resolution::Medium.dimensions(false)
                };
            }
            Edit::Advanced => self.advanced = !self.advanced,
            Edit::StartAfter(value) => self.start_after = value,
            Edit::Resolution(value) => {
                (self.request.width, self.request.height) =
                    value.dimensions(self.request.width > self.request.height);
            }
            Edit::Orientation(value) => {
                let short = self.request.width.min(self.request.height);
                let long = self.request.width.max(self.request.height);
                (self.request.width, self.request.height) = if value == Orientation::Landscape {
                    (long, short)
                } else {
                    (short, long)
                };
            }
        }
    }
}
impl Hub {
    pub(super) fn prepare_creation(&mut self) {
        self.cancel_modal();
        if self.creation_draft.is_some() && self.sdk_open {
            let _ = self.update_sdk(Message::CloseSdk);
        }
        self.creation = Some(self.creation_draft.take().unwrap_or_else(|| {
            Editor {
                request: CreateRequest::suggested(
                    self.state
                        .as_ref()
                        .map(|s| s.profiles.as_slice())
                        .unwrap_or(&[]),
                ),
                image_review: false,
                create_after_image: false,
                advanced: false,
                start_after: false,
                environment: None,
                error: None,
                retained: None,
                retry_blocked: false,
            }
        }));
    }
    pub(super) fn open_creation(&mut self) -> Task<Message> {
        self.prepare_creation();
        Task::batch([
            self.probe_creation(),
            // Enter the dialog immediately and clear the previous shell focus.
            iced::widget::text_input::focus("creation-name"),
        ])
    }
    pub(super) fn probe_creation(&mut self) -> Task<Message> {
        let Some(editor) = &mut self.creation else {
            return Task::none();
        };
        editor.environment = None;
        self.creation_epoch = self.creation_epoch.wrapping_add(1);
        let epoch = self.creation_epoch;
        let backend = self.backend.clone();
        let version = editor.request.android_version;
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || backend.creation_environment_for(version))
                    .await
                    .unwrap_or_else(|e| CreationEnvironment {
                        components: Err(e.to_string()),
                        image: Err(e.to_string()),
                        available_bytes: Err(e.to_string()),
                        minimum_bytes: 12 * 1024 * 1024 * 1024,
                    })
            },
            move |result| Message::CreationEnvironment(epoch, result),
        )
    }
    fn creation_validation(&self) -> Option<String> {
        self.creation_name_error()
            .or_else(|| self.creation.as_ref()?.request.validate().err())
    }

    pub(super) fn creation_name_error(&self) -> Option<String> {
        let editor = self.creation.as_ref()?;
        if let Err(error) = android_hub_domain::Profile::validate_name(&editor.request.name) {
            return Some(error);
        }
        self.state
            .as_ref()
            .is_some_and(|s| {
                s.profiles.iter().any(|p| {
                    p.name
                        .trim()
                        .eq_ignore_ascii_case(editor.request.name.trim())
                })
            })
            .then(|| "Tên máy đã có trong danh sách. Chọn tên khác trước khi tạo.".into())
    }
    pub(super) fn can_create(&self) -> bool {
        !self.busy
            && !self.stale
            && self.creation_validation().is_none()
            && self.creation.as_ref().is_some_and(|e| {
                !e.retry_blocked
                    && !e.image_review
                    && e.environment
                        .as_ref()
                        .is_some_and(CreationEnvironment::ready)
            })
    }
    pub(super) fn creation_image_review(&self) -> bool {
        self.creation
            .as_ref()
            .is_some_and(|editor| editor.image_review)
    }
    pub(super) fn can_download_create(&self) -> bool {
        !self.busy
            && !self.stale
            && self.creation_validation().is_none()
            && self.creation.as_ref().is_some_and(|editor| {
                !editor.retry_blocked
                    && !editor.image_review
                    && editor
                        .environment
                        .as_ref()
                        .is_some_and(CreationEnvironment::downloadable)
            })
    }
    pub(super) fn submit_creation(&mut self) -> Task<Message> {
        if self.can_download_create() {
            let editor = self.creation.as_mut().unwrap();
            editor.image_review = true;
            let version = editor.request.android_version;
            return self.update_sdk(Message::OpenImageReview(version));
        }
        if !self.can_create() {
            return Task::none();
        }
        self.launch_creation(None)
    }
    pub(super) fn launch_creation(&mut self, expected: Option<ImageIdentity>) -> Task<Message> {
        let editor = self.creation.as_mut().unwrap();
        editor.image_review = false;
        editor.create_after_image = false;
        editor.error = None;
        let request = editor.request.clone();
        let start = editor.start_after;
        let epoch = self.creation_epoch;
        self.creation_in_flight = Some(epoch);
        self.busy = true;
        self.command_epoch = self.command_epoch.wrapping_add(1);
        self.notice = "Đang tạo máy mới…".into();
        let backend = self.backend.clone();
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || match expected {
                    Some(image) => backend.create_with_image(request, image),
                    None => backend.create_with(request),
                }).await
                .unwrap_or_else(|e| Err(CreationFailure {
                    message: format!("Tác vụ tạo máy kết thúc không rõ kết quả: {e}. Kiểm tra lịch sử trước khi tạo lại."),
                    retained_profile: None,
                    outcome_unknown: true,
                }))
            },
            move |result| Message::Created(epoch, start, result),
        )
    }
    pub(super) fn creation_finished(
        &mut self,
        start: bool,
        result: Result<CreatedDevice, CreationFailure>,
    ) -> Task<Message> {
        self.creation_in_flight = None;
        self.busy = false;
        let images = if self.sdk_open && !self.quit_requested {
            self.update_sdk(Message::RefreshImages)
        } else {
            Task::none()
        };
        let completion = match result {
            Err(error) => {
                if let Some(editor) = &mut self.creation {
                    editor.error = Some(error.message.clone());
                    editor.retry_blocked =
                        error.outcome_unknown || error.retained_profile.is_some();
                    editor.retained = error.retained_profile.map(|profile| *profile);
                    editor.environment = None; // Recheck prerequisites before an explicit retry.
                }
                self.stale = true;
                self.error("Chưa tạo được máy", error.message);
                self.receipt_task()
            }
            Ok(outcome) => {
                let id = outcome.profile.id.clone();
                self.creation = None;
                let snapshot_ok = outcome.snapshot.is_ok();
                let refresh = self.update_normal(Message::Loaded(
                    outcome.snapshot,
                    Work::Poll(self.command_epoch),
                ));
                self.feedback.push(
                    feedback::Kind::Success,
                    "Đã tạo máy Android độc lập",
                    Some(outcome.profile.name),
                    None,
                );
                if let Some(warning) = outcome.warning {
                    self.error("Máy đã được tạo. Không cần tạo lại.", warning);
                }
                if snapshot_ok {
                    self.choose(id.clone());
                } else {
                    self.notify(
                        feedback::Kind::Error,
                        "Máy đã được tạo. Làm mới trạng thái trước khi khởi động.",
                        None,
                    );
                }
                let receipts = self.receipt_task();
                let launch = if start && snapshot_ok && !self.quit_requested {
                    self.launch(Work::Start(id))
                } else {
                    Task::none()
                };
                Task::batch([refresh, receipts, launch])
            }
        };
        Task::batch([completion, images])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tablet_selection_preserves_image_and_resources_and_rotates_as_tablet() {
        let mut hub = hub();
        let _ = hub.update(Message::Create);
        ready(&mut hub);
        let _ = hub.update(Message::EditCreation(Edit::Name("My tablet".into())));
        let _ = hub.update(Message::EditCreation(Edit::Ram(4096)));
        let version = hub.creation.as_ref().unwrap().request.android_version;
        let _ = hub.update(Message::EditCreation(Edit::Tablet(true)));
        let editor = hub.creation.as_ref().unwrap();
        assert_eq!((editor.request.width, editor.request.height), (2560, 1600));
        assert_eq!(editor.request.name, "My tablet");
        assert_eq!(editor.request.ram_mb, 4096);
        assert_eq!(editor.request.android_version, version);
        assert!(hub.can_create());
        let _ = hub.update(Message::EditCreation(Edit::Orientation(
            Orientation::Portrait,
        )));
        let request = &hub.creation.as_ref().unwrap().request;
        assert_eq!((request.width, request.height), (1600, 2560));
        assert_eq!(
            Resolution::from_dimensions(request.width, request.height).options(),
            &[Resolution::Tablet, Resolution::TabletHiDpi]
        );
        let _ = hub.update(Message::EditCreation(Edit::Resolution(Resolution::Tablet)));
        // Picking the current type again must preserve both advanced choices.
        let _ = hub.update(Message::EditCreation(Edit::Tablet(true)));
        let request = &hub.creation.as_ref().unwrap().request;
        assert_eq!((request.width, request.height), (800, 1280));
        let _ = hub.update(Message::EditCreation(Edit::Tablet(false)));
        let request = &hub.creation.as_ref().unwrap().request;
        assert_eq!((request.width, request.height), (720, 1280));
        assert_eq!(request.name, "My tablet");
        let _ = hub.update(Message::EditCreation(Edit::Resolution(Resolution::Large)));
        let _ = hub.update(Message::EditCreation(Edit::Tablet(false)));
        let request = &hub.creation.as_ref().unwrap().request;
        assert_eq!((request.width, request.height), (1080, 1920));
    }

    fn state() -> Snapshot {
        Snapshot {
            profiles: vec![Profile::standard(
                "hub-old".into(),
                "Android 1".into(),
                5660,
            )],
            runtime: Default::default(),
            android_versions: Default::default(),
        }
    }
    fn hub() -> Hub {
        let (mut hub, _) = Hub::new();
        let _ = hub.update(Message::Loaded(Ok(state()), Work::Initialize));
        hub
    }
    fn ready(hub: &mut Hub) {
        let _ = hub.update(Message::CreationEnvironment(
            hub.creation_epoch,
            CreationEnvironment {
                components: Ok(()),
                image: Ok(Some([9, 0, 0])),
                available_bytes: Ok(50 * 1024 * 1024 * 1024),
                minimum_bytes: 12 * 1024 * 1024 * 1024,
            },
        ));
    }
    #[test]
    fn sdk_detour_preserves_form_but_requires_fresh_probe() {
        let mut hub = hub();
        let _ = hub.update(Message::Create);
        let _ = hub.update(Message::EditCreation(Edit::Name("Pixel".into())));
        let _ = hub.update(Message::EditCreation(Edit::Advanced));
        let _ = hub.update(Message::EditCreation(Edit::Fps(60)));
        ready(&mut hub);
        let epoch = hub.creation_epoch;
        assert!(hub.can_create());
        let _ = hub.update(Message::CreateSdk);
        assert!(hub.sdk_open && hub.creation.is_none());
        let _ = hub.update(Message::Create);
        let editor = hub.creation.as_ref().unwrap();
        assert!(editor.advanced && !hub.sdk_open);
        assert_eq!(editor.request.name, "Pixel");
        assert_eq!(editor.request.fps, 60);
        assert_ne!(hub.creation_epoch, epoch);
        assert!(!hub.can_create() && editor.environment.is_none());
        ready(&mut hub);
        assert!(hub.can_create());
        let _ = hub.update(Message::CancelModal);
        let _ = hub.update(Message::Create);
        assert_ne!(hub.creation.as_ref().unwrap().request.name, "Pixel");
    }
    fn submit(hub: &mut Hub, start: bool) -> u64 {
        let _ = hub.update(Message::Create);
        ready(hub);
        let _ = hub.update(Message::EditCreation(Edit::StartAfter(start)));
        let _ = hub.update(Message::ConfirmCreate);
        assert!(hub.busy);
        hub.creation_epoch
    }
    fn outcome() -> CreatedDevice {
        let p = Profile::standard("hub-new".into(), "Android 2".into(), 5662);
        let mut s = state();
        // Explicit ID must win even when the created profile is not last.
        s.profiles.insert(0, p.clone());
        CreatedDevice {
            profile: p,
            snapshot: Ok(s),
            warning: None,
        }
    }

    #[test]
    fn form_opens_without_submission_and_cancel_has_no_creation_side_effects() {
        let mut hub = hub();
        let before = hub.state.as_ref().unwrap().profiles.clone();
        let command = hub.command_epoch;
        let _ = hub.update(Message::Create);
        let form = hub.creation.as_ref().unwrap();
        assert_eq!(form.request.name, "Android 2");
        assert!(!form.start_after && !form.advanced);
        assert!(!hub.busy && !hub.can_create());
        let _ = hub.update(Message::EditCreation(Edit::Name("New game".into())));
        let _ = hub.update(Message::CancelModal);
        assert!(hub.creation.is_none() && hub.creation_in_flight.is_none());
        assert_eq!(hub.command_epoch, command);
        assert_eq!(hub.state.as_ref().unwrap().profiles, before);
    }

    #[test]
    fn name_errors_are_separate_from_device_configuration_errors() {
        let mut hub = hub();
        let _ = hub.update(Message::Create);
        for name in [" ", "Android 1", " android 1 ", "a\nb", &"a".repeat(49)] {
            let _ = hub.update(Message::EditCreation(Edit::Name(name.into())));
            assert!(hub.creation_name_error().is_some());
        }
        let _ = hub.update(Message::EditCreation(Edit::Name("Pixel".into())));
        hub.creation.as_mut().unwrap().request.ram_mb = 0;
        assert!(hub.creation_name_error().is_none());
        assert!(hub.creation_validation().is_some());
    }

    #[test]
    fn creation_gates_validation_prerequisites_and_stale_environment_results() {
        let mut hub = hub();
        let _ = hub.update(Message::Create);
        let old = hub.creation_epoch;
        let _ = hub.update(Message::RefreshCreation);
        let _ = hub.update(Message::CreationEnvironment(
            old,
            CreationEnvironment {
                components: Ok(()),
                image: Ok(Some([9, 0, 0])),
                available_bytes: Ok(u64::MAX),
                minimum_bytes: 1,
            },
        ));
        assert!(hub.creation.as_ref().unwrap().environment.is_none());
        ready(&mut hub);
        assert!(hub.can_create());
        for name in [" ", "Android 1"] {
            let _ = hub.update(Message::EditCreation(Edit::Name(name.into())));
            let _ = hub.update(Message::ConfirmCreate);
            assert!(!hub.busy && !hub.can_create());
        }
        let _ = hub.update(Message::EditCreation(Edit::Name("Game".into())));
        hub.creation
            .as_mut()
            .unwrap()
            .environment
            .as_mut()
            .unwrap()
            .available_bytes = Ok(0);
        assert!(!hub.can_create());
        ready(&mut hub);
        hub.creation
            .as_mut()
            .unwrap()
            .environment
            .as_mut()
            .unwrap()
            .components = Err("missing Java".into());
        assert!(!hub.can_create());
    }

    #[test]
    fn submission_is_single_and_starts_only_the_returned_id() {
        let mut hub = hub();
        hub.sdk_open = true;
        let epoch = submit(&mut hub, true);
        let command = hub.command_epoch;
        let _ = hub.update(Message::ConfirmCreate);
        let _ = hub.update(Message::CancelModal);
        let _ = hub.update(Message::EditCreation(Edit::Name("changed".into())));
        assert_eq!(hub.command_epoch, command);
        assert_eq!(hub.creation.as_ref().unwrap().request.name, "Android 2");
        let _ = hub.update(Message::Created(epoch, true, Ok(outcome())));
        assert!(hub.creation.is_none());
        assert_eq!(hub.selected.as_deref(), Some("hub-new"));
        assert!(hub.images_loading);
        assert_eq!(hub.lifecycle_action.as_ref().unwrap().id, "hub-new");
        let _ = hub.update(Message::Loaded(
            Err("start failed".into()),
            Work::Start("hub-new".into()),
        ));
        assert!(hub.creation.is_none() && !hub.busy);
        assert_eq!(hub.state.as_ref().unwrap().profiles.len(), 2);
        let command = hub.command_epoch;
        let _ = hub.update(Message::ConfirmCreate);
        let _ = hub.update(Message::Created(epoch, true, Ok(outcome())));
        assert_eq!(hub.command_epoch, command);
        assert!(!hub.busy); // Duplicate/stale completions cannot start another operation.
    }

    #[test]
    fn retained_or_unknown_failure_keeps_input_but_blocks_retry() {
        for unknown in [false, true] {
            let mut hub = hub();
            let epoch = submit(&mut hub, false);
            let retained = (!unknown).then(|| outcome().profile);
            let _ = hub.update(Message::Created(
                epoch,
                false,
                Err(CreationFailure {
                    message: "Interrupted create; inspect retained data".into(),
                    retained_profile: retained.map(Box::new),
                    outcome_unknown: unknown,
                }),
            ));
            assert_eq!(hub.creation.as_ref().unwrap().request.name, "Android 2");
            assert!(hub.creation.as_ref().unwrap().error.is_some());
            let _ = hub.update(Message::Loaded(Ok(state()), Work::Poll(hub.command_epoch)));
            ready(&mut hub);
            let _ = hub.update(Message::ConfirmCreate);
            assert!(!hub.busy && !hub.can_create());
        }
    }

    #[test]
    fn committed_snapshot_failure_never_reopens_form_or_starts_guest() {
        let mut hub = hub();
        let epoch = submit(&mut hub, true);
        let mut result = outcome();
        result.snapshot = Err("ps failed".into());
        let _ = hub.update(Message::Created(epoch, true, Ok(result)));
        assert!(hub.creation.is_none() && hub.stale && !hub.busy);
        assert!(hub.lifecycle_action.is_none());
        assert!(
            hub.feedback
                .persistent
                .iter()
                .any(|n| n.title.contains("Máy đã được tạo"))
        );
    }

    #[test]
    fn quit_waits_for_creation_and_skips_optional_start() {
        let mut hub = hub();
        let epoch = submit(&mut hub, true);
        let _ = hub.update(Message::RequestQuit);
        assert!(hub.quit_requested && !hub.quitting && hub.busy);
        let _ = hub.update(Message::Created(epoch, true, Ok(outcome())));
        assert!(hub.quitting && !hub.busy);
        assert!(hub.lifecycle_action.is_none());
        assert_eq!(hub.state.as_ref().unwrap().profiles.len(), 2);
    }

    fn missing_image(hub: &mut Hub) {
        ready(hub);
        hub.creation
            .as_mut()
            .unwrap()
            .environment
            .as_mut()
            .unwrap()
            .image = Ok(None);
    }
    fn installed(
        version: AndroidVersion,
    ) -> Result<android_hub_infrastructure::ImageInstallResult, String> {
        Ok(android_hub_infrastructure::ImageInstallResult {
            identity: ImageIdentity {
                version,
                revision: [9, 0, 0],
                fingerprint: "a".repeat(64),
            },
            reused: false,
        })
    }
    #[test]
    fn version_selection_invalidates_readiness_and_review_preserves_the_form() {
        let mut hub = hub();
        let _ = hub.update(Message::Create);
        assert_eq!(
            hub.creation.as_ref().unwrap().request.android_version,
            AndroidVersion::Android16
        );
        ready(&mut hub);
        let old = hub.creation_epoch;
        let _ = hub.update(Message::EditCreation(Edit::Name("My Android 12".into())));
        let _ = hub.update(Message::EditCreation(Edit::Ram(4096)));
        let _ = hub.update(Message::EditCreation(Edit::Version(
            AndroidVersion::Android12,
        )));
        assert!(!hub.can_create() && hub.creation_epoch != old);
        let _ = hub.update(Message::CreationEnvironment(
            old,
            CreationEnvironment {
                components: Ok(()),
                image: Ok(Some([9, 0, 0])),
                available_bytes: Ok(u64::MAX),
                minimum_bytes: 1,
            },
        ));
        assert!(hub.creation.as_ref().unwrap().environment.is_none());
        missing_image(&mut hub);
        assert!(hub.can_download_create() && !hub.can_create());
        let request = hub.creation.as_ref().unwrap().request.clone();
        let _ = hub.update(Message::ConfirmCreate);
        assert!(hub.creation_image_review());
        assert_eq!(
            hub.sdk_plan.as_ref().unwrap().image_version(),
            Some(AndroidVersion::Android12)
        );
        let _ = hub.update(Message::StartSdkSetup);
        assert!(!hub.busy); // Consent is required even for the combined flow.
        let _ = hub.update(Message::EditCreation(Edit::Version(
            AndroidVersion::Android16,
        )));
        let _ = hub.update(Message::CloseSdkReview);
        assert_eq!(hub.creation.as_ref().unwrap().request, request);
        assert!(!hub.creation_image_review() && hub.creation_in_flight.is_none());
        let _ = hub.update(Message::CancelModal);
        assert!(hub.creation.is_none() && hub.accepted_licenses.is_empty());
    }

    #[test]
    fn download_create_freezes_target_rejects_stale_completion_and_submits_once() {
        let mut hub = hub();
        let _ = hub.update(Message::Create);
        let _ = hub.update(Message::EditCreation(Edit::Version(
            AndroidVersion::Android13,
        )));
        missing_image(&mut hub);
        let _ = hub.update(Message::ConfirmCreate);
        let _ = hub.update(Message::AcceptLicense(0, true));
        let _ = hub.update(Message::StartSdkSetup);
        let epoch = hub.command_epoch;
        assert!(hub.busy);
        let _ = hub.update(Message::ImageSetupFinished(
            epoch.wrapping_sub(1),
            installed(AndroidVersion::Android13),
        ));
        assert!(hub.busy && hub.creation_in_flight.is_none());
        let _ = hub.update(Message::StartSdkSetup);
        let _ = hub.update(Message::EditCreation(Edit::Version(
            AndroidVersion::Android12,
        )));
        assert_eq!(hub.command_epoch, epoch);
        assert_eq!(
            hub.creation.as_ref().unwrap().request.android_version,
            AndroidVersion::Android13
        );
        let _ = hub.update(Message::ImageSetupFinished(
            epoch,
            installed(AndroidVersion::Android13),
        ));
        assert!(hub.busy && hub.creation_in_flight.is_some() && hub.sdk_setup.is_none());
        let submitted = hub.command_epoch;
        let _ = hub.update(Message::ImageSetupFinished(
            epoch,
            installed(AndroidVersion::Android13),
        ));
        assert_eq!(hub.command_epoch, submitted);
    }

    #[test]
    fn cancel_after_image_publish_keeps_image_without_creating_and_failure_can_retry() {
        let mut hub = hub();
        let _ = hub.update(Message::Create);
        missing_image(&mut hub);
        let _ = hub.update(Message::ConfirmCreate);
        let _ = hub.update(Message::AcceptLicense(0, true));
        let _ = hub.update(Message::StartSdkSetup);
        let failed_epoch = hub.command_epoch;
        let _ = hub.update(Message::ImageSetupFinished(
            failed_epoch,
            Err("fixture network failure".into()),
        ));
        assert!(!hub.busy && hub.creation_image_review());
        assert_eq!(hub.creation.as_ref().unwrap().request.name, "Android 2");
        let _ = hub.update(Message::StartSdkSetup);
        let epoch = hub.command_epoch;
        assert!(epoch != failed_epoch && hub.busy);
        let _ = hub.update(Message::CancelSdkSetup);
        // Publication can win a late cancel, but device creation must still be canceled.
        let _ = hub.update(Message::ImageSetupFinished(
            epoch,
            installed(AndroidVersion::Android16),
        ));
        assert!(!hub.busy && !hub.creation_image_review() && hub.creation_in_flight.is_none());
        assert!(hub.accepted_licenses.is_empty());
        assert_eq!(hub.state.as_ref().unwrap().profiles.len(), 1);
    }
}
