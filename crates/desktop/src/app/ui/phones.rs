use super::*;
use crate::app::mirror::Event;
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
                let mut item = row![
                    column![
                        text(if list.len() > 1 {
                            format!("{} · #{}", p.label, p.id)
                        } else {
                            p.label.clone()
                        })
                        .size(BODY),
                        text(lang.tr(status)).size(CAPTION).style(secondary_text)
                    ]
                    .spacing(3)
                    .width(Length::Fill)
                ]
                .spacing(4)
                .align_y(Alignment::Center);
                if active {
                    item = item.push(tool(lang.tr("Dừng"), Message::Mirror(Event::Stop)));
                } else if p.status == Status::Ready && state.active.is_none() {
                    item = item.push(
                        tool(lang.tr("Chiếu"), Message::Mirror(Event::Start(p.id))).style(primary),
                    );
                }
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
    container(body).padding([8, 4]).into()
}

pub(super) fn stage<'a>(
    hub: &'a Hub,
    phone: &'a android_hub_infrastructure::mirror::Phone,
) -> Element<'a, Message> {
    use crate::app::mirror;
    use android_hub_infrastructure::mirror::Action;
    let state = &hub.mirror;
    let lang = hub.language;
    let dimensions = state
        .size
        .map(|(w, h)| format!("{w} × {h}"))
        .unwrap_or_else(|| lang.tr("Đang kết nối…").to_owned());
    let quality = |scaled, label| {
        tool(lang.tr(label), Message::Mirror(Event::Quality(scaled))).style(
            if state.scaled == scaled {
                primary
            } else {
                quiet
            },
        )
    };
    let nav = |icon, label, code| {
        let msg = Message::Mirror(Event::Send(state.input_epoch, Action::Key(code)));
        hint(
            icon_tool(icon, msg.clone())
                .style(quiet)
                .on_press_maybe(state.size.is_some().then_some(msg)),
            lang.tr(label),
            iced::widget::tooltip::Position::Bottom,
        )
    };
    let tools = row![
        icon(Icon::Device),
        heading_text(phone.label.clone(), SECTION),
        text(dimensions).size(LABEL).style(secondary_text),
        Space::with_width(Length::Fill),
        quality(false, "Gốc"),
        quality(true, "Mượt"),
        Space::with_width(10),
        nav(Icon::Back, "Quay lại", 4),
        nav(Icon::Home, "Màn hình chính", 3),
        nav(Icon::Recent, "Ứng dụng gần đây", 187),
        Space::with_width(10),
        tool(lang.tr("Dừng chiếu"), Message::Mirror(Event::Stop))
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    let display: Element<'a, Message> = if state.size.is_some() {
        mirror::screen(state)
    } else {
        container(muted(lang.tr("Đang kết nối…")))
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    };
    column![
        container(tools).padding([10, 18]),
        horizontal_rule(1),
        container(display)
            .padding(8)
            .width(Length::Fill)
            .height(Length::Fill),
        container(
            text(lang.tr("Bấm để chạm và nhập phím · Kéo để vuốt · Chuột phải để quay lại"))
                .size(CAPTION)
                .style(secondary_text)
        )
        .center_x(Length::Fill)
        .padding([6, 12])
    ]
    .into()
}
