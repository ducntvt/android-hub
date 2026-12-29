# US-011 — Cuộn chuột/trackpad trong màn hình Android

- **Status**: implemented
- **Created**: 2026-11-13
- **Owner**: Codex
- **Risk lane**: normal

## Contract

- Wheel nằm trong canvas gửi đến đúng session thiết bị dưới con trỏ; ngoài canvas để UI Hub cuộn bình thường.
- Gửi ACTION_SCROLL với tọa độ guest đúng dưới con trỏ host qua helper giữ kết nối (ADR 0036), không giả lập swipe hoặc tap.
- Host giữ thang Lines: 120 đơn vị mỗi nấc; Pixels: 3 đơn vị mỗi pixel và phần lẻ giữa sự kiện. Lớp truyền cuộn của Hub đổi 120 đơn vị host thành 1 đơn vị trục Android. Giới hạn 10 nấc/event; bỏ NaN/infinity.
- Không phát wheel trong khi kéo touch; không replay input sau reconnect.
- Kiểm tra chiều cuộn và hiệu ứng thật trên guest thử trước khi đánh dấu implemented.

## Verify

Xem [quy trình kiểm tra chung](README.md#verification) và [ứng dụng thử nhập liệu](../../tests/android-input/README.md). Trên hai máy thử, cuộn ngang và dọc trên từng vùng rồi ngoài màn hình Android. Chỉ vùng dưới con trỏ được đổi bộ đếm. Thử kéo sau khi cuộn và kiểm tra lại khi nối phiên.

## Evidence

- [Xử lý canvas](../../crates/desktop/src/app/screen.rs) có test đổi trục khi xoay, tích lũy phần lẻ, bỏ giá trị không hữu hạn, định tuyến theo con trỏ, chặn cuộn khi đang kéo và xóa trạng thái cũ khi nối lại.
- [Kênh cuộn](../../crates/infrastructure/src/scroll.rs) chuyển tọa độ và hai trục, kiểm tra số thứ tự phản hồi. [ScrollBridge](../../crates/infrastructure/android/ScrollBridge.java) gửi `ACTION_SCROLL` theo hướng màn hình Android. Xem [ADR 0036](../decisions/0036-framework-scroll-bridge.md).
- [Thử trên hai máy ảo ngày 16/11/2026](../reports/ui/input/framework-scroll-native-20261116.md) ghi nhận cuộn dọc đúng chiều, đúng vùng, không làm máy bên cạnh thay đổi. Cuộn bên ngoài không phát sự kiện vào Android. Kéo sau cuộn và nối lại thông thường hoạt động. Người dùng xác nhận bộ đếm ngang thay đổi khi cuộn hai ngón trên trackpad.
- [Kết quả test đã lưu](../reports/ui/input/queue-capacity-tests-20261116.log) có ca `wheel_routes_only_to_hovered_device_and_does_not_interrupt_drag`. Đây là kiểm tra logic khi kéo.

## Giới hạn kiểm chứng

Chưa thử trực tiếp tổ hợp giữ và cuộn, mất kết nối giữa một lần gửi cuộn, cả hai chiều ngang với từng cài đặt cuộn tự nhiên hoặc mọi ứng dụng Android. Kết quả thử trên API 36 chỉ xác nhận các trường hợp đã ghi nhận.
