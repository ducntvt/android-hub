# US-063 — Vòng đời kết nối, cleanup và đóng gói

- **Status**: implemented
- **Owner**: Android Hub maintainer
- **Created**: 2026-11-19
- **Risk lane**: high-risk
- **Related**: [Epic E02](README.md), [ADR 0060](../../../decisions/0060-physical-device-sessions.md)
- **Depends on**: US-057–062
- **Phase**: MVP

## Context

Là người dùng, tôi muốn đóng Hub hoặc rút điện thoại mà không tắt điện thoại hay ảnh hưởng công cụ khác.

## Contract (acceptance criteria)

- [x] Quit giữ hành vi dừng emulator đã đăng ký; với physical chỉ đóng stream/input, helper và tunnel do phiên Hub sở hữu. Không reboot/power-off/factory reset điện thoại.
- [x] Không kill ADB server dùng chung, scrcpy khác hoặc process không chứng minh được sở hữu. Hủy tác vụ và reap process con có timeout; không để helper/tunnel mồ côi sau thoát bình thường.
- [x] Rút/cắm cáp, khóa máy, sleep/wake Mac, ADB restart và helper crash có trạng thái rõ, retry có giới hạn và không tiếp tục tác vụ ghi của phiên cũ.
- [x] Gỡ Hub chỉ xóa metadata/helper host do Hub quản lý; không duyệt/xóa bộ nhớ điện thoại hoặc file người dùng đã export. Cleanup phía điện thoại chỉ đúng file tạm thuộc phiên, nếu còn kết nối.
- [x] Pin dependency/server, ghi nguồn/checksum/license và third-party notices; CI build bundle tự chứa thành phần cần thiết hoặc có bước setup minh bạch, không ngầm phụ thuộc Homebrew trên máy dev.
- [x] Verify đường dẫn có khoảng trắng, bundle release và máy/QA chưa có emulator SDK; không bắt cấp quyền root. Thử crash phải ghi phần cleanup không thể bảo đảm.

## Out of scope

Auto-update server, đổi cơ chế shutdown emulator ngoài phần dispatch cần thiết, cleanup máy thật khi mất kết nối.

## Affected areas

Infrastructure session/process/ownership, desktop quit/uninstall, packaging và setup docs.

## Implementation notes

Không coi toàn bộ adb forward/reverse hoặc /data/local/tmp là của Hub. Định danh và xóa đúng tài nguyên do phiên tạo.

## Verify

Lệnh dành cho lúc triển khai story, chạy từ repo root; không build/test Rust chỉ để viết US.

```bash
bash scripts/check.sh
git diff --check
```

Thêm test hồi quy đúng các lỗi/ranh giới nêu trên, chạy native QA tương ứng trên fixture và điện thoại được chỉ định. Khi sửa bundle/helper, build và verify chữ ký bằng script hiện có. Lệnh test thuần đạt không thay thế ca thiết bị thật.

## Evidence

Nghiệm thu ngày 2026-11-20 trên Samsung SM-G996B / Android 15, USB trực tiếp Mac:

- `scripts/check.sh` đạt: 312 Rust tests, 37 Python tests, fmt, Clippy, docs và
  shell syntax; 25 integration tests vẫn ignored. `git diff --check` đạt.
- Worker tests chứng minh reader idle được cancel/join và decoder kết thúc sau
  khi channel đóng. Completion lỗi/supervisor mất không được báo thành công.
  Desktop tests chặn Quit/gỡ app khi cleanup lỗi; ConfirmUninstall đợi physical
  trước luồng shutdown emulator hiện có. Không thay đổi engine shutdown emulator.
- Native khóa/mở khóa: người dùng thao tác nút nguồn và tự mở khóa; Hub hiển thị
  AOD rồi Home trong phiên cũ, không gửi unlock/power hoặc tự khởi động lại stream.
- Native sleep/wake: Hub giữ identity Samsung, đóng stream và hiện hướng dẫn mở
  lại. Server cũ không còn, ADB vẫn chạy, không có forward. Mở lại stream đạt.
- Native helper crash: chỉ kill server QA sau khi đối chiếu PID/scid. Hub hiện
  EOF, không tự retry; Dừng xem rồi Xem màn hình khôi phục được.
- USB ngắt trong lần Quit dev: host đã thoát; khi cắm lại, server và đúng file
  tạm của phiên không còn. Không tự gửi lại thao tác hoặc tự mở capture.
- Native Quit release khi USB vẫn kết nối: process host thoát, server và đúng
  JAR phiên không còn; Samsung vẫn `device`, cùng transport, ADB server giữ PID.
  Không có forward được tạo. Không chạy `kill-server`, reboot hoặc reset phone.
- ADB restart được kiểm bằng fixture socket EOF và test
  `repeated_updates_cache_metadata_but_server_restart_invalidates_tokens`;
  không restart ADB dùng chung trên máy người dùng. Test stale token/capture,
  clipboard và APK session bảo đảm tác vụ cũ không chuyển sang phiên mới.
- Uninstall kiểm bằng test dispatch physical cleanup và filesystem fixture:
  giữ SDK bên ngoài, đích symlink và backup được chọn; từ chối root bị thay thế.
  Không chạy gỡ thật trên Preview/Latest hoặc duyệt bộ nhớ điện thoại.
- Release ARM64 ở đường dẫn có khoảng trắng: chữ ký ad-hoc, version, bytes server
  nhúng và notices đạt; linkage chỉ thư viện hệ thống. QA release dùng SDK path
  không tồn tại và ADB được chỉ định riêng vẫn nhận Samsung và mở video hardware.
  Đây là QA thiếu emulator SDK, không phải thử trên một Mac sạch hoàn toàn.
- Preview build `20261120.4` (release profile, US-063) đã cài và mở, nhận Samsung;
  giữ dữ liệu Preview và bản Latest. Không commit/push trong đợt này.
- Đã đóng cả hai QA, kiểm tra chỉ Preview còn chạy, xóa bundle/staging/log US-063
  và Python cache; `cargo clean` workspace/metrics dọn khoảng 5.3 GiB artifact.

## Limits

Chỉ kiểm chứng native trên Samsung nói trên; không tuyên bố toàn bộ OEM hoặc độ
trễ camera. Force Quit/crash, mất USB và native decoder bị treo không bảo đảm dọn
hết tài nguyên; lỗi join có timeout được báo rõ. Cleanup remote chỉ nhắm file tạm
ngẫu nhiên của phiên trên transport đã xác minh; không tìm/xóa file điện thoại.
