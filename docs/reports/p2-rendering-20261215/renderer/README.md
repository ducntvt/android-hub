# P2.5 · Chi phí tải ảnh và chờ vẽ

Giữ Canvas mặc định. Tái sử dụng texture giúp giảm thời gian CPU tải mỗi ảnh khoảng 48% khi mở một máy và 39% khi mở hai máy. Với hai máy, tổng CPU chỉ giảm 6,8% so với mục tiêu 10%, còn trung bình p95 khoảng cách giữa các ảnh UI lấy tăng 13,2%, vượt ngưỡng 10%.

| Máy | Renderer | CPU Hub | CPU Hub + QEMU | Upload mỗi ảnh | Chờ surface | FPS UI mỗi ô | p95 khoảng cách | p95 chạm |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | Canvas | 37,02% | 239,64% | 2,30 ms | 21,24 ms | 27,96 | 78,01 ms | 127,44 ms |
| 1 | Trực tiếp | 31,79% | 210,88% | 1,18 ms | 29,79 ms | 33,54 | 56,41 ms | 122,60 ms |
| 2 | Canvas | 54,34% | 454,74% | 3,77 ms | 40,26 ms | 18,42 | 106,31 ms | 161,88 ms |
| 2 | Trực tiếp | 50,30% | 423,71% | 2,28 ms | 38,96 ms | 18,69 | 120,32 ms | 159,33 ms |

- Hai ô nhận gần 57–58 ảnh/giây mỗi máy. Thời gian chờ surface lớn hơn cả thời gian chuẩn bị vẽ hai ô (9,39 và 6,57 ms). Bước tiếp theo nên đo nhịp yêu cầu vẽ và hàng đợi trình bày của wgpu khi cửa sổ có và mất focus. Tách thời gian chờ đồng bộ với màn hình trước khi kết luận GPU quá tải.
- Cả 320 lần chạm trong chuỗi hoàn chỉnh đều có phản hồi. Sau một lần thu nhỏ và mở lại ở chế độ trực tiếp, hai ô phản hồi trong 67,41 và 67,32 ms tính từ lúc gửi chạm. Ảnh chụp cửa sổ cho thấy đúng bố cục và màu ở cả bốn cấu hình. Chưa thử xoay trên thiết bị thật hoặc đo input tới màn hình vật lý.
- QEMU một máy dao động từ khoảng 67% đến 383% CPU. Lượt trực tiếp đầu tiên đạt gần 60 FPS, các lượt sau thấp hơn đáng kể. Mẫu ngắn và tải sau boot biến động mạnh nên chưa thể quy toàn bộ chênh lệch CPU hoặc FPS cho renderer.

## Cách đọc kết quả

- Apple M2, Android 16 Google Play ARM64, 720 × 1280, 4 vCPU, RAM 3072 MiB mỗi máy, cấu hình 120 FPS. Bản debug trên nền `b467f77` với thay đổi P2, bật các cờ P2.3 và ghi số liệu. Chuyển renderer trong cùng tiến trình Hub, giữ nguyên máy ảo, dùng fixture chuyển động ngoại tuyến.
- Mỗi bố cục chạy theo thứ tự trực tiếp, Canvas, Canvas, trực tiếp, Canvas, trực tiếp, trực tiếp, Canvas. Chờ 2 giây trước mỗi lượt đo 11 giây. Mỗi lượt gửi 20 lần chạm qua DeviceInput, cách nhau khoảng 550 ms, luân phiên từng ô khi mở hai máy. [Dữ liệu chạm](taps.csv) tính đến lúc UI lấy ảnh có đổi màu ở tâm đúng ô. p95 lấy theo thứ hạng gần nhất trên 80 lần mỗi nhóm.
- [Dữ liệu từng lượt](renderer.csv) dùng CPU tích lũy từ ps chia cho thời gian thực, 100% tương ứng một lõi. FPS nhận tính từ cửa sổ FRAME_METRICS khoảng một giây. FPS UI và upload đếm sự kiện trong đúng khoảng đo, chia cho số ô. Cột gap là trung bình p95 từng cửa sổ. RSS lấy cuối lượt. Các cột thời gian còn lại là trung vị mỗi lượt trừ upload_p95_us. Bảng tổng hợp lấy trung bình bốn lượt, riêng p95 chạm gộp các mẫu.
- Chỉ bản đo tạm có đồng hồ Instant tại lúc tạo handle và trong iced_wgpu 0.13.5. Đo upload quanh Atlas::upload cho ảnh lớn hoặc queue.write_texture cho ảnh mới. Đếm cấp phát texture riêng trong khoảng đo, sau giai đoạn làm nóng. Trong compositor, tách get_current_texture, chuẩn bị và ghi lệnh vẽ (gồm upload), submit và frame.present. Các khoảng này đo trên CPU. Không cộng upload lần nữa vào prepare. Số lần present không chứng minh màn hình đã quét từng ảnh.
- Lượt thăm dò trước chuỗi trên dừng sau khi chuyển Canvas sang trực tiếp. QEMU gặp SIGSEGV trong gfxstream khi đọc ảnh qua ColorBufferGl::readPixelsScaled và Apple GPU setFragmentSamplerState. Hub vẫn thoát với mã 0. Không gộp lượt dở dang vào bảng. Chưa xác định quan hệ nhân quả với renderer.
