# Chiếu màn hình Android qua ADB trên macOS

Bản QA dùng Mac Apple M2 và AVD Android 16 ARM64 riêng, màn hình 720 × 1280.
Chưa đo điện thoại Samsung thật, cáp USB, độ trễ từ thao tác đến màn hình
hoặc mức tiêu thụ pin. Không suy ra tốc độ của điện thoại từ AVD.

## Cách thử

Bản thử tạm cho phép chọn đúng một AVD qua transport ID đã đối chiếu tên.
Bản giao cho người dùng loại AVD khỏi danh sách và chỉ bắt đầu khi bấm Chiếu.
Hai bản dùng chung giao thức video scrcpy-server 5.2, H.264, giới hạn cạnh dài
1920 px và 60 FPS, bitrate mục tiêu 12 Mbps. Bản đo chuyển động dùng khoảng
keyframe yêu cầu 1 giây. Không mở cổng TCP chuyển tiếp.

- Xoay dọc → ngang → dọc trả về 720 × 1280, 1280 × 720 và 720 × 1280.
  Mỗi lượt, AVFoundation trả về pixel buffer đang hiển thị sau hai giây.
- Chạy [ứng dụng thử chuyển động](../../../../tests/android-input/InputActivity.java)
  với cờ motion. Đọc bộ đếm tích lũy của AVSampleBufferVideoRenderer mỗi ba giây.
  Trình đo và tự chọn AVD chỉ có trong bản QA tạm.
- Đóng cửa sổ video ở giây 17. Hub kết thúc phiên, không còn tiến trình
  scrcpy-server hoặc tệp hub-*.jar trên AVD.
- Trong lượt khác, dừng AVD khi đang chiếu. Hub kết thúc phiên và nhận trạng
  thái offline, sau đó xóa thiết bị khỏi danh sách.

| Mốc gần đúng (giây) | Tổng frame | Rơi | Hỏng |
|---:|---:|---:|---:|
| 3 | 162 | 0 | 0 |
| 6 | 312 | 0 | 0 |
| 9 | 495 | 0 | 0 |
| 12 | 675 | 0 | 0 |
| 15 | 850 | 0 | 0 |

Trung bình 56,7 FPS ở đầu ra theo bộ đếm AVFoundation. Số này không tính
frame bị bỏ trước decoder và không đo khoảng cách giữa từng lần quét màn hình.
Công cụ tự động hóa giao diện macOS không khởi động được, nên chưa kiểm tra
bằng mắt bố cục thanh bên hoặc thao tác bấm nút.

## Xác minh trên Samsung

1. Dùng cáp dữ liệu, bật USB debugging. Kiểm tra trạng thái chờ cấp quyền
   và việc điện thoại xuất hiện sau khi đồng ý trên máy.
2. Bấm Chiếu, cuộn danh sách dài liên tục, đổi dọc/ngang, mở video không DRM.
3. Thử rút cáp khi đang phát và khi màn hình đứng yên. Cắm lại, kiểm tra
   Hub nhận phiên mới và chỉ chiếu sau khi chọn lại.
4. Kiểm tra khi có nhiều emulator và khi có hai điện thoại cùng model.
