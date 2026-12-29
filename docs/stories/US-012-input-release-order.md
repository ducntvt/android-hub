# US-012 — Giữ thứ tự nhả touch khi input đầy

- **Status**: implemented
- **Created**: 2026-11-13
- **Owner**: Codex
- **Risk lane**: normal

## Contract

- Khi queue đầy, chỉ một release chờ; release lặp cho cùng pointer không sinh thêm task.
- Input mới bị từ chối cho tới khi release chờ được enqueue, không chen một down/key/wheel trước release.
- Đổi selection hoặc single/split gửi release cho các session đang hiển thị, reset focus/gesture epoch.
- Không đổi giới hạn queue, auth, hoặc dữ liệu guest.

## Verify

Áp dụng [quy trình kiểm tra chung](README.md#verification). Dùng [ứng dụng thử nhập liệu](../../tests/android-input/README.md) để đối chiếu số lần nhấn và nhả khi kéo, chuyển máy và chuyển bố cục. Sau khi nối lại, kiểm tra trạng thái giữ đã tắt và lần nhấn mới được nhận.

## Evidence

- [Hàng đợi và phiên nhập liệu](../../crates/infrastructure/src/display.rs) triển khai [ADR 0013](../decisions/0013-release-order.md). Test `full_queue_release_cannot_be_overtaken_or_spawn_unbounded_waiters` lấp đầy hàng đợi dung lượng 1 và 64, lặp lệnh nhả 100 lần, kiểm tra thứ tự, chặn nhấn mới, phím và cuộn rồi nhận lại thao tác mới. Có [kết quả đã lưu](../reports/ui/input/queue-capacity-tests-20261116.log).
- [Canvas](../../crates/desktop/src/app/screen.rs) bỏ thao tác cũ khi phiên kết nối đổi, kể cả khi giao diện chưa kịp hiển thị lỗi. Test trong `display.rs` bao gồm mất kết nối, phản hồi RPC treo và thứ tự lần kéo cuối trước khi nhả.
- Ngày 16/11/2026, [thử kéo sau khi cuộn giao diện](../reports/ui/input/scrolled-cursor-native-20261116.md) bao gồm bố cục một và hai máy. Trong bản QA có hẹn giờ đổi bố cục hoặc đổi máy khi đang giữ, số lần nhấn và nhả bằng nhau sau mỗi lần chuyển. Trạng thái giữ đã tắt và lần nhấn tiếp theo hoạt động.
- [Thử ngắt kết nối sau khi nhận xác nhận nhấn](../reports/ui/input/reconnect-native-20261116.md) cho thấy máy nối lại, nhả chạm và nhận thao tác mới. Lỗi được tạo trong bản QA riêng.

## Giới hạn kiểm chứng

Hàng đợi đầy đã được kiểm tra tự động. Thử tải trực tiếp trên máy ảo đã hoãn, chưa có kết quả. Chưa đo thời điểm nhả chính xác hoặc xác nhận hành vi khi guest sập hay mất phản hồi sau khi nhận lệnh. Không tự chạy thử tải trên thiết bị cá nhân.
