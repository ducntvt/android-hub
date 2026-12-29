# P2.0 và P2.1 · Sàng lọc trên macOS ARM64 ngày 15/12/2026

Nhánh `feature/p2-adaptive-rendering`, nền `b467f77`. Một AVD QA Android 16 Google Play ARM64, 720 × 1280, 4 vCPU, RAM 3072 MiB. Profile đặt 120 FPS, nguồn thực tế khoảng 60 FPS. APK ngoại tuyến vẽ hình tròn chuyển động liên tục. Có thể tạo lại tải tương đương bằng [fixture input](../../../../tests/android-input/InputActivity.java) với `adb -s SERIAL_QA shell am start -S -n local.androidhub.inputqa/.InputActivity --ez motion true` trên AVD QA đã cài fixture.

## Lượt đầu

[Bảng đo](results.csv) giữ thứ tự thời gian. Cùng binary debug tối ưu hóa, cùng PID và có bật [bộ đếm QA](../../../development/METRICS.md). Bản đo tạm dùng AppKit thu nhỏ thật và đổi chính sách đánh thức UI trong cùng một phiên. Đối chứng mô phỏng chính sách cũ bằng cách báo mọi ảnh hợp lệ. Hai dòng show là lúc cửa sổ mở trước và sau. Mỗi dòng chờ 2 giây, đo khoảng 6 giây. CPU tính từ chênh lệch thời gian CPU của từng PID chia cho thời gian thực, 100% tương ứng một lõi. RSS lấy cuối khoảng. Tốc độ ảnh dùng các bản ghi một giây kết thúc trong khoảng đo.

| Khi thu nhỏ | Lượt | CPU Hub trung vị (min–max) | CPU QEMU trung vị | FPS nhận | FPS UI lấy |
|---|---:|---:|---:|---:|---:|
| full · báo mọi ảnh | 5 | 36,44% (24,29–39,91) | 95,01% | 59,61 | 34,61 |
| slow · báo tối đa 5 lần/giây | 4 | 11,31% (10,63–25,08) | 101,92% | 59,57 | 4,74 |
| pause · giữ ảnh mới nhất | 5 | 21,47% (10,48–22,28) | 89,39% | 60,00 | 0 |

Ghép theo thứ tự xuất hiện của full và pause, mức giảm CPU Hub tương đối là 59,6%, 56,9%, 41,1%, 43,5%, 44,2%. Chênh lệch giữa hai trung vị là 14,97 điểm phần trăm. Tải thay đổi nhiều trong suốt phiên, nhất là QEMU sau khởi động. Các lượt slow phân bố lệch về đầu phiên. Chưa thể xếp hạng slow với pause hay quy mức giảm QEMU và RSS cho thay đổi này.

Chọn pause để QA vì không cần tạo image handle liên tục khi cửa sổ nằm trong Dock. Vẫn giữ luồng ảnh, một ô chờ, thông báo lỗi, khung đầu lúc boot hoặc kết nối lại và phản hồi clipboard. Ở trạng thái này Hub vẫn nhận khoảng 221 MB RGBA mỗi giây. Đây là kích thước dữ liệu ảnh hợp lệ, chưa đo lưu lượng trên dây hay số bản sao bộ nhớ.

## Thử nghiệm ngắt riêng luồng ảnh

[Lượt thứ hai](probe.csv) khởi động lại cùng AVD, dùng PID mới. Trong bản đo tạm, stream đóng RPC ảnh khi đã thu nhỏ và có ảnh đến, giữ client input, mở lại RPC ảnh khi thoát chế độ thử. CPU Hub trung vị giảm từ 10,98% (pause) xuống 1,00% (stream) qua ba cặp ngắn. QEMU tương ứng 81,83% và 74,54%, có một mẫu pause lên 282,07%. Mẫu nhỏ và nhiễu do boot.

Mã thử nghiệm ngắt stream và điều khiển tự động cửa sổ chỉ có trong bản đo tạm. Cần thử riêng thời gian mở lại stream với ảnh tĩnh, mất kết nối khi đang ẩn, xác thực lại phiên, lần chạm đầu, đổi máy và thoát app trước khi cân nhắc đưa vào Hub. Số đo 30 lần khôi phục dưới đây chỉ áp dụng cho pause.

## Khôi phục khi vẫn nhận ảnh

[30 lần mở lại](restore.csv) đều có ảnh mới, không có lỗi stream trong chuỗi kiểm tra. Trung vị 11,06 ms, p95 theo thứ hạng gần nhất 20,17 ms, tối đa 22,57 ms. Bắt đầu tính khi Hub ghi nhận cửa sổ đã khôi phục và kết thúc khi UI lấy một ảnh nhận sau mốc đó. Không tính hoạt ảnh Dock, thời gian trước khi Hub nhận thông báo, GPU trình bày hoặc độ trễ chạm. Kiểm thử đơn vị kiểm tra riêng trường hợp chỉ còn ảnh cũ trong ô chờ.

## Phạm vi quyết định

Chỉ bật pause trong launcher QA P2. Chưa đủ dữ liệu để bật mặc định. Cần hoàn thành [ma trận P2](../../../archive/DISPLAY-PERFORMANCE.vi.md) gồm chi phí bật bộ đếm, lượt dài 60 giây, FPS hoạt động 60/120, hai máy, GPU, swap, kiểm tra âm thanh, input đầu cuối và hồi quy 5 lần Cold Boot. Các CSV ở đây là đo sàng lọc, chưa phải kết quả kiểm thử tải dài.

Xem thêm [đo ngắt luồng ảnh và phản hồi chạm](stream/README.md) ở vòng tiếp theo.

Xem [P2.3 và kiểm tra hai AVD](input/README.md) để đối chiếu độ trễ kéo thả khi hàng đợi bận.

Xem [P2.4 · ba lượt 10 phút trên giao diện Hub](soak/README.md) và [biểu đồ tương tác](soak/charts.html).

Xem [P2.5 · CPU, thời gian tải ảnh và phản hồi chạm theo renderer](renderer/README.md).

Xem [P2.6 · VSync và số bộ đệm trên Metal](surface/README.md).
