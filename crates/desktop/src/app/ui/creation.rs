use super::*;
use crate::app::creation::Edit;
use iced::widget::column;

pub(super) fn form(hub: &Hub) -> Element<'_, Message> {
    let editor = hub.creation.as_ref().unwrap();
    if let Some(wizard) = &hub.wizard {
        return super::wizard::view(hub, wizard);
    }
    if editor.image_review {
        return container(super::sdk::review(hub))
            .max_width(570)
            .max_height(680)
            .into();
    }
    let lang = hub.language;
    let request = &editor.request;
    let editable = !hub.busy && !editor.retry_blocked;
    let mut body = column![
        row![
            heading_text(lang.tr("Tạo máy Android"), DIALOG_TITLE).width(Length::Fill),
            muted("Google Play")
        ]
        .align_y(Alignment::Center),
        text(lang.tr("Tên thiết bị")).size(LABEL),
        text_input(lang.tr("Tên thiết bị"), &request.name)
            .id("creation-name")
            .on_input_maybe(editable.then_some(|s| Message::EditCreation(Edit::Name(s))))
            .padding(10),
    ]
    .spacing(GAP);
    let name_error = hub.creation_name_error();
    if let Some(error) = &name_error {
        body = body.push(
            text(lang.tr(error).to_owned())
                .size(CAPTION)
                .style(error_text),
        );
    }
    let resolution = Resolution::from_dimensions(request.width, request.height);
    let device_type = lang.tr(if resolution.is_tablet() {
        "Tablet"
    } else {
        "Điện thoại"
    });
    let field_padding = if smooth::enabled(hub) {
        [10, 10]
    } else {
        [5, 10]
    };
    let type_selector: Element<'_, Message> = if editable {
        pick_list(
            [lang.tr("Điện thoại"), lang.tr("Tablet")],
            Some(device_type),
            move |value| Message::EditCreation(Edit::Tablet(value == lang.tr("Tablet"))),
        )
        .text_size(BODY)
        .padding(field_padding)
        .width(Length::Fill)
        .into()
    } else {
        text(device_type).size(BODY).into()
    };
    let selector: Element<'_, Message> = if editable {
        pick_list(
            android_hub_domain::AndroidVersion::ALL,
            Some(request.android_version),
            |version| Message::EditCreation(Edit::Version(version)),
        )
        .text_size(BODY)
        .padding(field_padding)
        .width(Length::Fill)
        .into()
    } else {
        text(request.android_version.to_string()).size(BODY).into()
    };
    body = body
        .push(
            row![
                column![text(lang.tr("Loại máy")).size(LABEL), type_selector]
                    .spacing(6)
                    .width(Length::Fill),
                column![
                    text(match lang {
                        Language::Vi => "Phiên bản Android",
                        Language::En => "Android version",
                    })
                    .size(LABEL),
                    selector
                ]
                .spacing(6)
                .width(Length::Fill),
            ]
            .spacing(GAP),
        )
        .push(muted(lang.tr("Không thể đổi phiên bản sau khi tạo.")));
    if name_error.is_none()
        && let Err(error) = request.validate()
    {
        body = body.push(
            text(lang.tr(&error).to_owned())
                .size(CAPTION)
                .style(error_text),
        );
    }
    let needs_setup = editor
        .environment
        .as_ref()
        .is_some_and(|e| e.components.is_err());
    let mut status = column![].spacing(6);
    if let Some(env) = &editor.environment {
        if hub.can_create() {
            status = status.push(text(lang.tr("Sẵn sàng tạo máy")).size(LABEL));
        }
        if needs_setup {
            status = status.push(muted(
                lang.tr("Cần chuẩn bị Java và công cụ Android trước khi tạo máy."),
            ));
            if editor.advanced
                && let Err(error) = &env.components
            {
                status = status.push(text(lang.diagnostic(error)).size(CAPTION).style(error_text));
            }
        } else {
            match &env.image {
                Ok(None) => {
                    let message = match android_hub_infrastructure::SdkPlan::for_image(
                        request.android_version,
                    ) {
                        Ok(plan) => localized_format!(
                            lang,
                            "Cần tải {:.2} GB",
                            "Download required · {:.2} GB",
                            plan.download_bytes() as f64 / 1_000_000_000.
                        ),
                        Err(error) => lang.diagnostic(&error).into_owned(),
                    };
                    status = status.push(text(message).size(LABEL));
                }
                Err(error) => {
                    status =
                        status.push(text(lang.diagnostic(error)).size(CAPTION).style(error_text))
                }
                Ok(Some(_)) => {}
            }
        }
        match env.available_bytes {
            Ok(bytes)
                if bytes < env.minimum_bytes
                    || editor.advanced
                    || matches!(env.image, Ok(None)) =>
            {
                let space = localized_format!(
                    lang,
                    "Trống {:.1} GiB · Cần ít nhất {:.0} GiB",
                    "{:.1} GiB free · {:.0} GiB required",
                    bytes as f64 / 1073741824.,
                    env.minimum_bytes as f64 / 1073741824.
                );
                status = status.push(text(space).size(CAPTION).style(
                    if bytes < env.minimum_bytes {
                        error_text
                    } else {
                        secondary_text
                    },
                ));
            }
            Err(_) => {
                status = status.push(
                    text(lang.tr("Chưa đọc được dung lượng trống."))
                        .size(CAPTION)
                        .style(error_text),
                )
            }
            _ => {}
        }
    } else if editor.error.is_none() && !editor.retry_blocked {
        status = status.push(muted(lang.tr("Đang kiểm tra môi trường…")));
    }
    body = body
        .push(status)
        .push(
            row![
                tool(lang.tr("Kiểm tra lại"), Message::RefreshCreation)
                    .style(quiet)
                    .padding(8)
                    .on_press_maybe((!hub.busy).then_some(Message::RefreshCreation)),
                tool(lang.tr("Thiết lập SDK"), Message::CreateSdk)
                    .style(quiet)
                    .padding(8)
                    .on_press_maybe((!hub.busy).then_some(Message::CreateSdk)),
            ]
            .spacing(8),
        )
        .push(horizontal_rule(1))
        .push(
            button(row![
                text(lang.tr("Cấu hình nâng cao"))
                    .size(BODY)
                    .width(Length::Fill),
                text(if editor.advanced { "−" } else { "+" }).size(BODY)
            ])
            .padding(8)
            .width(Length::Fill)
            .style(quiet)
            .on_press_maybe(editable.then_some(Message::EditCreation(Edit::Advanced))),
        );
    if editor.advanced && editable {
        let landscape = request.width > request.height;
        let choices = resolution
            .options()
            .iter()
            .map(|&resolution| ResolutionChoice {
                resolution,
                landscape,
            })
            .collect::<Vec<_>>();
        body = body.push(
            row![
                column![
                    text("RAM · MiB").size(CAPTION),
                    pick_list(
                        [1024, 2048, 3072, 4096, 6144, 8192],
                        Some(request.ram_mb),
                        |v| Message::EditCreation(Edit::Ram(v))
                    )
                ]
                .spacing(6),
                column![
                    text("CPU").size(CAPTION),
                    pick_list([1, 2, 3, 4, 6, 8], Some(request.cpus), |v| {
                        Message::EditCreation(Edit::Cpus(v))
                    })
                ]
                .spacing(6),
                column![
                    text(lang.tr("Giới hạn FPS")).size(CAPTION),
                    pick_list(FPS_OPTIONS, Some(request.fps), |v| Message::EditCreation(
                        Edit::Fps(v)
                    ))
                ]
                .spacing(6),
            ]
            .spacing(16),
        );
        body = body.push_maybe((request.fps > 60).then(|| muted(lang.tr("90/120 FPS: không chọn cao hơn tần số màn hình Mac. Mức cao có thể tăng tải CPU/GPU, nhất là khi chạy nhiều máy."))));
        body = body.push(
            row![
                pick_list(
                    [lang.tr("Dọc"), lang.tr("Ngang")],
                    Some(lang.tr(if landscape { "Ngang" } else { "Dọc" })),
                    move |v| Message::EditCreation(Edit::Orientation(if v == lang.tr("Ngang") {
                        Orientation::Landscape
                    } else {
                        Orientation::Portrait
                    }))
                )
                .text_size(LABEL),
                pick_list(
                    choices,
                    Some(ResolutionChoice {
                        resolution,
                        landscape
                    }),
                    |v| Message::EditCreation(Edit::Resolution(v.resolution))
                )
                .text_size(LABEL),
            ]
            .spacing(GAP),
        );
    }
    body = body.push(
        checkbox(lang.tr("Khởi động sau khi tạo"), editor.start_after).on_toggle_maybe(
            editable.then_some(|value| Message::EditCreation(Edit::StartAfter(value))),
        ),
    );
    if let Some(error) = &editor.error {
        body = body.push(text(lang.diagnostic(error)).size(CAPTION).style(error_text));
    }
    if editor.retry_blocked {
        body = body.push(muted(
            lang.tr("Có dữ liệu tạo dở cần kiểm tra. Hub không tự xóa hoặc tạo lại."),
        ));
    }
    let actions = row![
        button(text(lang.tr("Hủy")).size(LABEL))
            .padding([9, 14])
            .on_press_maybe((!hub.busy).then_some(Message::CancelModal)),
        Space::with_width(Length::Fill),
        button(
            text(
                lang.tr(if needs_setup {
                    "Cài đặt môi trường Android"
                } else if hub.busy {
                    "Đang tạo máy mới…"
                } else if editor
                    .environment
                    .as_ref()
                    .is_some_and(|e| matches!(e.image, Ok(None)))
                {
                    "Tải và tạo máy"
                } else {
                    "Tạo máy"
                })
            )
            .size(LABEL)
        )
        .padding([9, 14])
        .style(primary)
        .on_press_maybe(if needs_setup && editable {
            Some(Message::Wizard(crate::app::wizard::Action::Open))
        } else {
            (hub.can_create() || hub.can_download_create()).then_some(Message::ConfirmCreate)
        }),
    ]
    .spacing(GAP);
    container(column![scroll::vertical(body).height(Length::Fill), actions].spacing(16))
        .padding(24)
        .max_width(570)
        .max_height(if editor.advanced { 680. } else { 520. })
        .style(dialog_surface)
        .into()
}
