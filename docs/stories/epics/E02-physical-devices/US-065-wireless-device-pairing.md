# US-065 — Ghép đôi điện thoại qua Wi-Fi

- **Status**: in_progress
- **Owner**: Android Hub maintainer
- **Created**: 2026-11-19
- **Risk lane**: high-risk
- **Related**: [Epic E02](README.md), [ADR 0060](../../../decisions/0060-physical-device-sessions.md)
- **Depends on**: MVP USB đạt US-064
- **Phase**: Future

## Context

Là người dùng, tôi muốn kết nối điện thoại không dây khi USB đã ổn định.

## Contract (acceptance criteria)

- [ ] Ưu tiên Wireless debugging Android 11+ bằng mã ghép đôi, hiển thị rõ địa chỉ đích; không tự mở legacy adb tcpip 5555.
- [ ] Phân biệt pair và connect; timeout/hủy/mDNS lỗi có hướng dẫn nhập địa chỉ. Không ghi log/lưu pairing code hoặc tự sửa Wi-Fi điện thoại.
- [ ] Xử lý cùng điện thoại qua USB và Wi-Fi, đổi transport/IP và mất mạng mà không gửi input nhầm hoặc replay APK.
- [ ] Đo độ trễ với cùng baseline USB, công bố khác biệt; Disconnect chỉ đóng kết nối do Hub quản lý.

## Out of scope

Kết nối Internet, port forwarding/router, QR pairing ở lượt đầu và tự bật Wireless debugging.

## Affected areas

ADB pairing/discovery, connection UI, session identity và docs.

## Implementation notes

Bàn giao ngày 2026-12-04: tạm dừng theo yêu cầu người dùng, lưu code trên nhánh
`feature/physical-devices`. Story giữ `in_progress`, chưa nghiệm thu và chưa phát
hành. Khi tiếp tục: kiểm tra pair bằng mã trong Hub, mất mạng/đổi endpoint,
USB + Wi-Fi đồng thời, input/APK trên Wi-Fi và baseline độ trễ USB; sau đó build
Preview, xác nhận UI và dọn QA. Không coi kết nối bằng trust có sẵn là bằng chứng
cho bước ghép đôi bằng mã.

Bắt đầu theo goal US-065 ngày 2026-11-25. Người dùng đồng ý hỗ trợ ghép đôi trên Samsung khi QA sẵn sàng. Chưa nghiệm thu; giữ nguyên các tiêu chí bên dưới.

## Verify

Lệnh dành cho lúc triển khai story, chạy từ repo root; không build/test Rust chỉ để viết US.

```bash
bash scripts/check.sh
git diff --check
```

Thêm test hồi quy đúng các lỗi/ranh giới nêu trên, chạy native QA tương ứng trên fixture và điện thoại được chỉ định. Khi sửa bundle/helper, build và verify chữ ký bằng script hiện có. Lệnh test thuần đạt không thay thế ca thiết bị thật.

## Evidence

Đã triển khai form pair/connect, mDNS/manual endpoint, che và xóa mã, hủy tác vụ,
phân biệt USB/Wi-Fi và kiểm tra transport hiện hành. ADR 0061 còn Proposed.

Ngày 2026-11-25: `bash scripts/check.sh` đạt với 321 workspace tests, 2 metrics
tests và 38 Python tests; các test socket chạy với quyền localhost cần thiết.
QA riêng đã nhận Samsung SM-G996B / Android 15 qua Wi-Fi sau khi người dùng
kết nối. ADB xác nhận transport mạng ở trạng thái `device`; UI báo kết nối thành
công và hiển thị màn hình điện thoại trong khi USB đã ngắt. Còn cần xác nhận
người dùng đã thực hiện bước pair bằng mã trong Hub hay dùng trust có sẵn.
Chưa có bằng chứng mất Wi-Fi/đổi IP, hồi quy input/APK trên Wi-Fi hoặc so sánh
độ trễ USB. Không đánh dấu implemented trước
khi hoàn tất những ca này và chạy lại kiểm tra sau các thay đổi cuối.

Rà soát bổ sung: test phản hồi phân mảnh, quá giới hạn, UTF-8 sai và thiếu dữ liệu
đã đạt. Nút mở Wi-Fi đưa inspector về đầu form thay vì giữ vị trí cuộn cũ;
kiểm tra đầy đủ đã đạt sau thay đổi này, còn chờ xác nhận UI trên bundle kế tiếp.

Native QA bổ sung ngày 2026-11-25: bấm Dừng xem trên phiên Wi-Fi đưa Hub về
màn hình chọn chất lượng; `adb devices -l` vẫn giữ cùng transport mạng ở trạng
thái `device`. Bấm Xem màn hình mở lại được stream Samsung. USB đang ngắt trong
ca này. Đây là bằng chứng cho việc dừng riêng viewer, chưa thay thế ca mất mạng.

Đo thăm dò Wi-Fi: 5 lượt warm-up + 20 lượt `adb -t <transport> shell true`,
median 62,9 ms, p95 133,6 ms. Số đo bao gồm khởi tạo tiến trình CLI và round-trip
lệnh, không phải độ trễ input-to-photon. Chưa có baseline USB cùng điều kiện,
không dùng số đo này để kết luận tiêu chí độ trễ đã đạt.

Đã bổ sung và chạy đạt test timeout/hủy sau dispatch: pair/connect trả
`OutcomeUnknown`, discovery trả lỗi/hủy tương ứng; không báo rollback hoặc
thành công giả. Full check đạt sau thay đổi. Chưa có bằng chứng native pair.
