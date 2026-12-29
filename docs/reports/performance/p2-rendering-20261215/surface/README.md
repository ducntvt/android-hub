# P2.6 · VSync và số bộ đệm trên Metal

Giữ AutoVsync với hai bộ đệm. Khi mở hai máy, tắt VSync làm tổng CPU tăng 6,3% và p95 chạm tăng 11,38 ms. Thêm một bộ đệm giúp UI lấy thêm 1,19 FPS mỗi ô nhưng tổng CPU tăng 1,5%. Cả hai phương án đều không đạt mục tiêu giảm 10% tổng CPU.

| Máy | Chế độ | CPU Hub | CPU Hub + QEMU | FPS UI mỗi ô | Chờ p50 / p95 (ms) | Vẽ và gửi (ms) | p95 khoảng cách ảnh (ms) | p95 chạm (ms) |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | A · VSync | 43,99% | 233,99% | 57,35 | 0,047 / 10,29 | 2,36 | 27,95 | 77,79 |
| 1 | B · Tắt VSync | 44,84% | 202,00% | 58,38 | 0,048 / 6,96 | 2,30 | 25,35 | 75,13 |
| 1 | C · VSync, ba bộ đệm | 45,02% | 184,71% | 57,91 | 0,049 / 9,74 | 2,19 | 27,19 | 79,52 |
| 2 | A · VSync | 60,29% | 342,78% | 35,70 | 0,072 / 28,80 | 7,85 | 72,03 | 171,08 |
| 2 | B · Tắt VSync | 60,76% | 364,35% | 34,37 | 0,070 / 25,71 | 11,15 | 71,76 | 182,46 |
| 2 | C · VSync, ba bộ đệm | 63,51% | 347,94% | 36,89 | 0,077 / 27,31 | 7,71 | 60,77 | 160,02 |

## Ảnh hưởng của tải nền

- Trong 36 lượt đo, cửa sổ không có focus và không ghi nhận thay đổi focus. Không có lỗi stream trong khoảng đo. Cả 720 lần chạm đều có phản hồi. Chưa thể kết luận cho trường hợp cửa sổ có focus.
- CPU QEMU dao động mạnh sau khi khởi động. Nếu chỉ lấy lượt 10–18 mỗi bố cục (ba lượt mỗi chế độ), tổng CPU một máy A/B/C là 142,87% / 141,61% / 133,58%. Chênh lệch khi tắt VSync giảm từ 13,7% còn 0,9%. Không đủ bằng chứng để quy mức tiết kiệm cho VSync.
- Trong nửa sau khi chạy hai máy, tổng CPU A/B/C là 268,15% / 293,56% / 284,36%, p95 chạm là 92,64 / 107,40 / 95,94 ms. Lợi thế p95 của ba bộ đệm không lặp lại. p95 chờ lấy texture xấp xỉ 32,5 ms ở cả ba chế độ.
- Không tái hiện thời gian chờ trung vị khoảng 39 ms của P2.5. Chênh lệch tải và trạng thái cửa sổ giữa các phiên khiến việc so sánh trực tiếp thiếu tin cậy. Trong nửa sau, cấu hình A nhận 59,07 FPS mỗi máy, UI lấy 42,97 FPS mỗi ô và gọi present 61,03 lần/giây cho cả cửa sổ. Nên đo số lần vẽ khi chỉ một ô có ảnh mới, thời gian từ Notify đến FrameReady và số ảnh bị thay trong lúc chờ UI trước khi thử gom yêu cầu vẽ của hai ô.

## Cách đo

Apple M2, Android 16 Google Play ARM64, mỗi máy 720 × 1280, 4 vCPU, 3072 MiB, cài đặt 120 FPS. Bản debug từ cây làm việc trên nền `b467f77`, bật các cờ P2.3 và texture trực tiếp P2.5. Fixture ngoại tuyến có chuyển động. Sau khi xác nhận fixture hiển thị, chờ 45 giây trước mỗi bố cục. Không khởi động lại guest giữa các chế độ.

| Mã | Cấu hình wgpu | desired_maximum_frame_latency | Số drawable tối đa trên Metal |
|---|---|---:|---:|
| A | AutoVsync | 1 | 2 |
| B | AutoNoVsync | 1 | 2 |
| C | AutoVsync | 2 | 3 |

- Trong bản sao tạm của iced_wgpu 0.13.5, cấu hình lại surface trước khi lấy texture, giữ nguyên kích thước, định dạng và alpha. Metal báo hỗ trợ Fifo và Immediate. wgpu-hal 0.19.5 đặt số drawable tối đa bằng độ trễ cấu hình cộng một trên thiết bị này. Chỉ A và B chọn được qua launcher. C cần thay đổi compositor trong bản đo.
- Mỗi bố cục chạy sáu hoán vị ABC, BCA, CAB, ACB, CBA, BAC. Mỗi lần chuyển chờ 2 giây rồi đo 11 giây. Gửi 20 lần chạm qua DeviceInput cách nhau khoảng 550 ms, luân phiên hai ô khi chạy hai máy. [Thời gian chạm](taps.csv) tính từ gửi sự kiện cho đến lúc UI lấy ảnh đổi màu ở tâm đúng ô. p95 theo thứ hạng gần nhất của toàn bộ mẫu trong nhóm.
- [Dữ liệu từng lượt](surface.csv) ghi CPU tích lũy từ ps chia thời gian thực, 100% bằng một lõi. FPS nhận theo FRAME_METRICS từng giây. FPS UI đếm số lần lấy ảnh thành công chia thời gian và số ô. slowest_fps là FPS của ô chậm nhất. gap_p95_us là trung bình p95 từng cửa sổ đo của từng ô. focused ghi trạng thái lúc bắt đầu và focus_changes đếm sự kiện trong lượt.
- Đo đồng hồ CPU quanh get_current_texture (acquire_us là trung vị, acquire_p95_us là p95). draw_submit_present_us là trung vị khoảng thời gian từ khi lấy được texture đến khi frame.present trả về. presents_s đếm số lần gọi thành công mỗi giây trên cả cửa sổ. Các số này không đo thời điểm màn hình quét ảnh, thời gian GPU xử lý hay hiện tượng xé hình. Bảng tổng hợp lấy trung bình theo lượt, trừ p95 chạm.

## Kiểm tra thu nhỏ riêng sau phép đo

Sau khi ghi đủ 36 lượt, bước thu nhỏ ở cấu hình A hết hạn sau 8 giây. Lần thử lại với hai máy qua Iced và hai lần thử AppKit trực tiếp trên cửa sổ QA trống đều hết hạn sau 12 giây. AppKit báo cửa sổ có thể thu nhỏ, không toàn màn hình, vẫn hiện, ứng dụng không active và isMiniaturized vẫn false. Chưa xác định nguyên nhân. Không ghi nhận được chu kỳ thu nhỏ và khôi phục nào ở P2.6. Không tính các lần thử này vào bảng trên. Hub thoát với mã 0 sau mỗi lần thử.
