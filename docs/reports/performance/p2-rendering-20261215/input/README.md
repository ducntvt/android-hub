# P2.3 · Độ trễ kéo thả trên Android 16 ARM64

Thử ngày 15/12/2026 trên Apple M2. Mỗi AVD QA dùng 4 vCPU, RAM 3072 MiB, 720 × 1280, profile 120 FPS. Dùng [drag-probe](../../../../development/METRICS.md) với APK ngoại tuyến có chuyển động nền. Phép đo đi qua Session, hàng đợi, gRPC và ảnh trả về. Không chạy renderer của Hub. Hai mốc thời gian tính từ lúc gửi thả vào hàng đợi đến khi worker bắt đầu gửi và đến khi nhận ảnh phản hồi. Phép đo chưa bao gồm sự kiện chuột trên macOS hay thời gian GPU trình bày.

Mỗi cử chỉ bắt đầu ở x = 120, di chuyển tới x = 600 và thả. **paced** gửi 12 điểm cách nhau khoảng 8,33 ms. **burst** gửi dồn 32 điểm, mô phỏng khi sự kiện tích lại. Thử FIFO → gộp → gộp → FIFO trên cùng một lần boot, sau đó thêm một lượt FIFO sau khi khởi động lại. Bản đo tạm ghi thời lượng theo sự kiện để ghép với lần thả. Bản QA chỉ ghi phân vị mỗi giây khi bật cờ đo.

## Một máy

[CSV theo cử chỉ](gestures.csv) gồm cả hai lần timeout. Thống kê dưới đây dùng các cử chỉ có ảnh phản hồi, p95 tính theo thứ hạng gần nhất. Đơn vị ms.

| Kiểu | Chính sách | Phản hồi | Chờ gửi thả, trung vị / p95 | Thả đến ảnh, trung vị / p95 |
|---|---|---:|---:|---:|
| paced | FIFO | 150/150 | 0,61 / 2,61 | 54,22 / 68,78 |
| paced | Gộp | 100/100 | 0,49 / 1,22 | 53,78 / 56,58 |
| burst | FIFO | 109/111 | 8,85 / 15,36 | 57,11 / 74,59 |
| burst | Gộp | 100/100 | 0,79 / 1,28 | 40,35 / 57,93 |

Hai lượt FIFO kết thúc sớm vì fixture không đổi màu trong 3 giây dù đã có ACK cho cả 34 lệnh. Chưa xác định Android bỏ qua điểm di chuyển hay phản hồi bị mất ở bước khác. Lượt bổ sung có trung vị burst 70,51 ms so với 56,47 và 56,36 ms ở hai lượt FIFO đầu. Các lượt gộp lần lượt đạt 41,45 và 39,93 ms. Khi kéo đều vẫn có ngoại lệ tới 318 ms với gộp và 351 ms với FIFO.

Khi gửi dồn, gộp giảm từ 34 xuống 3 lệnh mỗi cử chỉ, giữ điểm nhấn, điểm di chuyển cuối và điểm thả. Khi kéo đều chỉ có 2/1200 điểm di chuyển bị thay trong 100 cử chỉ. Không suy rộng cho thao tác vẽ hoặc game đòi hỏi đường đi chính xác. Giữ gộp sau cờ QA cho đến khi kiểm tra thêm đường cong, kéo dài và tải thực tế.

## Hai máy

[Hai tiến trình probe chạy đồng thời](dual.csv), mỗi máy hoàn thành 50 lượt paced và 50 lượt burst khi bật gộp. Trung vị paced và burst trên máy 1 là 57,21 và 62,37 ms, trên máy 2 là 60,31 và 63,86 ms. Đây là kiểm tra tải ngắn ở tầng truyền ảnh và input. Chưa đo bố cục hai màn hình trong Hub, so sánh CPU hai máy hoặc chạy tải dài 60 phút của P2.4.

Kiểm tra cách ly sau đó lần lượt chọn mỗi máy làm đích. Cả hai chiều đều ghi nhận một nhấn, một di chuyển, một thả, trạng thái Held=false, cuộn ngang và dọc, clipboard Unicode, xoay sang 1280 × 720 và kết nối lại. Bộ đếm và clipboard bên còn lại giữ nguyên. Bài cách ly dùng chuỗi chạm truyền thống của probe, riêng 200 cử chỉ chạy đồng thời dùng Input::Drag. Có tải build và test nền trong lúc kiểm tra cách ly, không dùng giai đoạn này để kết luận hiệu năng.
