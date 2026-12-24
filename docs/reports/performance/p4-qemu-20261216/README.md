# P4 · CPU của QEMU khi truyền và hiển thị ảnh

**Giữ cấu hình hiện tại.** Yêu cầu ảnh ở kích thước gốc thay cho khung vuông giảm 9,9% tổng CPU khi không chạm và 0,2% khi chạm, tính trên cả hai phiên. Mục tiêu là giảm ít nhất 10% tổng CPU, FPS UI giảm tối đa 5% và p95 chạm tăng tối đa 5 ms. Thử nghiệm không đạt nên không đưa thay đổi vào app.

## Chi phí khi nội dung chuyển động, không chạm

| Phiên | Chế độ | CPU QEMU | CPU Hub | Tổng CPU | FPS Android | FPS nhận | FPS UI |
|---|---|---:|---:|---:|---:|---:|---:|
| 1 | A · Không stream | 116,42% | 0,67% | 117,08% | 55,27 | 0 | 0 |
| 1 | B · Chỉ nhận | 126,14% | 16,31% | 142,46% | 58,05 | 57,73 | 0 |
| 1 | C · Hiện tại | 186,64% | 43,09% | 229,72% | 58,04 | 57,76 | 52,87 |
| 1 | D · Kích thước gốc | 163,24% | 37,21% | 200,45% | 58,70 | 58,42 | 55,07 |
| 2 | A · Không stream | 75,65% | 0,71% | 76,36% | 59,24 | 0 | 0 |
| 2 | B · Chỉ nhận | 85,42% | 12,52% | 97,95% | 59,55 | 59,58 | 0 |
| 2 | C · Hiện tại | 79,71% | 24,72% | 104,43% | 59,92 | 59,98 | 59,86 |
| 2 | D · Kích thước gốc | 76,42% | 24,30% | 100,72% | 58,95 | 59,00 | 58,72 |

- Chênh lệch A → B lặp lại ở hai phiên. Bật stream làm CPU QEMU tăng khoảng 9,7–9,8 điểm phần trăm và CPU Hub tăng 11,8–15,6 điểm. Hub nhận khoảng 203–209 MiB RGBA mỗi giây khi chỉ nhận.
- B → C làm CPU riêng Hub tăng 26,78 và 12,20 điểm. CPU QEMU cũng thay đổi theo tải nền. Không thể gán toàn bộ mức tăng tổng CPU cho bước vẽ.
- Tải phiên 1 dao động mạnh. Khi không stream, QEMU từ 188,11% ở lượt đầu xuống 90,99–94,65% ở ba lượt sau. Nếu bỏ vòng đầu ở cả hai phiên, tổng CPU C/D là 146,42% / 128,37% (giảm 12,3%). Kết quả nhạy với cách chọn mẫu. Mức giảm 12,7% của phiên 1 chỉ còn 3,6% ở phiên 2 khi lấy đủ bốn vòng.

## Khi có thao tác chạm

| Phiên | Chế độ | Tổng CPU | FPS UI | p95 chạm |
|---|---|---:|---:|---:|
| 1 | C | 155,66% | 51,87 | 85,86 ms |
| 1 | D | 153,52% | 48,70 | 93,24 ms |
| 2 | C | 108,74% | 59,33 | 66,93 ms |
| 2 | D | 110,35% | 59,67 | 67,01 ms |
| Cả hai | C | 132,20% | 55,60 | 78,92 ms |
| Cả hai | D | 131,94% | 54,18 | 80,74 ms |

Cả 320 lần chạm đều có phản hồi. Ở phiên 1, D giảm FPS UI khoảng 6,1% và tăng p95 chạm 7,38 ms. Ở phiên 2, D tăng tổng CPU khoảng 1,5%. Cả C và D đều trả ảnh 720 × 1280. Việc đổi tham số yêu cầu không làm giảm số byte mỗi ảnh.

Không có lỗi stream trong các khoảng lấy mẫu. Cửa sổ không có focus lúc bắt đầu từng lượt. Lượt 11 phiên 1 (B) có hai lần đổi focus. Chỉ thử một máy ở hướng dọc với fixture ngoại tuyến. Chưa kiểm tra game thực tế, Google Play hoặc hai máy.

## Cách đo

Ngày 16/12/2026, Apple M2, Android Emulator 37.2.12.0, GPU host, Android 16 Google Play ARM64. Một AVD 720 × 1280, 4 vCPU, RAM 3072 MiB, cấu hình 120 FPS. Hai phiên khởi động trên cùng AVD. Trong mỗi phiên giữ nguyên PID QEMU và Hub, chạy cùng fixture chuyển động ngoại tuyến. Bản debug từ cây làm việc P2 trên nền `b467f77`, bật các tính năng QA P2 và FRAME_METRICS. Bộ điều khiển chỉ có trong bản tạm.

- **A** đóng hẳn phiên display của Hub. QEMU tiếp tục chạy. Cửa sổ Hub vẫn mở để đo chi phí nền của chính Hub. Dùng riêng cột CPU QEMU để đánh giá emulator khi không truyền ảnh.
- **B** mở lại stream RGBA như hiện tại. Sau ảnh đầu tiên, chỉ giữ ảnh mới nhất, không đánh thức UI để vẽ. Ảnh đầu tiên nằm ngoài thời gian đo.
- **C** mở stream và hiển thị như QA P2. Yêu cầu khung tối đa 1280 × 1280, giữ tỷ lệ gốc.
- **D** giống C nhưng truyền width và height bằng 0 để yêu cầu kích thước gốc theo [giao thức của emulator](../../../../crates/infrastructure/proto/emulator_controller.proto). Không thay đổi kích thước màn hình Android, định dạng RGBA hay giới hạn FPS.

Chờ 90 giây ở phiên 1 và 120 giây ở phiên 2 sau khi fixture đã hiển thị. Mỗi lượt đóng phiên display, chờ 2,4 giây, mở lại theo chế độ rồi chờ thêm 3 giây trước khi lấy mẫu 12 giây. Mỗi phiên có bốn vòng không chạm để mỗi chế độ xuất hiện một lần ở mỗi vị trí. Tiếp theo là tám lượt có chạm, mỗi lượt gửi 20 lần qua DeviceInput cách nhau khoảng 600 ms.

| Phiên | Không chạm | Có chạm |
|---|---|---|
| 1 | ABDC, BCAD, CDBA, DACB | CDDCDCCD |
| 2 | BCAD, ABDC, DACB, CDBA | DCCDCDDC |

[Dữ liệu theo lượt](qemu.csv) lấy chênh lệch thời gian CPU tích lũy từ ps chia cho thời gian thực. 100% bằng một lõi. Tổng gồm hai tiến trình Hub và QEMU. FPS guest lấy từ mức tăng Total frames rendered của dumpsys gfxinfo cho fixture. FPS nhận và lưu lượng RGBA dựa trên cửa sổ FRAME_METRICS khoảng một giây. FPS UI đếm số ảnh Hub lấy trong khoảng đo. Không đo FPS quét vật lý hay điện năng. Các giá trị bảng là trung bình theo lượt, trừ p95 chạm lấy thứ hạng gần nhất trên [các lần chạm](taps.csv) từ khi gửi đến khi UI lấy ảnh đổi màu tại tâm.
