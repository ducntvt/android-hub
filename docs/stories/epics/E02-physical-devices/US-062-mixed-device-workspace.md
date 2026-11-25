# US-062 — Workspace chung cho điện thoại và máy ảo

- **Status**: implemented
- **Owner**: Android Hub maintainer
- **Created**: 2026-11-19
- **Risk lane**: normal
- **Related**: [Epic E02](README.md), [ADR 0060](../../../decisions/0060-physical-device-sessions.md)
- **Depends on**: US-058–061
- **Phase**: MVP

## Context

Là người dùng, tôi muốn quản lý điện thoại và máy ảo trong cùng giao diện mà không nhầm các chức năng.

## Contract (acceptance criteria)

- [x] Sidebar có nhóm Thiết bị thật/Máy ảo, tìm kiếm chung, icon và trạng thái USB/ủy quyền/ngắt kết nối rõ ràng; nút + vẫn tạo máy ảo.
- [x] Physical có Mở màn hình/Đóng màn hình và thông tin model/Android/transport. Không hiển thị nút xóa thiết bị thật hoặc cấu hình RAM/CPU/image AVD.
- [x] Hai slot hỗ trợ một physical + một emulator và không cho chọn trùng cùng phiên. Không yêu cầu phải có hai điện thoại để nghiệm thu MVP.
- [x] Giữ slot khi rút cáp với trạng thái mất kết nối, không tự thay bằng thiết bị khác. Chỉ kết nối lại đúng đích theo chính sách đã chốt.
- [x] EN/VI, dark/light, tooltip/icon, scrollbar, keyboard focus và panel nhỏ đồng nhất style hiện có; thao tác input không lọt qua modal.
- [x] Luồng chỉ dùng physical mở được workspace khi chưa có SDK emulator/image. Trạng thái thiếu ADB có hành động thiết lập rõ ràng.

## Out of scope

Thiết kế lại toàn bộ app, nhiều hơn hai slot, dashboard quản lý điện thoại hàng loạt.

## Affected areas

Desktop sidebar/workspace/settings/navigation, i18n và UI docs.

## Implementation notes

Dùng capabilities để quyết định control; tránh rải điều kiện serial/PID trong widget.

## Verify

Lệnh dành cho lúc triển khai story, chạy từ repo root; không build/test Rust chỉ để viết US.

```bash
bash scripts/check.sh
git diff --check
```

Thêm test hồi quy đúng các lỗi/ranh giới nêu trên, chạy native QA tương ứng trên fixture và điện thoại được chỉ định. Khi sửa bundle/helper, build và verify chữ ký bằng script hiện có. Lệnh test thuần đạt không thay thế ca thiết bị thật.

## Evidence

Nghiệm thu ngày 2026-11-20:

- Hồi quy state: giữ identity khi chưa có stream, rút/cắm, không thay bằng điện thoại
  khác, không tự mở stream, bỏ ô không xóa discovery; thiếu backend emulator không
  chặn workspace physical. Modal chặn input trước khi gửi vào control channel.
- Native QA trên root riêng: Samsung SM-G996B Android 15 qua USB cạnh máy ảo
  Android 16. Khi đang chọn máy ảo, người dùng rút/cắm cáp: ô Samsung giữ nguyên,
  mất kết nối khóa nút mở; trở lại đúng đích và chỉ mở stream khi bấm chủ động.
  Máy ảo tiếp tục chạy. Dừng xem giữ ô; bỏ ô giữ Samsung trong sidebar, chọn lại
  thêm vào workspace. Cấu hình AVD bị vô hiệu hóa khi chọn điện thoại.
- Tìm `SM` chỉ còn Samsung; tìm `US062` chỉ còn AVD QA. Nhóm, trạng thái và panel
  đã quan sát ở VI/light và EN/dark. Panel hẹp phát hiện nhãn resolution xuống dòng;
  đã sửa sang cột khi ô hẹp và xác nhận ở 1000×640, kể cả panel cài đặt mở.
- Native: cấu hình SDK riêng trỏ tới đường dẫn không tồn tại; modal tạo AVD xác
  nhận thiếu Emulator/Platform-Tools, nhưng Samsung vẫn nhận metadata và phát video
  qua ADB server dùng chung. Không đổi SDK thật hoặc dừng server. Nút thiết lập ADB
  khi discovery lỗi dẫn tới phần điện thoại trong Hub settings (kiểm tra view/update).
- Tab hiện viền focus; Return trên nút + mở modal tạo AVD. Tooltip navigation,
  scrollbar và controls đã quan sát ở cửa sổ nhỏ. Không cài app hoặc đổi cấu hình
  hệ thống điện thoại trong US này.
- `bash scripts/check.sh`: 306 Rust tests và 36 Python tests đạt; 25 integration
  tests được giữ ignored như thiết kế. Fmt, Clippy `-D warnings`, docs và shell syntax
  đạt; `git diff --check` đạt.
- Preview `20261120.3` (version 0.2.0) đã ký ad-hoc, kiểm tra chữ ký và hash, cài tại
  `~/Applications/Android Hub Preview.app`, mở lại và nhận Samsung. Bản này chứa
  thay đổi US-062 chưa commit trên nền `9e266e9`; Latest và dữ liệu Preview giữ nguyên.
- QA đã đóng, emulator QA dừng, bundle/data QA và staging đã xóa. Cargo cache được
  dọn sau bàn giao; không rebuild chỉ để kiểm tra cleanup.
