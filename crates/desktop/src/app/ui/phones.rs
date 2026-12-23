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
                    Status::Ready if active && state.live => "Đang chiếu · Chỉ xem",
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
