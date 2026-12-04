use super::*;
use crate::app::wireless::{Event, Outcome, Secret};
use android_hub_infrastructure::physical::wireless::{Endpoint, Error, ServiceKind};
use iced::widget::column;

pub(super) fn view(hub: &Hub) -> Element<'_, Message> {
    let lang = hub.language;
    let state = &hub.physical.wireless;
    if !state.open {
        return tool(lang.tr("Kết nối Wi-Fi…"), Message::Wireless(Event::Open))
            .width(Length::Fill)
            .into();
    }
    let enabled = !state.busy();
    let mut content = column![
        row![text(lang.tr("Wireless debugging")).width(Length::Fill), close_button(lang, Message::Wireless(Event::Close))].align_y(Alignment::Center),
        text(lang.tr("Android 11+: bật Gỡ lỗi không dây và dùng cùng mạng Wi-Fi với Mac. Hub không tự bật cài đặt điện thoại.")).size(CAPTION),
        tool(lang.tr("Tìm dịch vụ Wi-Fi"), Message::Wireless(Event::Refresh)).on_press_maybe(enabled.then_some(Message::Wireless(Event::Refresh))),
    ].spacing(10);
    for service in &state.services {
        let label = match service.kind {
            ServiceKind::Pairing => "Ghép đôi",
            ServiceKind::Connect => "Kết nối",
        };
        content = content.push(
            tool(
                format!("{} · {}", lang.tr(label), service.endpoint),
                Message::Wireless(Event::Select(service.clone())),
            )
            .width(Length::Fill)
            .on_press_maybe(enabled.then_some(Message::Wireless(Event::Select(service.clone())))),
        );
    }
    content = content.push(text(lang.tr("Không tìm thấy mDNS? Nhập IP:cổng trên điện thoại. Cổng ghép đôi và cổng kết nối là hai cổng khác nhau.")).size(CAPTION));
    content = content.push(section(lang.tr("1. Ghép đôi bằng mã"), column![
        text(lang.tr("Chọn Ghép đôi thiết bị bằng mã trên điện thoại.")).size(CAPTION),
        text_input("192.168.1.2:40001", &state.pair_address).padding(10).on_input_maybe(enabled.then_some(|v| Message::Wireless(Event::PairAddress(v)))),
        text_input(lang.tr("Mã 6 chữ số"), &state.code.0).secure(true).padding(10).on_input_maybe(enabled.then_some(|v| Message::Wireless(Event::Code(Secret(v))))),
        text(lang.tr("Mã chỉ dùng lần này; ghép đôi cấp quyền ADB cho máy Mac. Có thể thu hồi quyền trên điện thoại.")).size(CAPTION),
        tool(lang.tr("Ghép đôi"), Message::Wireless(Event::Pair)).style(primary)
            .on_press_maybe((enabled && state.code.0.len() == 6 && Endpoint::parse(&state.pair_address).is_ok()).then_some(Message::Wireless(Event::Pair))),
    ].spacing(8)));
    content = content.push(section(lang.tr("2. Kết nối thiết bị đã ghép đôi"), column![
        text(lang.tr("Dùng IP:cổng ở màn hình Gỡ lỗi không dây chính, không dùng cổng trong hộp mã ghép đôi.")).size(CAPTION),
        text_input("192.168.1.2:40002", &state.connect_address).padding(10).on_input_maybe(enabled.then_some(|v| Message::Wireless(Event::ConnectAddress(v)))),
        tool(lang.tr("Kết nối"), Message::Wireless(Event::Connect)).style(primary)
            .on_press_maybe((enabled && Endpoint::parse(&state.connect_address).is_ok()).then_some(Message::Wireless(Event::Connect))),
    ].spacing(8)));
    if state.busy() {
        content = content
            .push(text(lang.tr("Đang chờ ADB…")))
            .push(tool(lang.tr("Hủy"), Message::Wireless(Event::Cancel)));
    }
    if let Some(result) = &state.result {
        let label = match result {
            Ok(Outcome::Services(_)) => "Đã tìm dịch vụ. Chọn đúng địa chỉ trên điện thoại.",
            Ok(Outcome::Paired) => {
                "Đã ghép đôi. Tiếp tục với cổng kết nối; nếu ADB đã tự kết nối, chọn thiết bị trong danh sách."
            }
            Ok(Outcome::Connected) => {
                "ADB đã nhận kết nối. Chọn dòng Wi-Fi trong danh sách rồi bấm Xem màn hình."
            }
            Err(Error::Address) => {
                "Nhập địa chỉ IP nội bộ và cổng hợp lệ, ví dụ 192.168.1.2:40001."
            }
            Err(Error::Code) => "Mã ghép đôi phải có đúng 6 chữ số.",
            Err(Error::Server) => {
                "Không truy cập được ADB hoặc mDNS. Kiểm tra ADB; có thể nhập địa chỉ thủ công."
            }
            Err(Error::Rejected) => {
                "ADB từ chối. Kiểm tra mã mới, đúng cổng, cùng mạng và Wireless debugging."
            }
            Err(Error::Protocol) => {
                "Phản hồi ADB không hợp lệ. Kiểm tra Platform-Tools hoặc nhập địa chỉ thủ công."
            }
            Err(Error::OutcomeUnknown) => {
                "Chưa xác định kết quả. ADB có thể đã xử lý yêu cầu; kiểm tra điện thoại và danh sách thiết bị trước khi thử lại."
            }
            Err(Error::Canceled) => "Đã hủy thao tác đang chờ.",
        };
        content = content.push(text(lang.tr(label)).size(CAPTION));
    }
    content = content.push(text(lang.tr("Dừng xem chỉ đóng phiên của Hub. ADB dùng chung và quyền ghép đôi vẫn còn; Hub không ngắt kết nối của công cụ khác.")).size(CAPTION));
    section(lang.tr("Điện thoại qua Wi-Fi"), content)
}
