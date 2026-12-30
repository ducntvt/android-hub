<p align="center">
  <img src="crates/desktop/assets/android-hub.png" width="96" alt="Logo Android Hub">
</p>

# Android Hub

[Bản xem trước Windows x64 và ARM64 cùng hướng dẫn build](docs/guides/WINDOWS.vi.md)

**Chạy hai máy Android cạnh nhau trên Mac dùng chip Apple Silicon.**

[English](README.md) · **Tiếng Việt** &nbsp; | &nbsp; [Tải bản mới nhất](https://github.com/ducntvt/android-hub/releases/latest) · [Hướng dẫn thiết lập](docs/guides/SETUP.vi.md) · [Lịch sử phiên bản](CHANGELOG.md)

Dùng ứng dụng Android trên Mac trong một cửa sổ. Tạo điện thoại hoặc máy tính bảng,
mở một máy hoặc đặt hai máy cạnh nhau. Mỗi máy giữ riêng ứng dụng, tài khoản và
cài đặt của bạn giữa các lần sử dụng.

> **Sau v0.5.0** · Trong bản dựng từ mã nguồn, mở **Cấu hình nâng cao** để chỉnh
> hiệu năng và **Thiết lập SDK → Đường dẫn và thông số** để sửa đường dẫn SDK hoặc Java.
> Bản v0.5.0 hiển thị trực tiếp các trường này trong cài đặt máy và thiết lập SDK.

![Tổng quan Android Hub](docs/assets/screenshots/overview.png)

## Cài đặt trên macOS

Bản phát hành dành cho **Mac dùng chip Apple Silicon, chạy macOS 15 trở lên**.
Bạn cần có quyền truy cập kho mã riêng tư [ducntvt/android-hub](https://github.com/ducntvt/android-hub) để tải ứng dụng hoặc mã nguồn.

1. Mở [GitHub Releases](https://github.com/ducntvt/android-hub/releases/latest) và tải tệp **DMG**.
2. Mở DMG, kéo **Android Hub.app** vào **Applications**, rồi mở ứng dụng từ đó.
3. Chuẩn bị SDK và Java theo hướng dẫn bên dưới. Bạn có thể bỏ qua bước này nếu Hub đã nhận đúng cả hai.

Tệp `.app.zip` chứa cùng ứng dụng. Mỗi bản phát hành có hướng dẫn `INSTALL.txt` và mã kiểm tra `SHA256SUMS`.
Ứng dụng được ký ad hoc và chưa qua quy trình xác thực của Apple (notarization), nên Gatekeeper có thể chặn bản tải về.
Bạn cũng có thể tự biên dịch từ mã nguồn.

## Chiếu điện thoại Samsung qua USB

Chỉ cần Android SDK Platform-Tools và cáp USB truyền dữ liệu. Không cần tạo máy ảo
hoặc cài scrcpy riêng.

1. Trên Samsung, mở **Cài đặt → Thông tin điện thoại → Thông tin phần mềm**,
   chạm **Số hiệu bản tạo** 7 lần và xác nhận trên điện thoại.
2. Mở **Tùy chọn nhà phát triển → Gỡ lỗi USB**. Cắm cáp, mở khóa và chỉ cho phép
   gỡ lỗi với máy Mac bạn tin cậy.
3. Chọn điện thoại ở thanh bên rồi bấm **Bắt đầu chiếu**. Bấm vào hình để
   chạm và nhập phím (ASCII cơ bản), kéo để vuốt, lăn chuột để cuộn và bấm
   chuột phải để quay lại. Nút dừng chỉ kết thúc phiên chiếu.
4. Chọn **Chia đôi** để xem điện thoại bên trái và máy ảo bên phải. Bấm vào
   màn hình muốn điều khiển. Chọn máy ảo khác ở thanh bên để đổi ô phải.
   Dùng menu **⋯ → Trở về máy ảo** để rời chế độ USB.

Trong **Cấu hình thiết bị**, **Gốc** dùng độ phân giải hiện tại, **Mượt**
giới hạn cạnh dài ở 1920 px. **Tự động** thử Gốc trước và có thể thử lại với
giới hạn 1920 px khi khởi tạo video thất bại. Đổi FPS, bitrate hoặc chế độ giữ
máy thức khi sạc sẽ kết nối lại. Các tùy chọn áp dụng trong lần chạy Hub này.

Hub chạy tạm scrcpy-server 5.2 qua ADB cho một điện thoại mỗi lần (H.264, tối đa
60 hình/giây, mặc định 12 Mbps, không truyền âm thanh). Dùng thanh dưới màn hình
để chép văn bản từ Mac theo yêu cầu, chụp PNG, xoay, điều chỉnh âm lượng hoặc
chọn một APK. Xác nhận tên file và điện thoại trước khi cài. Hub không tự đồng
bộ clipboard. Tắt gỡ lỗi USB khi không còn cần.
Ứng dụng bảo vệ nội dung có thể hiện màu đen. Nếu không thấy thiết bị, kiểm tra
cáp dữ liệu, quyền gỡ lỗi, chính sách USB của Samsung và ADB cục bộ mặc định.

## Tạo máy Android đầu tiên

Từ v0.7.0, Hub tự tìm SDK và Java khi bạn chưa có máy Android. Nếu thiếu,
Hub mở trình thiết lập. Bạn không cần cài Android Studio. Bản phát hành v0.6.0
vẫn cần [chuẩn bị công cụ thủ công](docs/guides/SETUP.vi.md).

| Thành phần   | Cần chuẩn bị                                                                                             |
| ------------ | -------------------------------------------------------------------------------------------------------- |
| Android SDK  | Android Emulator, Platform-Tools và Command-line Tools (latest)                                          |
| Java         | Java 17 trở lên cho ARM64. Hub mặc định dùng JBR đi kèm Android Studio.                                  |
| Ảnh hệ thống | Google Play ARM64 cho phiên bản Android đã chọn. Có thể tải khi tạo máy.                                 |
| Dung lượng   | Ít nhất 12 GiB trống khi tạo máy. Cần thêm chỗ để tải và giải nén ảnh hệ thống, cài ứng dụng và sao lưu. |

1. **Chuẩn bị môi trường.** Chọn **Xem** và chấp nhận từng điều khoản nếu đồng ý.
   Nhấn **Cài đặt môi trường Android**. Hub hiển thị tiến trình, kiểm tra công cụ rồi mở màn hình tạo máy.
   Nếu đã có sẵn công cụ, chọn **Kiểm tra và sử dụng** khi được hỏi.
2. **Chọn cấu hình.** Nhấn **⌘N**, đặt tên, chọn **Điện thoại** hoặc **Tablet** và phiên bản Android từ 12 đến 16 (mặc định là 16).
   Muốn dùng phiên bản khác sau này, hãy tạo máy mới.
3. **Tạo và khởi động.** Nếu đã có ảnh hệ thống, chọn **Tạo máy**. Nếu chưa, kiểm tra dung lượng và điều khoản trước khi chọn **Tải và tạo máy**.
   Nhấn **Khởi động** nếu máy chưa chạy. Đăng nhập Google Play trong Android khi cần.
4. **Dùng hai máy cùng lúc.** Tạo thêm một máy, chọn **Chia đôi** (⌘2) rồi chọn máy cho từng bên. Nhấn **⌘1** để quay về chế độ một máy.

## Sử dụng hằng ngày

| Thao tác               | Cách thực hiện                                                                                                                                 |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| Tìm và điều khiển máy  | Nhấn **⌘F** để tìm máy. Nhấp vào màn hình cần điều khiển trước khi gõ, kéo, vuốt hoặc cuộn.                                                    |
| Nhập tiếng Việt có dấu | Sao chép văn bản trên Mac, gửi nội dung bảng nhớ tạm đến máy đã chọn, rồi nhấn giữ ô nhập trong Android để dán. Gõ trực tiếp chỉ hỗ trợ ASCII. |
| Chỉnh âm lượng         | Dùng các nút loa dưới màn hình từng máy để giảm, tăng hoặc tắt/bật tiếng. Kéo thanh âm lượng hiện ra trong Android để chỉnh nhanh.             |
| Cài ứng dụng           | Chọn **Cài APK…** và mở một tệp `.apk`. Hub chưa hỗ trợ XAPK, bộ APK tách phần hay cập nhật ứng dụng đã cài qua APK.                           |
| Điều chỉnh hiệu năng   | Dừng máy trước khi đổi CPU, RAM, độ phân giải, hướng màn hình hoặc giới hạn FPS. Cấu hình Tablet mặc định dùng 2560 × 1600.                    |
| Quản lý dung lượng     | Trong **Thiết lập SDK**, xem các phiên bản Android đã cài và gỡ ảnh do Hub quản lý khi không còn máy hay bản sao lưu nào cần đến.              |

Màn hình Android tự vừa với cửa sổ. Hub hỗ trợ tiếng Việt, tiếng Anh và giao diện sáng, tối hoặc theo hệ thống.
Khả năng chạy ứng dụng, dịch vụ Google Play và FPS thực tế phụ thuộc vào ứng dụng, ảnh hệ thống và máy Mac.
Mức 90 hoặc 120 FPS chỉ là giới hạn yêu cầu. Hub chưa hỗ trợ gán phím, cảm ứng đa điểm, nhân bản máy hay chụp trạng thái máy đang chạy.

## Cập nhật và bảo vệ dữ liệu

Hub lưu dữ liệu máy, danh sách thiết bị, tùy chọn, bản sao lưu và nhật ký tại
`~/Library/Application Support/Android Hub/`, độc lập với ứng dụng và mã nguồn.

- **Cập nhật Android Hub.** Hub kiểm tra GitHub Releases một lần khi khởi động. Để kiểm tra lại, mở **Cài đặt Hub → Kiểm tra bản cập nhật**. Hãy sao lưu thiết bị trước. Với bản cài trong Applications có quyền ghi, chọn **Cập nhật ngay** để tải ZIP chính thức. Hub đối chiếu SHA-256 với GitHub, kiểm tra chữ ký, dừng thiết bị, thoát, thay ứng dụng rồi mở lại. Nếu bản mới không khởi động được, Hub sẽ thử khôi phục bản cũ. Gatekeeper có thể chặn bản ký ad-hoc. Bản Develop và bản mở qua liên kết tới repo chỉ hỗ trợ tải DMG thủ công. Các bản trước 0.4.0 không đọc được danh sách thiết bị có Tablet.
- **Khôi phục.** Máy đích phải còn trong danh sách, đã dừng và có SDK cùng ảnh hệ thống tương thích. **Xóa máy là thao tác vĩnh viễn.** Chọn **Sao lưu trước…** chỉ tạo bản sao lưu.
- **Thoát ứng dụng.** Hub sẽ dừng các máy do Hub quản lý trước khi thoát bình thường. Nếu buộc thoát hoặc ứng dụng gặp sự cố, máy Android có thể vẫn chạy.

Nếu gặp lỗi, xem [cách kiểm tra kết nối, đọc nhật ký và xử lý lỗi](docs/guides/SETUP.vi.md) trước khi thay đổi dữ liệu.
Không xóa thư mục dữ liệu để sửa lỗi SDK hoặc lỗi biên dịch.

## Dành cho nhà phát triển

<details>
<summary>Biên dịch từ mã nguồn trên Apple Silicon</summary>

[Thiết lập quyền truy cập GitHub](docs/development/GITHUB.md), cài Xcode Command Line Tools
(`xcode-select --install`), [Rust qua rustup](https://www.rust-lang.org/tools/install) và Python 3.11 trở lên.
Bạn có thể biên dịch Hub mà chưa cần Android SDK hay Java.

```bash
git clone https://github.com/ducntvt/android-hub.git
cd android-hub
rustup toolchain install 1.96.1 --profile minimal --component rustfmt --component clippy
bash scripts/check.sh
bash scripts/build-android-hub.sh
open 'Android Hub.app'
```

Các lệnh trên tạo bản phát triển đã bật tối ưu hóa. Để đóng gói bản phát hành,
chạy `bash scripts/package-release.sh`. Ứng dụng, ZIP và DMG nằm trong `dist/v<version>-macos-arm64/`.
Dùng `ANDROID_HUB_ROOT` để tách dữ liệu khi kiểm thử. Xem [hướng dẫn thiết lập](docs/guides/SETUP.vi.md).

Hub dùng radb với ADB Server cục bộ để kiểm tra khởi động, chẩn đoán, chỉnh màn
hình, cuộn và gửi APK. Bạn có thể hủy khi đang gửi APK. Hub không cài đè ứng dụng
đã có. Đặt `ANDROID_HUB_ADB=cli` để dùng lệnh SDK. Hub cũng dùng CLI khi bạn cấu
hình địa chỉ ADB Server riêng. Chỉ chế độ radb hỗ trợ tiến độ và hủy truyền APK.

</details>

<details>
<summary>CI và quy trình phát hành</summary>

Trên Mac Apple Silicon, chạy `bash scripts/install-mac-ci.sh` một lần cho mỗi
bản clone để kiểm tra và đóng gói app trước khi push feature hoặc develop.
GitHub vẫn kiểm tra các công cụ Android cho develop và chạy kiểm tra macOS
cho PR vào main. Rust được cố định trong `rust-toolchain.toml`. Khi push tag `v*` thông thường,
workflow kiểm tra version, commit thuộc lịch sử `main` và changelog, chạy lại CI
rồi tạo release có app ZIP, DMG, ghi chú cài đặt và checksum. Xem [cách chuẩn bị release](docs/development/RELEASING.md)
trước khi tạo tag.

Để đóng gói trên Mac trong lúc CI kiểm tra `main`, xem [hướng dẫn release](docs/development/RELEASING.md).
Chạy `./scripts/release.sh 0.5.0` để xem trước. Thêm `--ship` trên `develop`
để tự động commit thông tin phiên bản, push, tạo và merge PR sau khi CI đạt,
rồi phát hành. Tag do script tạo chỉ chạy xác thực trên GitHub.

</details>

[Tài liệu](docs/README.md) · [Phát triển](docs/development/DEVELOPMENT.md) · [Kiến trúc](docs/development/ARCHITECTURE.md) · [Lộ trình](docs/product/ROADMAP.md) · [Đóng góp](CONTRIBUTING.md) · [Báo lỗi bảo mật](SECURITY.md)

Chủ sở hữu quản lý quyền truy cập và chia sẻ mã nguồn. Dự án chưa cấp giấy phép nguồn mở.
Các [thành phần bên thứ ba](THIRD_PARTY_NOTICES.md) giữ giấy phép riêng.
