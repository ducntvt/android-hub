use super::*;
use iced::widget::column;

pub(super) fn review(hub: &Hub) -> Element<'_, Message> {
    let lang = hub.language;
    let image = hub.sdk_plan.as_ref().and_then(|p| p.image_version());
    let mut content = column![
        text(match image {
            Some(version) if cfg!(windows) => format!("Windows x64 · Google Play · {version}"),
            None if cfg!(windows) => "Android SDK · Windows x64".into(),
            Some(version) => format!("macOS Apple Silicon · Google Play · {version}"),
            None => lang
                .tr("Công cụ SDK dùng chung · macOS Apple Silicon")
                .into(),
        })
        .size(CAPTION)
        .style(secondary_text)
    ]
    .spacing(GAP);
    if let Some(error) = &hub.sdk_plan_error {
        content = content.push(text(lang.diagnostic(error)));
    }
    if let Some(plan) = &hub.sdk_plan {
        for (index, package) in plan.summaries().iter().enumerate() {
            content = content
                .push(
                    text(format!(
                        "{} · {} · {:.0} MB",
                        package.name,
                        package.revision,
                        package.bytes as f64 / 1_000_000.
                    ))
                    .size(LABEL),
                )
                .push(
                    button(text(lang.tr("Tải lại cache gói này")).size(LABEL))
                        .padding(5)
                        .on_press_maybe((!hub.busy).then_some(Message::AskSdkCacheReset(index))),
                );
        }
        if let Some(index) = hub.sdk_cache_reset
            && let Some(package) = plan.summaries().get(index)
        {
            content = content.push(text(localized_format!(lang, "Giữ cache cũ của {} trong thư mục riêng? Lần thử tiếp theo sẽ tải lại gói này (tối đa {:.0} MB). Không xóa SDK đã hoàn tất.", "Set aside the old cache for {}? The next attempt will download this package again (up to {:.0} MB). Completed SDKs are not deleted.", package.name, package.bytes as f64 / 1_000_000.)).size(LABEL))
                .push(row![button(text(lang.tr("Giữ riêng và tải lại sau")).size(LABEL)).padding(8).on_press_maybe((!hub.busy).then_some(Message::ConfirmSdkCacheReset)), button(text(lang.tr("Bỏ qua")).size(LABEL)).padding(8).on_press_maybe((!hub.busy).then_some(Message::CancelSdkCacheReset))].spacing(8));
        }
        content = content.push(
            text(localized_format!(
                lang,
                "Tải xuống: {:.2} GB. Cần thêm dung lượng để giải nén.",
                "Download: {:.2} GB. Additional space is needed for extraction.",
                plan.download_bytes() as f64 / 1_000_000_000.
            ))
            .size(LABEL),
        );
        for (index, license) in plan.licenses().iter().enumerate() {
            content = content.push(
                button(
                    text(format!(
                        "{} {}",
                        if hub.accepted_licenses.contains(&license.sha256) {
                            "✓"
                        } else {
                            "○"
                        },
                        license.id
                    ))
                    .shaping(text::Shaping::Advanced)
                    .size(CAPTION),
                )
                .padding(8)
                .on_press_maybe((!hub.busy).then_some(Message::ReviewLicense(index))),
            );
        }
        if let Some(license) = plan.licenses().get(hub.review_license) {
            content = content
                .push(text(&license.id).size(BODY))
                .push(
                    container(scroll::vertical(
                        text(&license.text).size(LABEL).width(Length::Fill),
                    ))
                    .padding(12)
                    .height(280)
                    .style(|theme| surface(theme, Surface::Base, 8.)),
                )
                .push(
                    checkbox(
                        lang.tr("Tôi chấp nhận điều khoản này"),
                        hub.accepted_licenses.contains(&license.sha256),
                    )
                    .on_toggle_maybe((!hub.busy).then_some(move |accepted| {
                        Message::AcceptLicense(hub.review_license, accepted)
                    })),
                );
        }
        if image.is_none() {
            content = content
                .push(muted(if cfg!(windows) {
                    "Java home (Java 17+ x64)"
                } else {
                    lang.tr("Java home (Java 17+ ARM64, đã cài trên máy)")
                }))
                .push(path_field(
                    &hub.java_draft,
                    "/…/Contents/Home",
                    !hub.busy,
                    Message::JavaPath,
                ));
        }
        if let Some(control) = &hub.sdk_setup {
            use android_hub_infrastructure::SdkSetupStage;
            let status = match control.stage() {
                SdkSetupStage::Ready => lang.tr("Chuẩn bị…").into(),
                SdkSetupStage::DownloadingJava => "Eclipse Temurin 21…".into(),
                SdkSetupStage::CheckingJava => lang.tr("Kiểm tra Java…").into(),
                SdkSetupStage::CheckingSpace => lang.tr("Kiểm tra dung lượng…").into(),
                SdkSetupStage::Downloading(index) => localized_format!(
                    lang,
                    "Tải và kiểm tra gói {index}/{}",
                    "Downloading and verifying package {index}/{}",
                    plan.summaries().len()
                ),
                SdkSetupStage::Assembling => lang.tr("Giải nén, ghép và kiểm tra SDK…").into(),
                SdkSetupStage::Complete => lang.tr("Đã hoàn tất").into(),
                SdkSetupStage::Canceled => lang.tr("Đã hủy").into(),
                SdkSetupStage::Failed => lang.tr("Không hoàn tất").into(),
            };
            content = content
                .push(text(status).size(BODY))
                .push(
                    text(localized_format!(
                        lang,
                        "Archive: {:.1} / {:.1} MB · Giải nén: {:.1} MB",
                        "Archive: {:.1} / {:.1} MB · Extracted: {:.1} MB",
                        control.downloaded_bytes() as f64 / 1_000_000.,
                        plan.download_bytes() as f64 / 1_000_000.,
                        control.extracted_bytes() as f64 / 1_000_000.
                    ))
                    .size(CAPTION),
                )
                .push(
                    button(text(lang.tr("Hủy chuẩn bị SDK")).size(LABEL))
                        .padding(10)
                        .on_press(Message::CancelSdkSetup),
                );
        } else {
            content = content.push(
                button(
                    text(lang.tr(if hub.creation_image_review() {
                        "Tải và tạo máy"
                    } else if image.is_some() {
                        "Tải và cài image"
                    } else {
                        "Tải và chuẩn bị SDK"
                    }))
                    .size(LABEL),
                )
                .style(primary)
                .padding(10)
                .on_press_maybe(
                    (!hub.busy
                        && hub.sdk_cache_reset.is_none()
                        && plan.approved_packages(&hub.accepted_licenses).is_ok())
                    .then_some(Message::StartSdkSetup),
                ),
            );
        }
        if let Some(result) = &hub.sdk_setup_result {
            content = content.push(text(lang.diagnostic(result)).size(CAPTION));
        }
        content = content.push(muted(lang.tr(if image.is_some() {
            "Cài vào SDK hiện tại. Ước tính thêm 6 GiB staging và 12 GiB cho máy mới, ngoài archive. Hub kiểm tra dung lượng trước tải và trước giải nén; không cập nhật engine hoặc thay image đã có."
        } else {
            "Cần thêm tối thiểu 6 GiB trống để giải nén, ngoài archive tải xuống. SDK mới không được chọn tự động. Nếu hủy/lỗi, có thể thử lại từ cache; đóng màn hình sẽ xóa lựa chọn điều khoản."
        })));
    }
    let back = hint(
        icon_tool(Icon::Back, Message::CloseSdkReview)
            .style(quiet)
            .on_press_maybe((!hub.busy).then_some(Message::CloseSdkReview)),
        lang.tr("Quay lại"),
        iced::widget::tooltip::Position::Bottom,
    );
    side_panel(
        panels::header(
            lang.tr(if image.is_some() {
                "Cài image Android"
            } else {
                "Chuẩn bị SDK mới"
            }),
            back,
            if hub.creation_image_review() {
                DIALOG_TITLE
            } else {
                SECTION
            },
        ),
        content,
        520.,
    )
}

pub(super) fn view(hub: &Hub) -> Element<'_, Message> {
    let lang = hub.language;
    if hub.sdk_review_open && !hub.creation_image_review() {
        return review(hub);
    }
    let overridden = std::env::var_os("ANDROID_SDK_ROOT").is_some();
    let java_overridden = android_hub_infrastructure::Backend::java_override().is_some();
    let java_editable = !hub.busy && !java_overridden;
    let stopped = hub.state.as_ref().is_some_and(|s| s.runtime.is_empty());
    let editable = !hub.busy && !overridden;
    let details_open = hub.sdk_paths_open;
    let mut content = column![settings::disclosure(
        lang.tr("Đường dẫn và thông số"),
        details_open,
        Message::ToggleSdkPaths,
    )]
    .spacing(14);
    if cfg!(all(windows, target_arch = "aarch64")) {
        content = content.push(text(localized_format!(lang,
            "Windows ARM64 chưa hỗ trợ giả lập Android cục bộ. Hãy kết nối thiết bị thật qua ADB.",
            "Local Android Emulator is unavailable on Windows ARM64. Connect a physical device via ADB."
        )).size(CAPTION));
    }
    if hub.creation_draft.is_some() {
        content = content.push(
            tool(lang.tr("Quay lại tạo máy"), Message::Create)
                .width(Length::Fill)
                .on_press_maybe((!hub.busy && !hub.stale).then_some(Message::Create)),
        );
    }
    let mut images = column![
        tool(
            lang.tr(if hub.images_loading {
                "Đang đọc…"
            } else {
                "Làm mới danh sách"
            }),
            Message::RefreshImages
        )
        .on_press_maybe((!hub.busy && !hub.images_loading).then_some(Message::RefreshImages))
    ]
    .spacing(10);
    match &hub.images {
        Err(error) => {
            images = images.push(text(lang.diagnostic(error)).size(CAPTION).style(error_text))
        }
        Ok(items) => {
            for item in items {
                let mut details = column![
                    text(if details_open {
                        format!("{} · API {}", item.version, item.version.api())
                    } else {
                        item.version.to_string()
                    })
                    .size(BODY)
                ]
                .spacing(6);
                if let Some(error) = &item.error {
                    details =
                        details.push(text(lang.diagnostic(error)).size(CAPTION).style(error_text));
                } else if let Some([major, minor, micro]) = item.revision {
                    details = details.push(
                        text(if details_open {
                            format!(
                                "{} · r{major}.{minor}.{micro}",
                                lang.tr("Đã có bản Android này")
                            )
                        } else {
                            lang.tr("Đã có bản Android này").to_owned()
                        })
                        .size(CAPTION)
                        .style(secondary_text),
                    );
                } else {
                    details = details
                        .push(
                            text(localized_format!(
                                lang,
                                "Chưa cài · Tải {:.2} GB",
                                "Not installed · Download {:.2} GB",
                                item.download_bytes as f64 / 1_000_000_000.
                            ))
                            .size(CAPTION)
                            .style(secondary_text),
                        )
                        .push(
                            tool(
                                lang.tr("Cài image Android"),
                                Message::OpenImageReview(item.version),
                            )
                            .on_press_maybe(
                                (!hub.busy && !hub.images_loading)
                                    .then_some(Message::OpenImageReview(item.version)),
                            ),
                        );
                }
                if item.revision.is_some() || item.usage.removal_pending || item.error.is_some() {
                    details = details.push(
                        text(match item.usage.allocated_bytes {
                            Some(bytes) => localized_format!(
                                lang,
                                "Đang chiếm {:.2} GiB",
                                "Allocated {:.2} GiB",
                                bytes as f64 / 1073741824.
                            ),
                            None => lang.tr("Chưa xác định dung lượng").to_owned(),
                        })
                        .size(CAPTION)
                        .style(secondary_text),
                    );
                    if !item.usage.references.is_empty() {
                        details =
                            details.push(text(lang.tr("Đang được tham chiếu bởi:")).size(CAPTION));
                        for reference in &item.usage.references {
                            details = details.push(
                                text(lang.image_reference(reference))
                                    .size(CAPTION)
                                    .style(secondary_text),
                            );
                        }
                    }
                    if let Some(reason) = &item.usage.blocked {
                        details = details.push(
                            text(lang.diagnostic(reason).into_owned())
                                .size(CAPTION)
                                .style(secondary_text),
                        );
                    } else {
                        details = details.push(
                            tool(
                                lang.tr(if item.usage.removal_pending {
                                    "Tiếp tục gỡ image"
                                } else {
                                    "Gỡ image"
                                }),
                                Message::AskImageRemoval(item.version),
                            )
                            .style(danger)
                            .on_press_maybe(
                                (!hub.busy && !hub.images_loading)
                                    .then_some(Message::AskImageRemoval(item.version)),
                            ),
                        );
                    }
                }
                images = images.push(details).push(horizontal_rule(1));
            }
        }
    }
    images = images.push(muted(lang.tr(
        "Image đã cài tách biệt với cache tải. Hub không tự gỡ image khi xóa máy.",
    )));
    if !stopped {
        content = content.push(
            text(lang.tr("Dừng tất cả máy trước khi lưu SDK hoặc Java."))
                .size(CAPTION)
                .style(warning_text),
        );
    }
    let mut sdk = column![
        if details_open {
            column![
                muted(lang.tr("Đường dẫn Android SDK đã cài")),
                path_field(
                    &hub.sdk_draft,
                    if cfg!(windows) {
                        r"C:\Users\…\AppData\Local\Android\Sdk"
                    } else {
                        "/Users/…/Library/Android/sdk"
                    },
                    editable,
                    Message::SdkPath
                ),
            ]
            .push_maybe(
                hub.sdk_verified
                    .then(|| muted(lang.tr("Đã kiểm tra và lưu"))),
            )
            .spacing(8)
        } else {
            column![hint(
                muted(lang.tr(if hub.sdk_verified {
                    "Đã kiểm tra và lưu"
                } else if hub.sdk_draft.trim().is_empty() {
                    "Chưa chọn đường dẫn"
                } else {
                    "Đã chọn thư mục"
                })),
                &hub.sdk_draft,
                iced::widget::tooltip::Position::Top,
            )]
        },
        tool(lang.tr("Kiểm tra và lưu SDK"), Message::SaveSdk)
            .style(pill)
            .on_press_maybe((editable && stopped).then_some(Message::SaveSdk)),
    ]
    .spacing(10);
    if overridden {
        sdk = sdk.push(muted(lang.tr(
            "ANDROID_SDK_ROOT đang ưu tiên. Bỏ biến môi trường rồi mở lại Hub để đổi SDK tại đây.",
        )));
    }
    sdk = sdk.push(
        text(lang.tr("Chưa hỗ trợ đổi SDK khi còn máy hoặc bản lưu trữ."))
            .size(CAPTION)
            .style(secondary_text),
    );
    content = content.push(section("Android SDK", sdk));
    let mut java = column![
        if details_open {
            column![
                muted(if cfg!(windows) {
                    "Java 17+ · x64"
                } else {
                    "Java 17+ · ARM64"
                }),
                path_field(
                    &hub.java_draft,
                    "/…/Contents/Home",
                    java_editable,
                    Message::JavaPath
                ),
                text(lang.tr("Chọn thư mục chứa bin/java."))
                    .size(CAPTION)
                    .style(secondary_text),
            ]
            .push_maybe(
                hub.java_verified
                    .then(|| muted(lang.tr("Đã kiểm tra và lưu"))),
            )
            .spacing(8)
        } else {
            column![hint(
                muted(lang.tr(if hub.java_verified {
                    "Đã kiểm tra và lưu"
                } else if hub.java_draft.trim().is_empty() {
                    "Chưa chọn đường dẫn"
                } else {
                    "Đã chọn thư mục"
                })),
                &hub.java_draft,
                iced::widget::tooltip::Position::Top,
            )]
        },
        tool(lang.tr("Kiểm tra và lưu Java"), Message::SaveJava)
            .style(pill)
            .on_press_maybe((java_editable && stopped).then_some(Message::SaveJava)),
    ]
    .spacing(10);
    if java_overridden {
        java = java.push(muted(lang.tr("Biến môi trường Java đang ưu tiên. Bỏ ANDROID_HUB_JAVA_HOME rồi mở lại Hub để đổi Java tại đây.")));
    }
    content = content
        .push(horizontal_rule(1))
        .push(section("Java", java))
        .push(horizontal_rule(1));
    content = content.push(section(lang.tr("Phiên bản Android"), images));
    let mut catalog = column![
        tool(
            lang.tr(if hub.managed_loading {
                "Đang đọc…"
            } else {
                "Làm mới danh sách"
            }),
            Message::RefreshManagedSdks
        )
        .on_press_maybe((!hub.busy && !hub.managed_loading).then_some(Message::RefreshManagedSdks)),
    ]
    .spacing(10);
    if let Some(error) = &hub.managed_error {
        catalog = catalog.push(
            text(lang.diagnostic(error))
                .size(CAPTION)
                .style(error_text)
                .wrapping(text::Wrapping::WordOrGlyph),
        );
    } else if !hub.managed_loading && hub.managed_sdks.sdks.is_empty() {
        catalog = catalog.push(muted(lang.tr("Chưa có SDK hoàn tất.")));
    }
    for sdk in &hub.managed_sdks.sdks {
        catalog = catalog.push(
            column![
                text(format!("Emulator {}", sdk.emulator_revision)).size(BODY),
                text(sdk.path.to_string_lossy().into_owned())
                    .size(CAPTION)
                    .wrapping(text::Wrapping::WordOrGlyph),
                tool(
                    lang.tr("Kiểm tra và sử dụng"),
                    Message::UseManagedSdk(sdk.path.clone())
                )
                .on_press_maybe(
                    (editable && java_editable && stopped && !hub.managed_loading)
                        .then(|| Message::UseManagedSdk(sdk.path.clone()))
                ),
            ]
            .spacing(8),
        );
    }
    if hub.managed_sdks.incomplete > 0 || hub.managed_sdks.skipped > 0 {
        catalog = catalog.push(
            text(localized_format!(
                lang,
                "{} lượt cài còn dở; {} mục không hợp lệ. Dữ liệu được giữ để kiểm tra.",
                "{} incomplete installations; {} invalid entries. Data is retained for inspection.",
                hub.managed_sdks.incomplete,
                hub.managed_sdks.skipped
            ))
            .size(CAPTION),
        );
    }
    catalog = catalog.push(
        tool(lang.tr("Chuẩn bị SDK mới"), Message::OpenSdkReview)
            .on_press_maybe((!hub.busy).then_some(Message::OpenSdkReview)),
    );
    content = content.push(section(lang.tr("SDK do Hub chuẩn bị"), catalog));
    content = content.push(
        tool(
            lang.tr(if hub.sdk_details {
                "Ẩn chi tiết"
            } else {
                "Thông tin thiết lập"
            }),
            Message::ToggleSdkDetails,
        )
        .style(quiet),
    );
    if hub.sdk_details {
        content = content.push(section(lang.tr("Thông tin thiết lập"), column![
            text(lang.tr("Cần Emulator, Platform-Tools, Command-line Tools và Java. Cài riêng image Google Play ARM64 cho phiên bản Android muốn dùng.").replace("ARM64",if cfg!(windows){"x86_64"}else{"ARM64"})).size(LABEL).style(secondary_text),
            muted(lang.tr("Đường dẫn được lưu cho những lần mở Hub sau.")),
            muted(lang.tr("Chọn thư mục chứa bin/java. Kiểm tra Java và công cụ SDK hiện tại trước khi lưu; có thể mất khoảng một phút.")),
        ].spacing(10)));
    }
    side_panel(
        panel_header(
            lang.tr("Thiết lập SDK"),
            close_button(lang, Message::CloseSdk),
        ),
        content,
        320.,
    )
}
