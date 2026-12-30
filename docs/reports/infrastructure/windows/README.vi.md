# Android Hub trên Windows x64 và ARM64

## Bản xem trước từ nhánh research/windows-support

[Hướng dẫn cài đặt, build và kiểm thử](../../../guides/WINDOWS.vi.md)

Đã build bản phát hành thử x64 bằng Rust GNU, MinGW-w64 và NSIS trên macOS.
Các kết quả chạy thử x64 dưới đây dùng Wine 11.23 trên Apple Silicon.

| Phép thử | Kết quả |
| --- | --- |
| Khởi động với GPU | Khung hình RGBA 1180 × 773 từ ZIP, khởi tạo registry và thoát qua RequestQuit thành công |
| Khởi động với Tiny Skia | Khung hình RGBA 1180 × 773 từ bản cài, khởi tạo registry và thoát qua RequestQuit thành công |
| SDK và image | Đọc danh mục x64 cho 5 API, từ chối thiếu đồng ý giấy phép và package ARM64 |
| Job Object | Nhận diện tiến trình QEMU mẫu, từ chối PID sai và backup khi chạy, dừng qua ADB mẫu |
| Dữ liệu thử nghiệm | Đọc đường dẫn tiếng Việt, backup, restore, từ chối checksum sai và phát hiện payload bị sửa |
| NSIS | Cài im lặng, đối chiếu binary và registry, gỡ ứng dụng và giữ dữ liệu thử |

Lệnh đóng cửa sổ từ taskkill trong Wine chưa làm ứng dụng thoát ở hai lần thử ban đầu. Luồng đóng nội bộ đã qua kiểm tra riêng. Cần kiểm tra nút đóng cửa sổ trên Windows.

Chưa xác minh trên Windows thật với WHPX, hệ thống SDK tải từ mạng, máy ảo thật, APK, USB mirroring, âm thanh hoặc cập nhật qua GitHub Releases. Bản thử chưa ký số.

### Công cụ kiểm tra độc lập

Đã giải nén và chạy `AndroidHubCheck.exe` từ gói Checks trong Wine.
Bài thử mô phỏng trả về 0. Với `--live`, SDK trống và thư mục đã tồn tại
đều trả về 1 theo dự kiến. Chưa chạy được nhánh thành công với WHPX.
Gói có mã SHA-256 riêng trong `Android-Hub-v0.11.0-windows-x64-Checks.sha256`.

### Xác minh gói ngày 30/12/2026

Bản cài và bản giải nén x64 đều chạy `--windows-smoke` thành công với mã thoát 0.
Phép thử yêu cầu registry mới và hơn 32 màu khác nhau trong ảnh chụp cửa sổ.
Đã gỡ bộ cài thử và xác minh dữ liệu còn nguyên. Ở môi trường x64, bộ cài
ARM64 từ chối cài đặt, trả về 2 và không tạo ứng dụng.

Đã giải nén dữ liệu NSIS và đối chiếu từng `AndroidHub.exe` với binary từ Cargo.
Mã máy PE là `0x8664` cho x64 và `0xAA64` cho ARM64. Trình cài NSIS dùng chung
bootstrap x86. Bản ARM64 dùng LLVM-MinGW và liên kết tĩnh runtime C++.
Chưa chạy Hub trên Windows ARM64. Bản này chặn tạo, chạy và tải image máy ảo
cục bộ. Chức năng ADB với thiết bị thật cần được kiểm tra trên phần cứng.

### Font hệ thống Windows

Cả hai kiến trúc dùng tên font hộp thoại từ `SPI_GETNONCLIENTMETRICS`
khi khởi động. Giao diện giữ kích thước chữ của Hub và dùng Semibold
cho tiêu đề. Dấu chọn trong Cài đặt dùng SVG.

Đã cài và chạy bản x64 cùng bản portable trong môi trường Wine riêng.
Nội dung `AndroidHub.exe` trong hai gói khớp với binary do Cargo tạo.
Báo cáo `--windows-smoke` ghi nhận các kết quả sau.

| Tên Windows trả về | Font Hub chọn | Gói |
| --- | --- | --- |
| Noto Sans Regular | Noto Sans | Bộ cài x64 |
| Fira Sans Regular | Fira Sans | Portable x64 |
| Tahoma, không có trong cơ sở font của Iced khi thử | Inter | Bộ cài x64 |

Đây là kiểm tra chọn font và khởi động trong Wine. Cần xác nhận độ nét
tại mức Scale thực tế trên Windows. Chưa thử chạy bản ARM64.

### Bản Windows tích hợp develop ngày 31/12/2026

Đã tích hợp `develop` tại `ba57465` (PR #55), giữ font hệ thống Windows,
dấu chọn SVG và phím tắt Ctrl. Khung hình điện thoại USB trên Windows dùng
cùng bán kính bo góc với màn hình máy ảo.

Trong Wine x64, bản kiểm thử mở bảng Cài đặt với Smooth, Lagoon, Dusk và
Graphite ở 1180 × 773. Mỗi lần chạy tạo khung hình riêng và thoát thành công.
Bản đóng gói cuối không chứa mã chụp ảnh tạm. Bộ cài và ZIP x64 đều qua
`--windows-smoke`. Đã giải nén hai bộ cài và so sánh với các binary Cargo.
Chưa xác nhận thay đổi trên thiết bị USB thật hoặc chạy bản ARM64.

Mã SHA-256 của các gói hiện tại

```text
4906ff16e0b97076ff7c0dcb5be7d1505fbca143ff8174f6de4f990acf612684  Android-Hub-v0.11.0-windows.exe
fcb53df8732b3fc4b60843d21bf8f929be7fdf6fae3c22289f66643946fca205  Android-Hub-v0.11.0-windows-arm64.exe
a199028946cd08126741144ff27dc404a60211226ce9b0180991e634e99aee37  Android-Hub-v0.11.0-windows-x64-Portable.zip
```

## Khảo sát ban đầu trước khi port

Khảo sát ngày 30/12/2026 trên macOS Apple Silicon, từ `main` tại `47a08cb` (v0.11.0).
Đề xuất thử **Windows 11 x64 trên Intel/AMD**, dùng Rust MSVC, giữ Iced/wgpu
và Android Emulator của Google. Windows ARM64 cần đánh giá riêng.
Đây là khảo sát mã nguồn và kiểm tra biên dịch chéo. Chưa chạy ứng dụng trên Windows.

### Kết quả kiểm tra ban đầu

Rust 1.96.1 theo `rust-toolchain.toml`. Chạy từ thư mục gốc của repo.

```sh
rustup target add x86_64-pc-windows-msvc
cargo check --locked --target x86_64-pc-windows-msvc -p android-hub-domain
cargo check --locked --target x86_64-pc-windows-msvc -p iced --config profile.dev.build-override.opt-level=0
cargo check --locked --target x86_64-pc-windows-msvc -p android-hub --message-format short --config profile.dev.build-override.opt-level=0
```

| Gói | Kết quả trên target Windows MSVC |
| --- | --- |
| `android-hub-domain` | Đạt kiểm tra kiểu. Logic chọn ABI vẫn chỉ hỗ trợ ARM64. |
| `iced` | Đạt kiểm tra riêng. Cần thử liên kết và hiển thị trên GPU Windows. |
| `android-hub` | Dừng ở `android-hub-infrastructure` với 145 lỗi trong 23 tệp. Cargo chưa kiểm tra hết mã desktop. |

Có 26 lỗi phân giải import hoặc module (E0432/E0433), 17 lỗi thiếu hàm
hoặc hằng số (E0425, gồm `fcntl` và `renameatx_np`) và 102 lỗi thiếu phương
thức hoặc mục liên kết (E0599, gồm `mode`, `dev`, `ino`). Một API Unix được
dùng nhiều lần có thể gây nhiều lỗi. Các nhận xét về desktop bên dưới dựa
trên đọc mã nguồn. `cargo check` không tạo tệp .exe.

<details>
<summary>Số lỗi theo tệp trong crates/infrastructure/src</summary>

| Tệp | Số lỗi |
| --- | ---: |
| `uninstall.rs` | 16 |
| `sdk/download.rs` | 15 |
| `sdk/cache.rs` | 12 |
| `sdk/image_install.rs` | 12 |
| `logs.rs` | 8 |
| `uninstall/helper.rs` | 8 |
| `sdk/install.rs` | 7 |
| `sdk/probe.rs` | 7 |
| `images.rs` | 7 |
| `usage.rs` | 7 |
| `images/management.rs` | 6 |
| `sdk/extract.rs` | 5 |
| `removal/purge.rs` | 5 |
| `sdk/setup.rs` | 4 |
| `sdk/workflow/environment.rs` | 4 |
| `creation.rs` | 4 |
| `removal.rs` | 4 |
| `sdk/package.rs` | 3 |
| `restore.rs` | 3 |
| `sdk/registration.rs` | 2 |
| `backup.rs` | 2 |
| `scroll.rs` | 2 |
| `lib.rs` | 2 |

</details>

## Các điểm cần tách theo hệ điều hành

Đường dẫn dưới đây tính từ `crates/`. Giữ logic chung trong Rust, đặt
`#[cfg(target_os = …)]` tại các module giao tiếp với hệ điều hành.

| Phần | Ràng buộc hiện tại | Hướng làm trên Windows |
| --- | --- | --- |
| Dữ liệu | `desktop/src/data_root.rs` và `infrastructure/src/lib.rs` dùng HOME và Library | Giữ ANDROID_HUB_ROOT cho QA, mặc định dùng LocalAppData/Android Hub. Cho chọn SDK, thử ANDROID_HOME và LocalAppData/Android/Sdk. Tách AVD của Hub khỏi AVD của Android Studio. |
| Image | `domain/src/android.rs` suy ra package ARM64 từ phiên bản. `infrastructure/src/images.rs` kiểm tra ABI. | Tách phiên bản Android, tag và ABI. Đưa ABI vào định danh image và kiểm tra khi đọc registry, backup, restore. Đọc dữ liệu cũ theo ARM64, từ chối khôi phục chéo ABI. |
| SDK và Java | `infrastructure/src/sdk/{plan,package,probe,catalog}.rs` giả định macos-arm64, QEMU Darwin và Java ARM. `sdk/workflow/environment.rs` tải JRE cho Mac. | Dùng SDK và Java x64 có sẵn trước. Kiểm tra adb.exe, emulator.exe, java.exe và avdmanager.bat. Tách cách gọi batch, kiểm thử đường dẫn Unicode, khoảng trắng và ký tự đặc biệt. Chỉ bật tải tự động sau khi có danh mục, checksum và kiểm tra gói Windows riêng. |
| Tiến trình | `infrastructure/src/{lib,lifecycle,snapshot}.rs` dùng Bash, ps và tên qemu-system-aarch64. | Chạy emulator.exe trực tiếp với Command, truyền args, env và log riêng. Xác định tiến trình QEMU con bằng handle, thời điểm tạo, AVD và port. Kiểm tra lại khi mở Hub. Chỉ dừng engine đã xác nhận thuộc Hub. |
| Màn hình | `infrastructure/src/display.rs` tìm pid_*.ini trong Library/Caches/TemporaryItems. Module region đã giới hạn cho macOS. | Xác định thư mục discovery thực tế từ log Emulator trên Windows. Dùng luồng gRPC trả pixel trực tiếp. Giữ xác thực PID, cổng profile + 3000, token và loopback. Không ghi token vào log. Đo hiệu năng trước khi làm shared memory. |
| Tệp và dung lượng | `infrastructure/src/{logs,usage,backup,restore,removal}.rs` và `sdk/image_install.rs` dùng metadata Unix, quyền POSIX, cp, shasum hoặc renameatx_np. | Tách xử lý file theo nền tảng. Bảo vệ đường dẫn khỏi junction/reparse point, kiểm tra định danh file, khóa và đổi tên không ghi đè. Hoãn thao tác phá hủy dữ liệu đến khi có test Windows. |
| Tích hợp desktop | `desktop/build.rs` chỉ biên dịch player.m trên macOS nhưng `app/mirror/player.rs` gọi FFI. `emulator_audio/output.rs` liên kết AudioToolbox. `updater.rs` dùng codesign và plutil. | Tách module và các lệnh helper trong main.rs. Ẩn chức năng chưa hỗ trợ, gồm USB mirror, audio riêng, cập nhật và gỡ cài đặt. Bật rfd cho Windows khi cần hộp thoại. Thử Media Foundation và WASAPI sau. |

## Thứ tự làm bản thử

1. **Mở giao diện.** Tách phần phụ thuộc Unix trong infrastructure và desktop.
   Bổ sung kiểm tra Windows trên CI, giữ test macOS. Trên máy Windows cài
   [MSVC và Windows SDK](https://rust-lang.github.io/rustup/devel/installation/windows-msvc.html),
   chạy `cargo build --locked -p android-hub`, mở `target\debug\android-hub.exe`
   với thư mục QA trống. Kiểm tra mở, đóng và báo thiếu SDK.
2. **Chạy một AVD x64.** Dùng một SDK đã cài và một AVD thử nghiệm riêng.
   Kiểm tra tăng tốc và danh sách package bằng PowerShell bên dưới.
   Thử boot có cửa sổ Emulator trước để kiểm chứng ADB, theo dõi đúng PID,
   dừng và mở lại. Để một AVD ngoài Hub chạy song song và xác nhận nó không bị ảnh hưởng.
3. **Nhúng màn hình.** Chuyển sang `-no-window -grpc-use-token` với cổng gRPC
   của profile sau khi đã xác minh discovery. Thử khung hình đầu tiên, nhập liệu,
   xoay, clipboard, cài APK, mất kết nối, token cũ và đóng Hub khi đang boot.
4. **Mở rộng tính năng.** Thử tạo AVD và nhiều phiên, sau đó mới bật quản lý
   SDK, backup/restore, mirror, audio và phân phối bản ký số. Kiểm tra lại
   macOS ARM64 và dữ liệu cũ ở mỗi bước.

### Kiểm tra môi trường trước khi thử AVD

Trên máy Windows thật, bật ảo hóa CPU và
[Windows Hypervisor Platform](https://developer.android.com/studio/run/emulator-acceleration).
Dùng SDK có Platform-Tools, Emulator, Command-Line Tools và Java phù hợp.
Các lệnh này kiểm tra môi trường độc lập với việc build Hub.

```powershell
$sdk = $env:ANDROID_HOME
if (-not $sdk) { $sdk = Join-Path $env:LOCALAPPDATA 'Android\Sdk' }
& "$sdk\emulator\emulator.exe" -accel-check
& "$sdk\platform-tools\adb.exe" version
& "$sdk\cmdline-tools\latest\bin\sdkmanager.bat" --list |
    Select-String 'system-images;android-36;google_apis_playstore;x86_64'
& "$sdk\emulator\emulator.exe" -list-avds
```

Kỳ vọng WHPX khả dụng, ADB trả phiên bản và có package x86_64.
[Metadata đã lưu trong repo](../../sdk/sdk-installer/sys-img2-3.xml) có Google Play
x86_64 cho cả năm API mà Hub dùng (31, 33, 34, 35, 36).
Kiểm tra lại bằng [sdkmanager](https://developer.android.com/tools/sdkmanager)
vì danh mục có thể thay đổi. Danh sách AVD có thể trống khi chưa tạo máy.
