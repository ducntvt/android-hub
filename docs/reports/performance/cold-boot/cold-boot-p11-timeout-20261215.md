# P1.1 · Chờ luồng ảnh đầu tiên sau Start

Kết quả ngày 15/12/2026 trên Mac M2. Cả 5 lượt Cold Boot với thời hạn cũ đều phải mở lại luồng ảnh. Bản sửa nhận được ảnh ngay trên luồng đầu ở cả 5 lượt. Không có lượt nào cần người dùng can thiệp.

| Chỉ số | Giới hạn cũ | Bản sửa |
|---|---:|---:|
| Lượt hết hạn mở luồng ảnh | 5/5 | 0/5 |
| Số yêu cầu mở luồng mỗi lượt | 2 | 1 |
| Trung vị Start đến khung hình đầu | 11,433 s | 10,723 s |
| Trung vị Start đến Sẵn sàng | 12,836 s | 11,621 s |
| Trung vị thời lượng boot trong log emulator | 12,247 s | 11,282 s |

Bản sửa báo sẵn sàng sớm hơn ở 2/5 cặp. Trung vị thời gian boot của chính Android cũng giảm 0,965 giây. Với mẫu nhỏ và tải máy thay đổi, kết luận chắc nhất ở đây là loại bỏ lần mở lại luồng trong 5 lượt đo. Chưa thể quy toàn bộ chênh lệch tốc độ cho bản sửa.

**Trường hợp boot lâu.** Khi khởi tạo AVD lần đầu, emulator báo boot mất 25,263 giây và luồng đầu hết hạn một lần. Hub tự mở luồng thứ hai với giới hạn 8 giây và nhận hình lúc 24,768 giây. Lượt này được ghi riêng trong CSV, không tính vào 5 cặp. Nếu server im lặng, lần thử lại đầu tiên có thể chậm tối đa 12 giây so với trước.

**Cách đo.** Một bản QA có ghi mốc thời gian chạy cả hai chế độ, ép thời hạn 8 giây cho nhóm old, dùng chính sách mới cho nhóm new. Cùng một AVD riêng Android 16 Google Play ARM64, 4 CPU, RAM 3072 MiB, 720 × 1280, 120 Hz, GPU host, Cold Boot. Thứ tự old trước ở cặp lẻ và new trước ở cặp chẵn. Không đổi giới hạn xác nhận input 2 giây.

[Dữ liệu từng lượt](cold-boot-p11-timeout-20261215.csv). Connected, headers, frame, compact và ready tính bằng giây từ Start đến lần đầu kết nối kênh, nhận phản hồi luồng ảnh, nhận ảnh tại UI, xử lý xong cỡ hiển thị và dựng giao diện ở trạng thái Sẵn sàng. Boot là thời lượng giây theo emulator. First_timeout_ms là giới hạn thực cấp cho yêu cầu đầu. Streams đếm yêu cầu mở luồng, timeouts đếm lần chờ phản hồi luồng quá hạn. Phép đo không bao gồm độ trễ màn hình vật lý.
