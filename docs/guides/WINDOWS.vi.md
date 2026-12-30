# Android Hub trên Windows 11

Trong **Settings → System → About**, xem **System type** để chọn bộ cài.

| CPU | Bộ cài | Phạm vi bản thử |
| --- | --- | --- |
| Intel hoặc AMD x64 | `Android-Hub-v0.11.0-windows.exe` | Hub và Android Emulator x86_64 qua WHPX |
| ARM64, ví dụ Snapdragon | `Android-Hub-v0.11.0-windows-arm64.exe` | Hub native ARM64, kết nối thiết bị thật qua ADB |

Hai bản chưa ký số và chưa được kiểm chứng trên phần cứng Windows.
Xem [kết quả kiểm tra và giới hạn](../reports/infrastructure/windows/README.vi.md).

## Giao diện mới

Mở **Cài đặt Hub → Giao diện**, rồi chọn **Smooth**, **Lagoon**, **Dusk**
hoặc **Graphite** để thử các giao diện mới từ `develop`. Hub giữ lựa chọn
trước đó khi cài đè. Muốn quay lại màu của Windows, chọn **Hệ thống**.

## Font giao diện

Mỗi lần khởi động, Hub dùng tên font hộp thoại do Windows cung cấp. Tiêu đề
dùng cùng họ chữ với độ đậm Semibold. Nếu không đọc được tên, không tải được
font hoặc font thiếu ký tự tiếng Việt trong mẫu kiểm tra, Hub dùng Inter đi kèm.
Sau khi đổi font Windows, thoát hẳn Hub rồi mở lại. Dấu chọn trong Cài đặt
là biểu tượng SVG. Font của Android bên trong máy ảo không thay đổi.

## Windows on Arm

[Google chưa hỗ trợ Windows dùng CPU ARM](https://developer.android.com/studio/install).
Bản ARM64 chặn tải system image, tạo và chạy máy ảo cục bộ.
Công cụ Android SDK dành cho Windows trong Hub vẫn là x64.
Để thử với điện thoại, cài Platform-Tools, bật USB debugging, kết nối cáp
và chạy `.\adb.exe devices` trong thư mục platform-tools. Xác nhận quyền
trên điện thoại và kiểm tra trạng thái `device` trước khi mở Hub.
Bỏ qua các bước WHPX, tải image và kiểm tra Emulator bên dưới.

## Cài đặt

Các gói nằm trong `dist/windows` sau khi build. Dùng PowerShell chạy
`Get-FileHash .\Android-Hub-*.exe, .\Android-Hub-*.zip` trong thư mục đó và
đối chiếu với `SHA256SUMS.txt` trước khi mở.

- **Bộ cài .exe** cài cho người dùng hiện tại vào `%LOCALAPPDATA%\Programs\Android Hub`
  và tạo lối tắt trong Start. Đóng Hub trước khi cập nhật.
- **Portable.zip cho x64** cần giải nén toàn bộ rồi chạy `AndroidHub.exe`.
  Không cần cài đặt. Bản này vẫn dùng chung thư mục dữ liệu với Setup.
  Nếu muốn tách dữ liệu, đặt `$env:ANDROID_HUB_ROOT = 'D:\AndroidHubData'`
  trong PowerShell trước khi chạy `.\AndroidHub.exe` từ cùng cửa sổ.

Dữ liệu mặc định nằm ở `%LOCALAPPDATA%\Android Hub`. Dùng thư mục riêng cho
Hub, tránh trỏ đến AVD của Android Studio hoặc dữ liệu ARM64 từ Mac.
Gỡ bản Setup qua **Settings → Apps → Installed apps → Android Hub**.
Bản portable chỉ cần xóa thư mục vừa giải nén sau khi đóng ứng dụng.
Cả hai cách đều giữ lại dữ liệu, SDK và bản sao lưu mặc định.

## Mở máy Android đầu tiên trên x64

1. Bật ảo hóa CPU trong BIOS/UEFI và **Windows Hypervisor Platform** trong
   Windows Features. Khởi động lại theo
   [hướng dẫn của Android Developers](https://developer.android.com/studio/run/emulator-acceleration).
2. Mở Hub. Xem các điều khoản trong trình thiết lập trước khi tải Java và SDK.
   Nếu đã có Android Studio, chọn SDK có Emulator, Platform-Tools, Command-line
   Tools (latest) và Java 17+ x64. Đường dẫn SDK mặc định là
   `%LOCALAPPDATA%\Android\Sdk`. Hub nhận `ANDROID_SDK_ROOT`,
   `ANDROID_HOME`, `ANDROID_HUB_JAVA_HOME` và `JAVA_HOME`.
3. Chọn image Google Play **x86_64**. Nên bắt đầu với Android 16 (API 36).
   Dành ít nhất 12 GiB trống cho một máy ngoài dung lượng tải và giải nén.
4. Tạo máy, bấm chạy và chờ Android hoàn tất khởi động. Thử xoay, nhập liệu,
   kéo thả APK và dừng máy. Để kiểm tra tăng tốc, chạy
   `.\emulator.exe -accel-check` trong thư mục `emulator` của SDK.

Nếu cửa sổ đen, thử `$env:ICED_BACKEND = 'tiny-skia'` rồi mở
`.\AndroidHub.exe` trong cùng cửa sổ PowerShell. Tùy chọn này chỉ thay đổi
cách vẽ giao diện Hub.

## Kiểm tra trên Windows x64 không cần Rust

Gói tùy chọn `Checks.zip` có mã kiểm tra riêng trong `Checks.sha256`.
Giải nén toàn bộ và mở PowerShell ở thư mục chứa `AndroidHubCheck.exe`.
Chạy `.\AndroidHubCheck.exe` để thử với SDK và tiến trình mô phỏng.

Để thử **Emulator thật**, đóng Hub, bật WHPX và chuẩn bị SDK, Java cùng
image API 36 Google Play x86_64 như trên. Nếu Hub đã lưu SDK ở vị trí riêng,
đặt `ANDROID_SDK_ROOT` và `JAVA_HOME` vì thư mục thử mới không đọc cấu hình cũ.
Chỉ đặt `ANDROID_HUB_TEST_APK` nếu muốn cài APK tin cậy vào máy thử.

```powershell
$env:ANDROID_HUB_ROOT = Join-Path $env:TEMP ("HubLive-" + [guid]::NewGuid())
.\AndroidHubCheck.exe --live
$LASTEXITCODE
```

Công cụ yêu cầu thư mục mới, tạo AVD, chờ ADB, nhận khung hình gRPC,
kiểm tra xoay màn hình và yêu cầu dừng máy. Mã thoát 0 báo thành công.
Thư mục thử được giữ để xem log. Chỉ xóa thư mục này sau khi máy thử đã dừng.
Đóng cửa sổ PowerShell để tránh dùng lại biến môi trường thử.

## Build và kiểm thử

Dùng Rust theo `rust-toolchain.toml`, Python 3.11+, MinGW-w64 (g++, binutils)
và NSIS 3. Trên macOS, cài công cụ bằng `brew install mingw-w64 makensis`.
Trên Windows, thêm các công cụ GNU x64 và `makensis.exe` vào PATH.
Chạy từ thư mục gốc của repo.

```sh
rustup target add x86_64-pc-windows-gnu
python3 scripts/build-windows.py
python3 scripts/build-windows.py --checks-only
```

Để build ARM64, dùng [LLVM-MinGW UCRT](https://github.com/mstorsjo/llvm-mingw/releases)
(bản thử dùng 20261215). Giải nén nguyên bộ gồm `LICENSE.TXT`, thêm thư mục
`bin` vào PATH trong phiên build ARM64. Không dùng LLVM-MinGW thay GCC ở bước x64.

```sh
rustup target add aarch64-pc-windows-gnullvm
python3 scripts/build-windows.py --arm64
```

Workflow `windows-preview.yml` chạy thủ công trên Windows 2025 để kiểm tra
đóng gói, tiến trình mẫu và khởi động bản portable. Workflow chưa được chạy
trên GitHub và không thay thế bài thử WHPX ở trên.

Trên Windows, có thể thay `python3` bằng `py -3`. Kiểm tra tự động bằng
PowerShell trên máy Windows. Bài kiểm tra đầu dùng tiến trình mẫu, không tải SDK.
Bài thứ hai mở cửa sổ, kiểm tra khung hình và registry rồi yêu cầu Hub thoát.

```powershell
cargo test --locked --release --target x86_64-pc-windows-gnu -p android-hub-infrastructure --test windows
$env:ANDROID_HUB_ROOT = Join-Path $env:TEMP ("HubSmoke-" + [guid]::NewGuid())
$app = ".\target\x86_64-pc-windows-gnu\release\android-hub.exe"
$p = Start-Process $app -ArgumentList '--windows-smoke' -PassThru -Wait
if ($p.ExitCode -ne 0) { throw "Smoke failed ($($p.ExitCode))" }
Get-Content "$env:ANDROID_HUB_ROOT\windows-smoke.txt"
```
