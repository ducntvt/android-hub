use super::*;
use android_hub_infrastructure::LogSource;
use iced::widget::column;

// Inset the 8px hover surface inside the 12px glass card in both states.
const GLASS_INSET: u16 = 4;

pub(super) fn view(hub: &Hub) -> Element<'_, Message> {
    let panel = &hub.logs;
    let lang = hub.language;
    let glass = smooth::enabled(hub);
    let inset = if glass { GLASS_INSET } else { 8 };
    // Match the 36px close control when expanded. Keep the compact bar 34px tall.
    let vertical = match (glass, panel.open) {
        (true, true) => 8,
        (true, false) => 3,
        _ => 5,
    };
    let toggle = hint(
        button(
            row![icon(Icon::Terminal), text("Logs").size(LABEL)]
                .spacing(5)
                .align_y(Alignment::Center),
        )
        .padding([vertical, 8])
        .style(quiet)
        .on_press(Message::ToggleLogs),
        lang.tr("Nhật ký thiết bị"),
        iced::widget::tooltip::Position::Top,
    );
    if !panel.open {
        return container(toggle)
            .padding([if glass { inset } else { 2 }, inset])
            .width(Length::Fill)
            .style(region)
            .into();
    }
    let name = hub
        .state
        .as_ref()
        .and_then(|s| {
            s.profiles
                .iter()
                .find(|p| Some(&p.id) == hub.selected.as_ref())
        })
        .map(|p| p.name.as_str())
        .unwrap_or(lang.tr("Chọn máy"));
    let mut header = row![
        toggle,
        container(muted(name).wrapping(text::Wrapping::None))
            .width(Length::Fill)
            .clip(true)
    ]
    .spacing(5)
    .align_y(Alignment::Center);
    for (source, label) in [
        (LogSource::Engine, lang.tr("Máy ảo")),
        (LogSource::Crash, "Crash"),
        (LogSource::Logcat, "Logcat"),
    ] {
        header = header.push(
            tool(label, Message::LogSource(source))
                .padding([6, 10])
                .style(if panel.source == source {
                    primary
                } else {
                    quiet
                }),
        );
    }
    let enabled = panel.content.as_ref().is_some_and(|s| !s.is_empty());
    header = header
        .push(
            tool(
                lang.tr(if panel.paused {
                    "Tiếp tục"
                } else {
                    "Tạm dừng"
                }),
                Message::PauseLogs,
            )
            .padding([6, 10])
            .on_press_maybe(enabled.then_some(Message::PauseLogs)),
        )
        .push(
            tool(lang.tr("Sao chép"), Message::CopyLogs)
                .padding([6, 10])
                .on_press_maybe(enabled.then_some(Message::CopyLogs)),
        )
        .push(close_button(lang, Message::ToggleLogs));
    let value = match panel.content.as_deref() {
        Some("") if panel.source == LogSource::Crash => {
            lang.tr("Chưa có crash trong bộ đệm Android.")
        }
        Some("") => lang.tr("Chưa có log."),
        Some(value) => value,
        None if hub.selected.is_none() => lang.tr("Chọn máy để hiển thị."),
        None if panel.source != LogSource::Engine && !hub.running() => {
            lang.tr("Bật máy để đọc log Android.")
        }
        None if panel.failed => "",
        None => lang.tr("Đang đọc log…"),
    };
    let body = container(
        scroll::vertical(
            text(value)
                .font(iced::Font::MONOSPACE)
                .size(13)
                .wrapping(text::Wrapping::WordOrGlyph),
        )
        .anchor_bottom()
        .height(Length::Fill),
    )
    .padding([0, 8]);
    container(
        column![header]
            .push_maybe(
                (panel.failed && !panel.paused)
                    .then(|| muted(lang.tr("Không cập nhật được log. Đang thử lại…"))),
            )
            .push(body)
            .spacing(6),
    )
    .padding(iced::Padding {
        bottom: 8.,
        ..iced::Padding::new(inset as f32)
    })
    .height(210)
    .width(Length::Fill)
    .style(region)
    .into()
}

#[test]
fn logs_hover_follows_the_card_corners() {
    for preference in crate::appearance::Preference::ALL {
        if preference.is_glass() {
            let theme = preference.theme(true);
            let outer = region(&theme).border.radius.top_left;
            let inner = quiet(&theme, button_style::Status::Hovered)
                .border
                .radius
                .top_left;
            assert_eq!(outer - inner, f32::from(GLASS_INSET));
        }
    }
}
