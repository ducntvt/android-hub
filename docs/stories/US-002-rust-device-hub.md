# US-002 — Hub quản lý máy Android bằng Rust

- **Status**: implemented
- Owner: Codex
- Created: 2026-11-13
- Related: ADR 0004; user chọn bước 1

## Contract

- [x] UI native Rust hiển thị A/B hiện có, trạng thái và CPU/RSS.
- [x] Tạo máy độc lập mới, không ghi đè máy cũ; nhận diện SDK thiếu và lỗi rõ ràng.
- [x] Mở/dừng đúng máy, không khởi động trùng hoặc ảnh hưởng A/B đang dùng.
- [x] Sửa tên, RAM, CPU, resolution, FPS khi máy dừng; cấu hình lưu qua restart Hub.
- [x] Tác vụ nền không khóa giao diện, có trạng thái đang xử lý/lỗi.
- [x] Gói .app mở từ Finder; đóng Hub không tự dừng game.

> Hành vi khi đóng cửa sổ ở trên thuộc bản đầu. [US-029](US-029-stop-on-quit.md)
> thay đổi luồng thoát để dừng các engine đã đăng ký.

## Out of scope

Nhúng màn hình, keymap, xóa/clone máy đã đăng nhập.

## Verify

[Standard checks and isolated desktop QA](README.md#verification).

Kiểm tra CUA: list A/B, create máy test mới, chỉnh cấu hình, start/stop máy test, reopen Hub kiểm tra persistence; không dừng A/B của người dùng. Ghi evidence trước khi implemented.

## Evidence

[Validation report](../reports/qa/hub/hub-validation.md), including real UI lifecycle and automated smoke. Test profiles archived; data retained.
