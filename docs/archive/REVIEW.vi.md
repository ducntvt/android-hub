# Android Hub · Đánh giá lịch sử v0.5.0

> Các mô tả giao diện và số liệu dưới đây thuộc phiên bản được đánh giá. Tra cứu [phạm vi hiện tại](../product/PLAN.md), [quy chuẩn giao diện](../design/UI-STYLE.md) và [việc còn lại](../product/ROADMAP.md).

**Bài review ban đầu · v0.5.0 · 15/12/2026** — Mục 6 được mở rộng sau PR #18. Các mục còn lại giữ góc nhìn tại thời điểm review. [Ghi chú sau PR #18](#capnhat) ở cuối file cập nhật những gì đã thay đổi trên `develop`.

**Nhận xét chung** · Android Hub đã vượt qua giai đoạn MVP. Nền tảng kỹ thuật tốt, nhưng phần điều phối trạng thái và thiết lập lần đầu đang phức tạp. Nên tập trung vào trải nghiệm sử dụng, hiệu năng và khả năng bảo trì.

**Xem nhanh** · [Sơ đồ kiến trúc](#sodo) · [Luồng xử lý](#luong) · [Bố cục giao diện](#giaodien) · [Kiểm thử](#m7)

<a id="menu"></a>

| Đi tới | Điều cần nhớ |
| --- | --- |
| [1. Đánh giá tổng quan](#m1) | Nền tảng tốt, còn thiếu bằng chứng về cài đặt và hiệu năng |
| [2. Kiến trúc](#m2) | Ba crate Rust và luồng từ thao tác đến thiết bị |
| [3. Cách triển khai](#m3) | State, phiên Android, hiển thị, dữ liệu và SDK |
| [4. Tính năng nên giữ hoặc hoãn](#m4) | Giữ thao tác hằng ngày, thu gọn thông số kỹ thuật |
| [5. Tính năng đề xuất](#m5) | Khôi phục máy mới, đo hiệu năng và tiện ích |
| [6. Giao diện và trải nghiệm](#m6) | Thiết kế tối giản, phác thảo và tiêu chí kiểm tra |
| [7. Kiểm thử](#m7) | Kết quả đã ghi nhận và các tình huống còn thiếu |

Từng mục có phần chi tiết có thể mở riêng. [PLAN](../product/PLAN.md) ghi chức năng hiện có. [ROADMAP](../product/ROADMAP.md) ghi thứ tự ưu tiên. Các ý tưởng dưới đây chỉ là đề xuất tại thời điểm đánh giá.

<a id="m1"></a>

## 1. Đánh giá tổng quan

Android Hub đã đáp ứng luồng sử dụng chính từ tạo máy, mở ứng dụng đến điều khiển hai máy độc lập. Phần cần giảm độ phức tạp nhất cho người dùng là thiết lập lần đầu. Với người phát triển, đó là quản lý trạng thái giao diện.

| Hạng mục | Đánh giá ban đầu | Nhận xét |
| --- | --- | --- |
| Kiến trúc | 🟢 8,5/10 | Phân chia trách nhiệm hợp lý |
| Chất lượng code | 🟢 8/10 | Có quy ước, xử lý nhiều trường hợp bất thường |
| Khả năng bảo trì | 🟡 6,5/10 | Một số module lớn, state phức tạp |
| Tính đầy đủ của tính năng | 🟢 8/10 | Đáp ứng khá đầy đủ nhu cầu sử dụng |
| UI/UX | 🟡 7/10 | Còn cơ hội đơn giản hóa |
| Hiệu năng | ⚪ Chưa đủ dữ liệu | Cần đo sau khi chuyển sang độ phân giải gốc |
| Bảo vệ dữ liệu | 🟢 8,5/10 | Backup, checksum, rollback, kiểm tra phiên |
| Kiểm thử | 🟢 8/10 | Có nhiều regression test, còn thiếu kiểm chứng thực tế |
| Trải nghiệm cài đặt | 🟡 6/10 | SDK, Java và ảnh hệ thống vẫn là rào cản |
| Tài liệu | 🟡 7/10 | Đầy đủ nhưng phân tán, một số nội dung đã cũ |

Điểm số là nhận định dựa trên source và tài liệu ở v0.5.0. Lần review ban đầu chưa chạy giao diện hoặc ứng dụng Android thực tế.

[↑ Mục lục](#menu)

<a id="m2"></a>

## 2. Kiến trúc

**Nên giữ ba crate hiện tại.** Việc tách thêm tầng trung gian, đổi framework hoặc tự viết engine chưa đem lại lợi ích rõ ràng cho các vấn đề ở mục 1.

### Cấu trúc project

```text
Android Hub/
├── crates/
│   ├── domain/             Model và quy tắc nghiệp vụ
│   ├── infrastructure/     Android SDK, emulator, storage, ADB
│   └── desktop/            Giao diện và điều phối ứng dụng
├── tools/metrics/          Đo tài nguyên
├── scripts/                Build, QA, release, kiểm tra
├── tests/                  Kiểm thử bổ sung
├── docs/
│   ├── decisions/          Quyết định kiến trúc
│   ├── stories/            Yêu cầu và tiêu chí nghiệm thu
│   └── reports/            Kết quả kiểm chứng
├── .github/workflows/      CI/CD
├── Cargo.toml
└── Android Hub.app
```

Khoảng **31.000 dòng Rust** trong `crates/` ở v0.5.0, tính cả test.

<a id="sodo"></a>

### Cách các thành phần hoạt động

```mermaid
flowchart TD
    UI["Desktop UI · Iced"]
    STATE["Hub State / Update / Message"]
    DOMAIN["Domain · Profile / Validation"]
    BACKEND["Infrastructure · Backend"]
    SDK["SDK / Java / Image Manager"]
    STORAGE["Registry / Backup / Restore"]
    DISPLAY["gRPC Display / Input"]
    ADB["ADB / Process Manager"]
    A["Android Device A"]
    B["Android Device B"]

    UI <--> STATE
    STATE --> DOMAIN
    STATE --> BACKEND
    BACKEND --> DOMAIN
    BACKEND --> SDK
    BACKEND --> STORAGE
    BACKEND --> DISPLAY
    BACKEND --> ADB
    DISPLAY <--> A
    DISPLAY <--> B
    ADB --> A
    ADB --> B
```

**Đọc sơ đồ** · Giao diện gửi thao tác vào Hub. Backend quản lý SDK, dữ liệu và hai kênh liên lạc với từng máy. ADB theo dõi vòng đời, còn gRPC truyền hình ảnh và thao tác điều khiển.

<details>
<summary>Công nghệ và đường dẫn source</summary>

| Thành phần | Công nghệ |
| --- | --- |
| Ngôn ngữ | Rust 2024 |
| Desktop UI | Iced 0.13.1 |
| Rendering | wgpu / Metal |
| Async runtime | Tokio |
| Android engine | Android Emulator ARM64 |
| Hình ảnh và input | gRPC / Tonic |
| Quản lý thiết bị | ADB |
| Lưu cấu hình và kiểm tra dữ liệu | JSON, SHA-256 |
| Native macOS | objc2 / AppKit |

| Thành phần | Trách nhiệm |
| --- | --- |
| [domain](../../crates/domain/src) | Profile, phiên bản Android, quy tắc tạo và xác thực cấu hình |
| [infrastructure](../../crates/infrastructure/src) | Android Emulator, ADB, SDK, registry, sao lưu, truyền hình ảnh và input |
| [desktop](../../crates/desktop/src) | Giao diện Iced, trạng thái, sự kiện, tác vụ nền và tích hợp macOS |
| [tools/metrics](../../tools/metrics) | Đo tài nguyên process độc lập với app |
| [scripts](../../scripts) và [workflows](../../.github/workflows) | Build, QA, kiểm tra và phát hành |
| [docs](../README.md) | Hướng dẫn, quyết định kiến trúc, yêu cầu và bằng chứng kiểm thử |

Khi người dùng bấm **Khởi động**, Iced gửi một message. Hub kiểm tra trạng thái rồi giao tác vụ cho backend. Backend đọc cấu hình, kiểm tra điều kiện và mở Android Emulator. Hub theo dõi quá trình khởi động, kết nối màn hình và chuyển input tới đúng phiên.

- Rust, Iced và wgpu/Metal đảm nhiệm giao diện macOS. Tokio xử lý tác vụ nền.
- ADB và process cung cấp thông tin vòng đời. gRPC/Tonic truyền hình ảnh và input qua kết nối cục bộ.
- Mỗi máy có AVD, port và dữ liệu riêng. Registry JSON lưu cấu hình. SHA-256 phục vụ kiểm tra bản sao.
- Dữ liệu chính nằm trong `~/Library/Application Support/Android Hub/`, tách khỏi app và source.

Xem thêm [kiến trúc chi tiết](../development/ARCHITECTURE.md).

</details>

[↑ Mục lục](#menu)

<a id="m3"></a>

## 3. Cách triển khai

**Ưu tiên bảo trì** · Tách dần phần xử lý sao lưu và khôi phục khỏi hàm cập nhật chung. Giữ các kiểm tra máy đích, khóa ghi và phản hồi đến muộn trong suốt quá trình sửa.

### 3.1. Domain

**Domain.** [android.rs](../../crates/domain/src/android.rs) định nghĩa phiên bản và API. [snapshot.rs](../../crates/infrastructure/src/snapshot.rs) còn ánh xạ ngược API khi đọc cấu hình cũ. Có thể dùng chung một hàm tra cứu trong domain, kèm test cho API chưa biết và cấu hình thiếu thông tin.

<a id="luong"></a>

### 3.2. Desktop và quản lý trạng thái

```text
User Action
    ↓
Message
    ↓
Update State
    ↓
Async Task
    ↓
Result Message
    ↓
Render UI
```

Mô hình này gần với Elm Architecture. Tác vụ chặn như mở emulator, cài APK và sao lưu được chuyển sang luồng nền qua `tokio::task::spawn_blocking`.

<details>
<summary>Những file đáng chú ý ở v0.5.0 và ví dụ refactor Rust</summary>

| File | Số dòng |
| --- | ---: |
| desktop/app/tests.rs | 1.295 |
| desktop/app/update.rs | 1.254 |
| desktop/i18n.rs | 1.001 |
| infrastructure/sdk/download.rs | 955 |
| infrastructure/sdk/install.rs | 924 |
| infrastructure/creation.rs | 915 |
| infrastructure/display.rs | 908 |
| infrastructure/removal.rs | 858 |
| desktop/app/screen.rs | 739 |
| infrastructure/backup.rs | 669 |

Số dòng bao gồm cả test. [update.rs](../../crates/desktop/src/app/update.rs) xử lý nhiều nghiệp vụ trong cùng một nơi. Dấu hiệu cần refactor rõ nhất là [clear_backup_selection](../../crates/desktop/src/app.rs) phải đặt lại nhiều trường liên quan đến bản sao, kho lưu trữ và xóa máy.

Ví dụ, Hub hiện giữ các trường như `busy`, `polling`, `stale`, `quit_requested`, `quitting`, `pending_delete`, `delete_plan`, `delete_error`, `delete_backup`, `pending_restore`, `catalog_loading`, `catalog_loaded` và `catalog_error`.

Có thể gom theo nghiệp vụ như ví dụ minh họa sau. Đây là đề xuất refactor.

```rust
struct Hub {
    workspace: WorkspaceState,
    devices: DeviceState,
    backup: BackupState,
    deletion: DeletionState,
    sdk: SdkState,
    settings: SettingsState,
    shutdown: ShutdownState,
    feedback: FeedbackState,
}

enum BackupState {
    Idle,
    Loading,
    Ready(BackupCatalog),
    Running,
    Failed(String),
}
```

```text
app/
├── update.rs          Điều phối chung
├── workspace.rs
├── lifecycle.rs
├── backup.rs
├── deletion.rs
├── settings.rs
├── sdk.rs
├── apk.rs
└── shutdown.rs
```

1. Viết test cho chuyển máy khi đang tải danh sách, phản hồi cũ sau khi đóng bảng và máy thay đổi trước khi khôi phục.
2. Gom các trường cùng vòng đời vào nhóm như `BackupState` và `DeletionState`. Dùng enum cho các trạng thái loại trừ nhau như đang tải, đã có dữ liệu và lỗi.
3. Chuyển từng nhóm xử lý sang module tương ứng. Giữ kiểm tra phiên, số thứ tự yêu cầu và điều kiện thoát ở nơi điều phối chung.

Tiêu chí đạt là người dùng không mất bản nháp, phản hồi cũ không ghi đè dữ liệu mới và thao tác luôn áp dụng đúng máy.

</details>

<details>
<summary>3.3 · Hình ảnh, input và chi phí xử lý pixel</summary>

[display.rs](../../crates/infrastructure/src/display.rs) giữ frame mới nhất, giới hạn kích thước, tách luồng nhận hình khỏi gửi input và xử lý thứ tự nhấn/nhả khi hàng đợi đầy. Các cơ chế này đáng giữ khi tối ưu.

Ước tính lượng dữ liệu RGBA nếu nhận đủ khung hình, tính bằng chiều rộng × chiều cao × 4 byte × số khung hình mỗi giây.

| Độ phân giải | MiB/khung | MiB/s ở 30 FPS | MiB/s ở 60 FPS |
| --- | ---: | ---: | ---: |
| 720 × 1280 | 3,52 | 105 | 211 |
| 1080 × 1920 | 7,91 | 237 | 475 |
| 1280 × 800 | 3,91 | 117 | 234 |
| 2560 × 1600 | 15,63 | 469 | 938 |

Hai tablet 2560 × 1600 ở 60 FPS tương ứng khoảng **1,83 GiB/s** dữ liệu pixel thô. Đây là phép tính lý thuyết. Băng thông thực tế, bộ nhớ sử dụng và FPS hiển thị cần đo riêng.

Đo riêng Hub và từng emulator khi xem một máy, hai máy, ẩn một máy và thu nhỏ cửa sổ. Ghi cả số frame nhận, số frame hiển thị, CPU, RAM và áp lực bộ nhớ. Kiểm tra chuyển focus, kéo thả và kết nối lại để tránh đánh đổi độ chính xác của input.

</details>

### 3.4. Quản lý dữ liệu

**Dữ liệu.** Giữ khóa thao tác, ghi registry qua đổi tên, kiểm tra dung lượng, checksum, nhật ký khôi phục và rollback. [Hộp thoại xóa](../../crates/desktop/src/app/ui/feedback.rs) có cảnh báo giới hạn. [Luồng khôi phục](../../crates/infrastructure/src/restore.rs) yêu cầu máy còn trong registry.

**Hệ quả quan trọng** · Chọn **Sao lưu trước** rồi xóa vĩnh viễn vẫn giữ bản sao, nhưng hiện chưa thể dùng giao diện Hub để tạo lại máy đã xóa từ bản sao đó.

Luồng đề xuất cho **Restore as new device**.

```text
Backup Manager
└── Chọn bản sao lưu
    ├── Khôi phục vào máy hiện có
    └── Khôi phục thành máy mới  ← đề xuất
```

### 3.5. SDK Manager

Giữ kiểm tra công cụ, điều khoản, dung lượng, tải lại và phục hồi. Nên thử một luồng lần đầu chỉ rõ bước còn thiếu. Phân biệt đã chọn đường dẫn, xác minh thành công và Android đã khởi động được.

Phác thảo màn hình lần đầu khi các điều kiện đã đạt.

```text
Welcome to Android Hub

✓ Android SDK
✓ Java
✓ Android Emulator
✓ System Image
✓ Available Storage

[ Create your first device ]
```

[↑ Mục lục](#menu)

<a id="m4"></a>

## 4. Tính năng nên giữ hoặc hoãn

| Nhóm | Khuyến nghị |
| --- | --- |
| Giữ dễ tiếp cận | Tạo, tìm, mở và dừng máy, xem một hoặc hai máy, chuyển focus, điều hướng, âm lượng, clipboard, cài APK |
| Giữ và bảo vệ | Dữ liệu riêng, sao lưu, khôi phục, xác nhận xóa, dừng máy khi thoát |
| Giữ tùy chọn | Điện thoại và tablet, Android 12–16, tự vừa màn hình, ngôn ngữ, giao diện sáng/tối |
| Thu gọn mặc định | CPU, RAM, FPS, độ phân giải, đường dẫn SDK và Java, API, số bản sửa đổi |
| Mở khi cần | Chẩn đoán mạng, thống kê dung lượng, lịch sử, log, quản lý ảnh hệ thống |

<details>
<summary>Những tính năng chưa nên đầu tư và lý do</summary>

- **Engine riêng, nhiều engine, hỗ trợ 4–8 máy** làm tăng chi phí bảo trì và kiểm thử trong khi hiệu năng hai máy vẫn cần đo.
- **Tài khoản Hub, đồng bộ đám mây và plugin** mở rộng trách nhiệm quản lý dữ liệu và quyền truy cập.
- **Zoom thủ công, hiệu ứng phức tạp** cần có nhu cầu rõ ràng ngoài chế độ tự vừa cửa sổ hiện tại.
- **Snapshot đang chạy, clone và XAPK/APKS** cần thêm quy tắc tương thích, xử lý lỗi và bảo vệ dữ liệu.

Đây là khuyến nghị về đầu tư mới. Các nút và tính năng sẵn có vẫn được giữ.

</details>

[↑ Mục lục](#menu)

<a id="m5"></a>

## 5. Tính năng đề xuất

Phân nhóm P0–P2 dưới đây phản ánh bài review ban đầu. Xem [ROADMAP](../product/ROADMAP.md) để biết ưu tiên hiện tại.

| Nhóm | Đề xuất ban đầu |
| --- | --- |
| P0 | Cấu hình hiệu năng có sẵn, chế độ tiết kiệm khi chạy nền, khôi phục thành máy mới, chụp màn hình |
| P1 | Khởi động lại, mở cặp máy, nhớ bố cục, tắt âm thanh tất cả máy, toàn màn hình, đo FPS, cập nhật APK, chẩn đoán nhanh |
| P2 | Tùy nhu cầu chuyên biệt như gán phím, đa chạm, Logcat hoặc so sánh ảnh |

| Đề xuất | Người dùng được lợi gì? | Điều kiện để triển khai |
| --- | --- | --- |
| Khôi phục thành máy mới | Lấy lại dữ liệu khi máy gốc đã xóa | Xác minh checksum, phiên bản, dung lượng, cấp ID và port riêng, rollback nếu lỗi |
| Thống kê FPS thực tế | Hiểu vì sao màn hình giật | Phân biệt FPS yêu cầu, tốc độ nhận hình và tốc độ hiển thị |
| Giảm tải khi chạy nền | Giảm tài nguyên khi ẩn hoặc thu nhỏ | Đo hành vi hiện tại, tránh làm gián đoạn ứng dụng Android |
| Chụp màn hình | Lưu ảnh hoặc sao chép nhanh | Chụp đúng máy, đúng độ phân giải và hướng |
| Khởi động lại | Giảm thao tác dừng rồi mở | Chỉ mở lại khi máy cũ đã dừng an toàn |

<details>
<summary>Cấu hình hiệu năng mẫu và các ý tưởng khác</summary>

Các giá trị sau chỉ dùng làm giả thuyết để thử nghiệm. Chưa có preset nào trong bảng được chọn làm mặc định mới.

| Chế độ | CPU | RAM | Giới hạn FPS |
| --- | ---: | ---: | ---: |
| Tiết kiệm | 2 | 2 GiB | 15 |
| Cân bằng | 2 | 3 GiB | 30 |
| Hiệu năng cao | 4 | 4 GiB | 60 |
| Tùy chỉnh | Người dùng chọn | Người dùng chọn | Người dùng chọn |

**Tiện ích hằng ngày** · Mở cặp máy thường dùng, nhớ bố cục trước, tắt âm thanh tất cả máy, toàn màn hình, cập nhật APK tương thích và chẩn đoán nhanh khi mở máy thất bại.

**Nhu cầu chuyên biệt** · Chỉ cân nhắc gán phím, đa chạm, tay cầm, cấu hình theo ứng dụng, cài APK hàng loạt, so sánh ảnh, Logcat, quay màn hình, mô phỏng mạng hoặc quản lý ứng dụng khi có phản hồi cụ thể.

</details>

[↑ Mục lục](#menu)

<a id="m6"></a>

## 6. Giao diện và trải nghiệm · Tối giản

**Ưu tiên màn hình Android.** Khi dùng một máy, người dùng cần thấy ngay máy nào đang mở. Khi dùng hai máy, họ cần biết thêm bàn phím đang điều khiển máy nào. Khi có lỗi, họ cần biết cách tiếp tục.

Phần mở rộng này đối chiếu với `develop` sau PR #18. Các phác thảo là đề xuất thiết kế. [Bản phác thảo ban đầu](#goc6) vẫn được giữ ở cuối mục.

[Không gian làm việc](#giaodien) · [Tạo máy](#taomay) · [Cài đặt](#caidat) · [Phản hồi](#phanhoi) · [Cách kiểm tra](#thu6)

<a id="giaodien"></a>

### 6.1. Cửa sổ chính · Mỗi thông tin có một chỗ

**Một máy** — Tên máy ở thanh trên. Trạng thái và phiên bản ở danh sách bên trái. Vùng giữa dành cho nội dung Android và các nút điều khiển.

```text
┌──────────────────┬───────────────────────────────────────────────────┐
│ Android Hub  + ⌕ │ ☰  Pixel  ⌨  ⏻                    [1] 2   ◷  ⚙  ⛶│
├──────────────────┼───────────────────────────────────────────────────┤
│ Pixel          ⋯ │                  ┌─────────────┐                  │
│ Android 16       │                  │             │                  │
│                  │                  │             │                  │
│ Tablet         ⋯ │                  │   Android   │                  │
│ Đã dừng          │                  │             │                  │
│                  │                  │             │                  │
│                  │                  └─────────────┘                  │
│ Cài đặt Hub      │            ◁  ○  □  │  ↻  ▤  APK  │  −  +  ♪      │
└──────────────────┴───────────────────────────────────────────────────┘
```

**Hai máy** — Mỗi cột có tên máy, nút dừng và thanh điều khiển riêng. Trong ví dụ này, **Pixel** nhận bàn phím. Người dùng vẫn có thể chỉnh âm lượng của Tablet bằng nút bên dưới Tablet.

```text
┌─────────────────────────────────────────────────────────────────┐
│ ☰  Android Hub                                1 [2]   ◷  ⚙  ⛶  │
├─────────────────────────────────────────────────────────────────┤
│       Pixel ▾      ⌨  ⏻                 Tablet ▾        ⏻       │
│       ╔═══════════════╗           ┌─────────────────────────┐   │
│       ║               ║           │                         │   │
│       ║               ║           │                         │   │
│       ║               ║           │                         │   │
│       ║               ║           └─────────────────────────┘   │
│       ╚═══════════════╝                                         │
│  ◁  ○  □ │ ↻  ▤  APK │ −  +  ♪     ◁  ○  □ │ ↻  ▤  APK │ −  +  ♪│
└─────────────────────────────────────────────────────────────────┘
```

Các ký hiệu chỉ minh họa vị trí. Dùng lại bộ [icon hiện có](../../crates/desktop/src/app/ui/icons.rs). Thanh trên có lịch sử, cấu hình và chế độ tập trung. Viền đôi trong phác thảo biểu thị viền nhấn của máy nhận bàn phím.

<details>
<summary>Thanh công cụ, sidebar và bố cục khi cửa sổ hẹp</summary>

| Vùng | Giữ | Có thể giản lược |
| --- | --- | --- |
| Thanh trên | Tên máy khi xem đơn, chuyển bố cục, lịch sử, cấu hình, tập trung | Tránh lặp phiên bản, CPU hoặc trạng thái đã có ở nơi khác |
| Danh sách máy | Tạo, tìm, tên, trạng thái, menu từng máy | Một nền nhạt cho dòng được chọn. Bỏ khung riêng quanh từng biểu tượng nếu tên và hình dáng đã phân biệt được máy |
| Màn hình Android | Đúng tỷ lệ, viền focus, dấu bàn phím | Bỏ lớp nền trang trí và bóng đổ quanh khung đang chạy |
| Máy đã dừng | Một nút **Khởi động** và lỗi cần xử lý nếu có | Không dành chỗ cho thanh điều khiển bị vô hiệu hóa |
| Chế độ tập trung | Tên máy, dừng, thoát chế độ và điều khiển thiết bị | Ẩn vùng quản lý theo lựa chọn người dùng. Khi thoát, khôi phục bố cục trước đó |

**Giữ đủ chín nút trên mỗi máy đang chạy**, chia thành ba nhóm bằng khoảng cách. Dùng cùng thứ tự ở cả hai cột để người dùng hình thành thói quen.

| Điều hướng | Thao tác trên máy | Âm thanh |
| --- | --- | --- |
| Quay lại · Trang chủ · Gần đây | Xoay · Chép vào Android · Cài APK | Giảm · Tăng · Tắt/bật tiếng |

[Quy tắc bố cục tại thời điểm đánh giá](../../crates/desktop/src/app/workspace.rs) đã phù hợp. Khi chiều rộng **mỗi ô máy** dưới 262 pt, chuyển nhóm âm thanh xuống hàng thứ hai. Thanh cao 44 pt khi một hàng và 82 pt khi hai hàng. Giữ vùng bấm, tránh ép nhỏ icon hoặc đưa nút vào menu phụ.

**Điểm cần thử** · Thu gọn sidebar bằng ⌘B rồi mở lại bằng ⌘F. Chuyển từ một sang hai máy bằng ⌘2. Khi mở bảng cấu hình, kiểm tra lại vị trí thanh điều khiển và đích nhận bàn phím.

</details>

<a id="taomay"></a>

### 6.2. Tạo máy · Chỉ hỏi những gì cần quyết định

Ở cửa sổ 1000 × 640 trong lần QA tiếng Việt, nút **Tạo máy** vẫn thấy rõ nhưng phải cuộn mới thấy trọn **Cấu hình nâng cao**. Có thể thu gọn các dòng báo thành công trước khi thay đổi kích thước chữ hoặc nút.

```text
Tạo máy Android

Tên thiết bị        [ Android 1                 ]
Loại máy            [ Điện thoại              ▾ ]
Phiên bản Android   [ Android 16               ▾ ]
                    Muốn đổi phiên bản, hãy tạo máy mới.

✓ Sẵn sàng tạo máy                Kiểm tra lại   Thiết lập SDK
  Cấu hình nâng cao                                          +
□ Khởi động sau khi tạo

[ Hủy ]                                           [ Tạo máy ]
```

<details>
<summary>Khi thiếu SDK, chưa tải Android hoặc không đủ dung lượng</summary>

Chỉ hiện **Sẵn sàng tạo máy** sau khi các kiểm tra bắt buộc đều đạt. Nếu còn lỗi, thay dòng này bằng lý do và cách xử lý. Giữ các trường đã nhập và các nút hiện có.

| Tình huống | Nội dung đề xuất | Hành động |
| --- | --- | --- |
| Đang kiểm tra | Đang kiểm tra thiết bị… | Chờ kết quả, giữ ổn định vị trí nút |
| Thiếu Java | Chưa tìm thấy Java. Chọn thư mục Java để tiếp tục. | Thiết lập SDK |
| Chưa có bản Android | Cần tải Android 16 · {dung lượng tải} | Xem điều khoản, sau đó tải và tạo máy |
| Thiếu chỗ | Cần 12 GiB trống. Hiện còn {dung lượng trống}. | Kiểm tra lại |
| Không đọc được dung lượng | Chưa xác định được dung lượng trống. | Kiểm tra lại |

Khi mọi thứ hợp lệ, chuyển số liệu dung lượng và kết quả chi tiết vào phần mở rộng. Luôn hiện dung lượng cần tải, điều khoản và lỗi chặn thao tác khi có liên quan. Nếu một thiết lập nâng cao không hợp lệ, mở đúng nhóm và đưa focus tới trường cần sửa.

Giữ **Hủy** và thao tác chính ở chân hộp thoại. Chỉ phần nội dung cuộn. Với bản tiếng Anh, kiểm tra cả nhãn dài như **Download and create**.

</details>

<a id="caidat"></a>

### 6.3. Cài đặt · Tách rõ máy đang chọn và toàn bộ Hub

**Cấu hình máy** trả lời “Tôi muốn đổi gì trên máy này?”. **Cài đặt Hub** dành cho những lựa chọn dùng chung cho mọi máy như ngôn ngữ, giao diện và SDK.

```text
Cấu hình · Pixel           ×       Cài đặt Hub                 ×

Tên máy        [ Pixel     ]       Ngôn ngữ     [ Việt | EN    ]
Hướng màn hình [ Dọc     ▾ ]       Giao diện    [ Auto | ☀ | ☾ ]

Cấu hình nâng cao          +       Thiết lập SDK               ›
Dữ liệu                    +       Dung lượng dữ liệu          ›
Chẩn đoán                  +       Máy đã lưu trữ              ›
                                   Phím tắt                    +

                                   Gỡ cài đặt Android Hub…
```

<details>
<summary>Chi tiết khi chỉnh cấu hình và thiết lập SDK</summary>

**Cấu hình máy**

- Đặt tên máy trong tiêu đề để xác định đúng đích khi chia đôi. Nếu người dùng sửa tên, giữ tên đã lưu ở tiêu đề tới khi lưu thành công.
- Chưa sửa gì thì không cần dòng “Đã lưu”. Khi có thay đổi, hiện **Lưu cấu hình** và **Hủy thay đổi** ở vị trí ổn định, kể cả khi thu gọn nâng cao.
- Nếu máy đang chạy, hiện một hướng dẫn **Dừng máy để chỉnh cấu hình**. Tránh lặp lại trên từng trường.

**Cài đặt Hub**

- Giữ các nút ngôn ngữ và giao diện hiện có. Dùng nền trung tính cho lựa chọn đang bật, chỉ dùng màu nhấn cho hành động chính và focus.
- Dùng khoảng cách để phân nhóm. Ưu tiên một danh sách phẳng thay cho nhiều thẻ nằm trong thẻ.
- Tách thao tác gỡ cài đặt ở cuối bảng. Luôn mô tả rõ dữ liệu nào bị xóa trước khi xác nhận.

**SDK và Java**

| Trạng thái | Hiện mặc định | Khi mở chi tiết |
| --- | --- | --- |
| Chưa chọn | Chưa chọn thư mục | Trường đường dẫn và ví dụ |
| Có đường dẫn | Đã chọn thư mục | Đường dẫn đầy đủ và cách sửa |
| Đã xác minh | Đã kiểm tra và lưu | Kết quả tương ứng đúng đường dẫn đã kiểm tra |
| Lỗi | Nguyên nhân và bước sửa | Tự mở trường cần sửa, giữ nội dung vừa nhập |

Chỉ hiển thị trạng thái đã xác minh nếu có kết quả tương ứng. Khi đường dẫn thay đổi, bỏ dấu xác minh cũ. Giữ cả hai nút **Kiểm tra và lưu SDK** và **Kiểm tra và lưu Java**. Ràng buộc chung như dừng tất cả máy chỉ cần thông báo một lần.

</details>

<a id="phanhoi"></a>

### 6.4. Phản hồi · Hiện đúng lúc, đúng chỗ

| Tình huống | Cách hiển thị | Ví dụ |
| --- | --- | --- |
| Thao tác đã tự thể hiện kết quả | Đổi trạng thái tại chỗ | Chọn bố cục hai máy, hai màn hình xuất hiện |
| Đang chờ | Một trạng thái tại vị trí đang thao tác | Đang mở Android… |
| Có thể thử lại | Giữ lỗi cạnh máy liên quan | Mất kết nối với Pixel. **Thử lại** |
| Lỗi cần tra cứu | Một câu dễ hiểu kèm **Chi tiết** | Không thể lưu đường dẫn Java. |
| Có thể mất dữ liệu | Hộp thoại nêu tên máy, hậu quả và lựa chọn an toàn | **Xóa vĩnh viễn Pixel?** |

**Giới hạn của tối giản** · Khi xóa máy, phải nói rõ rằng bản sao được giữ riêng và Hub hiện chưa thể tạo lại máy đã xóa từ bản sao. Không giấu cảnh báo này trong tooltip hoặc mục chi tiết.

<details>
<summary>Màu sắc, chữ, khoảng cách và bàn phím</summary>

Dùng lại [quy chuẩn giao diện](../design/UI-STYLE.md) để giữ nhất quán với app hiện tại.

- **Màu** · Nền trung tính, một màu xanh nhấn. Màu đỏ dành cho lỗi hoặc mất dữ liệu. Dùng biểu tượng hoặc chữ kèm màu để nhận biết trạng thái.
- **Chữ** · Tiêu đề bảng 18 pt, nội dung 14 pt, nút 13 pt, chú thích 12 pt. Rút gọn câu trước khi giảm cỡ chữ.
- **Khoảng cách đề xuất** · 4 pt giữa các nút cùng nhóm, 8 pt giữa nhãn và trường, 16 pt giữa nhóm, 24 pt quanh hộp thoại. Giữ thuật toán co giãn riêng của thanh điều khiển Android.
- **Viền** · Một lớp phân tách cho mỗi vùng. Chỉ dùng viền đậm để chỉ focus hoặc lỗi. Tránh đồng thời dùng nền đậm, viền và bóng trên một thành phần.
- **Bàn phím** · Giữ vòng focus rõ ở cả hai theme, kiểm tra Tab và Shift-Tab. Khi mở hộp thoại, chặn input tới Android. Khi đóng, trả focus về nơi người dùng vừa thao tác.
- **Trợ năng** · Tooltip giúp giải nghĩa icon. Tên truy cập và trạng thái vẫn cần kiểm chứng với VoiceOver theo [US-043](../stories/US-043-native-hub-accessibility.md).

</details>

<a id="thu6"></a>

### 6.5. Nên thử gì trước?

**Thử đầu tiên** · Gộp các dòng báo thành công trong form tạo máy. Thay đổi nhỏ này có thể đưa phần nâng cao và lựa chọn khởi động vào vùng nhìn thấy ở cửa sổ nhỏ mà vẫn giữ nguyên các nút.

| Bài thử | Đạt khi |
| --- | --- |
| Tạo máy ở 1000 × 640, tiếng Việt và Anh | Thấy tên, loại, phiên bản, nút mở nâng cao và thao tác chính khi mọi kiểm tra đã đạt |
| Hai máy, mở thêm bảng cấu hình | Nhận ra máy đang nhận phím. Cả chín nút của mỗi máy vẫn bấm được khi đủ điều kiện |
| Sửa FPS, thu gọn rồi mở lại | Giá trị nháp còn nguyên, lưu và hủy vẫn truy cập được |
| Nhập sai đường dẫn Java | Hiện đúng nơi cần sửa và không làm mất đường dẫn SDK |
| Chỉ dùng bàn phím, thử cả sáng và tối | Biết focus ở đâu, thoát được hộp thoại, không gửi nhầm phím vào Android |

Đây là tiêu chí đề xuất cho vòng thử tiếp theo. Xem [bằng chứng QA hiện có](#capnhat) để phân biệt phần đã kiểm tra.

<a id="goc6"></a>

<details>
<summary>6.6. Xem lại phác thảo gốc trước PR #18</summary>

### Phác thảo cửa sổ chính

Bố cục đề xuất trong bài review ban đầu. Nút chụp màn hình là ý tưởng cho phiên bản sau.

```text
┌────────────────────────────────────────────────────────────┐
│ Android Hub                 [Single] [Split]     ⚙         │
├───────────────┬─────────────────────┬──────────────────────┤
│               │                     │                      │
│ + New Device  │   Device A     ●    │   Device B      ●    │
│               │                     │                      │
│ ● Device A    │                     │                      │
│ ● Device B    │                     │                      │
│ ○ Device C    │      Android        │       Android        │
│               │                     │                      │
│               │                     │                      │
│               │                     │                      │
│               ├─────────────────────┼──────────────────────┤
│ Settings      │ ◁  ○  □  🔉  📷  ⋯ │ ◁  ○  □  🔉  📷  ⋯  │
└───────────────┴─────────────────────┴──────────────────────┘
```

Ưu tiên diện tích màn hình Android, cho phép thu gọn sidebar, làm rõ máy đang nhận bàn phím và giữ thao tác thường dùng trong một lần bấm. Khi gặp lỗi, hiển thị nguyên nhân cùng cách xử lý.

### Cách nhóm cài đặt được đề xuất

```text
Hub Settings
├── General
├── Appearance
├── Performance
├── Android SDK
├── Data & Storage
├── Diagnostics
└── About
```

</details>

[↑ Mục lục](#menu)

<a id="m7"></a>

## 7. Kiểm thử

**Kết quả lần review v0.5.0** · 312 test đạt, 0 thất bại, 26 được bỏ qua.

| Nhóm | Số test đạt |
| --- | ---: |
| Desktop | 106 |
| Domain | 5 |
| Infrastructure | 153 |
| Metrics | 2 |
| Python | 46 |
| **Tổng** | **312** |

Hai test backup ban đầu gặp lỗi quyền trong sandbox. Khi chạy lại bên ngoài sandbox, bộ kiểm tra local đã đạt, gồm Rustfmt, Clippy, kiểm tra tài liệu và cú pháp shell. Rust cảnh báo về khả năng tương thích trong tương lai của dependency gián tiếp `block v0.1.6`.

<details>
<summary>Danh sách tình huống nên thử tiếp</summary>

| Tình huống | Điều cần quan sát |
| --- | --- |
| Mac sạch | Tự thiết lập SDK, Java, tải Android, xử lý lỗi và mở máy đầu tiên |
| Hai ứng dụng chạy trên hai máy trong 60 phút | Độ ổn định, tài nguyên, độ trễ input và âm thanh |
| Hai tablet độ phân giải cao | Tốc độ hiển thị và áp lực bộ nhớ |
| Thu nhỏ trong 30 phút | Tải nền và khả năng tiếp tục khi mở lại |
| Khởi động và dừng lặp lại | Process còn sót, port chưa giải phóng |
| Mac ngủ rồi thức | Kết nối lại đúng máy, không kẹt phím hoặc thao tác kéo |
| Sao lưu, khôi phục, mở lại | Ứng dụng và dữ liệu thử còn nguyên |
| VoiceOver và bàn phím | Thứ tự focus, tên điều khiển, thông báo lỗi |

Dùng dữ liệu QA riêng theo [hướng dẫn phát triển](../development/DEVELOPMENT.md). Xem [cách đo tài nguyên](../development/METRICS.md) để ghi rõ điều kiện đo và giới hạn của từng chỉ số.

</details>

[↑ Mục lục](#menu)

<a id="capnhat"></a>

## Ghi chú sau PR #18

**15/12/2026 · develop · `736e90b`** — Hướng sản phẩm đã chuyển sang người dùng phổ thông. [PLAN](../product/PLAN.md) mô tả tính năng hiện tại và [ROADMAP](../product/ROADMAP.md) chia ưu tiên thành Bây giờ, Tiếp theo và Để sau.

**Đã có trên develop sau PR #18** · Các nút thao tác vẫn ở vị trí dễ truy cập. Hướng dẫn Việt/Anh được rút gọn. Những thay đổi dưới đây chưa có trong bản phát hành v0.5.0.

| Khu vực | Hiện mặc định | Mở thêm khi cần |
| --- | --- | --- |
| Màn hình chính | Danh sách máy, vùng hiển thị, các nút thao tác | Cấu hình, lịch sử và cài đặt Hub |
| Tạo máy | Tên, loại máy, phiên bản Android, kiểm tra môi trường | **Cấu hình nâng cao** cho thông số phần cứng |
| Cấu hình máy | Tên và hướng màn hình | **Cấu hình nâng cao**, **Dữ liệu**, **Chẩn đoán** |
| Thiết lập SDK | Các nút kiểm tra và lưu SDK, Java | **Đường dẫn và thông số** tự mở nếu xác minh thất bại |

Bộ kiểm tra desktop có thêm một test về giữ bản nháp khi thu gọn và hiện đường dẫn khi xác minh thất bại. Vì vậy tổng số test đạt tăng từ **312 lên 313**.

**Kết quả ghi nhận trước khi merge PR #18** · 313 test đạt, 26 test được bỏ qua trong lần chạy local cuối. CI macOS ARM64 và Android helper đều đạt. Một test danh mục SDK từng lỗi ở lần chạy trung gian rồi đạt khi chạy lại, nguyên nhân chưa xác định.

<details>
<summary>Xem số liệu, phạm vi QA và giới hạn</summary>

| Nhóm | Số test đạt |
| --- | ---: |
| Desktop | 107 |
| Domain | 5 |
| Infrastructure | 153 |
| Metrics | 2 |
| Python | 46 |
| **Tổng** | **313** |

Rustfmt, Clippy, kiểm tra tài liệu và build đều đạt. Rust cảnh báo dependency gián tiếp `block v0.1.6` có vấn đề tương thích với phiên bản Rust tương lai.

[US-074](../stories/US-074-general-audience.md) ghi lại QA tiếng Việt ở 1000 × 640 và tiếng Anh ở 1200 × 800 với profile thử đã dừng. Đợt này chưa khởi động Android thật hoặc cài SDK trên Mac sạch.

</details>

[↑ Mục lục](#menu)
