# US-064 — Nghiệm thu USB và hiệu năng workspace hỗn hợp

- **Status**: implemented
- **Owner**: Android Hub maintainer
- **Created**: 2026-11-19
- **Risk lane**: high-risk
- **Related**: [Epic E02](README.md), [ADR 0060](../../../decisions/0060-physical-device-sessions.md)
- **Depends on**: US-056–063
- **Phase**: MVP

## Context

Là người dùng, tôi muốn biết feature đã được thử trên thiết bị nào và có đủ mượt để sử dụng.

## Scope decision — 2026-11-20

Người dùng miễn camera và sau khi xem kết quả Hub 35,305% CPU một lõi so với
scrcpy 26,8925%, chọn **“Chốt chức năng, tách tối ưu hiệu năng sang US riêng”**.
US-064 chốt hồi quy chức năng USB/workspace và tài liệu giới hạn; không chứng nhận
ngân sách hiệu năng. Ba lượt 120 giây, soak 600 giây, tối ưu CPU và đo FPS trình bày
chuyển sang [US-069](US-069-physical-rendering-performance.md). Camera/độ trễ vẫn
chưa kiểm chứng, không gọi là pass. Người dùng yêu cầu build Preview, clean,
commit và push đợt US-062–064 trên nhánh feature; không release/tăng product version.

## Contract (acceptance criteria, revised with user approval)

- [x] Ghi thiết bị/môi trường/cấu hình và kết quả CPU/RSS; giới hạn phạm vi Samsung SM-G996B Android 15, không suy hỗ trợ mọi OEM.
- [x] Đối chiếu matrix USB, input, clipboard, APK, workspace hỗn hợp và vòng đời; phân biệt bằng chứng native trước đó với rerun và fixture-only.
- [x] Hồi quy native emulator-only tạo/start/stop/restart/two-slot/input/install; gỡ QA khi có phone stream chỉ xóa dữ liệu host QA, giữ điện thoại và SDK bên ngoài.
- [x] check.sh và release bundle verification đạt; build/mở Preview mới.
- [x] Cập nhật EN/VI, kiến trúc, changelog, báo cáo và US-069; dọn QA host và cache.
- [x] Gỡ riêng APK fixture trên Samsung; xác minh package không còn ngày 2026-11-25.

## Out of scope

Benchmark game/tài khoản nhiều giờ, Wi-Fi, chứng nhận mọi thiết bị và phát hành tự động.

## Affected areas

Báo cáo qualification, tests liên quan, docs và cleanup sau QA.

## Implementation notes

Không có thiết bị thật thì có thể hoàn tất test thuần nhưng story chưa implemented. Chốt fixture và lịch đo ngắn với người dùng, không mở rộng QA không giới hạn.

## Performance follow-up

Ngân sách gốc (CPU ≤25% một lõi, RSS ≤256 MiB, decode/present ≥58 FPS) không
được đánh dấu đạt hoặc âm thầm nới. US-069 giữ lịch sử ngân sách và yêu cầu review
phương pháp/target trước khi chạy lại. Các phép đo US-064 là chẩn đoán, chưa phải
qualification 3 lượt + soak.

## Verify

Lệnh dành cho lúc triển khai story, chạy từ repo root; không build/test Rust chỉ để viết US.

```bash
bash scripts/check.sh
git diff --check
```

Thêm test hồi quy đúng các lỗi/ranh giới nêu trên, chạy native QA tương ứng trên fixture và điện thoại được chỉ định. Khi sửa bundle/helper, build và verify chữ ký bằng script hiện có. Lệnh test thuần đạt không thay thế ca thiết bị thật.

## Evidence

[USB qualification report](../../../reports/physical-device-qualification-20261120.md)
ghi matrix, kết quả đo và giới hạn. Phần gỡ QA giữ nguyên điện thoại đã được xác minh
native; không reset authorization trên điện thoại cá nhân để tạo ca unauthorized.
