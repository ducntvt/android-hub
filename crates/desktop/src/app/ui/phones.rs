use super::*;
use crate::app::mirror::{self, Event, Tool};
use crate::app::workspace::{
    CARD_GAP, DEVICE_HEADER_HEIGHT, FRAME, NavigationLayout, screen_size, split_header_width,
};
use android_hub_infrastructure::mirror::{Action, Phone, VideoOptions};
use android_hub_infrastructure::mirror::{Failure, Status};
use iced::widget::column;

pub(super) fn section(hub: &Hub) -> Element<'_, Message> {
    let lang = hub.language;
    let state = &hub.mirror;
    let mut body = column![
        row![
            text(lang.tr("Điện thoại USB")).size(LABEL),
            Space::with_width(Length::Fill),
            button(text(lang.tr(if state.help { "Ẩn" } else { "Hướng dẫn" })).size(CAPTION))
                .padding([5, 8])
                .style(quiet)
                .on_press(Message::Mirror(Event::Help))
        ]
        .align_y(Alignment::Center)
    ]
    .spacing(6);
    if state.help {
        let guide = lang.tr("Samsung · Cài đặt → Thông tin điện thoại → Thông tin phần mềm. Chạm 7 lần vào Số hiệu bản tạo. Bật Gỡ lỗi USB trong Tùy chọn nhà phát triển. Cắm cáp dữ liệu và cho phép Mac này.");
        body = body.push(muted(guide));
    }
    match &state.devices {
        None => body = body.push(muted(lang.tr("Đang chờ ADB · Kiểm tra SDK"))),
        Some(list) if list.is_empty() => {
            body = body.push(muted(lang.tr("Cắm cáp và bật Gỡ lỗi USB")))
        }
        Some(list) => {
            for p in list {
                let active = state.active.as_ref() == Some(p);
                let status = match p.status {
                    Status::Unauthorized => "Cho phép gỡ lỗi trên điện thoại",
                    Status::Offline => "Ngoại tuyến · Cắm lại cáp",
                    Status::Ready if active && state.size.is_some() => "Đang chiếu",
                    Status::Ready if active => "Đang kết nối…",
                    Status::Ready => "Sẵn sàng",
                };
                let name = if list.len() > 1 {
                    format!("{} · #{}", p.name(), p.id)
                } else {
                    p.name().to_owned()
                };
                if !name
                    .to_lowercase()
                    .contains(&hub.search.trim().to_lowercase())
                    && !p
                        .label
                        .to_lowercase()
                        .contains(&hub.search.trim().to_lowercase())
                {
                    continue;
                }
                let selected = hub.usb_phone() == Some(p);
                let menu = state.menu == Some(p.id);
                let summary = state
                    .versions
                    .get(&p.id)
                    .map(|v| format!("Android {v} · {}", lang.tr(status)))
                    .unwrap_or_else(|| lang.tr(status).to_owned());
                let selection = device_button(
                    hub,
                    name,
                    summary,
                    &format!("{} · USB · {}", p.label, lang.tr(status)),
                    selected || active,
                    Some(Message::Mirror(Event::Select(p.id))),
                );
                let mut row_content = column![
                    row![
                        selection,
                        hint(
                            icon_tool(Icon::More, Message::Mirror(Event::Menu(p.id)))
                                .padding(7)
                                .style(quiet),
                            lang.tr("Tùy chọn thiết bị"),
                            iced::widget::tooltip::Position::Right
                        )
                    ]
                    .align_y(Alignment::Center)
                ];
                if menu {
                    if active {
                        row_content = row_content
                            .push(tool(lang.tr("Dừng chiếu"), Message::Mirror(Event::Stop)));
                    } else if p.status == Status::Ready && state.active.is_none() {
                        row_content = row_content.push(tool(
                            lang.tr("Bắt đầu chiếu"),
                            Message::Mirror(Event::Start(p.id)),
                        ));
                    }
                    if selected && hub.state.as_ref().is_some_and(|s| !s.profiles.is_empty()) {
                        row_content = row_content.push(tool(
                            lang.tr("Trở về máy ảo"),
                            Message::Mirror(Event::Leave),
                        ));
                    }
                    row_content = row_content.push(
                        container(
                            text(format!("{} · USB #{}", p.label, p.id))
                                .size(CAPTION)
                                .style(secondary_text),
                        )
                        .padding(8),
                    );
                }
                let item = container(row_content)
                    .width(Length::Fill)
                    .style(move |theme| {
                        if selected || menu {
                            surface(theme, Surface::Selected, CONTROL_RADIUS)
                        } else {
                            Default::default()
                        }
                    });
                body = body.push(item);
            }
        }
    }
    if let Some(failure) = state.error {
        body = body.push(muted(lang.tr(match failure {
            Failure::Device => "Mất kết nối USB. Hãy cắm lại cáp.",
            Failure::Timeout => "Quá thời gian. Mở khóa rồi thử lại.",
            Failure::Server => "Không mở được scrcpy. Kiểm tra quyền gỡ lỗi USB.",
            Failure::Video => "Luồng H.264 bị gián đoạn. Hãy thử lại.",
            Failure::Decoder => "Không giải mã được video. Hãy thử lại.",
        })));
    }
    container(body).padding([8, 0]).into()
}

pub(super) fn stop(hub: &Hub) -> Element<'static, Message> {
    hint(
        icon_tool(Icon::Stop, Message::Mirror(Event::Stop)).style(quiet),
        hub.language.tr("Dừng chiếu"),
        iced::widget::tooltip::Position::Bottom,
    )
    .into()
}

pub(super) fn card<'a>(hub: &'a Hub, phone: &'a Phone, size: iced::Size) -> Element<'a, Message> {
    let lang = hub.language;
    let state = &hub.mirror;
    let active = state.active.as_ref() == Some(phone);
    let nav = NavigationLayout::phone(size.width);
    let chrome = if active { nav.height() + CARD_GAP } else { 0. }
        + if hub.split {
            DEVICE_HEADER_HEIGHT + CARD_GAP
        } else {
            0.
        };
    let fit = screen_size(
        size,
        state.size.unwrap_or((1080, 2400)),
        hub.host_display.map_or(1., |d| d.scale),
        chrome,
    );
    let mut body = column![].align_x(Alignment::Center).spacing(CARD_GAP);
    if hub.split {
        let mut header = row![
            text(phone.name().to_owned())
                .size(LABEL)
                .width(Length::Fill)
        ]
        .align_y(Alignment::Center);
        if state.focused {
            header = header.push(icon(Icon::Keyboard));
        }
        if active {
            header = header.push(stop(hub));
        }
        body = body.push(
            container(header)
                .width(split_header_width(fit.width + FRAME, size.width))
                .height(DEVICE_HEADER_HEIGHT)
                .center_y(DEVICE_HEADER_HEIGHT),
        );
    }
    if !active {
        let label = match phone.status {
            Status::Ready => "Sẵn sàng kết nối",
            Status::Unauthorized => "Cho phép gỡ lỗi trên điện thoại",
            Status::Offline => "Ngoại tuyến · Cắm lại cáp",
        };
        let mut intro = column![
            icon(Icon::Device),
            heading_text(phone.name().to_owned(), SECTION),
            text(
                state
                    .versions
                    .get(&phone.id)
                    .map(|v| format!("Android {v} · USB"))
                    .unwrap_or_else(|| format!("{} · USB", phone.label))
            )
            .size(LABEL)
            .style(secondary_text),
            muted(lang.tr(label))
        ]
        .align_x(Alignment::Center)
        .spacing(12);
        if phone.status == Status::Ready {
            intro = intro.push(
                tool(
                    lang.tr(if state.error.is_some() {
                        "Thử lại"
                    } else {
                        "Bắt đầu chiếu"
                    }),
                    Message::Mirror(Event::Start(phone.id)),
                )
                .style(primary),
            );
        }
        body = body.push(
            container(intro)
                .padding(12)
                .center_x(fit.width.max(190.).min(size.width))
                .center_y(fit.height)
                .style(|theme| surface(theme, Surface::Panel, 18.)),
        );
    } else {
        if state.size.is_some() && !hub.modal_open() {
            let focused = state.focused;
            body = body.push(
                container(mirror::screen(state))
                    .width(fit.width + FRAME)
                    .height(fit.height + FRAME)
                    .padding(FRAME / 2.)
                    .style(move |theme: &Theme| container::Style {
                        background: focused.then(|| theme.palette().primary.into()),
                        ..Default::default()
                    }),
            );
        } else {
            body = body.push(workspace::waiting_screen(
                lang.tr("Đang kết nối…"),
                false,
                fit.width,
                fit.height,
            ));
        }
        let ready = state.size.is_some() && !hub.modal_open();
        let input = |a| ready.then_some(Message::Mirror(Event::Send(state.input_epoch, a)));
        body = body.push(workspace::navigation(
            lang,
            nav,
            workspace::Actions {
                back: input(Action::Key(4)),
                home: input(Action::Key(3)),
                recent: input(Action::Key(187)),
                rotate: input(Action::Rotate),
                clipboard: ready.then_some(Message::UsbTool(Tool::Clipboard(state.input_epoch))),
                install: (ready && !state.installing)
                    .then(|| Message::UsbTool(Tool::Install(phone.clone()))),
                capture: ready.then(|| Message::UsbTool(Tool::Screenshot(phone.clone()))),
                quieter: input(Action::Key(25)),
                louder: input(Action::Key(24)),
                mute: input(Action::Key(164)),
            },
        ));
    }
    container(body)
        .center_x(size.width)
        .center_y(size.height)
        .into()
}

pub(super) fn settings<'a>(hub: &'a Hub, phone: &Phone) -> Element<'a, Message> {
    let s = &hub.mirror;
    let lang = hub.language;
    let opts = s.options;
    let quality = |label, auto, native| {
        tool(
            lang.tr(label),
            Message::Mirror(Event::Options(VideoOptions { native, ..opts }, auto)),
        )
        .padding([7, 10])
        .style(if auto == s.auto && (auto || native == opts.native) {
            primary
        } else {
            quiet
        })
    };
    let choice = |label: String, next: VideoOptions| {
        tool(label, Message::Mirror(Event::Options(next, s.auto)))
            .padding([7, 12])
            .style(if next == opts { primary } else { quiet })
    };
    let mut fps = row![].spacing(5);
    for value in [30, 45, 60] {
        fps = fps.push(choice(
            value.to_string(),
            VideoOptions { fps: value, ..opts },
        ));
    }
    let mut rate = row![].spacing(5);
    for value in [4, 8, 12, 16, 24] {
        rate = rate.push(choice(
            value.to_string(),
            VideoOptions {
                mbps: value,
                ..opts
            },
        ));
    }
    let info = s
        .size
        .map(|(w, h)| format!("USB · {w} × {h} · H.264"))
        .unwrap_or_else(|| format!("USB · {}", phone.label));
    let fields = column![
        heading_text(phone.name().to_owned(), SECTION),
        text(info).size(LABEL).style(secondary_text),
        horizontal_rule(1),
        muted(lang.tr("Chất lượng")),
        row![
            quality("Tự động", true, true),
            quality("Gốc", false, true),
            quality("Mượt", false, false)
        ]
        .spacing(5),
        muted(lang.tr("Tự động thử độ phân giải gốc trước, rồi giảm xuống 1920 px nếu cần.")),
        muted(lang.tr("FPS tối đa")),
        fps,
        muted("Bitrate (Mbps)"),
        rate,
        muted(lang.tr("Đổi cấu hình video sẽ kết nối lại phiên chiếu.")),
        horizontal_rule(1),
        checkbox(lang.tr("Giữ máy thức khi sạc"), opts.stay_awake).on_toggle_maybe(Some(
            move |on| Message::Mirror(Event::Options(
                VideoOptions {
                    stay_awake: on,
                    ..opts
                },
                s.auto
            ))
        )),
        checkbox(lang.tr("Tắt màn hình khi chiếu"), s.screen_off).on_toggle_maybe(
            s.size
                .is_some()
                .then_some(|off: bool| Message::Mirror(Event::Power(!off)))
        ),
        muted(lang.tr("Chỉ chép văn bản từ Mac khi bấm nút clipboard.")),
    ]
    .spacing(12);
    side_panel(
        panel_header(
            lang.tr("Cấu hình thiết bị"),
            close_button(lang, Message::ToggleSettings),
        ),
        fields,
        320.,
    )
}
