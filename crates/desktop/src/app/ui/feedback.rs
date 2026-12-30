use super::*;
use crate::app::feedback::{Kind, Notification};
use crate::app::releases::State as ReleaseState;
use iced::widget::{column, opaque, stack, tooltip};

pub(super) fn layers<'a>(hub: &'a Hub, base: Element<'a, Message>) -> Element<'a, Message> {
    let mut layers = vec![base];
    let mut notifications = column![].spacing(8).width(320);
    if let Some(n) = hub.feedback.persistent.front() {
        notifications = notifications.push(notification(hub, n, hub.feedback.persistent.len()));
    }
    if let Some(n) = &hub.feedback.toast {
        notifications = notifications.push(notification(hub, n, 1));
    }
    let show_update = !hub.release_hidden
        && !hub.preferences_open
        && !hub.workspace_focus
        && !hub.modal_open()
        && !hub.quit_requested
        && !hub.busy
        && hub.feedback.toast.is_none()
        && hub.feedback.persistent.is_empty()
        && matches!(
            hub.release,
            ReleaseState::Available(_)
                | ReleaseState::Downloading(..)
                | ReleaseState::Prepared(_)
                | ReleaseState::InstallFailed
                | ReleaseState::RolledBack
                | ReleaseState::DownloadFailed(_)
                | ReleaseState::Ready(..)
                | ReleaseState::Opening
                | ReleaseState::Opened
                | ReleaseState::OpenFailed
        );
    if show_update {
        notifications = notifications.push(opaque(
            container(preferences::updates(hub, true))
                .width(320)
                .padding(16)
                .style(|theme| surface(theme, Surface::Raised, 12.)),
        ));
    }
    // The stack takes its constraints from the base. Neither alerts nor modals
    // participate in stage sizing. Only the notification cards capture clicks.
    if show_update || hub.feedback.toast.is_some() || !hub.feedback.persistent.is_empty() {
        layers.push(
            container(notifications)
                // Leave the device navigation strip reachable below the overlay.
                .padding(iced::Padding {
                    top: 20.,
                    right: 20.,
                    bottom: 72.,
                    left: 20.,
                })
                .align_right(Length::Fill)
                .align_bottom(Length::Fill)
                .into(),
        );
    }
    if hub.apk_hover && !hub.modal_open() {
        layers.push(
            container(text(
                hub.language.tr("Thả một file APK, sau đó chọn máy nhận"),
            ))
            .padding(20)
            .center_x(Length::Fill)
            .align_top(Length::Fill)
            .into(),
        );
    }
    if let Some(dialog) = dialog(hub) {
        layers = layers.into_iter().map(super::modal::background).collect();
        layers.push(super::modal::blocking(
            container(dialog)
                .id(container::Id::new("hub-modal"))
                .padding(28)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .style(|theme| surface(theme, Surface::Scrim, 0.))
                .into(),
            hub.creation.is_some() || hub.uninstall.is_some(),
        ));
    }
    stack(layers).into()
}

fn notification<'a>(hub: &'a Hub, n: &'a Notification, count: usize) -> Element<'a, Message> {
    let lang = hub.language;
    let kind = n.kind;
    let color = move |theme: &Theme| match kind {
        Kind::Success => theme.palette().success,
        Kind::Info => theme.palette().primary,
        Kind::Error => theme.palette().danger,
        Kind::Unknown => warning_color(theme),
    };
    // Keep a target when multiple devices or a file/archive could be involved.
    // A single visible device does not need its name repeated in every toast.
    let subject = n.subject.as_deref().filter(|subject| {
        hub.state.as_ref().is_none_or(|state| {
            state.profiles.len() != 1
                || state.profiles[0].name != *subject
                || hub.selected.as_deref() != Some(state.profiles[0].id.as_str())
        })
    });
    use iced::font::Weight;
    let symbol = match kind {
        Kind::Success => Icon::Success,
        Kind::Info => Icon::Info,
        Kind::Error => Icon::Error,
        Kind::Unknown => Icon::Warning,
    };
    let mut content = column![weighted_text(lang.tr(n.title), BODY, Weight::Semibold)]
        .spacing(4)
        .width(Length::Fill)
        .padding(iced::Padding::ZERO.top(5));
    if let Some(subject) = subject {
        content = content.push(weighted_text(subject, LABEL, Weight::Normal).style(secondary_text));
    }
    if n.details.is_some() || matches!(kind, Kind::Error | Kind::Unknown) {
        content = content.push(
            button(weighted_text(lang.tr("Chi tiết"), LABEL, Weight::Medium))
                .on_press(Message::ShowNotificationDetails(n.id))
                .padding([5, 0])
                .style(quiet),
        );
    }
    if count > 1 {
        content = content.push(
            weighted_text(
                localized_format!(lang, "+{} thông báo", "+{} alerts", count - 1),
                CAPTION,
                Weight::Normal,
            )
            .style(secondary_text),
        );
    }
    let card = row![
        container(icons::colored_icon(symbol, color)).center_y(28),
        content,
        hint(
            panels::close_icon(Message::DismissNotification(n.id), false).padding(4),
            lang.tr("Đóng"),
            tooltip::Position::Top,
        )
    ]
    .spacing(10);
    opaque(container(card).padding(12).width(320).style(move |theme| {
        let dark = theme.extended_palette().is_dark;
        let mut style = surface(
            theme,
            if dark { Surface::Raised } else { Surface::Base },
            12.,
        );
        style.shadow = iced::Shadow {
            color: Color::from_rgba(0., 0., 0., 0.12),
            offset: iced::Vector::new(0., 4.),
            blur_radius: 16.,
        };
        style
    }))
}

fn dialog(hub: &Hub) -> Option<Element<'_, Message>> {
    if hub.uninstall.is_some() {
        return Some(super::uninstall::dialog(hub));
    }
    if let Some(profile) = &hub.pending_delete {
        return Some(delete_dialog(hub, profile));
    }
    let lang = hub.language;
    if hub.apk_request.is_some() {
        return Some(super::apk::dialog(hub));
    }
    if hub.creation.is_some() {
        return Some(super::creation::form(hub));
    }
    if hub.pending_navigation.is_some() {
        let name = hub
            .draft_base
            .as_ref()
            .or(hub.draft.as_ref())
            .map(|p| p.name.as_str())
            .unwrap_or("");
        let focus = hub.modal_focus;
        let mut content = column![heading_text(
            localized_format!(lang, "Lưu thay đổi của {}?", "Save changes to {}?", name),
            DIALOG_TITLE
        ),]
        .spacing(16);
        if hub.settings_conflict() {
            content = content.push(text(lang.tr("Cấu hình đã thay đổi bên ngoài. Ở lại để xem bản nháp hoặc bỏ thay đổi để dùng cấu hình mới nhất.")).size(LABEL));
        } else if !hub.can_save_settings() {
            content = content.push(
                text(lang.tr(
                    "Chỉ lưu được cấu hình hợp lệ khi máy đã dừng và Hub có trạng thái mới nhất.",
                ))
                .size(LABEL),
            );
        }
        content = content.push(
            row![
                dialog_action(lang.tr("Ở lại"), ActionStyle::Secondary, focus == 0)
                    .on_press(Message::CancelModal),
                dialog_action(lang.tr("Bỏ thay đổi"), ActionStyle::Secondary, focus == 1)
                    .on_press_maybe((!hub.busy).then_some(Message::DiscardAndContinue)),
                dialog_action(lang.tr("Lưu và tiếp tục"), ActionStyle::Primary, focus == 2)
                    .on_press_maybe(hub.can_save_settings().then_some(Message::SaveAndContinue)),
            ]
            .spacing(GAP),
        );
        return Some(
            container(content)
                .padding(24)
                .max_width(560)
                .style(|theme| surface(theme, Surface::Base, 16.))
                .into(),
        );
    }
    let (title, explanation, detail, confirm, destructive) = if let Some(id) = hub.detail_id {
        let n = hub.feedback.find(id)?;
        (
            lang.tr(n.title).to_owned(),
            lang.tr("Chỉ sao chép tóm tắt, không kèm đường dẫn hay nội dung Android.")
                .to_owned(),
            n.details.clone(),
            "Sao chép lỗi",
            false,
        )
    } else if let Some(p) = &hub.image_removal {
        (
            localized_format!(lang, "Gỡ {}?", "Remove {}?", p.identity.version),
            lang.tr("Gỡ image không dùng khỏi SDK do Hub quản lý. Muốn tạo máy sau này cần tải lại image.").to_owned(),
            Some(localized_format!(lang, "Dung lượng đang chiếm: {:.2} GiB", "Allocated size: {:.2} GiB", p.allocated_bytes as f64 / 1073741824.)),
            "Gỡ image", true,
        )
    } else if let Some(p) = &hub.pending_stop {
        return Some(stop_dialog(hub, &p.name));
    } else if let Some(p) = &hub.pending_apk {
        (
            localized_format!(lang, "Cài APK vào {}?", "Install APK on {}?", p.name),
            lang.tr("Hub sẽ cài file đã chọn và không tự mở ứng dụng.")
                .to_owned(),
            Some(super::apk::description(
                &crate::app::apk::File {
                    path: p.path.clone(),
                    bytes: p.bytes,
                },
                lang,
            )),
            "Cài APK",
            false,
        )
    } else if let Some(p) = &hub.pending_restore {
        (localized_format!(lang, "Khôi phục dữ liệu của {}?", "Restore data for {}?", p.profile.name), lang.tr("Dữ liệu và cấu hình hiện tại sẽ được thay bằng bản sao. Dữ liệu cũ được giữ để phục hồi.").to_owned(), Some(super::data::backup_description(&p.backup, lang)), "Khôi phục dữ liệu", true)
    } else if let Some(plan) = &hub.pending_purge {
        (
            localized_format!(lang, "Xóa vĩnh viễn {}?", "Permanently delete {}?", plan.device),
            lang.tr("Toàn bộ ứng dụng, tài khoản và dữ liệu trong máy này sẽ bị xóa, không thể hoàn tác. SDK/image dùng chung và backup riêng được giữ nguyên.").to_owned(),
            Some(localized_format!(lang,
                "Dung lượng đang chiếm: {:.2} GiB. Dung lượng thực tế thu hồi có thể khác do snapshot hoặc dữ liệu dùng chung trên ổ đĩa.",
                "Allocated size: {:.2} GiB. Actual reclaimed space may differ due to snapshots or shared disk blocks.",
                plan.allocated_bytes as f64 / 1073741824.)),
            "Xóa vĩnh viễn",
            true,
        )
    } else if let Some(p) = &hub.pending_undo {
        (
            localized_format!(
                lang,
                "Đưa {} trở lại danh sách?",
                "Restore {} to the list?",
                p.profile.name
            ),
            lang.tr("Khôi phục dữ liệu đã giữ và cấu hình cũ. Máy chưa tự khởi động.")
                .to_owned(),
            Some(p.archive.display().to_string()),
            "Đưa máy trở lại",
            false,
        )
    } else {
        return None;
    };
    let heading: Element<'_, Message> = if hub.detail_id.is_some() {
        let focus = hub.modal_focus;
        panels::header(
            title,
            hint(
                panels::close_icon(Message::CancelModal, focus == 0),
                lang.tr("Đóng"),
                tooltip::Position::Bottom,
            ),
            DIALOG_TITLE,
        )
    } else {
        heading_text(title, DIALOG_TITLE).into()
    };
    let mut fields = column![heading, text(explanation).size(BODY)].spacing(16);
    if let Some(detail) = detail {
        fields = fields.push(
            container(scroll::vertical(
                text(lang.diagnostic(&detail).into_owned())
                    .size(CAPTION)
                    .wrapping(text::Wrapping::WordOrGlyph),
            ))
            .max_height(140),
        );
    }
    let primary_focused = hub.modal_focus == 1;
    let mut actions = row![].spacing(GAP).align_y(Alignment::Center);
    if hub.detail_id.is_none() {
        actions = actions.push(
            dialog_action(lang.tr("Hủy"), ActionStyle::Secondary, !primary_focused)
                .on_press(Message::CancelModal),
        );
    } else {
        actions = actions.push(Space::with_width(Length::Fill));
    }
    let style = if destructive {
        ActionStyle::Danger
    } else {
        ActionStyle::Primary
    };
    fields = fields.push(
        actions.push(
            dialog_action(lang.tr(confirm), style, primary_focused)
                .on_press_maybe(hub.modal_primary_action()),
        ),
    );
    Some(
        container(fields)
            .padding(24)
            .max_width(560)
            .style(|theme| surface(theme, Surface::Base, 16.))
            .into(),
    )
}

pub(super) enum ActionStyle {
    Secondary,
    Primary,
    Danger,
}

pub(super) fn dialog_action(label: &str, kind: ActionStyle, focused: bool) -> focus::Button<'_> {
    button(
        container(text(label).size(BODY).align_x(Alignment::Center))
            .center(Length::Fill)
            .height(38),
    )
    .width(Length::Fill)
    .padding(0)
    .style(move |theme, status| kind.style(theme, status, focused))
}

impl ActionStyle {
    pub(super) fn style(
        &self,
        theme: &Theme,
        status: button_style::Status,
        focused: bool,
    ) -> button_style::Style {
        let mut style = match self {
            Self::Secondary => pill(theme, status),
            Self::Primary => primary(theme, status),
            Self::Danger => danger(theme, status),
        };
        if status == button_style::Status::Disabled {
            return style;
        }
        if matches!(self, Self::Secondary) {
            style.border = control_border(theme, focused, status == button_style::Status::Hovered);
        } else if focused {
            style.border.color = style.text_color;
            style.border.width = 1.5;
        }
        style
    }
}

fn stop_dialog<'a>(hub: &'a Hub, name: &str) -> Element<'a, Message> {
    let lang = hub.language;
    let stop_focused = hub.modal_focus == 1;
    let cancel = dialog_action(lang.tr("Hủy"), ActionStyle::Secondary, !stop_focused)
        .on_press(Message::CancelModal);
    let stop = dialog_action(lang.tr("Dừng máy"), ActionStyle::Primary, stop_focused)
        .on_press_maybe(hub.modal_primary_action());
    let heading = heading_text(
        localized_format!(lang, "Dừng {}?", "Stop {}?", name),
        DIALOG_TITLE,
    )
    .width(Length::Fill)
    .align_x(Alignment::Center)
    .wrapping(text::Wrapping::WordOrGlyph);
    let message = text(lang.tr("Các ứng dụng trên máy này sẽ đóng."))
        .size(BODY)
        .style(secondary_text)
        .width(Length::Fill)
        .align_x(Alignment::Center);
    container(
        column![
            column![heading, message].spacing(8),
            row![cancel, stop].spacing(GAP),
        ]
        .spacing(22),
    )
    .padding(24)
    .width(380)
    .style(|theme| surface(theme, Surface::Base, 16.))
    .into()
}

fn delete_dialog<'a>(
    hub: &'a Hub,
    profile: &'a android_hub_domain::Profile,
) -> Element<'a, Message> {
    let lang = hub.language;
    let ready = !hub.busy && !hub.stale && hub.delete_plan.is_some() && hub.delete_target_current();
    let mut fields = column![
        heading_text(localized_format!(lang, "Xóa {}?", "Delete {}?", hub.device_label(profile)), DIALOG_TITLE),
        text(lang.tr("Toàn bộ ứng dụng, tài khoản và dữ liệu trong máy này sẽ bị xóa, không thể hoàn tác. SDK/image dùng chung và backup riêng được giữ nguyên.")).size(BODY),
    ].spacing(16);
    if let Some(plan) = &hub.delete_plan {
        fields = fields.push(
            text(localized_format!(
                lang,
                "Dung lượng đang chiếm: {:.2} GiB (ước tính).",
                "Allocated size: {:.2} GiB (estimated).",
                plan.allocated_bytes as f64 / 1073741824.
            ))
            .size(BODY),
        );
    }
    fields = fields.push(muted(lang.tr("Bản sao được giữ riêng. Hiện chưa hỗ trợ tạo lại máy đã xóa từ bản sao trong giao diện Hub.")));
    if hub.busy {
        fields = fields.push(
            text(lang.diagnostic(&hub.notice))
                .size(LABEL)
                .style(secondary_text),
        );
    }
    if let Some(path) = &hub.delete_backup {
        fields = fields
            .push(muted(lang.tr(
                "Đã sao lưu. Máy chưa bị xóa; bạn có thể Hủy hoặc xác nhận Xóa vĩnh viễn.",
            )))
            .push(
                container(scroll::vertical(
                    text(path.display().to_string())
                        .size(CAPTION)
                        .wrapping(text::Wrapping::WordOrGlyph),
                ))
                .max_height(70),
            );
    }
    if let Some(error) = &hub.delete_error {
        fields = fields.push(
            container(scroll::vertical(
                text(lang.diagnostic(error)).size(CAPTION).style(error_text),
            ))
            .max_height(100),
        );
    }
    fields = fields.push(
        row![
            dialog_action(lang.tr("Hủy"), ActionStyle::Secondary, hub.modal_focus == 0)
                .on_press(Message::CancelModal),
            dialog_action(
                lang.tr("Sao lưu trước…"),
                ActionStyle::Secondary,
                hub.modal_focus == 1
            )
            .on_press_maybe(
                (ready && hub.delete_backup.is_none()).then_some(Message::BackupBeforeDelete)
            ),
            dialog_action(
                lang.tr("Xóa vĩnh viễn"),
                ActionStyle::Danger,
                hub.modal_focus == 2
            )
            .on_press_maybe(ready.then_some(Message::ConfirmDelete)),
        ]
        .spacing(GAP),
    );
    container(fields)
        .padding(24)
        .max_width(580)
        .style(|theme| surface(theme, Surface::Base, 16.))
        .into()
}

pub(super) fn history(hub: &Hub) -> Element<'_, Message> {
    let lang = hub.language;
    let mut events = column![].spacing(14);
    for receipt in &hub.receipts {
        events = events.push(
            column![
                text(&receipt.profile_name).size(BODY),
                text(lang.tr(if receipt.rolled_back {
                    "đã đưa dữ liệu cũ trở lại sau gián đoạn"
                } else {
                    "đã khôi phục thành công"
                }))
                .size(LABEL),
            ]
            .spacing(4),
        );
    }
    if !hub.removal_history.is_empty() || !hub.creation_history.is_empty() {
        events = events.push(muted(lang.tr("Chi tiết thao tác tạo và lưu trữ máy")));
        for event in hub.removal_history.iter().chain(&hub.creation_history) {
            events = events.push(text(lang.history_entry(event)).size(CAPTION));
        }
    }
    if hub.receipts.is_empty() && hub.removal_history.is_empty() && hub.creation_history.is_empty()
    {
        events = events.push(muted(lang.tr("Chưa có lịch sử dữ liệu.")));
    }
    side_panel(
        panel_header(
            lang.tr("Lịch sử dữ liệu"),
            close_button(lang, Message::CloseHistory),
        ),
        column![
            muted(lang.tr("Lịch sử thao tác dữ liệu gần nhất")),
            events,
            tool(lang.tr("Đã xem"), Message::DismissReceipts)
        ]
        .spacing(14),
        320.,
    )
}

#[test]
fn dialog_actions_share_focus_width_and_skip_disabled_focus() {
    use button_style::Status;
    for dark in [false, true] {
        let theme = crate::appearance::theme(dark);
        for kind in [
            ActionStyle::Secondary,
            ActionStyle::Primary,
            ActionStyle::Danger,
        ] {
            let active = kind.style(&theme, Status::Active, false);
            let focused = kind.style(&theme, Status::Active, true);
            assert_eq!(focused.border.width, 1.5);
            assert_eq!(focused.background, active.background);
            assert_eq!(focused.border.radius, active.border.radius);
            let disabled = kind.style(&theme, Status::Disabled, true);
            assert_eq!(disabled.border, pill(&theme, Status::Disabled).border);
        }
        assert_eq!(
            ActionStyle::Secondary
                .style(&theme, Status::Active, true)
                .border
                .color,
            theme.palette().primary
        );
    }
}
