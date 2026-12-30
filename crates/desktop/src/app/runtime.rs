//! Window bootstrap and subscriptions; no guest state mutations.
use super::{Hub, Message, lifecycle, shortcuts, workspace};
use crate::quit;
use android_hub_domain::{DEFAULT_FPS, FPS_OPTIONS};
use iced::Subscription;
use std::time::Duration;

pub(super) fn frame_updates(
    id: String,
    pid: u32,
    fps: u32,
    updates: std::sync::Arc<tokio::sync::Notify>,
) -> impl iced::futures::Stream<Item = Message> {
    iced::futures::stream::unfold((id, updates), move |(id, updates)| async move {
        // Cap UI work; Notify retains only one wakeup while frames accumulate.
        tokio::time::sleep(frame_interval(fps)).await;
        updates.notified().await;
        Some((Message::FrameReady(id.clone(), pid), (id, updates)))
    })
}

pub(super) fn frame_interval(fps: u32) -> Duration {
    let fps = if FPS_OPTIONS.contains(&fps) {
        fps
    } else {
        DEFAULT_FPS
    };
    Duration::from_secs_f64(1. / f64::from(fps))
}

pub(crate) fn run() -> iced::Result {
    quit::install();
    #[cfg(target_os = "macos")]
    let _observer = super::minimization::install();
    iced::application("Android Hub", Hub::update, Hub::view)
        .settings(iced::Settings {
            default_font: super::ui::body_font(),
            default_text_size: super::ui::BODY.into(),
            ..Default::default()
        })
        .font(include_bytes!("../../assets/inter/Inter-Regular.ttf").as_slice())
        .font(include_bytes!("../../assets/inter/Inter-Medium.ttf").as_slice())
        .font(include_bytes!("../../assets/inter/Inter-SemiBold.ttf").as_slice())
        .font(include_bytes!("../../assets/inter/Inter-Bold.ttf").as_slice())
        .theme(|hub: &Hub| hub.appearance.theme(hub.system_dark))
        .subscription(|hub: &Hub| {
            let boots = hub
                .boot_checks
                .iter()
                .filter(|(_, check)| !check.finished && !hub.quit_requested)
                .filter_map(|(id, check)| {
                    let p = hub
                        .state
                        .as_ref()?
                        .profiles
                        .iter()
                        .find(|p| &p.id == id)?
                        .clone();
                    Some(Subscription::run_with_id(
                        ("boot", id.clone(), check.pid, check.epoch),
                        lifecycle::boot_updates(
                            hub.backend.clone(),
                            p,
                            check.pid,
                            check.epoch,
                            check.compact_on_ready,
                        ),
                    ))
                });
            let displays = hub.displays.iter().map(|(id, display)| {
                let id = id.clone();
                let pid = display.pid;
                // Use saved device settings, never an unsaved inspector draft.
                let fps = hub
                    .state
                    .as_ref()
                    .and_then(|s| s.profiles.iter().find(|p| p.id == id))
                    .map_or(DEFAULT_FPS, |p| p.fps);
                let updates = display.session.updates();
                Subscription::run_with_id(
                    (id.clone(), pid, fps),
                    frame_updates(id, pid, fps, updates),
                )
            });
            Subscription::batch(displays.chain(boots).chain([
                if !hub.quit_requested
                    && !hub.modal_open()
                    && (hub.lifecycle_action.is_some()
                        || hub.displays.iter().any(|(id, d)| {
                            d.image.is_none()
                                && hub
                                    .boot_checks
                                    .get(id)
                                    .is_none_or(|check| check.failure().is_none())
                        }))
                {
                    // Animate pending start/stop or devices waiting for frames.
                    iced::time::every(Duration::from_millis(40)).map(|_| Message::LoadingTick)
                } else {
                    Subscription::none()
                },
                if hub.apk_transfer.is_some()
                    || hub.sdk_setup.is_some()
                    || matches!(hub.release, super::releases::State::Downloading(..))
                {
                    iced::time::every(Duration::from_millis(200)).map(|_| Message::LoadingTick)
                } else {
                    Subscription::none()
                },
                hub.resource_subscription(),
                hub.connectivity_subscription(),
                hub.log_subscription(),
                #[cfg(any(windows, target_os = "macos"))]
                hub.mirror_subscription(),
                #[cfg(target_os = "macos")]
                if super::minimization::enabled() {
                    Subscription::run_with_id(
                        "minimize",
                        iced::futures::stream::unfold((), |_| async {
                            super::minimization::CHANGED.notified().await;
                            Some((Message::HostWindowChanged, ()))
                        }),
                    )
                } else {
                    Subscription::none()
                },
                iced::time::every(Duration::from_secs(3)).map(|_| Message::Tick),
                Subscription::run_with_id(
                    "native-quit",
                    iced::futures::stream::unfold(quit::requests(), |requests| async move {
                        requests.notified().await;
                        Some((Message::RequestQuit, requests))
                    }),
                ),
                iced::event::listen_with(|event, status, _| match event {
                    iced::Event::Window(
                        iced::window::Event::Opened { .. }
                        | iced::window::Event::Moved(_)
                        | iced::window::Event::Resized(_)
                        | iced::window::Event::Focused,
                    ) => Some(Message::HostWindowChanged),
                    iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                        key,
                        modifiers,
                        ..
                    }) => shortcuts::command(&key, modifiers, status),
                    iced::Event::Window(iced::window::Event::CloseRequested) => {
                        Some(Message::RequestQuit)
                    }
                    iced::Event::Window(iced::window::Event::FileHovered(_)) => {
                        Some(Message::ApkHover(true))
                    }
                    iced::Event::Window(iced::window::Event::FilesHoveredLeft) => {
                        Some(Message::ApkHover(false))
                    }
                    iced::Event::Window(iced::window::Event::FileDropped(path)) => {
                        Some(Message::DropApk(path))
                    }
                    iced::Event::Window(iced::window::Event::Unfocused) => {
                        Some(Message::ReleaseInputs)
                    }
                    _ => None,
                }),
            ]))
        })
        .window(iced::window::Settings {
            exit_on_close_request: false,
            size: workspace::initial_size(std::env::var("ANDROID_HUB_WINDOW_SIZE").ok().as_deref()),
            min_size: Some(iced::Size::new(1000., 640.)),
            ..Default::default()
        })
        .run_with(Hub::new)
}

/// Exercise the actual renderer and normal shutdown in a fresh QA root.
/// Only the application window is sampled. No pixels are written to disk.
#[cfg(windows)]
pub(super) fn smoke(root: std::path::PathBuf) -> iced::Task<Message> {
    use iced::{Task, window};
    Task::perform(
        async { tokio::time::sleep(Duration::from_secs(4)).await },
        |_| (),
    )
    .then(|()| window::get_oldest())
    .then(|id| window::screenshot(id.expect("QA window missing")))
    .map(move |frame| {
        let size = frame.size;
        let mut colors = std::collections::HashSet::new();
        for pixel in frame.bytes.chunks_exact(4) {
            colors.insert(pixel);
            if colors.len() > 32 {
                break;
            }
        }
        if colors.len() <= 32 || !root.join("hub-profiles.json").is_file() {
            std::process::exit(3);
        }
        let report = format!(
            "{}x{} RGBA, registry initialized, font {:?}",
            size.width,
            size.height,
            super::ui::body_font().family
        );
        std::fs::write(root.join("windows-smoke.txt"), report).expect("QA report");
        Message::RequestQuit
    })
}
