//! Application state and initialization; feature handlers live in child modules.
mod apk;
mod connectivity;
mod creation;
mod deletion;
mod feedback;
mod host_display;
mod lifecycle;
mod logs;
mod message;
#[cfg(target_os = "macos")]
mod minimization;
#[cfg(any(windows, target_os = "macos"))]
mod mirror;
mod releases;
mod resources;
mod rgba;
mod runtime;
mod sdk;
use message::Message;
pub(crate) use runtime::run;
mod screen;
mod settings;
#[cfg(test)]
mod settings_tests;
mod shortcuts;
#[cfg(test)]
mod tests;
mod ui;
mod uninstall;
mod update;
mod wizard;
mod workspace;

use crate::{appearance, data_root, i18n::Language};
use android_hub_domain::Profile;
use android_hub_infrastructure::display::{Input, Session};
use android_hub_infrastructure::{
    Backend, BackupCatalog, BackupInfo, DeletePlan, DiskUsage, PurgePlan, RemovedCatalog,
    RemovedDevice, RestoreReceipt, Snapshot,
};
use iced::widget::image;
use iced::{Element, Task};
use std::collections::BTreeMap;
use std::{path::PathBuf, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Resolution {
    Small,
    Medium,
    Large,
    Tablet,
    TabletHiDpi,
}
impl Resolution {
    fn dimensions(self, landscape: bool) -> (u32, u32) {
        let (short, long) = match self {
            Self::Small => (480, 854),
            Self::Medium => (720, 1280),
            Self::Large => (1080, 1920),
            Self::Tablet => (800, 1280),
            Self::TabletHiDpi => (1600, 2560),
        };
        if landscape {
            (long, short)
        } else {
            (short, long)
        }
    }
    fn from_dimensions(width: u32, height: u32) -> Self {
        match width.min(height) {
            480 => Self::Small,
            800 => Self::Tablet,
            1080 => Self::Large,
            1600 => Self::TabletHiDpi,
            _ => Self::Medium,
        }
    }
    fn options(self) -> &'static [Self] {
        if self.is_tablet() {
            &[Self::Tablet, Self::TabletHiDpi]
        } else {
            &[Self::Small, Self::Medium, Self::Large]
        }
    }
    fn is_tablet(self) -> bool {
        matches!(self, Self::Tablet | Self::TabletHiDpi)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Orientation {
    Portrait,
    Landscape,
}
impl std::fmt::Display for Orientation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Portrait => "Dọc",
            Self::Landscape => "Ngang",
        })
    }
}
#[derive(Clone, Debug)]
enum Work {
    Initialize,
    Poll(u64),
    Start(String),
    Stop(String, u32),
    Save(Profile, Profile),
    InstallApk(PendingApk),
    Delete(DeletePlan),
    UndoRemove(RemovedDevice),
    Purge(PurgePlan),
}
#[derive(Clone, Debug)]
struct PendingApk {
    transfer: android_hub_infrastructure::ApkTransfer,
    id: String,
    name: String,
    pid: u32,
    path: PathBuf,
    bytes: u64,
    epoch: u64,
    selection: Option<String>,
}
#[derive(Clone, Debug)]
struct PendingRestore {
    profile: Profile,
    backup: BackupInfo,
}
#[derive(Clone, Debug)]
struct PendingStop {
    id: String,
    name: String,
    pid: u32,
}
struct DisplayState {
    pid: u32,
    session: Session,
    image: Option<image::Handle>,
    received_frame: bool,
    size: (u32, u32),
    rotation: u8,
    error: Option<String>,
    input_generation: Option<u64>,
}
struct Hub {
    #[cfg(any(windows, target_os = "macos"))]
    mirror: mirror::State,
    release: releases::State,
    release_hidden: bool,
    logs: logs::Panel,
    uninstall: Option<uninstall::Dialog>,
    resources: Option<resources::Reading>,
    connectivity: Option<connectivity::Check>,
    connectivity_epoch: u64,
    quit_requested: bool,
    quitting: bool,
    quit_error: Option<String>,
    shutdown_progress: Vec<android_hub_infrastructure::ShutdownProgress>,
    boot_checks: BTreeMap<String, lifecycle::BootCheck>,
    lifecycle_action: Option<lifecycle::Action>,
    lifecycle_errors: BTreeMap<String, String>,
    language: Language,
    appearance: appearance::Preference,
    system_dark: bool,
    preferences_open: bool,
    minimized: bool,
    displays: BTreeMap<String, DisplayState>,
    split: bool,
    sidebar_collapsed: bool,
    workspace_focus: bool,
    slots: workspace::Slots,
    search: String,
    search_open: bool,
    settings_open: bool,
    settings_advanced: bool,
    sdk_paths_open: bool,
    sdk_verified: bool,
    java_verified: bool,
    settings_data_open: bool,
    settings_diagnostics_open: bool,
    shortcuts_open: bool,
    creation: Option<creation::Editor>,
    wizard: Option<wizard::Wizard>,
    creation_draft: Option<creation::Editor>,
    creation_epoch: u64,
    creation_in_flight: Option<u64>,
    sdk_open: bool,
    sdk_details: bool,
    sdk_draft: String,
    java_draft: String,
    managed_sdks: android_hub_infrastructure::ManagedSdkCatalog,
    managed_loading: bool,
    managed_epoch: u64,
    managed_error: Option<String>,
    sdk_review_open: bool,
    sdk_setup: Option<android_hub_infrastructure::SdkSetupControl>,
    sdk_setup_result: Option<String>,
    images: Result<Vec<android_hub_infrastructure::ImageAvailability>, String>,
    images_loading: bool,
    images_epoch: u64,
    image_removal: Option<android_hub_infrastructure::ImageRemovalPlan>,
    sdk_cache_reset: Option<usize>,
    sdk_plan: Option<android_hub_infrastructure::SdkPlan>,
    sdk_plan_error: Option<String>,
    review_license: usize,
    accepted_licenses: std::collections::BTreeSet<String>,
    host_display: Option<host_display::Snapshot>,
    input_focus: Option<String>,
    input_epoch: u64,
    backend: Backend,
    state: Option<Snapshot>,
    selected: Option<String>,
    draft: Option<Profile>,
    draft_base: Option<Profile>,
    pending_navigation: Option<settings::Navigation>,
    saving_navigation: Option<settings::Navigation>,
    busy: bool,
    polling: bool,
    command_epoch: u64,
    stale: bool,
    pending_stop: Option<PendingStop>,
    pending_apk: Option<PendingApk>,
    apk_transfer: Option<android_hub_infrastructure::ApkTransfer>,
    apk_request: Option<apk::Request>,
    apk_epoch: u64,
    apk_hover: bool,
    feedback: feedback::Feedback,
    detail_id: Option<u64>,
    modal_focus: usize,
    modal_return_focus: Option<(String, u32, u64)>,
    history_open: bool,
    history_unread: bool,
    backups: BackupCatalog,
    catalog_loading: bool,
    catalog_loaded: bool,
    catalog_error: Option<String>,
    backup_details: bool,
    catalog_epoch: u64,
    chosen_backup: Option<BackupInfo>,
    pending_restore: Option<PendingRestore>,
    receipts: Vec<RestoreReceipt>,
    removal_history: Vec<String>,
    creation_history: Vec<String>,
    receipt_epoch: u64,
    refresh_draft: bool,
    removed_open: bool,
    removed_loading: bool,
    removed_error: Option<String>,
    archive_details: bool,
    removed_epoch: u64,
    removed: RemovedCatalog,
    chosen_removed: Option<RemovedDevice>,
    device_menu: Option<String>,
    delete_epoch: u64,
    delete_plan: Option<DeletePlan>,
    delete_error: Option<String>,
    delete_backup: Option<PathBuf>,
    pending_delete: Option<Profile>,
    pending_undo: Option<RemovedDevice>,
    pending_purge: Option<PurgePlan>,
    storage_open: bool,
    storage_loading: bool,
    storage_error: Option<String>,
    storage_details: bool,
    storage: Option<DiskUsage>,
    location_notice: Option<String>,
    notice: String,
}
impl Hub {
    fn new() -> (Self, Task<Message>) {
        let home = PathBuf::from(
            std::env::var_os(if cfg!(windows) {
                "LOCALAPPDATA"
            } else {
                "HOME"
            })
            .expect("User data directory"),
        );
        let root = data_root::resolve(
            std::env::var_os("ANDROID_HUB_ROOT").map(PathBuf::from),
            &home,
        );
        #[cfg(windows)]
        let smoke =
            std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--windows-smoke"));
        #[cfg(windows)]
        if smoke
            && (std::env::var_os("ANDROID_HUB_ROOT").is_none()
                || !root.is_absolute()
                || std::fs::create_dir(&root).is_err())
        {
            std::process::exit(2);
        }
        let mut location_notice = None;
        let backend = Backend::new(root.clone()).unwrap_or_else(|error| {
            location_notice = Some(format!(
                "Không đọc được cấu hình SDK: {error}. Mở Thiết lập SDK để sửa."
            ));
            Backend::environment_sdk(root.clone()).expect("SDK directory")
        });
        let task = Self::task(backend.clone(), Work::Initialize);
        let (release, check) = if std::env::args_os().nth(1).as_deref()
            == Some(std::ffi::OsStr::new("--update-rolled-back"))
        {
            (releases::State::RolledBack, Task::none())
        } else {
            (releases::State::Checking, releases::State::check())
        };
        #[cfg(windows)]
        let check = if smoke { runtime::smoke(root) } else { check };
        (
            Self {
                #[cfg(any(windows, target_os = "macos"))]
                mirror: mirror::State::default(),
                release,
                release_hidden: false,
                uninstall: None,
                logs: logs::Panel::default(),
                resources: None,
                connectivity: None,
                connectivity_epoch: 0,
                quit_requested: false,
                quitting: false,
                quit_error: None,
                shutdown_progress: vec![],
                boot_checks: BTreeMap::new(),
                lifecycle_action: None,
                lifecycle_errors: BTreeMap::new(),
                language: Language::load(&backend.root),
                appearance: appearance::Preference::load(&backend.root),
                system_dark: appearance::system_dark().unwrap_or(false),
                preferences_open: false,
                minimized: false,
                displays: BTreeMap::new(),
                split: false,
                sidebar_collapsed: false,
                workspace_focus: false,
                slots: Default::default(),
                search: String::new(),
                search_open: false,
                settings_open: false,
                settings_advanced: false,
                sdk_paths_open: false,
                sdk_verified: false,
                java_verified: false,
                settings_data_open: false,
                settings_diagnostics_open: false,
                shortcuts_open: false,
                creation: None,
                wizard: None,
                creation_draft: None,
                creation_epoch: 0,
                creation_in_flight: None,
                sdk_open: false,
                sdk_details: false,
                managed_sdks: Default::default(),
                managed_loading: false,
                managed_epoch: 0,
                managed_error: None,
                sdk_review_open: false,
                sdk_setup: None,
                sdk_setup_result: None,
                images: Ok(vec![]),
                images_loading: false,
                images_epoch: 0,
                image_removal: None,
                sdk_cache_reset: None,
                sdk_plan: None,
                sdk_plan_error: None,
                review_license: 0,
                accepted_licenses: Default::default(),
                sdk_draft: backend.sdk.to_string_lossy().into_owned(),
                java_draft: backend
                    .java_home()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                host_display: None,
                input_focus: None,
                input_epoch: 0,
                backend,
                state: None,
                selected: None,
                draft: None,
                draft_base: None,
                pending_navigation: None,
                saving_navigation: None,
                busy: true,
                polling: false,
                command_epoch: 0,
                stale: true,
                pending_stop: None,
                pending_apk: None,
                apk_transfer: None,
                apk_request: None,
                apk_epoch: 0,
                apk_hover: false,
                feedback: Default::default(),
                detail_id: None,
                modal_focus: 0,
                modal_return_focus: None,
                history_open: false,
                history_unread: false,
                backups: BackupCatalog::default(),
                catalog_loading: false,
                catalog_loaded: false,
                catalog_error: None,
                backup_details: false,
                catalog_epoch: 0,
                chosen_backup: None,
                pending_restore: None,
                receipts: vec![],
                removal_history: vec![],
                creation_history: vec![],
                receipt_epoch: 0,
                refresh_draft: false,
                removed_open: false,
                removed_loading: false,
                removed_error: None,
                archive_details: false,
                removed_epoch: 0,
                removed: RemovedCatalog::default(),
                chosen_removed: None,
                device_menu: None,
                delete_epoch: 0,
                delete_plan: None,
                delete_error: None,
                delete_backup: None,
                pending_delete: None,
                pending_undo: None,
                pending_purge: None,
                storage_open: false,
                storage_loading: false,
                storage_error: None,
                storage_details: false,
                storage: None,
                location_notice,
                notice: "Đang đọc danh sách máy…".into(),
            },
            Task::batch([task, check]),
        )
    }
    fn task(backend: Backend, work: Work) -> Task<Message> {
        let returned = work.clone();
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || match work {
                    Work::Initialize => backend.initialize(),
                    Work::Poll(_) => backend.snapshot(),
                    Work::Start(id) => backend.start(&id),
                    Work::Stop(id, pid) => backend.stop_session(&id, pid),
                    Work::Save(p, expected) => backend.save_if_unchanged(&expected, p),
                    Work::InstallApk(p) => backend.install_apk_with_progress(
                        &p.id,
                        p.pid,
                        &p.path,
                        p.bytes,
                        &p.transfer,
                    ),
                    Work::Delete(plan) => backend.delete_device(&plan),
                    Work::Purge(plan) => backend.purge_device(&plan),
                    Work::UndoRemove(info) => {
                        backend.undo_remove_device(&info.archive, &info.profile)
                    }
                })
                .await
                .unwrap_or_else(|e| Err(format!("Tác vụ nền thất bại: {e}")))
            },
            move |result| Message::Loaded(result, returned.clone()),
        )
    }
    fn clear_backup_selection(&mut self) {
        self.pending_delete = None;
        self.delete_plan = None;
        self.delete_error = None;
        self.delete_backup = None;
        self.device_menu = None;
        self.pending_undo = None;
        self.pending_purge = None;
        self.removed_epoch = self.removed_epoch.wrapping_add(1);
        self.removed_loading = false;
        self.removed_error = None;
        self.archive_details = false;
        self.removed = RemovedCatalog::default();
        self.chosen_removed = None;
        self.catalog_epoch = self.catalog_epoch.wrapping_add(1);
        self.catalog_loading = false;
        self.catalog_loaded = false;
        self.catalog_error = None;
        self.backup_details = false;
        self.backups = BackupCatalog::default();
        self.chosen_backup = None;
        self.pending_restore = None;
    }
    fn receipt_task(&mut self) -> Task<Message> {
        self.receipt_epoch = self.receipt_epoch.wrapping_add(1);
        let epoch = self.receipt_epoch;
        let backend = self.backend.clone();
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    (
                        backend.restore_receipts(),
                        backend.removal_history(),
                        backend.creation_history(),
                    )
                })
                .await
                .unwrap_or_else(|e| {
                    let error = e.to_string();
                    (Err(error.clone()), Err(error.clone()), Err(error))
                })
            },
            move |(restore, removal, creation)| {
                Message::ReceiptsLoaded(epoch, restore, removal, creation)
            },
        )
    }
    fn choose(&mut self, id: String) {
        self.release_inputs();
        self.slots.select(id.clone());
        self.select_metadata(id);
        self.sync_displays();
    }
    // A successful pointer-down already belongs to the current input epoch.
    // Updating its inspector must not invalidate the matching drag/release.
    fn select_metadata(&mut self, id: String) {
        let preserve_draft = self.selected.as_ref() == Some(&id) && self.draft.is_some();
        self.removed_open = false;
        self.clear_backup_selection();
        self.pending_apk = None;
        self.apk_request = None;
        self.pending_delete = None;
        self.delete_plan = None;
        self.delete_error = None;
        self.delete_backup = None;
        self.device_menu = None;
        self.pending_undo = None;
        self.pending_purge = None;
        if !preserve_draft {
            self.draft = self
                .state
                .as_ref()
                .and_then(|s| s.profiles.iter().find(|p| p.id == id))
                .cloned();
            self.draft_base = self.draft.clone();
        }
        self.selected = Some(id);
        self.pending_stop = None;
    }
    fn has_unsaved_settings(&self) -> bool {
        self.draft.is_some() && self.draft != self.draft_base
    }
    fn activate_visible(&mut self, id: String) {
        if let Some(slot) = self
            .slots
            .ids
            .iter()
            .position(|value| value.as_ref() == Some(&id))
        {
            self.slots.active = slot;
        }
        self.select_metadata(id);
    }
    fn release_inputs(&mut self) {
        #[cfg(any(windows, target_os = "macos"))]
        if self.mirror.active.is_some() {
            self.mirror.release();
        }
        self.release_emulator_inputs();
    }
    fn release_emulator_inputs(&mut self) {
        self.input_focus = None;
        self.input_epoch = self.input_epoch.wrapping_add(1);
        for d in self.displays.values() {
            let _ = d.session.send(Input::Mouse {
                x: 0,
                y: 0,
                down: false,
            });
        }
    }
    fn running(&self) -> bool {
        self.selected
            .as_ref()
            .and_then(|id| self.state.as_ref()?.runtime.get(id))
            .is_some_and(|r| r.pid.is_some())
    }
    fn launch(&mut self, work: Work) -> Task<Message> {
        if matches!(work, Work::Start(_)) {
            self.refresh_host_display();
        }
        if let Work::Start(id) | Work::Stop(id, _) = &work {
            self.lifecycle_errors.remove(id);
            self.lifecycle_action = Some(lifecycle::Action {
                id: id.clone(),
                starting: matches!(work, Work::Start(_)),
                since: std::time::Instant::now(),
            });
        }
        self.command_epoch = self.command_epoch.wrapping_add(1);
        self.busy = true;
        self.clear_backup_selection();
        self.pending_apk = None;
        self.pending_stop = None;
        if let Work::InstallApk(p) = &work {
            self.apk_transfer = Some(p.transfer.clone());
        }
        self.notice = match &work {
            Work::Delete(_) => "Đang xóa vĩnh viễn máy…",
            Work::UndoRemove(_) => "Đang đưa máy trở lại…",
            Work::Purge(_) => "Đang xóa vĩnh viễn máy…",
            Work::Start(_) => "Đang mở Android trong Hub…",
            Work::Stop(..) => "Đang dừng máy…",
            Work::Save(..) => "Đang lưu cấu hình…",
            Work::InstallApk(_) => "Đang cài APK…",
            _ => "Đang tải…",
        }
        .into();
        Self::task(self.backend.clone(), work)
    }
    fn sync_displays(&mut self) {
        self.sync_displays_for_start(None);
    }
    fn sync_displays_for_start(&mut self, started: Option<&str>) {
        if self.quit_requested {
            self.displays.clear();
            return;
        }
        if let Some(state) = &self.state {
            self.slots.retain(&state.profiles);
        }
        #[cfg(any(windows, target_os = "macos"))]
        let usb = self.usb_phone().is_some();
        #[cfg(not(any(windows, target_os = "macos")))]
        let usb = false;
        let visible = if usb && !self.split {
            Vec::new()
        } else if self.split && !usb {
            self.slots.ids.iter().flatten().cloned().collect::<Vec<_>>()
        } else {
            self.selected.iter().cloned().collect()
        };
        let desired: Vec<_> = self
            .state
            .as_ref()
            .map(|s| {
                s.profiles
                    .iter()
                    .filter(|p| visible.contains(&p.id))
                    .filter_map(|p| {
                        s.runtime
                            .get(&p.id)
                            .and_then(|r| r.pid)
                            .map(|pid| (p.clone(), pid))
                    })
                    .take(2)
                    .collect()
            })
            .unwrap_or_default();
        self.displays
            .retain(|id, d| desired.iter().any(|(p, pid)| &p.id == id && *pid == d.pid));
        for (p, pid) in desired {
            let display = self
                .displays
                .entry(p.id.clone())
                .or_insert_with(|| DisplayState {
                    pid,
                    session: if started == Some(p.id.as_str()) {
                        Session::open_after_start(self.backend.clone(), p, pid)
                    } else {
                        Session::open(self.backend.clone(), p, pid)
                    },
                    image: None,
                    received_frame: false,
                    size: (480, 854),
                    rotation: 0,
                    error: None,
                    input_generation: None,
                });
            display.session.set_minimized(self.minimized);
        }
    }
    fn view(&self) -> Element<'_, Message> {
        ui::view(self)
    }
}
