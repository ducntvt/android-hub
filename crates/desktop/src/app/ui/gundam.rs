//! Cockpit accents are confined to Hub chrome, outside the Android viewport.
use super::*;
use iced::widget::{column, stack, svg};
use std::sync::OnceLock;

pub(super) fn enabled(hub: &Hub) -> bool {
    hub.appearance == crate::appearance::Preference::Gundam
}

static NAVY: OnceLock<Theme> = OnceLock::new();

pub(super) fn navy() -> Theme {
    NAVY.get_or_init(|| {
        Theme::custom(
            "Gundam sidebar".into(),
            iced::theme::Palette {
                background: iced::color!(0x0D1D37),
                text: iced::color!(0xF5F9FF),
                primary: iced::color!(0xFFCD38),
                success: iced::color!(0x57FFCA),
                danger: iced::color!(0xFF9A9A),
            },
        )
    })
    .clone()
}

pub(super) fn is_navy(theme: &Theme) -> bool {
    NAVY.get() == Some(theme)
}

fn art(bytes: &'static [u8]) -> svg::Svg<'static> {
    svg(svg::Handle::from_memory(bytes))
}

pub(super) fn crest(width: f32) -> svg::Svg<'static> {
    art(include_bytes!("../../../assets/gundam/crest.svg"))
        .width(width)
        .height(width * 240. / 256.)
}

pub(super) fn watermarks(width: f32, screen: f32) -> Option<Element<'static, Message>> {
    let margin = (width - screen) / 2.;
    if margin < 96. {
        return None;
    }
    let mark = || {
        container(crest((margin * 0.6).min(112.)).opacity(0.11))
            .center_x(margin)
            .center_y(Length::Fill)
    };
    Some(row![mark(), Space::with_width(screen), mark()].into())
}

pub(super) fn device_icon(ready: bool) -> Element<'static, Message> {
    let icon = icons::colored_icon(Icon::Device, move |theme| {
        if ready {
            theme.palette().success
        } else {
            theme.palette().primary
        }
    });
    let light = container(Space::new(10, 3)).style(move |theme: &Theme| {
        let color = if ready {
            theme.palette().success
        } else {
            iced::color!(0xFF5262)
        };
        container::Style {
            background: Some(color.into()),
            shadow: iced::Shadow {
                color: color.scale_alpha(if ready { 0.7 } else { 0. }),
                blur_radius: 6.,
                ..Default::default()
            },
            ..Default::default()
        }
    });
    column![icon, light]
        .spacing(3)
        .align_x(Alignment::Center)
        .into()
}

pub(super) fn identification() -> Element<'static, Message> {
    column![
        row![
            container(weighted_text("RX-78-2", 16, iced::font::Weight::Bold).color(Color::WHITE))
                .padding([4, 9])
                .style(|_| container::Style::default().background(iced::color!(0xC41E35))),
            Space::with_width(Length::Fill),
            text("E.F.S.F.  /  01")
                .font(iced::Font::MONOSPACE)
                .size(CAPTION)
                .color(iced::color!(0xB5CBE7)),
        ]
        .align_y(Alignment::Center),
        art(include_bytes!("../../../assets/gundam/vents.svg"))
            .width(218)
            .height(10),
    ]
    .spacing(9)
    .into()
}

pub(super) fn deck(stage: Element<'_, Message>) -> Element<'_, Message> {
    stack![
        art(include_bytes!("../../../assets/gundam/deck.svg"))
            .width(Length::Fill)
            .height(Length::Fill)
            .content_fit(iced::ContentFit::Cover),
        stage
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

pub(super) fn divider() -> Element<'static, Message> {
    let strip = |weight, color: Color| {
        container(Space::with_height(3))
            .width(Length::FillPortion(weight))
            .style(move |_| container::Style::default().background(color))
    };
    row![
        strip(2, iced::color!(0xD92338)),
        strip(1, iced::color!(0xFFCB32)),
        strip(19, iced::color!(0x163967))
    ]
    .into()
}

pub(super) const LAUNCH_WIDTH: f32 = 168.;

pub(super) fn launch(label: &str, message: Message, enabled: bool) -> Element<'static, Message> {
    let shape = art(include_bytes!("../../../assets/gundam/action.svg"))
        .width(LAUNCH_WIDTH)
        .height(40)
        .style(move |theme: &Theme, status| svg::Style {
            color: Some(if !enabled {
                iced::color!(0x526783)
            } else if matches!(status, svg::Status::Hovered) {
                iced::color!(0x09338D)
            } else {
                theme.palette().primary
            }),
        });
    button(stack![
        shape,
        container(
            weighted_text(label.to_owned(), LABEL, iced::font::Weight::Semibold)
                .color(Color::WHITE)
        )
        .center(Length::Fill)
    ])
    .padding(0)
    .style(|_, _| button_style::Style::default())
    .on_press_maybe(enabled.then_some(message))
    .into()
}
