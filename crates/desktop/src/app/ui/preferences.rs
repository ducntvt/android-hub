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
    let mark = if selected {
        icon(Icon::Check)
    } else {
        Space::with_width(14).into()
    };
    button(
        row![
            mark,
            text(label.to_owned())
                .size(LABEL)
                .shaping(text::Shaping::Advanced),
        ]
        .spacing(2)
        .align_y(Alignment::Center),
    )
    .padding([8, 8])
    .style(if selected { selected_option } else { quiet })
    .on_press(message)
    .into()
}

pub(super) fn view(hub: &Hub) -> Element<'_, Message> {
    let lang = hub.language;
    let shortcut = |s: &str| {
        lang.tr(s)
            .replace("⌘", if cfg!(windows) { "Ctrl+" } else { "⌘" })
    };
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
        section(lang.tr("Giao diện"), themes.wrap()),
        horizontal_rule(1),
        updates(hub, false),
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
            text(shortcut("⌘, Cài đặt Hub · ⌘F Tìm máy
⌘N Tạo máy · ⌘1/2 Số máy
⌘B Danh sách")).size(CAPTION).style(secondary_text),
            text(shortcut("Tab/Shift-Tab: chuyển control · Enter/Space: chọn · ↑/↓: đổi giá trị. Từ Android, dùng ⌘F để quay lại Hub."))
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

pub(super) fn updates(hub: &Hub, card: bool) -> Element<'_, Message> {
    use crate::app::releases::State;
    let lang = hub.language;
    let current = env!("CARGO_PKG_VERSION");
    let (status, action): (String, _) = match &hub.release {
        State::Checking => (lang.tr("Đang kiểm tra bản cập nhật…").into(), None),
        State::Current => (
            lang.tr("Bạn đang dùng bản mới nhất.").into(),
            Some("Kiểm tra bản cập nhật"),
        ),
        State::CheckFailed => (
            lang.tr("Không kiểm tra được GitHub Releases. Kiểm tra kết nối và thử lại.").into(),
            Some("Thử lại"),
        ),
        State::Available(r) => {
            let mut status = localized_format!(
                lang,
                "Có bản v{} · {} MB",
                "Update available · v{} · {} MB",
                r.version,
                r.size.div_ceil(1_000_000)
            );
            if r.target.is_some() {
                status.push('\n');
                status.push_str(lang.tr("Hub sẽ dừng máy Android và tự mở lại sau khi cập nhật."));
                (status, Some("Cập nhật ngay"))
            } else {
                (status, Some("Tải bản cập nhật"))
            }
        }
        State::Downloading(bytes, total) => {
            let n = bytes.load(std::sync::atomic::Ordering::Relaxed);
            if n == *total {
                (lang.tr("Đang xác minh bản cập nhật…").into(), None)
            } else {
                (localized_format!(lang, "Đang tải… {}%", "Downloading… {}%", n * 100 / total), None)
            }
        }
        State::Prepared(_) => (
            lang.tr("Đã sẵn sàng. Hoàn tất thao tác và lưu thay đổi trước khi khởi động lại.").into(),
            Some("Cài và mở lại"),
        ),
        State::Installing(_) => (lang.tr("Đang cập nhật…").into(), None),
        State::RolledBack => (
            lang.tr("Bản mới không mở được. Hub đã khôi phục phiên bản trước.").into(),
            Some("Kiểm tra bản cập nhật"),
        ),
        State::InstallFailed => (
            lang.tr("Chưa thể cài đặt. Bản hiện tại vẫn được giữ lại.").into(),
            Some("Kiểm tra bản cập nhật"),
        ),
        State::DownloadFailed(r) if r.target.is_some() => (
            lang.tr("Không thể chuẩn bị bản cập nhật. Kiểm tra mạng và quyền ghi vào thư mục ứng dụng.").into(),
            Some("Thử lại"),
        ),
        State::DownloadFailed(_) => (
            lang.tr("Không tải hoặc xác minh được DMG. Kiểm tra mạng và thư mục Downloads.").into(),
            Some("Thử lại"),
        ),
        State::Ready(..) => (
            lang.tr("Đã xác minh tệp DMG trong Downloads. Sao lưu thiết bị trước khi cài đặt.").into(),
            Some("Mở DMG để cài đặt"),
        ),
        State::Opening => (lang.tr("Đang mở DMG…").into(), None),
        State::Opened => (
            lang.tr("Sao lưu thiết bị, thoát Hub rồi kéo Android Hub.app vào Applications và chọn Replace.").into(),
            Some("Thoát Android Hub"),
        ),
        State::OpenFailed => (
            lang.tr("Không mở được DMG. Kiểm tra thư mục Downloads.").into(),
            Some("Kiểm tra bản cập nhật"),
        ),
    };
    let mut actions = row![].spacing(6);
    if let Some(label) = action {
        let button = tool(
            lang.tr(label),
            if matches!(hub.release, State::Opened) {
                Message::RequestQuit
            } else {
                Message::ReleaseAction
            },
        );
        actions = actions.push(
            if matches!(hub.release, State::Available(_) | State::Ready(..)) {
                button.style(primary)
            } else {
                button
            },
        );
    }
    if card {
        actions = actions.push(tool(lang.tr("Để sau"), Message::DismissRelease).style(quiet));
    }
    let mut content = column![
        heading_text(format!("Android Hub v{current}"), BODY),
        text(status).size(LABEL).style(secondary_text),
    ]
    .spacing(8);
    if let State::Downloading(bytes, total) = &hub.release {
        content = content.push(
            iced::widget::progress_bar(
                0.0..=*total as f32,
                bytes.load(std::sync::atomic::Ordering::Relaxed) as f32,
            )
            .height(6),
        );
    }
    content.push(actions).into()
}
