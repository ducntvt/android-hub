use super::*;
use iced::widget::{column, tooltip};

pub(super) fn view(hub: &Hub) -> Element<'_, Message> {
    let lang = hub.language;
    let Some(p) = &hub.draft else {
        return side_panel(
            panel_header(
                lang.tr("Cấu hình thiết bị"),
                close_button(lang, Message::ToggleSettings),
            ),
            muted(lang.tr("Chọn một thiết bị để cấu hình")),
            320.,
        );
    };
    let editable = !hub.busy && !hub.stale && !hub.running();
    let runtime = hub.state.as_ref().and_then(|s| s.runtime.get(&p.id));
    let dirty = hub.has_unsaved_settings();
    let mut fields = column![hint(
        text(if hub.settings_advanced || p.image.is_none() {
            device_version(hub, Some(&p.id))
        } else {
            compact_device_version(hub, Some(&p.id))
        })
        .size(CAPTION)
        .style(secondary_text),
        lang.tr("Đổi phiên bản bằng cách tạo máy mới."),
        tooltip::Position::Bottom,
    ),]
    .spacing(GAP);
    // Keep the input at the same child index when the first edit makes it dirty.
    // Inserting a separate status above it would replace its Iced focus state.
    let name_label = if dirty {
        format!("{} · {}", lang.tr("Tên thiết bị"), lang.tr("Chưa lưu"))
    } else {
        lang.tr("Tên thiết bị").to_owned()
    };
    fields = fields
        .push(text(name_label).size(CAPTION).style(if dirty {
            accent_text
        } else {
            secondary_text
        }))
        .push(
            text_input(lang.tr("Tên máy"), &p.name)
                .padding(10)
                .on_input_maybe(editable.then_some(Message::Name)),
        );
    if let Some(error) = super::super::settings::name_error(p) {
        fields = fields.push(text(lang.tr(error)).size(CAPTION).style(error_text));
    }
    if hub.settings_conflict() {
        fields = fields
            .push(
                text(lang.tr("Cấu hình đã thay đổi bên ngoài. Bản nháp của bạn vẫn được giữ."))
                    .size(LABEL)
                    .style(warning_text),
            )
            .push(tool(lang.tr("Nạp lại cấu hình"), Message::DiscardSettings));
    }
    if !editable {
        fields = fields.push(muted(lang.tr(if hub.busy {
            "Đang xử lý…"
        } else if hub.stale {
            "Đang cập nhật trạng thái…"
        } else {
            "Dừng máy để chỉnh cấu hình."
        })));
    }
    fields = fields.push(horizontal_rule(1));
    fields = fields.push(hint(
        muted(lang.tr("Chiều khung màn hình")),
        lang.tr("Ứng dụng có thể tự xoay màn hình."),
        tooltip::Position::Bottom,
    ));
    let orientation = if p.width > p.height {
        lang.tr("Ngang")
    } else {
        lang.tr("Dọc")
    };
    let orientation_control: Element<'_, Message> = if editable {
        pick_list(
            [lang.tr("Dọc"), lang.tr("Ngang")],
            Some(orientation),
            move |value| {
                Message::Orientation(if value == lang.tr("Ngang") {
                    Orientation::Landscape
                } else {
                    Orientation::Portrait
                })
            },
        )
        .width(Length::Fill)
        .padding(10)
        .into()
    } else {
        readonly_value(orientation)
    };
    fields = fields.push(orientation_control).push(disclosure(
        lang.tr("Cấu hình nâng cao"),
        hub.settings_advanced,
        Message::ToggleSettingsAdvanced,
    ));
    if hub.settings_advanced {
        fields = fields.push(muted(lang.tr("Độ phân giải")));
        let resolution = Resolution::from_dimensions(p.width, p.height);
        let choice = |resolution| ResolutionChoice {
            resolution,
            landscape: p.width > p.height,
        };
        let resolution_control: Element<'_, Message> = if editable && !resolution.is_tablet() {
            pick_list(
                resolution
                    .options()
                    .iter()
                    .copied()
                    .map(choice)
                    .collect::<Vec<_>>(),
                Some(choice(resolution)),
                |choice| Message::Resolution(choice.resolution),
            )
            .width(Length::Fill)
            .padding(10)
            .into()
        } else {
            readonly_value(format!("{} × {}", p.width, p.height))
        };
        fields = fields
            .push(resolution_control)
            .push(horizontal_rule(1))
            .push(text(lang.tr("Hiệu năng")).size(BODY));
        for (label, value, choices, message) in [
            (
                "Bộ nhớ · MiB",
                p.ram_mb,
                vec![1024u32, 2048, 3072, 4096, 6144, 8192],
                Message::Ram as fn(u32) -> Message,
            ),
            (
                "Số CPU",
                p.cpus,
                vec![1, 2, 4, 6, 8],
                Message::Cpus as fn(u32) -> Message,
            ),
            (
                "Giới hạn FPS",
                p.fps,
                FPS_OPTIONS.to_vec(),
                Message::Fps as fn(u32) -> Message,
            ),
        ] {
            fields = if label == "Giới hạn FPS" {
                fields.push(hint(
                    muted(lang.tr(label)),
                    lang.tr("FPS thực tế có thể thấp hơn."),
                    tooltip::Position::Bottom,
                ))
            } else {
                fields.push(muted(lang.tr(label)))
            };
            let control: Element<'_, Message> = if editable {
                pick_list(choices, Some(value), message)
                    .width(Length::Fill)
                    .padding(10)
                    .into()
            } else {
                readonly_value(value.to_string())
            };
            fields = fields.push(control);
            let valid = match label {
                "Bộ nhớ · MiB" => (1024..=8192).contains(&value),
                "Số CPU" => (1..=8).contains(&value),
                _ => FPS_OPTIONS.contains(&value),
            };
            if !valid {
                fields = fields.push(
                    text(lang.tr("Giá trị chưa được hỗ trợ."))
                        .size(CAPTION)
                        .style(error_text),
                );
            }
        }
    }
    let footer = dirty.then(|| {
        column![horizontal_rule(1)]
            .spacing(8)
            .push_maybe((p.fps > 60).then(|| muted(lang.tr("FPS cao có thể tăng tải CPU/GPU."))))
            .push(muted(lang.tr("Áp dụng khi khởi động lại.")))
            .push(
                row![
                    button(text(lang.tr("Lưu cấu hình")).size(LABEL))
                        .style(primary)
                        .padding(10)
                        .on_press_maybe(hub.can_save_settings().then_some(Message::Save)),
                    button(text(lang.tr("Hủy thay đổi")).size(LABEL))
                        .style(pill)
                        .padding(10)
                        .on_press_maybe((!hub.busy).then_some(Message::DiscardSettings)),
                ]
                .spacing(8),
            )
            .into()
    });
    fields = fields.push(horizontal_rule(1)).push(disclosure(
        lang.tr("Dữ liệu"),
        hub.settings_data_open,
        Message::ToggleSettingsData,
    ));
    if hub.settings_data_open {
        fields = fields.push(data::device_data(hub, editable, dirty));
    }
    let checking = hub
        .connectivity
        .as_ref()
        .is_some_and(|check| check.result.is_none());
    let diagnostics_open = hub.settings_diagnostics_open || checking;
    fields = fields.push(horizontal_rule(1)).push(disclosure(
        lang.tr("Chẩn đoán"),
        diagnostics_open,
        Message::ToggleSettingsDiagnostics,
    ));
    if diagnostics_open {
        if let Some(r) = runtime {
            fields = fields
                .push(hint(
                    text(lang.tr("Tài nguyên đang dùng")).size(BODY),
                    lang.tr("CPU 100% = một core.\nRSS chưa gồm GPU/helper."),
                    tooltip::Position::Bottom,
                ))
                .push(
                    text(format!(
                        "CPU   {}",
                        r.cpu_percent
                            .map(|v| format!("{v:.1}%"))
                            .unwrap_or("—".into())
                    ))
                    .size(BODY),
                )
                .push(
                    text(format!(
                        "RAM   {}",
                        r.rss_kib
                            .map(|v| format!("{:.0} MiB", v as f64 / 1024.))
                            .unwrap_or("—".into())
                    ))
                    .size(BODY),
                );
        }
        fields = fields.push(connectivity::view(hub));
    }
    let saved_name = hub.device_name(&p.id).unwrap_or_else(|| p.name.clone());
    panels::panel_with_footer(
        panel_header(
            format!("{} · {}", lang.tr("Cấu hình"), saved_name),
            close_button(lang, Message::ToggleSettings),
        ),
        fields,
        footer,
        320.,
    )
}
fn readonly_value<'a>(value: impl Into<String>) -> Element<'a, Message> {
    container(text(value.into()).size(BODY).style(secondary_text))
        .padding(10)
        .width(Length::Fill)
        .style(|theme| surface(theme, Surface::Raised, 6.))
        .into()
}

/// Compact disclosure keeps optional information out of the default inspector.
pub(super) fn disclosure(label: &str, open: bool, message: Message) -> Element<'_, Message> {
    button(
        row![
            text(label).size(BODY).width(Length::Fill),
            text(if open { "−" } else { "+" })
                .size(BODY)
                .width(16)
                .align_x(Alignment::Center),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([8, 12])
    .width(Length::Fill)
    .style(quiet)
    .on_press(message)
    .into()
}
