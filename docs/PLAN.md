# Android Hub hiện tại

Cập nhật ngày 15/12/2026. Bản phát hành gần nhất là [v0.5.0](../CHANGELOG.md).
Các thay đổi giao diện sau bản này được ghi riêng ở cuối trang.
Xem [lộ trình](ROADMAP.md) để biết thứ tự ưu tiên.

## Dành cho ai?

Android Hub giúp người dùng phổ thông chạy ứng dụng Android trên Mac dùng chip
Apple Silicon. Người dùng có thể mở một máy hoặc đặt hai máy cạnh nhau,
chuyển qua lại giữa các ứng dụng và giữ dữ liệu riêng cho từng máy.
Mục tiêu là để người dùng tạo, điều khiển và quản lý máy mà ít phải chỉnh
thông số kỹ thuật.

## Những gì người dùng có thể làm trong v0.5.0

| Nhu cầu | Cách Hub hỗ trợ | Giới hạn cần biết |
| --- | --- | --- |
| Bắt đầu | Chọn SDK và Java, kiểm tra công cụ, tải bản Android sau khi xem dung lượng và điều khoản | Cần macOS 15 trở lên. Hub chưa đóng gói sẵn SDK, Java hoặc ảnh hệ thống. Bản tải hiện cần quyền truy cập kho riêng |
| Tạo máy | Đặt tên, chọn điện thoại hoặc máy tính bảng, chọn Android 12–16, mặc định 16 | Muốn đổi phiên bản Android phải tạo máy mới |
| Sử dụng hằng ngày | Tìm, mở, dừng máy, xem một hoặc hai màn hình tự vừa cửa sổ, chỉnh âm lượng riêng từng máy | Chọn màn hình trước khi gõ. Dùng bảng nhớ tạm cho tiếng Việt có dấu |
| Cài ứng dụng | Dùng Google Play khi khả dụng hoặc cài một tệp APK vào máy đã chọn | Chưa hỗ trợ XAPK, APK chia nhỏ hoặc cập nhật qua tệp APK |
| Tùy chỉnh | Đổi tên, hướng màn hình, CPU, RAM, giới hạn FPS và độ phân giải được hỗ trợ khi máy dừng | Giới hạn FPS là mức yêu cầu. Độ phân giải máy tính bảng được chọn lúc tạo |
| Quản lý dữ liệu | Sao lưu khi máy dừng, kiểm tra tính toàn vẹn, khôi phục và xem dung lượng | Chỉ khôi phục vào máy còn đăng ký và tương thích. Xóa vĩnh viễn không thể hoàn tác |
| Xử lý sự cố | Xem thông báo, lịch sử, tài nguyên và kiểm tra kết nối theo yêu cầu | Kết quả kiểm tra mạng chỉ phản ánh điểm truy cập được kiểm tra |

Hub có giao diện tiếng Việt và tiếng Anh, hỗ trợ chế độ sáng, tối hoặc theo hệ thống.
Khi thoát bình thường, Hub dừng các máy đã đăng ký. Nếu dừng thất bại, Hub ở lại để
người dùng xử lý. Sau sự cố hoặc buộc thoát, máy Android có thể vẫn chạy.

## Giao diện trong mã nguồn sau v0.5.0

- Khi mở **Thiết lập SDK** từ form tạo máy, chọn **Quay lại tạo máy** để tiếp tục
  bản nháp trong cùng phiên. Hub kiểm tra lại môi trường trước khi cho phép tạo.
- Tiêu đề cấu hình giữ tên máy đã lưu. Khi sửa, nút lưu và hủy ở cuối bảng
  vẫn hiển thị khi cuộn.
- Màn hình chính giữ các nút điều khiển và rút gọn hướng dẫn.
- Khi tạo máy, thông số chỉ hiện trong **Cấu hình nâng cao**. Trong cấu hình máy,
  tên và hướng màn hình luôn hiện. Mở **Cấu hình nâng cao** để xem độ phân giải,
  RAM, CPU và giới hạn FPS.
- Trong **Thiết lập SDK**, mở **Đường dẫn và thông số** để sửa đường dẫn SDK,
  Java hoặc xem API và số bản sửa đổi. Các nút kiểm tra và lưu luôn hiện.

Xem [thiết lập](SETUP.vi.md), [kiến trúc](ARCHITECTURE.md) và
[hướng dẫn phát triển](DEVELOPMENT.md) để tra cứu chi tiết.
