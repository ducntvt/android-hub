# Lộ trình Android Hub

[Phạm vi hiện tại](PLAN.md) mô tả các tính năng đã có. Các mục dưới đây chưa có lịch phát hành.

## Cần kiểm chứng

| Phạm vi | Bằng chứng còn thiếu |
| --- | --- |
| Giao diện | [US-074](../stories/US-074-general-audience.md) và [US-075](../stories/US-075-minimal-ui.md) đã triển khai. Bổ sung kiểm tra cả hai ngôn ngữ ở nhiều kích thước, gồm nút chụp ảnh và bản nháp khi thu gọn |
| Cài đặt lần đầu | [US-025](../stories/US-025-managed-sdk-installer.md) đã thử đường dẫn SDK và Java có sẵn. Còn thiếu lượt cài trên Mac sạch, gồm xem điều khoản, tải gói, gián đoạn khi tải và công bố SDK, thử lại và mở máy đầu tiên |
| Phiên làm việc | [Cuộn](../stories/US-011-device-scroll.md) và [thứ tự nhả chạm](../stories/US-012-input-release-order.md) đã triển khai. Còn thiếu thử ngắt kết nối giữa lúc cuộn, giữ kết hợp cuộn và nối lại sau khi Mac ngủ. Thử tải trực tiếp khi hàng đợi đầy đã hoãn |
| Điện thoại USB | [Báo cáo USB](../reports/android/usb/usb-mirror-20261223.md) dùng AVD. Cần thử thiết bị thật, cấp quyền, xoay, rút và cắm lại cáp, chọn đúng đích khi có nhiều điện thoại, độ trễ và pin |
| Hiệu năng | Trước khi bật MMAP mặc định, cần chạy lâu trên hai máy, đo bộ nhớ sau khi mở lại, thử xoay, thu nhỏ, khôi phục, đường dự phòng khi emulator từ chối MMAP. Xem [kết quả thử ban đầu](../archive/DISPLAY-PERFORMANCE.vi.md). |

## Tiếp theo

- **Khôi phục thành máy mới.** Xác minh bản sao, phiên bản Android và dung lượng
  trước khi tạo. Nếu thất bại, giữ nguyên bản sao cùng các máy hiện có.
- **Hiệu năng một và hai máy.** Đo tài nguyên Hub và từng máy khi hiển thị,
  ẩn và thu nhỏ. Phân biệt số khung hình nhận với số hiển thị. Chỉ chọn
  biện pháp giảm tải sau khi có [số liệu](../development/METRICS.md).
- **Khả năng tiếp cận.** Đánh giá tích hợp macOS AX, công bố tên, vai trò và trạng thái của các điều khiển rồi thử thao tác bằng VoiceOver theo [US-043](../stories/US-043-native-hub-accessibility.md).
- **Thao tác thường dùng.** Đánh giá nhu cầu khởi động lại đúng máy đang chọn khi mở hai máy. Chụp ảnh đã có trên máy ảo và điện thoại USB.

## Để sau

- Cân nhắc cấu hình hiệu năng có sẵn và tự mở lại bố cục gần nhất dựa trên phản hồi.
- Nếu mở phân phối công khai, kiểm tra quyền phân phối, ký và công chứng ứng dụng,
  quy trình cập nhật và khả năng cài đặt trên máy sạch trước khi mở quyền tải.
- Chỉ mở rộng sang nền tảng khác hoặc thêm định dạng cài đặt khi có nhu cầu cụ thể.

## Cập nhật tài liệu

Khi hành vi thay đổi, sửa [PLAN](PLAN.md), hướng dẫn Việt/Anh liên quan và
[nhật ký thay đổi](../../CHANGELOG.md). Ghi bằng chứng vào [story](../stories/README.md)
rồi cập nhật ưu tiên tại đây. [TASKS](../archive/TASKS.md), [UX roadmap cũ](../archive/UX-ROADMAP.md)
và các báo cáo giữ lại bối cảnh tại thời điểm viết.
