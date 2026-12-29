# US-025 — Cài SDK riêng có resume/rollback

- **Status**: in_progress
- **Owner**: Codex
- **Created**: 2026-11-13
- **Risk lane**: high-risk
- **Related**: [ADR 0023](../decisions/0023-managed-sdk-plan.md)

## Contract

- I1: bản kê từ repository chính thức, chọn stable đúng macOS ARM64, pin revision/URL/size/checksum/license, không tự nâng SDK đang dùng.
- I2: downloader Rust lưu staging riêng, tải tiếp khi interruption với validator phù hợp, verify toàn bộ trước publish, sai checksum không coi là complete; disk preflight gồm archive + extracted budget.
- I3: kiểm tra ZIP paths/types/limits trước giải nén, verify các thành phần, publish SDK root mới bằng transaction; rollback/recovery không sửa SDK người dùng. Java và dependency cần giải quyết đầy đủ trước đánh dấu usable.
- I4: UI hiển thị gói/version/dung lượng/license, người dùng tự xem và chấp nhận license tương ứng trước thực thi; không `yes | licenses`, không suy ra đồng ý từ thao tác chọn SDK có sẵn.
- I5: native setup từ runtime trống, tạo/boot guest, gián đoạn tải/publish và retry được kiểm chứng; SDK mới chỉ được chọn sau khi hoàn tất và phù hợp guard dữ liệu US-024.

## Verify

Áp dụng [quy trình kiểm tra chung](README.md#verification). Kiểm tra bộ tạo bản kê bằng lệnh sau.

```bash
python3 -m unittest discover -s scripts -p 'test_prepare_sdk_manifest.py'
```

Dùng [hướng dẫn thiết lập](../guides/SETUP.vi.md) để kiểm tra I5 trong môi trường thử trống. Ghi rõ công cụ sẵn có, gói thực sự tải, điểm gián đoạn, kết quả khi thử lại và máy ảo đã mở. Người thử tự xem và quyết định chấp nhận từng điều khoản.

## Evidence

| Tiêu chí | Triển khai và phạm vi kiểm chứng |
| --- | --- |
| I1 | [Bộ tạo bản kê](../../scripts/prepare-sdk-manifest.py) có chế độ riêng cho danh mục Android. [SdkPlan](../../crates/infrastructure/src/sdk/plan.rs) tách công cụ dùng chung khỏi ảnh hệ thống theo phiên bản. [Test bộ tạo](../../scripts/test_prepare_sdk_manifest.py) kiểm tra kiến trúc, kênh phát hành, URL, checksum và điều khoản. |
| I2 | [Tải gói](../../crates/infrastructure/src/sdk/download.rs) có test tải tiếp đúng archive, mất thông tin xác thực phiên bản, hủy và máy chủ bỏ qua yêu cầu tải từng phần. [Giải nén](../../crates/infrastructure/src/sdk/extract.rs) có test giới hạn dung lượng, đường dẫn và liên kết. |
| I3 | [Lắp đặt SDK](../../crates/infrastructure/src/sdk/install.rs) có test lỗi kiểm tra công cụ, thử lại từ bộ nhớ đệm và gián đoạn khi công bố SDK. [Chuẩn bị môi trường](../../crates/infrastructure/src/sdk/workflow/environment.rs) xử lý Java và SDK còn thiếu, kiểm tra trước khi lưu lựa chọn. [Cấu hình](../../crates/infrastructure/src/sdk/setup.rs) chặn đổi SDK khi còn dữ liệu không tương thích. |
| I4 | [Màn hình duyệt gói](../../crates/desktop/src/app/ui/sdk.rs) hiển thị nội dung điều khoản và ghi nhận theo mã băm. Test `incomplete_extra_or_canceled_consent_never_starts_a_transfer` kiểm tra trường hợp thiếu, thừa hoặc hủy chấp thuận. |
| I5 | [Thử SDK và Java trên giao diện](../reports/sdk/sdk-java-native-20261116.md) đã kiểm tra khóa lưu khi máy đang chạy, từ chối đường dẫn sai, lưu lại đường dẫn hợp lệ và giữ lựa chọn sau khi mở lại Hub. Lượt này dùng công cụ đã cài. |

## Còn thiếu để nghiệm thu I5

Chưa có bằng chứng trọn quy trình từ môi trường trống qua tải gói thật, gián đoạn và thử lại khi tải hoặc công bố, chọn SDK đã kiểm tra, cài ảnh hệ thống, tạo và mở máy đầu tiên. Các test với gói mô phỏng và thử cấu hình SDK có sẵn chỉ xác nhận từng phần. Giữ trạng thái `in_progress` đến khi có kết quả cho quy trình này.
