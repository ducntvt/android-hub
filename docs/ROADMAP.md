# Lộ trình Android Hub

Cập nhật ngày 15/12/2026. [PLAN](PLAN.md) mô tả chức năng hiện có.
Các mục dưới đây thể hiện thứ tự ưu tiên, chưa ấn định phiên bản hoặc ngày phát hành.
Ưu tiên những thay đổi giúp người mới dùng được ứng dụng và bảo vệ dữ liệu đang có.

## Bây giờ

| Việc cần làm | Khi nào có thể coi là hoàn thành |
| --- | --- |
| Đơn giản hóa giao diện và hướng dẫn [US-074](stories/US-074-general-audience.md) | Kiểm tra cả hai ngôn ngữ trên cửa sổ nhỏ và lớn. Các nút vẫn truy cập được, thông số mở lại được và bản nháp được giữ khi thu gọn |
| Kiểm tra lần đầu sử dụng trên Mac sạch | Từ bản cài đặt, người mới có thể chọn SDK và Java, xử lý đường dẫn sai, xem điều khoản, thử lại khi tải gián đoạn và mở máy đầu tiên |
| Kiểm tra độ ổn định | Thử chuyển máy, nhập liệu, kết nối lại sau khi Mac ngủ, đóng Hub và mở lại bằng dữ liệu thử riêng. Ghi lại lỗi và cách tái hiện |

## Tiếp theo

- **Khôi phục thành máy mới.** Xác minh bản sao, phiên bản Android và dung lượng
  trước khi tạo. Nếu thất bại, giữ nguyên bản sao cùng các máy hiện có.
- **Hiệu năng một và hai máy.** Đo tài nguyên Hub và từng máy khi hiển thị,
  ẩn và thu nhỏ. Phân biệt số khung hình nhận với số hiển thị. Chỉ chọn
  biện pháp giảm tải sau khi có [số liệu](METRICS.md).
- **Khả năng tiếp cận.** Kiểm tra thứ tự bàn phím, nhãn và trạng thái thực tế
  với VoiceOver theo [US-043](stories/US-043-native-hub-accessibility.md).
- **Thao tác thường dùng.** Đánh giá nhu cầu chụp màn hình và khởi động lại
  đúng máy đang chọn, kể cả khi mở hai máy.

## Để sau

- Cân nhắc cấu hình hiệu năng có sẵn và tự mở lại bố cục gần nhất dựa trên phản hồi.
- Nếu mở phân phối công khai, kiểm tra quyền phân phối, ký và công chứng ứng dụng,
  quy trình cập nhật và khả năng cài đặt trên máy sạch trước khi mở quyền tải.
- Chỉ mở rộng sang nền tảng khác hoặc thêm định dạng cài đặt khi có nhu cầu cụ thể.

## Cập nhật tài liệu

Khi hành vi thay đổi, sửa [PLAN](PLAN.md), hướng dẫn Việt/Anh liên quan và
[nhật ký thay đổi](../CHANGELOG.md). Ghi bằng chứng vào [story](stories/README.md)
rồi cập nhật ưu tiên tại đây. [TASKS](TASKS.md), [UX roadmap cũ](UX-ROADMAP.md)
và các báo cáo giữ lại bối cảnh tại thời điểm viết.
