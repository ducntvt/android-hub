# US-069 — Tối ưu renderer và nghiệm thu hiệu năng điện thoại

- **Status**: planned
- **Owner**: Android Hub maintainer
- **Created**: 2026-11-20
- **Risk lane**: high-risk
- **Related**: [Epic E02](README.md), [US-064](US-064-physical-device-qualification.md)
- **Depends on**: US-064
- **Phase**: Follow-up

## Context

Người dùng chốt chức năng US-064 và yêu cầu tách tối ưu/đo FPS sang US riêng.
Lượt chẩn đoán trên M2 16 GB, màn hình ngoài 3840×2160, Samsung SM-G996B Android 15:
Hub 35,305% CPU một lõi / 93 MiB peak RSS; scrcpy gốc 26,8925% / 107,5 MiB.
CPU là ps averaged, RSS gồm viewer + decoder sở hữu, chưa gồm GPU.
Xem [báo cáo](../../../reports/physical-device-qualification-20261120.md).

## Contract

- [ ] Review phương pháp đo và ngân sách trước thử nghiệm: mục tiêu cũ CPU ≤25%
  một lõi, RSS ≤256 MiB, decode và actual-present ≥58 FPS. Đối chứng hiện vượt
  CPU target; mọi sửa target cần lý do và người dùng duyệt, không sửa sau để gọi pass.
- [ ] Xác minh display/refresh/foreground, cùng fixture chuyển động, cùng H.264
  576×1280 / 8 Mbps / cap 60 / no audio; mỗi lúc chỉ một encoder/viewer.
- [ ] Chọn công cụ có thể quy FPS thực về đúng cửa sổ. Iced handle count,
  Core Animation present requests và FPS toàn màn hình không thay thế actual-present.
- [ ] Profile copy/conversion/upload và event scheduling; chỉ giữ tối ưu có bằng
  chứng lợi ích. Texture trial của US-064 chưa đạt, đã gỡ khỏi code bàn giao.
- [ ] Chạy 3×120 giây đối chiếu và soak 600 giây, ghi CPU/RSS/FPS, lỗi, queue bounds
  và xu hướng tài nguyên; không crash, ngắt stream bất ngờ hoặc stuck touch.
- [ ] Hồi quy fit/zoom/resize/rotation/clipping/modal/input và workspace hỗn hợp;
  check.sh, release bundle verification, Preview mới và cleanup sau thử.
- [ ] Cập nhật report/setup/architecture/limitations với số đo thật, không suy mọi OEM.

## Limits

Optical input-to-visible latency chưa đo; miễn camera đã được chấp nhận trong
US-064. Không tự thêm lại gate camera hoặc benchmark game/tài khoản cá nhân.
Không tự triển khai US này trong đợt chốt US-064. Không tự release/tăng version.

## Verify

`bash scripts/check.sh`, `git diff --check`, native qualification theo contract.
