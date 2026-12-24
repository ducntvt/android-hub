# Phát hiện Android khởi động xong · 15/12/2026

Trong CSV gốc, `old` là bản gốc và `p0` là bản tăng nhịp kiểm tra khởi động.

Hub báo sẵn sàng sớm hơn trong 5/5 cặp thử. Trung vị từ Start đến trạng thái Sẵn sàng giảm 3,108 giây (19,4%). Thời gian Android khởi động gần như giữ nguyên.

| Trung vị | Bản gốc | Tăng nhịp kiểm tra |
|---|---:|---:|
| Start đến sys.boot_completed | 11,436 s | 11,546 s |
| Start đến frame đầu | 10,579 s | 12,780 s |
| Start đến Sẵn sàng | 16,043 s | 12,935 s |
| Từ Android hoàn tất đến Hub phát hiện | 4,256 s | 0,308 s |
| Từ phát hiện đến xử lý xong DPI và font | 0,385 s | 0,173 s |
| Từ Android hoàn tất đến Sẵn sàng | 4,682 s | 1,094 s |
| Số lần bắt đầu kiểm tra boot | 5 | 12 |

[Dữ liệu 10 lượt](boot-detection-20261215.csv). Mỗi cặp chạy bản gốc trước, bản tăng nhịp kiểm tra sau trên cùng AVD đã khởi tạo. Hai bản cùng dùng mã nguồn workspace ở đầu lần thử, chỉ khác hai thay đổi về kiểm tra khởi động. Bản đo tạm tự gửi StartDevice, ghi thời điểm và dùng cổng QA 5678. Mac M2 16 GiB, Android 16 Google Play ARM64, 4 vCPU, RAM 3072 MiB, 720 × 1280, 120 Hz, GPU host, tắt snapshot. Không gộp với các lần đo trước hay thử nghiệm điều chỉnh nhịp kiểm tra.

Các cột android, frame, detected, compact, ready tính bằng giây từ Start. ADB độc lập đọc sys.boot_completed cách khoảng 150 ms cộng thời gian chạy lệnh. Frame là khung hình đầu Hub nhận. Detected là lần đầu Hub xác minh boot thành công. Compact là lúc Hub nhận kết quả cấu hình hiển thị thành công. Ready là lần dựng giao diện đầu tiên đủ điều kiện Sẵn sàng, bao gồm hình ảnh và kết nối input. Chưa đo độ trễ chạm hay thời điểm pixel hiển thị trên màn hình Mac.

Lag = detected − android, apply = compact − detected, gap = ready − android. Apply có thể gồm lần xác minh lặp lại khi kết nối input thay đổi. Polls đếm số lần bắt đầu observe_boot, mỗi lần có thể gọi nhiều lệnh ADB. Tính các khoảng theo từng lượt trước khi lấy trung vị.

Bản tăng nhịp kiểm tra giảm thời gian chờ kiểm tra nhưng gọi kiểm tra thường xuyên hơn. Frame đầu có trung vị trễ hơn 2,201 giây. Trong 3/5 lượt tăng nhịp kiểm tra, Hub đã xử lý xong cấu hình trước khi có frame. Cần đo thêm chi phí CPU của ADB và thời gian kết nối stream trước khi quy nguyên nhân. Cỡ mẫu nhỏ, thứ tự chạy cố định và tải nền không được kiểm soát.

Đọc lại độc lập xác nhận cả 10 lượt đạt DPI 272 và font_scale 0,85. Một lượt đo riêng với bản tăng nhịp kiểm tra sau khi reset DPI và đặt font_scale 1,0 cũng khôi phục đúng cả hai giá trị. Lượt này không tính vào thống kê.
