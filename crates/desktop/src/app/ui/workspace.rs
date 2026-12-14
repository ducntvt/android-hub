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
    widget::{canvas, column, responsive, tooltip},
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

pub(super) fn view(hub: &Hub) -> Element<'_, Message> {
    responsive(move |size| {
        let lang = hub.language;
        if hub.state.as_ref().is_none_or(|s| s.profiles.is_empty()) {
            return container(
                column![
                    text(lang.tr("Chưa có máy Android")).size(24),
                    muted(lang.tr("Tạo máy để bắt đầu sử dụng Android trong Hub.")),
                    tool(lang.tr("Tạo máy Android"), Message::Create)
                        .style(primary)
                        .on_press_maybe((!hub.busy && !hub.stale).then_some(Message::Create))
                ]
                .spacing(16)
                .align_x(Alignment::Center),
            )
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into();
        }
        let columns = if hub.split { 2. } else { 1. };
        let slot_size = Size::new(
            ((size.width - STAGE_PADDING * 2. - SLOT_GAP * (columns - 1.)) / columns).max(1.),
            (size.height - STAGE_PADDING * 2.).max(1.),
        );
        let mut cards = row![].spacing(SLOT_GAP).align_y(Alignment::Center);
        if hub.split {
            for (slot, id) in hub.slots.ids.iter().enumerate() {
                cards = cards.push(card(hub, slot, id.as_deref(), slot_size));
            }
        } else {
            cards = cards.push(card(
                hub,
                hub.slots.active,
                hub.selected.as_deref(),
                slot_size,
            ));
        }
        scroll::both(container(cards).padding(STAGE_PADDING)).into()
    })
    .into()
}

fn card<'a>(hub: &'a Hub, slot: usize, id: Option<&str>, size: Size) -> Element<'a, Message> {
    let lang = hub.language;
    let available = !hub.busy && !hub.stale;
    let profile = hub
        .state
        .as_ref()
        .and_then(|s| s.profiles.iter().find(|p| Some(p.id.as_str()) == id));
    let choices = hub
        .state
        .as_ref()
        .map(|s| {
            s.profiles
                .iter()
                .map(|p| DeviceChoice {
                    id: p.id.clone(),
                    label: if Some(p.id.as_str()) == id {
                        format!("✓ {}", p.name)
                    } else {
                        p.name.clone()
                    },
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let picked = choices.iter().find(|p| Some(p.id.as_str()) == id).cloned();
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
        let picker_width = (header_width - 80.).clamp(64., 220.).min(header_width);
        let selector: Element<'_, Message> = if hub.busy {
            text(
                profile
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| lang.tr("Chọn máy").to_owned()),
            )
            .size(BODY)
            .width(picker_width)
            .into()
        } else {
            pick_list(choices, picked, move |choice| {
                Message::PickSlot(slot, choice.id)
            })
            .placeholder(lang.tr("Chọn máy"))
            .compact()
            .text_size(13)
            .padding([6, 8])
            .width(picker_width)
            .into()
        };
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
        return container(content.push(muted(lang.tr("Chọn một máy để hiển thị tại đây."))))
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
            let display: Element<'_, Message> = container(
                canvas(screen::Screen {
                    focused,
                    epoch: hub.input_epoch,
                    generation,
                    id: &p.id,
                    image: handle,
                    width: p.width,
                    height: p.height,
                    rotation: d.rotation,
                })
                .width(fit.width)
                .height(fit.height),
            )
            .padding(7)
            .style(move |theme| {
                // The guest framebuffer has square corners. Keep its bezel
                // square too, without masking pixels or adding per-frame work.
                let mut style = surface(theme, Surface::Device, 0.);
                style.border.color = if focused {
                    theme.palette().primary
                } else {
                    Color::TRANSPARENT
                };
                style.border.width = 2.;
                style
            })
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
                "Đang khởi động Android…"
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
            lang.tr("Đang khởi động Android…"),
            true,
            device_width,
            fit.height,
        ));
    } else {
        content = content.push(
            container(
                column![]
                    .push_maybe(hub.lifecycle_errors.get(&p.id).map(|error| {
                        text(lang.diagnostic(error))
                            .size(BODY)
                            .align_x(Alignment::Center)
                            .style(error_text)
                    }))
                    .push(
                        tool(
                            if hub.busy {
                                lang.tr("Đang xử lý…")
                            } else {
                                lang.tr("Khởi động")
                            },
                            Message::StartDevice(p.id.clone()),
                        )
                        .style(primary)
                        .on_press_maybe(
                            (available && !running).then(|| Message::StartDevice(p.id.clone())),
                        ),
                    )
                    .spacing(16)
                    .align_x(Alignment::Center),
            )
            .padding(16)
            .center_x(device_width)
            .center_y(fit.height.max(140.))
            .style(|theme| surface(theme, Surface::Panel, 18.)),
        );
    }
    let generation = d
        .filter(|d| d.image.is_some() && d.error.is_none())
        .filter(|_| !hub.modal_open() && !stopping)
        .and_then(|d| d.session.input_generation());
    let can_install = available && hub.apk_targets().iter().any(|target| target.id == p.id);
    let action = |symbol, label: &'static str, message: Message, enabled: bool| {
        hint(
            button(
                container(icons::enabled_icon(symbol, enabled))
                    .center_x(20)
                    .center_y(20),
            )
            .padding([8., nav.padding])
            .style(quiet)
            .on_press_maybe(enabled.then_some(message)),
            lang.tr(label),
            tooltip::Position::Top,
        )
    };
    let control = |symbol, label, input| {
        action(
            symbol,
            label,
            Message::DeviceInput(p.id.clone(), hub.input_epoch, generation, input),
            generation.is_some(),
        )
    };
    if running {
        let controls = row![
            control(Icon::Back, "Quay lại", Input::Key("GoBack".into())),
            control(Icon::Home, "Màn hình chính", Input::Key("GoHome".into())),
            control(
                Icon::Recent,
                "Ứng dụng gần đây",
                Input::Key("AppSwitch".into())
            ),
            container(iced::widget::vertical_rule(1))
                .height(18)
                .padding([0, 4]),
            control(Icon::Rotate, "Xoay thiết bị", Input::Rotate),
            action(
                Icon::Clipboard,
                "Chép vào Android",
                Message::SendClipboard(p.id.clone()),
                available && generation.is_some()
            ),
            action(
                Icon::InstallApk,
                "Cài APK…",
                Message::PickApk(p.id.clone()),
                can_install
            ),
        ]
        .spacing(2)
        .align_y(Alignment::Center);
        let volume = row![
            control(
                Icon::VolumeDown,
                "Giảm âm lượng",
                Input::Volume(VolumeKey::Down)
            ),
            control(
                Icon::VolumeUp,
                "Tăng âm lượng",
                Input::Volume(VolumeKey::Up)
            ),
            control(
                Icon::VolumeMute,
                "Tắt/bật tiếng",
                Input::Volume(VolumeKey::ToggleMute)
            ),
        ]
        .spacing(2)
        .align_y(Alignment::Center);
        let bar: Element<'_, Message> = if nav.stacked {
            column![controls, volume]
                .spacing(2)
                .align_x(Alignment::Center)
                .into()
        } else {
            row![
                controls,
                container(iced::widget::vertical_rule(1))
                    .height(18)
                    .padding([0, 4]),
                volume
            ]
            .spacing(2)
            .align_y(Alignment::Center)
            .into()
        };
        content = content.push(
            container(bar)
                .padding(4)
                .height(nav.height())
                .style(|theme| surface(theme, Surface::Raised, 14.)),
        );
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
    container(content)
        .center_x(size.width)
        .height(size.height)
        .align_y(Alignment::Center)
        .into()
}

fn waiting_screen(label: &str, animate: bool, width: f32, height: f32) -> Element<'_, Message> {
    let mut status = column![].spacing(12).align_x(Alignment::Center);
    if animate {
        status = status.push(canvas(Spinner).width(24).height(24));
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
        .into()
}

struct Spinner;
struct SpinnerState(std::time::Instant);
impl Default for SpinnerState {
    fn default() -> Self {
        Self(std::time::Instant::now())
    }
}
impl canvas::Program<Message> for Spinner {
    type State = SpinnerState;

    fn draw(
        &self,
        state: &Self::State,
        renderer: &iced::Renderer,
        theme: &Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let angle = state.0.elapsed().as_secs_f32() * std::f32::consts::TAU;
        let arc = canvas::Path::new(|path| {
            path.arc(canvas::path::Arc {
                center: frame.center(),
                radius: 9.,
                start_angle: iced::Radians(angle),
                end_angle: iced::Radians(angle + std::f32::consts::TAU * 0.75),
            });
        });
        frame.stroke(
            &arc,
            canvas::Stroke::default()
                .with_width(2.)
                .with_color(theme.palette().primary),
        );
        vec![frame.into_geometry()]
    }
}
