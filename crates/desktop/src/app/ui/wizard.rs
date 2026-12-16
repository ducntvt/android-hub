use super::*;
use crate::app::wizard::{Action, Wizard};
use android_hub_infrastructure::SdkSetupStage;
use iced::widget::{column, progress_bar};

pub(super) fn view<'a>(hub: &'a Hub, w: &'a Wizard) -> Element<'a, Message> {
    let lang = hub.language;
    let msg = Message::Wizard;
    let header = row![
        logo(),
        heading_text(lang.tr("Thiết lập môi trường Android"), DIALOG_TITLE)
    ]
    .spacing(10)
    .align_y(Alignment::Center);
    let mut body = column![].spacing(14);
    let mut actions = row![].spacing(8).align_y(Alignment::Center);
    if let Some(error) = &w.error {
        body = body
            .push(heading_text(
                lang.tr(if w.canceling {
                    "Đã hủy"
                } else {
                    "Thiết lập chưa hoàn tất"
                }),
                SECTION,
            ))
            .push(muted(
                lang.tr("Thử lại hoặc chọn công cụ đã cài trong Thiết lập SDK."),
            ))
            .push(
                tool(
                    lang.tr(if w.details {
                        "Ẩn chi tiết"
                    } else {
                        "Chi tiết"
                    }),
                    msg(Action::Details),
                )
                .style(quiet),
            );
        if w.details {
            body = body.push(
                scroll::vertical(text(lang.diagnostic(error)).size(CAPTION).style(error_text))
                    .height(130),
            );
        }
        actions = actions
            .push(tool(lang.tr("Hủy"), Message::CancelModal))
            .push(tool(lang.tr("Thiết lập SDK"), Message::CreateSdk).style(quiet))
            .push(Space::with_width(Length::Fill))
            .push(tool(lang.tr("Thử lại"), msg(Action::Open)).style(primary));
    } else if let Some(plan) = &w.plan {
        if let Some(control) = &hub.sdk_setup {
            let bytes = control.downloaded_bytes();
            let total = plan.download_bytes();
            let status = match control.stage() {
                SdkSetupStage::DownloadingJava => "Đang tải Java…",
                SdkSetupStage::Downloading(1) => "Đang tải công cụ dòng lệnh…",
                SdkSetupStage::Downloading(2) => "Đang tải Platform-Tools…",
                SdkSetupStage::Downloading(_) => "Đang tải Android Emulator…",
                SdkSetupStage::CheckingSpace => "Kiểm tra dung lượng…",
                SdkSetupStage::Assembling => "Giải nén, ghép và kiểm tra SDK…",
                _ => "Đang kiểm tra Java và công cụ Android…",
            };
            body = body.push(
                text(lang.tr(if w.canceling {
                    "Đang hủy…"
                } else {
                    status
                }))
                .size(BODY),
            );
            if total > 0 {
                body = body
                    .push(progress_bar(0.0..=total as f32, bytes as f32).height(6))
                    .push(
                        text(format!(
                            "{:.1} / {:.1} MB",
                            bytes as f64 / 1e6,
                            total as f64 / 1e6
                        ))
                        .size(LABEL)
                        .style(secondary_text),
                    );
            }
            body = body.push(muted(lang.tr("Khi hoàn tất, Hub sẽ mở màn hình tạo máy.")));
            actions = actions.push(Space::with_width(Length::Fill)).push(
                tool(lang.tr("Hủy"), msg(Action::Cancel))
                    .on_press_maybe((!w.canceling).then_some(msg(Action::Cancel))),
            );
        } else if let Some(l) = w.reviewing.and_then(|i| plan.licenses().get(i)) {
            body = body
                .push(text(&l.id).size(BODY))
                .push(scroll::vertical(text(&l.text).size(LABEL).width(Length::Fill)).height(230))
                .push(
                    checkbox(
                        lang.tr("Tôi chấp nhận điều khoản này"),
                        w.accepted.contains(&l.sha256),
                    )
                    .on_toggle_maybe(Some(|v| Message::Wizard(Action::Accept(v)))),
                );
            actions = actions
                .push(Space::with_width(Length::Fill))
                .push(tool(lang.tr("Quay lại"), msg(Action::Back)).style(primary));
        } else {
            body = body.push(muted(
                lang.tr("Hub dùng lại công cụ có sẵn. Không cần cài Android Studio."),
            ));
            let mut list = column![].spacing(10);
            for (title, needed) in [
                ("Java", plan.needs_java()),
                ("Android SDK", plan.needs_sdk()),
            ] {
                list = list.push(
                    row![
                        text(if needed && title == "Java" {
                            "Java · Eclipse Temurin 21"
                        } else {
                            title
                        })
                        .size(BODY)
                        .width(Length::Fill),
                        muted(lang.tr(if needed {
                            "Cần tải"
                        } else {
                            "Đã tìm thấy"
                        }))
                    ]
                    .align_y(Alignment::Center),
                );
            }
            if plan.needs_sdk() {
                list = list.push(muted(
                    "Android Emulator, Platform-Tools, Command-line Tools",
                ));
            }
            body = body.push(
                container(list)
                    .padding(14)
                    .style(|t| surface(t, Surface::Panel, 10.)),
            );
            if plan.download_bytes() > 0 {
                body = body.push(
                    text(localized_format!(
                        lang,
                        "Cần tải {:.1} MB · Xem và chấp nhận từng điều khoản",
                        "Download {:.1} MB · Review and accept each license",
                        plan.download_bytes() as f64 / 1e6
                    ))
                    .size(LABEL),
                );
                let mut links = column![].spacing(4);
                for (i, l) in plan.licenses().iter().enumerate() {
                    let title = match l.id.as_str() {
                        "android-sdk-license" => "Android SDK",
                        "android-sdk-arm-dbt-license" => "Android SDK · ARM DBT",
                        _ => &l.id,
                    };
                    links = links.push(
                        button(
                            row![
                                text(title).size(LABEL).width(Length::Fill),
                                text(lang.tr(if w.accepted.contains(&l.sha256) {
                                    "Đã chấp nhận"
                                } else {
                                    "Xem"
                                }))
                                .size(LABEL)
                            ]
                            .align_y(Alignment::Center),
                        )
                        .width(Length::Fill)
                        .padding([8, 10])
                        .on_press(msg(Action::Review(i))),
                    );
                }
                body = body.push(links);
            }
            body = body.push(muted(lang.tr("Khi hoàn tất, Hub sẽ mở màn hình tạo máy.")));
            actions = actions
                .push(tool(lang.tr("Để sau"), Message::CancelModal))
                .push(tool(lang.tr("Thiết lập SDK"), Message::CreateSdk).style(quiet))
                .push(Space::with_width(Length::Fill))
                .push(
                    button(
                        text(lang.tr(if plan.download_bytes() == 0 {
                            "Kiểm tra và sử dụng"
                        } else {
                            "Cài đặt môi trường Android"
                        }))
                        .size(LABEL),
                    )
                    .padding([10, 14])
                    .style(primary)
                    .on_press_maybe(
                        (!hub.stale && plan.approved(&w.accepted)).then_some(msg(Action::Install)),
                    ),
                );
        }
    } else {
        body = body.push(muted(lang.tr("Đang tìm Java và Android SDK…")));
        actions = actions.push(tool(lang.tr("Để sau"), Message::CancelModal));
    }
    container(column![header, body, actions].spacing(20))
        .padding(24)
        .width(Length::Fill)
        .max_width(560)
        .style(|t| surface(t, Surface::Base, 16.))
        .into()
}
