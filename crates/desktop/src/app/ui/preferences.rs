use super::*;
use crate::appearance::Preference;
use iced::widget::column;

fn destination(label: &str, message: Message, enabled: bool) -> Element<'static, Message> {
    button(
        row![
            text(label.to_owned()).size(BODY).width(Length::Fill),
            text("›").size(16).style(secondary_text)
        ]
        .align_y(Alignment::Center),
    )
    .padding([8, 12])
    .width(Length::Fill)
    .style(quiet)
    .on_press_maybe(enabled.then_some(message))
    .into()
}

fn option(label: &str, message: Message, selected: bool) -> Element<'static, Message> {
    button(row![
        text(if selected { "✓" } else { "" }).size(LABEL).width(16),
        text(label.to_owned()).size(LABEL),
    ])
    .padding([8, 8])
    .style(if selected { selected_option } else { quiet })
    .on_press(message)
    .into()
}

pub(super) fn view(hub: &Hub) -> Element<'_, Message> {
    let lang = hub.language;
    let mut themes = row![].spacing(4);
    for preference in Preference::ALL {
        themes = themes.push(option(
            lang.tr(preference.label()),
            Message::SetAppearance(preference),
            hub.appearance == preference,
        ));
    }
    let mut content = column![
        section(
            lang.tr("Ngôn ngữ"),
            row![
                option(
                    "Tiếng Việt",
                    Message::SetLanguage(Language::Vi),
                    lang == Language::Vi
                ),
                option(
                    "English",
                    Message::SetLanguage(Language::En),
                    lang == Language::En
                ),
            ]
            .spacing(4)
        ),
        section(lang.tr("Giao diện"), themes),
        horizontal_rule(1),
        column![
            destination(lang.tr("Thiết lập SDK"), Message::OpenSdk, !hub.busy),
            destination(
                lang.tr("Dung lượng dữ liệu"),
                Message::MeasureStorage,
                !hub.busy && !hub.stale && !hub.storage_loading
            ),
            destination(
                lang.tr("Máy đã lưu trữ"),
                Message::OpenRemoved,
                !hub.busy && !hub.stale
            )
        ]
        .spacing(4),
        settings::disclosure(
            lang.tr("Phím tắt Hub"),
            hub.shortcuts_open,
            Message::ToggleShortcuts
        ),
    ]
    .spacing(14);
    if hub.shortcuts_open {
        content = content.push(column![
            text(lang.tr("⌘, Cài đặt Hub · ⌘F Tìm máy
⌘N Tạo máy · ⌘1/2 Số máy
⌘B Danh sách")).size(CAPTION).style(secondary_text),
            text(lang.tr("Tab/Shift-Tab: chuyển control · Enter/Space: chọn · ↑/↓: đổi giá trị. Từ Android, dùng ⌘F để quay lại Hub."))
                .size(CAPTION).style(secondary_text),
        ].spacing(10));
    }
    content = content.push(horizontal_rule(1)).push(
        tool(lang.tr("Gỡ cài đặt Android Hub…"), Message::OpenUninstall)
            .width(Length::Fill)
            .style(quiet)
            .on_press_maybe((!hub.busy && !hub.stale).then_some(Message::OpenUninstall)),
    );
    side_panel(
        panel_header(
            lang.tr("Cài đặt Hub"),
            close_button(lang, Message::ClosePreferences),
        ),
        content,
        320.,
    )
}
