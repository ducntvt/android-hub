//! Device-first workspace. UI-only state stays in the desktop crate.
mod apk;
mod connectivity;
mod creation;
mod data;
use data::{removed_devices, storage_usage};
mod feedback;
mod focus;
pub(super) mod focus_reveal;
use focus::{checkbox, pick_list, text_input};
mod gundam;
mod icons;
mod logs;
mod modal;
mod panels;
#[cfg(any(windows, target_os = "macos"))]
mod phones;
mod preferences;
mod scroll;
mod sdk;
use panels::{close_button, panel_header, path_field, section, side_panel};
mod settings;
mod smooth;
mod style;
mod uninstall;
mod wizard;
mod workspace;
use icons::{Icon, icon};
pub(super) use style::BODY;
#[cfg(any(windows, test))]
mod system_font;
#[cfg(windows)]
pub(super) use system_font::body_font;
#[cfg(not(windows))]
pub(super) fn body_font() -> iced::Font {
    iced::Font::DEFAULT
}
use style::*;

use super::{Hub, Message, Orientation, Resolution, feedback::DeviceLabels};
use crate::i18n::{Language, localized_format};
use android_hub_domain::FPS_OPTIONS;
use iced::widget::button as button_style;
use iced::{
    Alignment, Border, Color, Element, Length, Theme,
    widget::{Space, column, container, horizontal_rule, row, text},
};

#[derive(Clone, Copy, PartialEq, Eq)]
struct ResolutionChoice {
    resolution: Resolution,
    landscape: bool,
}
impl std::fmt::Display for ResolutionChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (width, height) = self.resolution.dimensions(self.landscape);
        write!(f, "{width} × {height}")
    }
}

fn button<'a>(content: impl Into<Element<'a, Message>>) -> focus::Button<'a> {
    focus::Button::new(content).style(pill)
}
fn tool<'a>(label: impl Into<String>, message: Message) -> focus::Button<'a> {
    button(text(label.into()).size(LABEL))
        .padding([9, 14])
        .style(pill)
        .on_press(message)
}
fn icon_tool(symbol: Icon, message: Message) -> focus::Button<'static> {
    button(container(icon(symbol)).center_x(20).center_y(20))
        .padding(8)
        .on_press(message)
}
fn muted(value: &str) -> iced::widget::Text<'_> {
    text(value).size(LABEL).style(secondary_text)
}

/// Sidebar summaries stay brief; the full lifecycle phase remains in a tooltip.
fn compact_device_phase(hub: &Hub, id: &str) -> (&'static str, bool) {
    let label = if let Some(action) = &hub.lifecycle_action
        && action.id == id
    {
        if action.starting {
            "Đang khởi động…"
        } else {
            "Đang dừng…"
        }
    } else if hub.lifecycle_errors.contains_key(id) {
        "Cần kiểm tra"
    } else if let Some(check) = hub.boot_checks.get(id) {
        if hub
            .displays
            .get(id)
            .is_some_and(|d| d.received_frame && d.error.is_some())
        {
            "Đang kết nối lại…"
        } else if check.failure().is_some() {
            "Cần kiểm tra"
        } else if check.result.is_none() {
            "Đang kiểm tra…"
        } else if !check
            .result
            .as_ref()
            .is_some_and(|r| r.as_ref().is_ok_and(|v| v.completed))
        {
            "Đang khởi động…"
        } else if hub
            .displays
            .get(id)
            .is_some_and(|d| d.image.is_some() && d.session.input_generation().is_some())
        {
            return (hub.language.tr("Sẵn sàng"), true);
        } else {
            "Đang kết nối…"
        }
    } else if hub.stale {
        "Đang kiểm tra…"
    } else {
        "Đã dừng"
    };
    (hub.language.tr(label), false)
}
/// One compact help treatment for toolbars, notifications and long hints.
fn hint<'a>(
    control: impl Into<Element<'a, Message>>,
    label: &str,
    position: iced::widget::tooltip::Position,
) -> iced::widget::Tooltip<'a, Message> {
    iced::widget::tooltip(
        control,
        container(
            text(label.to_owned())
                .size(CAPTION)
                .wrapping(text::Wrapping::WordOrGlyph),
        )
        .max_width(260),
        position,
    )
    .gap(8)
    .padding(6)
    .style(tooltip_style)
}
fn logo() -> iced::widget::Image {
    use iced::widget::image;
    static HANDLE: std::sync::OnceLock<image::Handle> = std::sync::OnceLock::new();
    image(
        HANDLE
            .get_or_init(|| {
                image::Handle::from_bytes(include_bytes!("../../assets/android-hub.png").as_slice())
            })
            .clone(),
    )
    .width(28)
    .height(28)
}

fn device_button(
    hub: &Hub,
    name: String,
    summary: String,
    description: &str,
    highlight: bool,
    msg: Option<Message>,
) -> focus::Button<'static> {
    let custom = gundam::enabled(hub);
    button(
        row![
            if custom && highlight {
                gundam::device_icon(true)
            } else {
                icon(Icon::Device)
            },
            column![
                text(name).size(BODY).wrapping(text::Wrapping::WordOrGlyph),
                hint(
                    text(summary)
                        .size(CAPTION)
                        .font(if custom {
                            iced::Font::MONOSPACE
                        } else {
                            body_font()
                        })
                        .style(secondary_text),
                    description,
                    iced::widget::tooltip::Position::Right
                )
            ]
            .spacing(3)
            .width(Length::Fill)
        ]
        .spacing(GAP)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([10, 12])
    .style(quiet)
    .on_press_maybe(msg)
}

#[cfg(any(windows, target_os = "macos"))]
fn section_label<'a>(hub: &Hub, label: &'a str) -> iced::widget::Text<'a> {
    if smooth::enabled(hub) {
        weighted_text(label, LABEL, iced::font::Weight::Semibold)
    } else {
        text(label).size(LABEL)
    }
}

fn sidebar<'a>(hub: &'a Hub, labels: &DeviceLabels<'_>, mirroring: bool) -> Element<'a, Message> {
    let lang = hub.language;
    let available = !hub.busy && !hub.stale;
    let query = hub.search.trim().to_lowercase();
    let smooth = smooth::enabled(hub);
    let mut devices = column![].spacing(if smooth { 8 } else { 3 });
    #[cfg(any(windows, target_os = "macos"))]
    {
        devices = devices
            .push(phones::section(hub, &query))
            .push(horizontal_rule(1))
            .push(
                container(section_label(hub, lang.tr("Máy ảo")))
                    .padding([8, if smooth { 0 } else { 4 }]),
            );
    }
    let mut found = false;
    if let Some(state) = &hub.state {
        for p in state
            .profiles
            .iter()
            .filter(|p| query.is_empty() || p.name.to_lowercase().contains(&query))
        {
            found = true;
            let selected = (!mirroring || hub.split) && hub.selected.as_ref() == Some(&p.id);
            let (phase, ready) = compact_device_phase(hub, &p.id);
            let summary = match state.android_versions.get(&p.id) {
                Some(version) => format!(
                    "{} · {phase}",
                    version.split(" · ").next().unwrap_or(version)
                ),
                None => phase.to_owned(),
            };
            let stopped = state.runtime.get(&p.id).is_none_or(|r| r.pid.is_none());
            let selection = device_button(
                hub,
                labels.label(p),
                summary,
                &hub.device_phase(&p.id),
                ready || selected,
                (!hub.busy).then(|| Message::Select(p.id.clone())),
            );
            let menu_open = hub.device_menu.as_ref() == Some(&p.id);
            let mut item = column![
                row![
                    selection,
                    hint(
                        button(icon(Icon::More))
                            .padding(7)
                            .style(quiet)
                            .on_press_maybe(
                                (!hub.busy).then(|| Message::ToggleDeviceMenu(p.id.clone()))
                            ),
                        lang.tr("Tùy chọn thiết bị"),
                        iced::widget::tooltip::Position::Right
                    )
                ]
                .align_y(Alignment::Center)
            ]
            .spacing(4);
            if menu_open {
                item = item.push(
                    container(
                        column![
                            button(text(lang.tr("Xóa máy…")).size(LABEL))
                                .style(danger)
                                .padding([8, 12])
                                .width(Length::Fill)
                                .on_press_maybe(
                                    (available && stopped)
                                        .then(|| Message::AskDelete(p.id.clone()))
                                ),
                        ]
                        .push_maybe((!stopped).then(|| muted(lang.tr("Dừng máy trước khi xóa"))))
                        .spacing(6),
                    )
                    .padding(10),
                );
            }
            devices = devices.push(container(item).width(Length::Fill).style(move |theme| {
                if selected || menu_open {
                    surface(theme, Surface::Selected, CONTROL_RADIUS)
                } else {
                    iced::widget::container::Style::default()
                }
            }));
        }
    }
    if !found {
        devices = devices.push(muted(lang.tr(
            if hub.state.as_ref().is_some_and(|s| s.profiles.is_empty()) {
                "Chưa có máy ảo"
            } else {
                "Không tìm thấy thiết bị"
            },
        )));
    }
    let show_search = hub.search_open
        || !hub.search.is_empty()
        || hub.state.as_ref().is_some_and(|s| s.profiles.len() >= 6);
    let brand_size = if smooth { 16 } else { SECTION };
    let mut sidebar_content = column![
        row![
            if gundam::enabled(hub) {
                Element::from(gundam::crest(32.))
            } else {
                logo().into()
            },
            row![
                weighted_text("Android", brand_size, iced::font::Weight::Bold),
                weighted_text("Hub", brand_size, iced::font::Weight::Bold).style(
                    |theme: &Theme| {
                        text::Style {
                            color: Some(theme.palette().primary),
                        }
                    }
                ),
            ]
            .spacing(3),
            Space::with_width(Length::Fill),
            hint(
                button(icon(Icon::Plus))
                    .padding([7, 4])
                    .style(quiet)
                    .on_press_maybe(available.then_some(Message::Create)),
                lang.tr("Tạo máy Android"),
                iced::widget::tooltip::Position::Right
            ),
            hint(
                icon_tool(Icon::Search, Message::ToggleSearch)
                    .padding([8, 4])
                    .style(quiet),
                lang.tr("Tìm thiết bị…"),
                iced::widget::tooltip::Position::Right
            )
        ]
        .spacing(4)
        .align_y(Alignment::Center),
    ]
    .spacing(16);
    if gundam::enabled(hub) {
        sidebar_content = sidebar_content.push(gundam::identification());
    }
    if show_search {
        sidebar_content = sidebar_content.push(
            text_input(lang.tr("Tìm thiết bị…"), &hub.search)
                .id("device-search")
                .on_input(Message::Search)
                .padding([9, 12])
                .size(BODY),
        );
    }
    let body = sidebar_content
        .push(scroll::vertical(devices).height(Length::Fill))
        .push(
            button(
                row![
                    icon(Icon::Settings),
                    text(lang.tr("Cài đặt Hub")).size(BODY)
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([12, 14])
            .style(if smooth && hub.preferences_open {
                selected_option
            } else {
                quiet
            })
            .on_press_maybe((!hub.busy).then_some(Message::OpenPreferences)),
        );
    container(body)
        .padding(if smooth {
            iced::Padding::from([10, 16])
        } else {
            iced::Padding::from(16)
        })
        .width(250)
        .height(Length::Fill)
        .style(smooth::rail)
        .into()
}

pub fn view(hub: &Hub) -> Element<'_, Message> {
    let lang = hub.language;
    #[cfg(any(windows, target_os = "macos"))]
    let mirroring = hub.usb_phone().is_some();
    #[cfg(not(any(windows, target_os = "macos")))]
    let mirroring = false;
    #[cfg(any(windows, target_os = "macos"))]
    if mirroring && (hub.modal_open() || hub.quit_requested) {
        // AppKit subviews would otherwise cover Iced dialogs.
        hub.mirror.hide();
    }
    if hub.quit_requested {
        let uninstalling = hub.uninstall.as_ref().is_some_and(|u| u.confirmed);
        let title = if uninstalling {
            "Đang chuẩn bị gỡ cài đặt Android Hub…"
        } else if hub.quit_error.is_some() {
            "Chưa thể đóng Hub"
        } else if hub.busy {
            "Đang chờ thao tác hiện tại hoàn tất…"
        } else {
            "Đang dừng các máy Android…"
        };
        let mut content = column![
            heading_text(lang.tr(title), DIALOG_TITLE),
            muted(lang.tr(if uninstalling {
                "Đang dừng máy và chuẩn bị gỡ. Hub sẽ tự đóng trước khi xóa."
            } else {
                "Hub sẽ đóng sau khi các máy đã dừng."
            })),
        ]
        .spacing(18)
        .max_width(640);
        let mut progress = column![].spacing(10);
        for event in &hub.shutdown_progress {
            use android_hub_infrastructure::ShutdownStatus;
            let status = match &event.status {
                ShutdownStatus::Waiting => lang.tr("Đang chờ dừng"),
                ShutdownStatus::Stopping => lang.tr("Đang dừng máy…"),
                ShutdownStatus::Stopped => lang.tr("Đã dừng"),
                ShutdownStatus::Failed(_) => lang.tr("Chưa dừng được"),
            };
            progress = progress.push(text(format!("{} · {status}", event.name)).size(BODY));
            if let ShutdownStatus::Failed(error) = &event.status {
                progress = progress.push(text(lang.diagnostic(error)).size(CAPTION));
            }
        }
        if !hub.shutdown_progress.is_empty() {
            content = content.push(scroll::vertical(progress).height(180));
        }
        if let Some(error) = &hub.quit_error {
            content = content
                .push(scroll::vertical(text(lang.diagnostic(error))).height(180))
                .push(
                    row![
                        tool(lang.tr("Thử lại"), Message::RequestQuit).style(primary),
                        tool(lang.tr("Quay lại Hub"), Message::CancelQuit),
                    ]
                    .spacing(GAP),
                );
        }
        return container(content)
            .padding(32)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into();
    }
    let available = !hub.busy && !hub.stale;
    let show_sidebar = !hub.sidebar_collapsed && !hub.workspace_focus;
    let labels = if (show_sidebar || hub.split)
        && let Some(state) = &hub.state
    {
        DeviceLabels::new(&state.profiles)
    } else {
        DeviceLabels::default()
    };
    let sidebar = show_sidebar.then(|| sidebar(hub, &labels, mirroring));
    let title = hub
        .state
        .as_ref()
        .and_then(|s| {
            s.profiles
                .iter()
                .find(|p| Some(&p.id) == hub.selected.as_ref())
        })
        .map(|p| {
            if show_sidebar || hub.split {
                labels.label(p)
            } else {
                hub.device_label(p)
            }
        })
        .unwrap_or_else(|| lang.tr("Thiết bị của bạn").to_owned());
    #[cfg(any(windows, target_os = "macos"))]
    let title = hub
        .usb_phone()
        .map(|p| p.name().to_owned())
        .unwrap_or(title);
    let smooth = smooth::enabled(hub);
    let mode_selected: fn(&Theme, button_style::Status) -> button_style::Style =
        if smooth { selected_option } else { primary };
    let mut toolbar_controls = row![]
        .spacing(if smooth { 4 } else { 8 })
        .align_y(Alignment::Center);
    if !hub.workspace_focus {
        toolbar_controls = toolbar_controls.push(hint(
            icon_tool(Icon::Sidebar, Message::ToggleSidebar).style(quiet),
            lang.tr(if hub.sidebar_collapsed {
                "Hiện danh sách"
            } else {
                "Ẩn danh sách"
            }),
            iced::widget::tooltip::Position::Bottom,
        ));
    }
    toolbar_controls = toolbar_controls.push(
        heading_text(
            if hub.split {
                "Android Hub".to_owned()
            } else {
                title.clone()
            },
            if smooth { 16 } else { SECTION },
        )
        .width(Length::Fill),
    );
    let keyboard_focus = hub.input_focus.is_some() && hub.input_focus == hub.selected;
    #[cfg(any(windows, target_os = "macos"))]
    let keyboard_focus = if mirroring {
        hub.mirror.focused
    } else {
        keyboard_focus
    };
    if !hub.split && !hub.modal_open() && keyboard_focus {
        toolbar_controls = toolbar_controls.push(hint(
            icon(Icon::Keyboard),
            lang.tr("Đang nhận bàn phím"),
            iced::widget::tooltip::Position::Bottom,
        ));
    }
    if !mirroring && !hub.split && hub.running() {
        toolbar_controls = toolbar_controls.push(hint(
            icon_tool(Icon::Stop, Message::AskStop)
                .style(quiet)
                .on_press_maybe(available.then_some(Message::AskStop)),
            &localized_format!(lang, "Dừng {}…", "Stop {}…", title),
            iced::widget::tooltip::Position::Bottom,
        ));
    }
    #[cfg(any(windows, target_os = "macos"))]
    if !hub.split && hub.mirror.active.is_some() {
        toolbar_controls = toolbar_controls.push(phones::stop(hub));
    }
    if !hub.workspace_focus {
        let modes = row![
            hint(
                button(icons::selected_icon(Icon::SingleView, !hub.split))
                    .padding(if smooth { 5 } else { 8 })
                    .on_press(Message::SetSplit(false))
                    .style(if !hub.split { mode_selected } else { quiet }),
                lang.tr("Đơn"),
                iced::widget::tooltip::Position::Bottom
            ),
            hint(
                button(icons::selected_icon(Icon::SplitView, hub.split))
                    .padding(if smooth { 5 } else { 8 })
                    .on_press(Message::SetSplit(true))
                    .style(if hub.split { mode_selected } else { quiet }),
                lang.tr("Chia đôi"),
                iced::widget::tooltip::Position::Bottom
            )
        ]
        .spacing(3);
        toolbar_controls = if smooth {
            toolbar_controls
                .push(container(modes).padding(3).style(smooth::segment))
                .push(Space::with_width(4))
        } else {
            toolbar_controls.push(modes)
        };
    }
    if !hub.workspace_focus {
        toolbar_controls = toolbar_controls.push(hint(
            button(
                row![icon(Icon::History)]
                    .push_maybe(
                        hub.history_unread
                            .then(|| text("•").size(BODY).style(accent_text)),
                    )
                    .spacing(2)
                    .align_y(Alignment::Center),
            )
            .padding(8)
            .style(if hub.history_open && smooth {
                selected_option
            } else if hub.history_open {
                pill
            } else {
                quiet
            })
            .on_press(Message::OpenHistory),
            lang.tr("Lịch sử"),
            iced::widget::tooltip::Position::Bottom,
        ));
    }
    if !hub.workspace_focus {
        toolbar_controls = toolbar_controls.push(hint(
            icon_tool(Icon::Settings, Message::ToggleSettings).style(
                if hub.settings_open && smooth {
                    selected_option
                } else if hub.settings_open {
                    pill
                } else {
                    quiet
                },
            ),
            lang.tr("Cấu hình"),
            iced::widget::tooltip::Position::Bottom,
        ));
    }
    toolbar_controls = toolbar_controls.push(hint(
        button(icons::selected_icon(Icon::Focus, hub.workspace_focus))
            .padding(8)
            .on_press(Message::ToggleWorkspaceFocus)
            .style(if hub.workspace_focus {
                mode_selected
            } else {
                quiet
            }),
        lang.tr(if hub.workspace_focus {
            "Thoát chế độ tập trung"
        } else {
            "Chế độ tập trung"
        }),
        iced::widget::tooltip::Position::Bottom,
    ));
    let toolbar = container(toolbar_controls).padding([10, 16]);

    let stage = workspace::view(hub, labels);
    let stage = if gundam::enabled(hub) && !hub.workspace_focus {
        gundam::deck(stage)
    } else {
        stage
    };
    let stage = if smooth {
        smooth::stage(hub, mirroring, stage)
    } else {
        stage
    };
    let mut workspace = row![stage].spacing(if smooth { 10 } else { 0 });
    if !hub.workspace_focus {
        if hub.history_open {
            workspace = workspace.push(feedback::history(hub));
        } else if hub.preferences_open {
            workspace = workspace.push(preferences::view(hub));
        } else if hub.sdk_open {
            workspace = workspace.push(sdk::view(hub));
        } else if hub.storage_open {
            workspace = workspace.push(storage_usage(hub));
        } else if hub.removed_open {
            workspace = workspace.push(removed_devices(hub));
        } else if hub.settings_open {
            #[cfg(any(windows, target_os = "macos"))]
            let panel = match hub.usb_phone() {
                Some(p) => phones::settings(hub, p),
                None => settings::view(hub),
            };
            #[cfg(not(any(windows, target_os = "macos")))]
            let panel = settings::view(hub);
            workspace = workspace.push(panel);
        }
    }
    let divider: Element<'_, Message> = if smooth {
        Space::with_height(1).into()
    } else if gundam::enabled(hub) {
        gundam::divider()
    } else {
        horizontal_rule(1).into()
    };
    let mut content = column![toolbar, divider];
    // Keep actionable/background progress visible, without a permanent Ready footer.
    if let Some(control) = &hub.apk_transfer
        && !hub.modal_open()
    {
        use android_hub_infrastructure::ApkStage;
        let progress = match control.stage() {
            ApkStage::Uploading(percent) => row![
                text(localized_format!(
                    lang,
                    "Đang gửi APK · {}%",
                    "Uploading APK · {}%",
                    percent
                ))
                .size(CAPTION),
                iced::widget::progress_bar(0.0..=100.0, percent as f32).height(6),
                iced::widget::button(text(lang.tr("Hủy")).size(CAPTION))
                    .on_press(Message::CancelApkTransfer(hub.command_epoch))
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            ApkStage::Installing => row![text(lang.tr("Đang cài APK…")).size(CAPTION)],
            ApkStage::Cancelled => row![text(lang.tr("Đang hủy…")).size(CAPTION)],
        };
        content = content.push(container(progress).padding([6, 16]));
    } else if hub.stale || (hub.busy && hub.lifecycle_action.is_none() && !hub.modal_open()) {
        content = content.push(
            container(
                text(lang.diagnostic(if hub.stale {
                    "Chưa đọc được trạng thái máy"
                } else {
                    &hub.notice
                }))
                .size(CAPTION)
                .style(secondary_text),
            )
            .padding([6, 16]),
        );
    }
    content = content.push(workspace.height(Length::Fill));
    if !mirroring && !hub.workspace_focus && (hub.selected.is_some() || hub.logs.open) {
        // Smooth already outlines each device pane, including its lower corners.
        if !smooth {
            content = content.push(horizontal_rule(1));
        }
        if smooth {
            content = content.push(Space::with_height(8));
        }
        content = content.push(logs::view(hub));
    }
    let mut layout = row![];
    if let Some(sidebar) = sidebar {
        layout = if gundam::enabled(hub) {
            layout.push(iced::widget::themer(gundam::navy(), sidebar))
        } else {
            layout.push(sidebar)
        };
    }
    let main = container(content).width(Length::Fill).height(Length::Fill);
    let base = if let crate::appearance::Preference::Glass(preset) = hub.appearance {
        let main = main.padding(iced::Padding::ZERO.left(10).right(10).bottom(10));
        smooth::backdrop(preset, layout.push(main).height(Length::Fill).into())
    } else {
        layout
            .push(main.style(|theme| surface(theme, Surface::Base, 0.)))
            .height(Length::Fill)
            .into()
    };
    feedback::layers(hub, base)
}

fn device_version(hub: &Hub, id: Option<&str>) -> String {
    if let Some(profile) =
        id.and_then(|id| hub.state.as_ref()?.profiles.iter().find(|p| p.id == id))
    {
        if let Some(image) = &profile.image {
            return format!(
                "{} · API {} · r{}.{}.{}",
                image.version,
                image.version.api(),
                image.revision[0],
                image.revision[1],
                image.revision[2]
            );
        }
        return hub
            .language
            .tr("Chưa xác định image máy cũ. Kiểm tra SDK và mở lại Hub.")
            .into();
    }
    match id.and_then(|id| {
        hub.state
            .as_ref()?
            .android_versions
            .get(id)
            .map(String::as_str)
    }) {
        Some(version) => format!("{version} · {}", hub.language.tr("Image đã cấu hình")),
        None => hub.language.tr("Chưa xác định phiên bản Android").into(),
    }
}

fn profile_summary(p: &android_hub_domain::Profile) -> String {
    format!(
        "{} MiB RAM · {} CPU\n{} × {} · {} FPS",
        p.ram_mb, p.cpus, p.width, p.height, p.fps
    )
}

fn compact_device_version(hub: &Hub, id: Option<&str>) -> String {
    id.and_then(|id| hub.state.as_ref()?.android_versions.get(id))
        .map(|version| version.split(" · ").next().unwrap_or(version).to_owned())
        .unwrap_or_else(|| hub.language.tr("Chưa xác định phiên bản Android").into())
}
