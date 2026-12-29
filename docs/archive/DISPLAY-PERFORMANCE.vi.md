# P2 · Hiệu năng hiển thị và thao tác trong Android Hub

> Xem [các phép thử còn lại](../product/ROADMAP.md#cần-kiểm-chứng) và [cách đo hiện hành](../development/METRICS.md).

Đề xuất ngày 15/12/2026. Mốc đối chứng ban đầu là develop tại `b467f77`. Ghi lại SHA thực tế khi bắt đầu mỗi vòng A/B. Các ngưỡng dưới đây là mục tiêu thử nghiệm và cần xem lại sau khi có số liệu nền.

## Kết quả P2 và P4 ngày 16/12/2026

- [QA P2](../development/METRICS.md) gộp theo dõi thu nhỏ, tạm ngừng stream khi có chuyển động, gộp sự kiện kéo, texture riêng mỗi ô và MMAP trên macOS. Các tối ưu này cần cờ QA trên bản debug. Giữ đường truyền mặc định của release và giữ VSync.
- [Đo P2](../reports/performance/p2-rendering-20261215/README.md) gồm hiển thị, thao tác và bài thử 30 phút trước khi thêm MMAP. [Thử kích thước ảnh gốc](../reports/performance/p4-qemu-20261216/README.md) không đạt mục tiêu nên không áp dụng.
- [Đo MMAP](../reports/performance/p4-mmap-20261216/README.md) trên một máy ghi nhận tổng CPU khi thao tác giảm 10,54% và p95 chạm giảm từ 83,82 xuống 68,69 ms. Mức giảm CPU khác nhau giữa hai phiên. Có 8 lần lặp mã trên 17.166 ảnh MMAP.
- Trước khi bật mặc định, cần kiểm tra hai máy chạy lâu với MMAP, bộ nhớ sau đóng và mở lại, xoay màn hình, thu nhỏ, khôi phục, đường dự phòng khi emulator từ chối MMAP và game thực tế.

## Đề xuất ban đầu

Các mục bên dưới ghi lại giả thuyết và tiêu chí trước thử nghiệm. Xem kết quả ở đầu trang và [hướng dẫn đo hiện hành](../development/METRICS.md) trước khi thử lại.

### Mục tiêu

Giảm CPU, mức sử dụng bộ nhớ và công việc GPU khi thu nhỏ cửa sổ hoặc dùng hai máy. Khi người dùng quay lại, ưu tiên hiển thị ảnh mới và phản hồi thao tác đầu tiên. Giữ cấu hình FPS đã chọn, trạng thái máy Android, Cold Boot, âm thanh và kiểm tra danh tính thiết bị.

### Mốc đối chứng và câu hỏi cần đo

- [Display session](../../crates/infrastructure/src/display.rs) đọc ảnh RGBA qua gRPC, kiểm tra kích thước rồi thay khung hình cũ trong một ô nhớ. Cần phân biệt ảnh bị thay trước khi UI đọc với ảnh bị mất khi truyền.
- [Vòng cập nhật](../../crates/desktop/src/app/runtime.rs) dùng Notify và giới hạn nhịp nhận theo FPS của profile. UI không cần chạy timer vẽ liên tục khi không có ảnh. Hạ nhịp UI có thể vẫn để gRPC nhận đủ dữ liệu.
- [Xử lý FrameReady](../../crates/desktop/src/app/update.rs) tạo image handle từ RGBA. Cần đo cấp phát, sao chép và upload thực tế trước khi thay renderer. Thời điểm tạo handle không chứng minh ảnh đã xuất hiện trên màn hình.
- [Quản lý hiển thị](../../crates/desktop/src/app.rs) chỉ duy trì session cho máy được chọn hoặc tối đa hai máy ở chế độ chia đôi. Máy vẫn chạy trong QEMU có thể tiếp tục dùng tài nguyên khi không có session.
- [Công cụ đo hiện tại](../development/METRICS.md) lấy CPU và RSS của engine. Cần đo thêm tiến trình Hub, độ trễ input và nhịp khung hình.

### P2.0 · Đo trước khi sửa

1. Thêm chế độ đo chỉ bật cho QA. Dùng đồng hồ monotonic và số thứ tự frame theo phiên. Mỗi giây ghi tổng số frame nhận hợp lệ, bị thay trước khi đọc, được UI lấy, số byte RGBA và độ trễ nhận đến UI. Phân biệt lỗi, reconnect, chuyển phiên và frame đang chờ. Không ghi ảnh, token, clipboard, phím gõ hay nội dung ứng dụng.
2. Thu CPU và RSS riêng cho Hub và từng QEMU, cùng mức tăng swap-in/out toàn máy. Đo GPU và thời điểm trình bày bằng Instruments nếu có. Nếu thiếu dữ liệu, ghi rõ phạm vi đo. Không cộng RSS thành lượng RAM vật lý duy nhất.
3. Đo từ sự kiện chuột đến lúc gửi RPC và nhận ACK. Dùng ứng dụng QA có phản hồi hình xác định để ghép thao tác với frame phản hồi. Báo p50 và p95. Nếu chưa ghép được, chỉ báo độ trễ từng bước, không coi ACK là phản hồi hiển thị.
4. Kiểm tra chi phí đo với cùng binary bật/tắt ghi số liệu. Nếu CPU hoặc nhịp frame lệch trên 5% thì giảm tần suất lấy mẫu trước khi dùng kết quả để chọn giải pháp.

| Kịch bản | Cách thực hiện | Chỉ số quyết định |
|---|---|---|
| Một máy, ảnh tĩnh | Để Home đứng yên, sau đó thao tác | CPU nền, số frame mới, độ trễ lần chạm đầu |
| Một máy, chuyển động | Cuộn lặp lại và phát nội dung chuyển động cục bộ không chạm | FPS tại UI, p95 khoảng cách frame, p95 phản hồi |
| Mất focus nhưng còn nhìn thấy | Chuyển sang ứng dụng khác, giữ video hiển thị | Nhịp hình, âm thanh, không kẹt phím |
| Thu nhỏ và khôi phục | Thu nhỏ khi vẫn có chuyển động, mở lại 10 lần | CPU Hub và QEMU, byte/s, thời gian đến ảnh mới, thao tác đầu |
| Hai máy | Hai nội dung động, đổi máy thao tác rồi chuyển về một máy | Tài nguyên từng PID, độ trễ từng máy, đúng đích input |
| Đổi trạng thái | Xoay màn hình, ngắt kết nối thử, đổi máy khi đang kéo | Không phát lại cử chỉ, không dùng nhầm frame, phục hồi input |

Giữ Android 16 Google Play ARM64, 720 × 1280, 4 vCPU, 3072 MiB mỗi máy. Đo 60 và 120 FPS riêng, ghi tần số màn hình Mac và tải nền. Dùng AVD QA, không đụng phiên người dùng. Làm nóng 30 giây, đo 60 giây mỗi lượt, chạy sàng lọc 3 lượt. Xác nhận thay đổi có triển vọng bằng 5 cặp A/B đảo thứ tự. Thu ít nhất 100 thao tác cho mỗi kịch bản báo p95 input. Báo trung vị, độ phân tán, số cặp tốt hơn và mọi lượt lỗi. Tách các lượt đo ngắn khỏi kiểm thử dài theo METRICS.md.

### P2.1 · Thu nhỏ và khôi phục

- Xác minh tín hiệu thu nhỏ thực tế của cửa sổ macOS. Mất focus chỉ giải phóng input theo logic hiện có. Nếu trạng thái không chắc chắn, giữ nhịp đang dùng.
- A/B ba chế độ khi thu nhỏ gồm hiện trạng, giới hạn UI ở 5 FPS và tạm ngưng cập nhật hình. Vẫn nhận thông báo lỗi, trạng thái kết nối, phản hồi clipboard và yêu cầu dừng máy. Notify hiện dùng chung cho ảnh và sự kiện điều khiển nên phải kiểm thử đường này.
- Khi khôi phục, lấy ảnh mới nhất ngay, xử lý cả màn hình tĩnh không phát frame tiếp theo. Phân biệt ảnh lưu sẵn với ảnh mới. Không cho phép gửi input vào phiên cũ.
- Nếu gRPC hoặc QEMU vẫn chiếm phần lớn chi phí, thử tạm dừng riêng luồng ảnh dưới cờ QA. Chỉ áp dụng sau khi kiểm tra kết nối lại, input, thoát app và chuyển máy.

### P2.2 · Tối ưu đường đi của frame

- Nếu profiling cho thấy cấp phát hoặc upload là điểm nghẽn, thử tái sử dụng texture theo kích thước và định dạng. Kiểm tra xoay máy, đổi độ phân giải, mất thiết bị GPU và giới hạn kích thước ảnh.
- Giữ đường render hiện tại để so sánh và quay lại khi có lỗi. Chỉ nghiên cứu zero-copy khi API nguồn và đích hỗ trợ. Không suy ra số lần copy từ băng thông RGBA lý thuyết.
- Nếu chi phí nằm ở trước UI, chuyển ưu tiên sang giảm ảnh truyền hoặc xử lý thừa. Không thay renderer chỉ để giảm số image handle.

### P2.3 · Input và độ trễ

- Khi hàng đợi gây trễ, thử gộp sự kiện di chuyển liên tiếp của cùng cử chỉ. Giữ thứ tự nhấn, thả, phím, cuộn và ranh giới phiên. Không trì hoãn input để chờ frame hoặc timer FPS.
- Kiểm tra kéo dài, cuộn nhanh, chuyển focus, xoay, mất kết nối và đổi máy liên tục. Giữ kiểm tra PID, generation, epoch và thao tác giải phóng con trỏ ban đầu.

### P2.4 · Hai máy và thử tải dài

- Dựa vào số liệu từng máy để thử chính sách nhịp hình riêng cho từng ô. Giữ video và game đang chuyển động ở nhịp người dùng chọn. Không tự giảm FPS chỉ vì không có input.
- Chạy 60 phút với một máy, hai máy và hai máy thu nhỏ theo hướng dẫn đo hiện có. Đối chiếu xu hướng RSS sau làm nóng, swap và độ trễ sau khi khôi phục. Xác nhận không rò session khi thay đổi bố cục.

### Tiêu chí đề xuất trước khi bật mặc định

| Chỉ số | Mục tiêu so với đối chứng |
|---|---|
| CPU Hub khi thu nhỏ, có chuyển động | Giảm ít nhất 25% tương đối, báo cả số điểm phần trăm CPU và chi phí QEMU |
| Hiển thị đang hoạt động | FPS tại UI giảm tối đa 5%, p95 khoảng cách frame tăng tối đa 10% |
| Input khi đang thao tác | p95 phản hồi tăng tối đa 5 ms, không bỏ lần chạm đầu |
| Khôi phục với nội dung động | p95 đến frame mới dưới 250 ms, xác nhận với ít nhất 30 lần khôi phục |
| Hai máy | Nếu thay đổi nhắm tới hai máy, giảm ít nhất 10% tổng CPU Hub và QEMU, không làm chậm máy đang thao tác vượt ngưỡng trên |
| An toàn phiên | Không kẹt input, gửi sai máy, mất âm thanh hoặc tự dừng Android. Không làm tái xuất hiện timeout P1.1 trong 5 lượt Cold Boot thông thường |

Không kết luận từ tỷ lệ khi tải nền gần bằng 0. Nếu kết quả nằm trong nhiễu hoặc có lỗi an toàn phiên, giữ hành vi mặc định và ghi rõ nguyên nhân. Mỗi thay đổi có test riêng, số liệu CSV, báo cáo A/B và bản QA độc lập khi cần người dùng đánh giá. Dọn target và dữ liệu đo tạm sau khi xác nhận đã thoát, giữ các bản QA người dùng yêu cầu cùng dữ liệu của họ.

### P2.5 · Tách chi phí vẽ trên Hub

Đối chiếu Canvas với texture tái sử dụng theo ô, giữ nguyên luồng ảnh từ Android. Đo riêng tạo handle, tải RGBA, chờ surface, chuẩn bị lệnh vẽ và submit. Kiểm tra ảnh, phản hồi chạm và tổng CPU của Hub cùng QEMU trước khi cân nhắc bật mặc định. Xem [kết quả A/B](../reports/performance/p2-rendering-20261215/renderer/README.md).

### P2.6 · Chờ bộ đệm và đồng bộ màn hình

Giữ renderer trực tiếp của P2.5 và FPS guest, lần lượt thay VSync hoặc số bộ đệm. So sánh thời gian chờ surface với nhịp UI, độ trễ chạm và CPU của cả Hub lẫn QEMU. Ghi lại focus để nhận diện lượt không tương đương. Xem [báo cáo Metal](../reports/performance/p2-rendering-20261215/surface/README.md).
