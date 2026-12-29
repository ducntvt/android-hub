# P2.1 và P2.2 · Chi phí luồng ảnh khi thu nhỏ

Thử trên Mac Apple M2 với một AVD QA Android 16 Google Play ARM64, RAM 3072 MiB, 720 × 1280, 4 vCPU. Profile chọn 120 FPS, ứng dụng Android vẽ khoảng 60 FPS. Cùng binary thử nghiệm tối ưu hóa, bật bộ đếm và điều khiển cửa sổ qua AppKit trong bản đo tạm. Hai lần khởi động cùng AVD, chạy stream trước rồi pause. Lần chuẩn bị đầu bị gián đoạn do ADB rớt kết nối lúc khởi động, chưa bắt đầu lấy mẫu. Công cụ đo đã chờ ADB trở lại và kiểm tra tên AVD trước khi chạy.

- **pause** giữ RPC ảnh và chỉ tạm ngưng thông báo tới UI. Đây là đối chứng của vòng này.
- **stream** là bản đo trung gian, đóng riêng RPC ảnh khi thu nhỏ, kiểm tra lại PID, cổng và token trước khi mở lại. Kênh input vẫn hoạt động. Xem [cờ QA và cách tạo tải](../../../../development/METRICS.md).

## Cách đo

Mỗi lần chạm tổng hợp đi qua DeviceInput của Hub với epoch và generation hiện hành. APK đổi màu vùng giữa màn hình khi nhận ACTION_DOWN. Bản đo đọc màu ở tâm ảnh ngay lúc UI lấy frame. Mỗi lần chỉ gửi một cặp nhấn và nhả, đợi đúng một lần đổi màu rồi mới gửi tiếp. Cơ chế này chỉ có trong bản đo tạm. Các CSV lưu thời gian theo micro giây, không chứa ảnh.

- active đo 100 lần chạm khi đang hiển thị chuyển động.
- motion và static gửi một lần chạm ngay trong lần Hub nhận cửa sổ đã khôi phục, lần lượt 30 và 10 lượt. Các file fresh dùng sequence để loại ảnh có sẵn trước khi khôi phục. Ảnh mới có thể đến trước phản hồi chạm.
- cpu lấy chênh lệch thời gian CPU của từng PID qua 60 giây sau 2 giây ổn định ở Dock. 100% là một lõi. RSS là giá trị cuối khoảng. Nội dung động vẫn chạy trong Android.

Phép đo bắt đầu trong Hub, không tính phần cứng chuột, hoạt ảnh Dock và thời gian trình bày của GPU. P95 dùng thứ hạng gần nhất, chỉ báo p95 phản hồi input cho nhóm đủ 100 mẫu.

## Kết quả

| Chỉ số | pause | stream |
|---|---:|---:|
| CPU Hub khi thu nhỏ | 14,90% | 0,80% |
| CPU QEMU | 80,78% | 94,05% |
| CPU Hub + QEMU | 95,68% | 94,85% |
| Ảnh nhận mỗi giây | 59,84 | 0 |
| Chạm khi mở, trung vị / p95 | 68,83 / 97,51 ms | 69,24 / 98,01 ms |
| Mở lại ảnh động, p95 tới ảnh mới | 18,60 ms | 88,58 ms |
| Chạm đầu trên ảnh động, trung vị | 65,93 ms | 55,53 ms |
| Chạm đầu trên ảnh tĩnh, trung vị | 44,37 ms | 202,89 ms |
| Chạm đầu trên ảnh tĩnh, min–max | 38,56–48,38 ms | 168,18–212,55 ms |

Cả hai chế độ đều có đủ 140 phản hồi mỗi bên và không báo lỗi stream trong các khoảng đo. Khi đang mở, p95 chạm chênh 0,50 ms. Với ảnh động, stream đạt mục tiêu 250 ms tới ảnh mới. Với ảnh tĩnh, cả 10 lần chạm đầu của stream đều chậm hơn lần chậm nhất của pause. Hai lượt đều thoát được khi đang thu nhỏ.

**Giữ pause cho bản QA P2 hiện tại.** Stream giảm 94,6% CPU của riêng Hub, trong khi tổng Hub và QEMU chỉ chênh 0,83 điểm phần trăm CPU. Mới đo một cặp ở hai lần boot khác nhau. Chưa thể gán biến động QEMU cho chế độ hiển thị hoặc suy ra tiết kiệm điện. RSS cuối lượt không đủ để kết luận về RAM.

Từ hai kết quả trên, thử chỉ ngắt khi có lưu lượng ảnh đáng kể trong lúc thu nhỏ. Với màn hình tĩnh, giữ RPC để tránh chi phí mở lại. Cần đo riêng thời gian xác minh phiên, mở RPC và chờ ảnh đầu. Vẫn cần thử nhiều cặp đảo thứ tự, chuyển máy, hai máy, xoay, âm thanh và kiểm thử dài trước khi bật mặc định.

## Bản QA P2 Stream sau điều chỉnh

Chế độ **adaptive** chỉ ngắt khi nhận ít nhất 6 ảnh trong một khoảng 250 ms liên tục ở Dock. Đây là ngưỡng thử để giữ kết nối cho màn hình ít thay đổi. Mở lại rồi thu nhỏ sẽ bắt đầu đếm lại. Launcher QA P2 Stream chọn adaptive, không bật ghi số liệu mặc định. Bản QA P2 cũ giữ pause. Các file stream-*.csv ở trên là phép đo trước điều chỉnh.

| Chỉ số | adaptive |
|---|---:|
| CPU Hub / QEMU trong 60,02 giây thu nhỏ | 0,52% / 53,78% |
| Nhận ảnh / UI lấy ảnh khi đang đo trong Dock | 0 / 0 FPS |
| Phản hồi chạm khi mở, trung vị / p95, 100 lần | 66,57 / 67,01 ms |
| Khôi phục với ảnh động, p95 tới ảnh mới, 30 lần | 84,76 ms |
| Chạm đầu khi mở lại ảnh động, trung vị | 56,27 ms |
| Chạm đầu khi mở lại ảnh tĩnh, trung vị (min–max), 10 lần | 39,41 ms (26,05–44,25) |

Đủ 140 phản hồi, không có lỗi stream trong các khoảng đo. Lượt adaptive khởi động lại cùng AVD và chờ thêm trước khi đo. Ảnh tĩnh đã trở về khoảng trễ tương đương pause. QEMU khác nhiều giữa ba lượt. Chưa kết luận về mức tiết kiệm tổng CPU. Các phép đo này chưa thay thế 5 cặp A/B đảo thứ tự hoặc thử hai máy.

### Mất phiên và khởi động lại

Ở bản stream trung gian, ba lần mở lại màn hình tĩnh không chạm đều có ảnh mới. Sau khi dừng AVD đang ẩn và mở lại máy, một lần chạm thử có ACK nhưng không ghi nhận đổi màu. Lúc đó chưa xác nhận APK có focus nên chưa xác định được nguyên nhân. Một lần chạy sau bị lỗi script trước bước kiểm tra PID mới, ngoài các khoảng đo chính.

Ở lần chạy lại với adaptive, công cụ xác minh đúng AVD tạm, dừng emulator khi Hub đang ẩn và luồng ảnh đã ngắt. Công cụ thử khởi động lại AVD bằng luồng Start của Hub. PID thay đổi và bộ đếm chuyển sang session mới. Sau khi xác nhận APK nhận focus, cả [5 lần chạm](retry-reconnected.csv) có phản hồi, trung vị 34,38 ms. Hub thoát được khi đang thu nhỏ. Đây là kiểm tra sau khi máy đã sẵn sàng, chưa bao phủ thao tác trong lúc máy đang khởi động lại.
