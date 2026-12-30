//! Device cards keep their order independently of display-session storage.
use super::*;
use crate::app::{
    screen,
    workspace::{
        CARD_GAP, DEVICE_HEADER_HEIGHT, FRAME, NavigationLayout, RETRY_HEIGHT, SLOT_GAP,
        STAGE_PADDING, screen_size, split_header_width,
    },
};
use android_hub_infrastructure::display::{Input, VolumeKey};
use iced::{
    Size,
    widget::{column, responsive, svg, tooltip},
};

#[derive(Clone, PartialEq, Eq)]
struct DeviceChoice {
    id: String,
    label: String,
}
impl std::fmt::Display for DeviceChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

fn launch_button(hub: &Hub, label: &str, action: Message, width: f32) -> Element<'static, Message> {
    let enabled = !hub.busy && !hub.stale;
    if gundam::enabled(hub) && width >= gundam::LAUNCH_WIDTH {
        gundam::launch(label, action, enabled)
    } else {
        tool(label, action.clone())
            .style(primary)
            .on_press_maybe(enabled.then_some(action))
            .into()
    }
}

pub(super) fn view<'a>(hub: &'a Hub, labels: DeviceLabels<'a>) -> Element<'a, Message> {
    responsive(move |size| {
        let lang = hub.language;
        let columns = if hub.split { 2. } else { 1. };
        let slot_size = Size::new(
            ((size.width - STAGE_PADDING * 2. - SLOT_GAP * (columns - 1.)) / columns).max(1.),
            (size.height - STAGE_PADDING * 2.).max(1.),
        );
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(phone) = hub.usb_phone() {
            let mut cards = row![phones::card(hub, phone, slot_size)]
                .spacing(SLOT_GAP)
                .align_y(Alignment::Center);
            if hub.split {
                if hub.state.as_ref().is_some_and(|s| s.profiles.is_empty()) {
                    cards = cards.push(
                        container(
                            column![
                                muted(lang.tr("Chưa có máy ảo")),
                                launch_button(
                                    hub,
                                    lang.tr("Tạo máy Android"),
                                    Message::Create,
                                    slot_size.width
                                )
                            ]
                            .spacing(12)
                            .align_x(Alignment::Center),
                        )
                        .center_x(slot_size.width)
                        .center_y(slot_size.height),
                    );
                } else {
                    cards = cards.push(card(
                        hub,
                        &labels,
                        hub.slots.active,
                        hub.selected.as_deref(),
                        slot_size,
                    ));
                }
            }
            return container(cards).padding(STAGE_PADDING).into();
        }
        if hub.state.as_ref().is_none_or(|s| s.profiles.is_empty()) {
            return container(
                column![]
                    .push_maybe(
                        (gundam::enabled(hub) && size.height >= 300.).then(|| gundam::crest(160.)),
                    )
                    .push_maybe(
                        (smooth::enabled(hub) && size.height >= 290. && size.width >= 210.)
                            .then(smooth::empty_device),
                    )
                    .push(heading_text(lang.tr("Chưa có máy Android"), DIALOG_TITLE))
                    .push(
                        muted(lang.tr(if smooth::enabled(hub) {
                            "Chọn cấu hình và phiên bản Android cho máy ảo."
                        } else {
                            "Tạo máy đầu tiên để bắt đầu."
                        }))
                        .center(),
                    )
                    .push(launch_button(
                        hub,
                        lang.tr("Tạo máy Android"),
                        Message::Create,
                        size.width,
                    ))
                    .spacing(16)
                    .align_x(Alignment::Center),
            )
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into();
        }
        let mut cards = row![].spacing(SLOT_GAP).align_y(Alignment::Center);
        if hub.split {
            for (slot, id) in hub.slots.ids.iter().enumerate() {
                cards = cards.push(card(hub, &labels, slot, id.as_deref(), slot_size));
            }
        } else {
            cards = cards.push(card(
                hub,
                &labels,
                hub.slots.active,
                hub.selected.as_deref(),
                slot_size,
            ));
        }
        scroll::both(container(cards).padding(STAGE_PADDING)).into()
    })
    .into()
}

fn card<'a>(
    hub: &'a Hub,
    labels: &DeviceLabels<'_>,
    slot: usize,
    id: Option<&str>,
    size: Size,
) -> Element<'a, Message> {
    let lang = hub.language;
    let available = !hub.busy && !hub.stale;
    let profile = hub
        .state
        .as_ref()
        .and_then(|s| s.profiles.iter().find(|p| Some(p.id.as_str()) == id));
    let running = id.is_some_and(|id| {
        hub.state
            .as_ref()
            .and_then(|s| s.runtime.get(id))
            .is_some_and(|r| r.pid.is_some())
    });
    let stopping = hub
        .lifecycle_action
        .as_ref()
        .is_some_and(|action| Some(action.id.as_str()) == id && !action.starting);
    let focused = !hub.modal_open() && id.is_some_and(|id| hub.input_focus.as_deref() == Some(id));
    let d = id.and_then(|id| hub.displays.get(id));
    let dims = d
        .filter(|d| d.image.is_some())
        .map(|d| d.size)
        .or_else(|| profile.map(|p| (p.width, p.height)))
        .unwrap_or((720, 1280));
    let retry_error = id
        .and_then(|id| hub.boot_checks.get(id))
        .and_then(|check| check.failure());
    let nav = NavigationLayout::new(size.width);
    let chrome = if running { nav.height() + CARD_GAP } else { 0. }
        + if hub.split {
            DEVICE_HEADER_HEIGHT + CARD_GAP
        } else {
            0.
        }
        + if retry_error.is_some() {
            RETRY_HEIGHT + CARD_GAP
        } else {
            0.
        };
    let fit = screen_size(
        size,
        dims,
        hub.host_display.map_or(1., |display| display.scale),
        chrome,
    );
    // Keep the device centered when its slot is wider than a portrait frame.
    let device_width = if d.is_some_and(|d| d.image.is_some()) {
        fit.width + FRAME
    } else {
        fit.width.max(160.).min(size.width)
    };
    let header_width = split_header_width(device_width, size.width);
    let mut content = column![].spacing(CARD_GAP).align_x(Alignment::Center);
    if hub.split {
        let empty = smooth::enabled(hub) && profile.is_none();
        let picker_width = if empty {
            (size.width - 24.).clamp(1., 208.)
        } else {
            (header_width - 80.).clamp(64., 220.).min(header_width)
        };
        let selector: Element<'_, Message> = if hub.busy {
            text(
                profile
                    .map(|p| labels.label(p))
                    .unwrap_or_else(|| lang.tr("Chọn máy").to_owned()),
            )
            .size(BODY)
            .width(picker_width)
            .into()
        } else {
            let choices = hub
                .state
                .as_ref()
                .map(|s| {
                    s.profiles
                        .iter()
                        .map(|p| DeviceChoice {
                            id: p.id.clone(),
                            label: if Some(p.id.as_str()) == id {
                                format!("✓ {}", labels.label(p))
                            } else {
                                labels.label(p)
                            },
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let picked = choices.iter().find(|p| Some(p.id.as_str()) == id).cloned();
            let picker = pick_list(choices, picked, move |choice| {
                Message::PickSlot(slot, choice.id)
            })
            .placeholder(lang.tr("Chọn máy"))
            .text_size(LABEL)
            .width(picker_width);
            if empty {
                picker.padding([10, 12]).into()
            } else {
                picker.compact().padding([6, 8]).into()
            }
        };
        if empty {
            let position = slot + 1;
            #[cfg(any(windows, target_os = "macos"))]
            let position = if hub.usb_phone().is_some() {
                2
            } else {
                position
            };
            return container(
                column![
                    icons::colored_icon(Icon::Device, |_| smooth::MUTED),
                    weighted_text(
                        localized_format!(lang, "Màn hình {}", "Screen {}", position),
                        BODY,
                        iced::font::Weight::Semibold
                    ),
                    selector,
                ]
                .align_x(Alignment::Center)
                .spacing(12),
            )
            .center_x(size.width)
            .center_y(size.height)
            .into();
        }
        // Tooltips must not wrap the picker: their overlay can obscure its menu.
        let mut header = row![selector, Space::with_width(Length::Fill)]
            .spacing(8)
            .align_y(Alignment::Center);
        if focused {
            header = header.push(hint(
                icon(Icon::Keyboard),
                lang.tr("Đang nhận bàn phím"),
                tooltip::Position::Top,
            ));
        }
        if running && let Some(p) = profile {
            header = header.push(hint(
                icon_tool(Icon::Stop, Message::AskStopDevice(p.id.clone()))
                    .style(quiet)
                    .on_press_maybe(available.then(|| Message::AskStopDevice(p.id.clone()))),
                &localized_format!(lang, "Dừng {}…", "Stop {}…", p.name),
                tooltip::Position::Bottom,
            ));
        }
        content = content.push(
            container(header)
                .width(header_width)
                .height(DEVICE_HEADER_HEIGHT)
                .align_y(Alignment::Center)
                .padding([3, 0]),
        );
    }
    let Some(p) = profile else {
        return container(content.push(muted(lang.tr("Chọn máy để hiển thị."))))
            .width(size.width)
            .center_y(size.height)
            .into();
    };
    if stopping {
        content = content.push(waiting_screen(
            lang.tr("Đang dừng…"),
            true,
            device_width,
            fit.height,
        ));
    } else if let Some(d) = d {
        if let Some(handle) = &d.image {
            let generation = if hub.modal_open() {
                None
            } else {
                d.session.input_generation()
            };
            let display: Element<'_, Message> = container(screen::display(
                screen::Screen {
                    focused,
                    epoch: hub.input_epoch,
                    generation,
                    id: &p.id,
                    image: handle,
                    width: p.width,
                    height: p.height,
                    rotation: d.rotation,
                },
                fit.width,
                fit.height,
            ))
            .style(move |theme| crate::app::screen::focus_ring(theme, focused, fit))
            .into();
            content = content.push(if let Some(error) = &d.error {
                hint(display, &lang.diagnostic(error), tooltip::Position::Top).into()
            } else {
                display
            });
        } else {
            let label = if retry_error.is_some() {
                "Chưa xác minh được Android"
            } else if d.received_frame {
                "Đang kết nối lại…"
            } else {
                "Đang mở Android…"
            };
            let waiting = waiting_screen(
                lang.tr(label),
                retry_error.is_none(),
                device_width,
                fit.height,
            );
            content = content.push(if let Some(error) = &d.error {
                hint(waiting, &lang.diagnostic(error), tooltip::Position::Top).into()
            } else {
                waiting
            });
        }
    } else if running
        || hub
            .lifecycle_action
            .as_ref()
            .is_some_and(|action| action.id == p.id && action.starting)
    {
        content = content.push(waiting_screen(
            lang.tr("Đang mở Android…"),
            true,
            device_width,
            fit.height,
        ));
    } else {
        let label = lang.tr(if hub.busy {
            "Đang xử lý…"
        } else {
            "Khởi động"
        });
        const PADDING: f32 = 16.;
        let error = hub.lifecycle_errors.get(&p.id);
        let show_art = gundam::enabled(hub) && error.is_none();
        let show_deck = show_art && !hub.split && !hub.workspace_focus;
        let launch = launch_button(
            hub,
            label,
            Message::StartDevice(p.id.clone()),
            device_width - 2. * PADDING,
        );
        content = content.push(
            container(
                column![]
                    .push_maybe(
                        (show_art && fit.height >= 244.)
                            .then(|| gundam::crest((device_width - 40.).clamp(80., 160.))),
                    )
                    .push_maybe(error.map(|error| {
                        let message = text(lang.diagnostic(error))
                            .size(BODY)
                            .align_x(Alignment::Center)
                            .style(error_text);
                        if smooth::enabled(hub) {
                            Element::from(
                                container(message).padding(10).style(smooth::error_notice),
                            )
                        } else {
                            message.into()
                        }
                    }))
                    .push(launch)
                    .spacing(16)
                    .align_x(Alignment::Center),
            )
            .padding(PADDING)
            .center_x(device_width)
            .center_y(fit.height.max(140.))
            .style(move |theme| {
                if show_deck {
                    container::Style::default()
                } else {
                    surface(theme, Surface::Panel, 18.)
                }
            }),
        );
    }
    let generation = d
        .filter(|d| d.image.is_some() && d.error.is_none())
        .filter(|_| !hub.modal_open() && !stopping)
        .and_then(|d| d.session.input_generation());
    if running {
        let control = |input| {
            generation.map(|g| Message::DeviceInput(p.id.clone(), hub.input_epoch, Some(g), input))
        };
        #[cfg(any(windows, target_os = "macos"))]
        let capture = d
            .filter(|d| d.image.is_some())
            .map(|d| Message::UsbTool(crate::app::mirror::Tool::Emulator(p.id.clone(), d.pid)));
        #[cfg(not(any(windows, target_os = "macos")))]
        let capture = None;
        content = content.push(navigation(
            lang,
            nav,
            Actions {
                back: control(Input::Key("GoBack".into())),
                home: control(Input::Key("GoHome".into())),
                recent: control(Input::Key("AppSwitch".into())),
                rotate: control(Input::Rotate),
                clipboard: (available && generation.is_some())
                    .then(|| Message::SendClipboard(p.id.clone())),
                install: available.then(|| Message::PickApk(p.id.clone())),
                quieter: control(Input::Volume(VolumeKey::Down)),
                louder: control(Input::Volume(VolumeKey::Up)),
                mute: control(Input::Volume(VolumeKey::ToggleMute)),
                capture,
            },
        ));
    }
    if let Some(error) = retry_error {
        content = content.push(
            container(hint(
                tool(lang.tr("Kiểm tra lại"), Message::RetryBoot(p.id.clone())),
                &lang.diagnostic(error),
                tooltip::Position::Top,
            ))
            .height(RETRY_HEIGHT)
            .align_y(Alignment::Center),
        );
    }
    let card = container(content)
        .center_x(size.width)
        .height(size.height)
        .align_y(Alignment::Center);
    if gundam::enabled(hub)
        && !hub.workspace_focus
        && !hub.split
        && !stopping
        && d.is_some_and(|display| display.image.is_some())
        && let Some(marks) = gundam::watermarks(size.width, device_width)
    {
        return iced::widget::stack![marks, card]
            .width(size.width)
            .height(size.height)
            .into();
    }
    card.into()
}

pub(super) struct Actions {
    pub back: Option<Message>,
    pub home: Option<Message>,
    pub recent: Option<Message>,
    pub rotate: Option<Message>,
    pub clipboard: Option<Message>,
    pub install: Option<Message>,
    pub quieter: Option<Message>,
    pub louder: Option<Message>,
    pub mute: Option<Message>,
    pub capture: Option<Message>,
}

pub(super) fn navigation(
    lang: Language,
    nav: NavigationLayout,
    a: Actions,
) -> Element<'static, Message> {
    let nav = &nav;
    let actions = |first_row| {
        move |symbol, label: &'static str, message: Option<Message>| {
            hint(
                button(
                    container(icons::enabled_icon(symbol, message.is_some()))
                        .center_x(20)
                        .center_y(20),
                )
                .padding([8., nav.padding])
                .style(quiet)
                .on_press_maybe(message),
                lang.tr(label),
                nav.hints,
            )
            .gap(nav.hint_gap(first_row))
        }
    };
    let divider = || {
        container(iced::widget::vertical_rule(1))
            .height(18)
            .padding([0, 4])
    };
    let action = actions(true);
    let controls = row![
        action(Icon::Back, "Quay lại", a.back),
        action(Icon::Home, "Màn hình chính", a.home),
        action(Icon::Recent, "Ứng dụng gần đây", a.recent),
        divider(),
        action(Icon::Rotate, "Xoay thiết bị", a.rotate),
        action(Icon::Clipboard, "Chép vào Android", a.clipboard),
        action(Icon::InstallApk, "Cài APK…", a.install),
    ]
    .spacing(2)
    .align_y(Alignment::Center);
    let action = actions(false);
    let volume = row![
        action(Icon::Camera, "Chụp màn hình", a.capture),
        action(Icon::VolumeDown, "Giảm âm lượng", a.quieter),
        action(Icon::VolumeUp, "Tăng âm lượng", a.louder),
        action(Icon::VolumeMute, "Tắt/bật tiếng", a.mute)
    ]
    .spacing(2)
    .align_y(Alignment::Center);
    let bar: Element<'_, Message> = if nav.stacked {
        column![controls, volume]
            .spacing(2)
            .align_x(Alignment::Center)
            .into()
    } else {
        row![controls, divider(), volume]
            .spacing(2)
            .align_y(Alignment::Center)
            .into()
    };
    let panel = container(bar)
        .padding(4)
        .height(nav.bar_height())
        .style(|theme| surface(theme, Surface::Panel, CONTROL_RADIUS));
    container(panel).height(nav.height()).into()
}

pub(super) fn waiting_screen(
    label: &str,
    animate: bool,
    width: f32,
    height: f32,
) -> Element<'_, Message> {
    let mut status = column![].spacing(12).align_x(Alignment::Center);
    if animate {
        status = status.push(spinner());
    }
    status = status.push(
        text(label)
            .size(BODY)
            .style(secondary_text)
            .width(Length::Fill)
            .align_x(Alignment::Center),
    );
    container(status)
        .padding(16)
        .center_x(width)
        .center_y(height.max(140.))
        .style(|theme| {
            if crate::appearance::is_smooth(theme) {
                smooth::waiting(theme)
            } else {
                container::Style::default()
            }
        })
        .into()
}

// Rotate the vector before rasterization. Iced samples rotated SVG textures
// with nearest filtering, which would reintroduce jagged edges.
fn spinner() -> Element<'static, Message> {
    use std::sync::OnceLock;
    use std::time::Instant;

    const FRAMES: usize = 25;
    static START: OnceLock<Instant> = OnceLock::new();
    static ARCS: OnceLock<[svg::Handle; FRAMES]> = OnceLock::new();

    let arcs = ARCS.get_or_init(|| {
        std::array::from_fn(|i| {
            let angle = i as f32 * 360. / FRAMES as f32;
            let source = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24">
                <path transform="rotate({angle} 12 12)" d="M21 12 A9 9 0 1 1 12 3"
                    fill="none" stroke="black" stroke-width="2" stroke-linecap="round"/>
                </svg>"#
            );
            svg::Handle::from_memory(source.into_bytes())
        })
    });
    let phase = START.get_or_init(Instant::now).elapsed().subsec_millis() as usize;
    svg(arcs[phase * FRAMES / 1000].clone())
        .width(24)
        .height(24)
        .style(|theme: &Theme, _| svg::Style {
            color: Some(theme.palette().primary),
        })
        .into()
}
