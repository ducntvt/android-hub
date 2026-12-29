# P4 · Truyền ảnh qua bộ nhớ dùng chung trên macOS

Bật MMAP trong QA P2 để thử tiếp. Giữ nguyên bản release. Tổng CPU gộp hai phiên giảm 10,54% khi chạm và 18,22% khi chỉ có chuyển động. Phần tiết kiệm ổn định nhất nằm ở Hub. Khi chạm, CPU QEMU gần như giữ nguyên (81,04% và 81,05%). Chưa có bằng chứng rằng MMAP giảm tải của riêng QEMU khi thao tác.

| Nội dung | Chế độ | CPU Hub | Tổng CPU | FPS UI | p95 chạm |
|---|---|---:|---:|---:|---:|
| Chuyển động | C · gRPC | 30,99% | 125,69% | 57,02 | — |
| Chuyển động | D · MMAP | 21,32% | 102,79% | 57,52 | — |
| Có chạm | C · gRPC | 32,96% | 114,00% | 55,13 | 83,82 ms |
| Có chạm | D · MMAP | 20,94% | 101,98% | 56,66 | 68,69 ms |

## Mức độ ổn định

| Phiên | Tổng CPU chuyển động C → D | Mức giảm | Tổng CPU có chạm C → D | Mức giảm |
|---|---:|---:|---:|---:|
| 1 | 125,32 → 89,13% | 28,88% | 98,45 → 96,25% | 2,23% |
| 2 | 126,05 → 116,44% | 7,63% | 129,55 → 107,71% | 16,86% |

- Mốc giảm 10% tổng CPU đạt khi gộp mẫu. Trong 12 cặp lượt liền nhau có chạm, 6 cặp đạt mốc và trung vị mức giảm là 9,23%. CPU QEMU của lượt đầu phiên 1 lên đến 239,91%. Nếu bỏ bốn lượt đầu mỗi pha trong mỗi phiên, mức giảm khi chỉ có chuyển động còn 4,6%, khi chạm là 12,35%. Có thay đổi focus trong quá trình đo, ghi ở CSV.
- 480/480 lần chạm có phản hồi. Không ghi nhận lỗi stream trong các khoảng đo. Trong 17.162 ảnh C và 17.166 ảnh D, không phát hiện dải màu lệch hoặc mã màu sai. D có 8 lần lặp mã liên tiếp, C có 0. Chưa thể xác nhận mọi pixel của mọi ảnh đều nhất quán.
- Bản đo riêng ép từng chế độ và kiểm tra độ dài payload. Bản đóng gói QA có thêm cơ chế dùng dữ liệu inline nếu không cấp phát được vùng nhớ, nếu emulator trả ảnh inline hoặc khi kết nối lại sau lỗi stream. Đã thử khởi chạy app đóng gói với dữ liệu trống. Chưa kiểm tra tình huống emulator từ chối MMAP trên máy thật.
- Có một phiên QA khác đang chạy trên máy khi cập nhật. CPU của phiên đó không được cộng vào số liệu. Tải hệ thống có thể ảnh hưởng kết quả.

## Phạm vi và cách đo

Apple M2, Android Emulator 37.2.12.0, GPU host, Android 16 Google Play ARM64. Một AVD dọc 720 × 1280, 4 vCPU, RAM 3072 MiB, cài đặt 120 FPS. Hai phiên khởi động cùng AVD. Mỗi phiên giữ nguyên PID Hub và QEMU. Bản debug tạm từ cây làm việc P2 trên nền `b467f77`, bật cùng cờ QA và đo FRAME_METRICS.

- C dùng streamScreenshot mặc định. Mỗi phản hồi gRPC chứa 3.686.400 byte RGBA.
- D dùng [ImageTransport.MMAP](../../../../crates/infrastructure/proto/emulator_controller.proto) trên cùng RPC. Mở một vùng nhớ POSIX riêng cho từng stream với tên ngẫu nhiên, quyền 0600 và kích thước 3.686.400 byte. Hub ánh xạ chỉ đọc, gỡ tên sau ảnh đầu và giải phóng ánh xạ khi đóng stream. Kiểm tra kích thước, xác nhận payload pixel gRPC trống và sao chép dữ liệu sang bộ đệm của Hub để đưa vào renderer P2.5. Vẫn có một lần sao chép ở Hub. Cả C và D đều yêu cầu khung tối đa 1280 × 1280 và nhận ảnh 720 × 1280.
- Fixture chuyển động ngoại tuyến có hai dải màu, cùng mã tăng theo khung hình. Kiểm tra 126 điểm (x = 18 và 701, y từ 160 đến 1152 cách nhau 16 pixel) trên từng ảnh nhận. Đếm ảnh có điểm lệch màu, mã sai và số lần lặp mã liên tiếp trong mỗi lượt. Kiểm tra mẫu không loại trừ xé hình ở vùng khác. Lượt hiệu chỉnh ban đầu dùng y = 128 trúng thanh tiêu đề Android đã dừng trước khi đo.
- Sau kiểm tra đường truyền, chờ 95 giây ở phiên 1, 120 giây ở phiên 2. Mỗi lượt ngắt phiên display, chờ 2,4 giây, mở lại, xác nhận ảnh và chờ thêm 3 giây trước 12 giây đo. Trong pha có thao tác, gửi 20 lần chạm cách nhau khoảng 600 ms mỗi lượt.

| Phiên | Chuyển động, không chạm | Chuyển động có chạm |
|---|---|---|
| 1 | CDDC DCCD CDDC | DCCD CDDC DCCD |
| 2 | DCCD CDDC DCCD | CDDC DCCD CDDC |

[Dữ liệu từng lượt](mmap.csv) dùng chênh lệch thời gian CPU từ ps chia thời gian thực. Tổng chỉ gồm QEMU và Hub, 100% bằng một lõi. FPS Android dựa trên gfxinfo của fixture. FPS nhận và lưu lượng RGBA tính từ FRAME_METRICS theo cửa sổ khoảng một giây. Cột rgba_mib_s là lượng ảnh giải mã ở Hub cho cả hai chế độ, không phải băng thông gRPC. FPS UI đếm ảnh Hub lấy trong khoảng đo. Các bảng dùng trung bình theo lượt. Riêng p95 dùng thứ hạng gần nhất từ [từng lần chạm](taps.csv), từ khi gửi DeviceInput đến khi UI nhận ảnh đổi màu tại tâm, chưa tính thời gian màn hình trình bày. Chưa thử xoay, hai máy, game hoặc Google Play.
