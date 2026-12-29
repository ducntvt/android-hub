# US-043 — Native accessibility cho control Hub

- **Status**: planned
- **Owner**: Desktop
- **Created**: 2026-11-17
- **Risk lane**: normal
- **Related**: [US-040](US-040-desktop-visual-language-accessibility.md), [ADR 0050](../decisions/0050-keyboard-focus-and-scroll-reveal.md)

## Context

Audit native US-040 thấy AX chỉ có cửa sổ, title/menu và nút quản lý cửa sổ. Các button, input, checkbox và lựa chọn do Iced vẽ chưa được công bố thành accessibility nodes. Focus bằng Tab hoạt động nhưng không đồng nghĩa VoiceOver đọc và thao tác được các control này.

## Contract (acceptance criteria)

- [ ] Đánh giá khả năng tích hợp accessibility của phiên bản Iced/backend thực tế; chốt ADR trước khi nâng dependency hoặc thay backend.
- [ ] Sidebar, toolbar, form và dialog có role, tên VI/EN, giá trị, trạng thái enabled/selected/focused và action đúng đích trên macOS AX.
- [ ] VoiceOver đọc và thao tác được control Hub; focus modal không thoát ra nền. Kiểm chứng nội dung đọc thực tế, không suy từ tooltip hoặc viền focus.
- [ ] Không đưa frame/game/account/clipboard Android vào cây AX hoặc log. Phân biệt rõ accessibility của Hub với Android canvas.
- [ ] Không làm tăng vòng lặp render/poll hoặc phá keyboard/input, dirty draft, session identity và quit guards.

## Out of scope

- Cây accessibility của ứng dụng bên trong Android; viết lại engine; tự bật VoiceOver cho máy người dùng.

## Affected areas

- `crates/desktop/src/app/`, backend accessibility của Iced và Cargo dependencies nếu cần.

## Verify

[Standard checks and isolated desktop QA](README.md#verification).

Native QA riêng: AX tree và VoiceOver spoken output cho danh sách máy, tìm kiếm, cấu hình, tạo máy, xác nhận/hủy. Kiểm tra VI/EN, focus order và stale target. Đóng QA và dọn artifact sau kiểm tra.

## Evidence

- [Đánh giá giao diện ngày 17/11/2026](../reports/ui/ux/ux-appearance-20261117.md) chỉ thấy thành phần cửa sổ hệ thống trong cây trợ năng. Chưa kiểm tra nội dung VoiceOver đọc.
- [Cargo.toml](../../Cargo.toml) dùng Iced 0.13.1. Các test trong [focus.rs](../../crates/desktop/src/app/ui/focus.rs) kiểm tra điều hướng bằng phím, trạng thái bật/tắt và hủy thao tác khi đổi đích. Chưa thấy mã công bố nhóm điều khiển của Hub cho macOS AX.
- Giữ trạng thái `planned`. Bước tiếp theo là đánh giá cách tích hợp với backend hiện tại, thử một biểu mẫu có nhãn và nút xác nhận bằng cả hai ngôn ngữ rồi ghi quyết định trước khi thay thư viện. Các tiêu chí VoiceOver vẫn mở.
