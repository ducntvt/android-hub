# Android Hub hiện tại

Android Hub quản lý máy ảo Android trên Mac Apple Silicon chạy macOS 15 trở lên.
Hub cũng có thể chiếu và điều khiển một điện thoại Android qua USB. Xem
[nhật ký thay đổi](../../CHANGELOG.md) để đối chiếu từng phiên bản và
[lộ trình](ROADMAP.md) để biết những phần còn cần kiểm chứng.

## Chức năng và giới hạn

| Nhu cầu | Cách Hub hỗ trợ | Giới hạn cần biết |
| --- | --- | --- |
| Bắt đầu | Chọn SDK và Java, kiểm tra công cụ, tải bản Android sau khi xem dung lượng và điều khoản | Cần macOS 15 trở lên. Hub chưa đóng gói sẵn SDK, Java hoặc ảnh hệ thống. Bản tải hiện cần quyền truy cập kho riêng |
| Tạo máy | Đặt tên, chọn điện thoại hoặc máy tính bảng, chọn Android 12–16, mặc định 16 | Muốn đổi phiên bản Android phải tạo máy mới |
| Sử dụng hằng ngày | Tìm, mở, dừng máy, xem một hoặc hai màn hình tự vừa cửa sổ, chỉnh âm lượng riêng từng máy | Chọn màn hình trước khi gõ. Có thể chụp ảnh PNG. Dùng bảng nhớ tạm cho tiếng Việt có dấu |
| Cài ứng dụng | Dùng Google Play khi khả dụng hoặc cài một tệp APK vào máy đã chọn | Chưa hỗ trợ XAPK, APK chia nhỏ hoặc cập nhật qua tệp APK |
| Tùy chỉnh | Đổi tên, hướng màn hình, CPU, RAM, giới hạn FPS và độ phân giải được hỗ trợ khi máy dừng | Giới hạn FPS là mức yêu cầu. Độ phân giải máy tính bảng được chọn lúc tạo |
| Quản lý dữ liệu | Sao lưu khi máy dừng, kiểm tra tính toàn vẹn, khôi phục và xem dung lượng | Chỉ khôi phục vào máy còn đăng ký và tương thích. Xóa vĩnh viễn không thể hoàn tác |
| Xử lý sự cố | Xem thông báo, lịch sử, tài nguyên và kiểm tra kết nối theo yêu cầu | Kết quả kiểm tra mạng chỉ phản ánh điểm truy cập được kiểm tra |
| Điện thoại USB | Chiếu một điện thoại hoặc đặt cạnh một máy ảo. Có thể chụp ảnh, gửi văn bản, xoay và cài APK | Cần bật gỡ lỗi USB và cấp quyền cho Mac. Không truyền âm thanh. Dừng chiếu vẫn giữ điện thoại hoạt động |
| Cập nhật Hub | Kiểm tra GitHub Releases khi mở Hub hoặc từ Cài đặt Hub | Cần truy cập được bản phát hành. Bản phát triển và liên kết dùng cách tải thủ công |

## Giao diện và phiên làm việc

- Hub hỗ trợ tiếng Việt và tiếng Anh với bốn lựa chọn giao diện gồm Hệ thống, Sáng, Tối và Gundam.
- Khi tạo máy, mở **Cấu hình nâng cao** để xem thông số. Từ **Thiết lập SDK**, chọn **Quay lại tạo máy** để tiếp tục bản nháp. Hub kiểm tra lại môi trường.
- Khi sửa cấu hình, tên và hướng màn hình luôn hiện. RAM, CPU, độ phân giải và FPS nằm trong **Cấu hình nâng cao**. Nút lưu và hủy vẫn hiện khi cuộn.
- Khi thoát bình thường, Hub dừng các máy ảo đã đăng ký. Nếu dừng thất bại, Hub giữ cửa sổ để người dùng xử lý. Sau sự cố hoặc buộc thoát, máy ảo có thể vẫn chạy.

Xem [thiết lập](../guides/SETUP.vi.md), [kiến trúc](../development/ARCHITECTURE.md) và
[hướng dẫn phát triển](../development/DEVELOPMENT.md) để tra cứu chi tiết.
