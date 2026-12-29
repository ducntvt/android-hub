# Android Hub · Màu sắc, cỡ chữ và độ đậm

[Giao diện trong mã nguồn](../../crates/desktop/src/appearance.rs) · Iced 0.13.1

Chế độ **Hệ thống** chọn bảng sáng hoặc tối theo macOS. Đổi giao diện chỉ tác động đến Hub, không đổi màu bên trong Android.

![Màu sắc, trạng thái nút và mẫu chữ của Android Hub ở chế độ sáng và tối](../assets/design/theme.svg)

[Xem mẫu màu và chữ](../assets/design/theme.svg) · [Bộ icon](ICONS.vi.md) · [Cỡ chữ và độ đậm](#type) · [Màu nút](#buttons) · [Kết quả rà soát](#audit) · [Quy chuẩn giao diện](UI-STYLE.md)

## Màu sắc và kiểu chữ

### Gundam

Chọn **Cài đặt Hub → Giao diện → Gundam** để dùng bảng sáng cố định lấy cảm hứng từ RX-78-2. Hub lưu lựa chọn này dưới khóa `gundam` trong `ui-appearance`. Thanh bên dùng nền navy `#0D1D37`, viền vàng cho máy đang chọn và đèn xanh cho máy sẵn sàng. Nhãn trạng thái vẫn hiển thị bằng chữ. Logo đầu RX-78-2 rộng 32 pt trên thanh bên và tối đa 160 pt ở màn hình chờ. Khi một máy đang hiển thị, logo chìm xuất hiện ở hai bên nếu mỗi lề rộng ít nhất 96 pt. Nền lục giác nằm sau vùng hiển thị Android và ẩn trong chế độ tập trung.

| Vai trò | Màu Gundam |
| --- | --- |
| Base · Panel · Raised · Selected | `#FAFCFF` · `#E5ECF6` · `#D3DEED` · `#BED7FF` |
| Text · Secondary · Primary | `#14243C` · `#41546D` · `#1246B5` |
| Success · Warning · Danger | `#00644E` · `#824E08` · `#B7192C` |

### Màu theo vai trò

Giá trị HEX dùng hệ sRGB. Chọn theo vai trò và lấy cả cặp sáng, tối khi thêm màn hình.

| Vai trò | Sáng | Tối | Áp dụng |
| --- | --- | --- | --- |
| `Base` | `#FFFFFF` | `#181B21` | Nền chính |
| `Panel` | `#F5F7FB` | `#1F232B` | Thanh bên và bảng cài đặt |
| `Raised` | `#E9EDF3` | `#2C323C` | Giá trị chỉ đọc, tùy chọn đang dùng và nút bị khóa |
| `Selected` | `#E1EBFC` | `#273955` | Máy đang chọn |
| `Device` | `#1E2126` | `#1E2126` | Viền màn hình Android |
| `Text` | `#212429` | `#ECEFF5` | Chữ và biểu tượng |
| `Secondary` | `#5A6678` | `#B0BBCC` | Chú thích và gợi ý |
| `Primary` | `#2563EB` | `#78AAFF` | Thao tác chính và focus |
| `Success` | `#146A42` | `#64D29E` | Thành công |
| `Warning` | `#824E08` | `#F0C473` | Cảnh báo |
| `Danger` | `#AA2323` | `#FF9696` | Lỗi và xóa dữ liệu |

**Cách dùng** · Chọn **Primary** cho thao tác chính, **Selected** cho máy đang chọn trong danh sách. **Dừng máy** dùng màu chính. **Xóa vĩnh viễn** dùng màu nguy hiểm và luôn có lời cảnh báo. Các nhãn trong bảng là tên vai trò để tra cứu, còn giá trị trong mã nguồn nằm tại [appearance.rs](../../crates/desktop/src/appearance.rs) và [style.rs](../../crates/desktop/src/app/ui/style.rs).

<a id="type"></a>

### Cỡ chữ và độ đậm

**Đã duyệt ngày 16/12/2026.** Dùng Inter 4.1 cho tên Android Hub trên thanh bên và thẻ thông báo. Ứng dụng nhúng [bốn tệp TTF](../../crates/desktop/assets/inter) khi [khởi chạy](../../crates/desktop/src/app/runtime.rs), nên người dùng không cần cài phông. Bảng SVG có thể dùng phông thay thế nếu trình xem không tải được Inter.

| Thành phần | Cỡ chữ (font size) | Độ đậm (font weight) |
| --- | --- | --- |
| Tiêu đề hộp thoại và trạng thái trống | 20 pt | Medium 500 |
| Tiêu đề thanh công cụ và bảng cài đặt | 18 pt | Medium 500 |
| Android Hub trên thanh bên | 18 pt | Inter Bold 700 |
| Tiêu đề thông báo | 14 pt | Inter SemiBold 600 |
| Tên thiết bị hoặc tệp trong thông báo | 13 pt | Inter Regular 400 |
| Nút Chi tiết trong thông báo | 13 pt | Inter Medium 500 |
| Số thông báo còn lại | 12 pt | Inter Regular 400 |
| Nội dung, giá trị ô nhập | 14 pt | Regular 400 |
| Nhãn và nút thông thường | 13 pt | Regular 400 |
| Chú thích, tooltip, lỗi tại ô nhập và đường dẫn | 12 pt | Regular 400 |

Trong [tên ứng dụng](../../crates/desktop/src/app/ui.rs), chữ **Android** dùng màu chữ chính, chữ **Hub** dùng màu Primary theo giao diện sáng hoặc tối. Hai chữ cách nhau 3 pt. Trong [thẻ thông báo](../../crates/desktop/src/app/ui/feedback.rs), tên thiết bị hoặc tệp nằm dưới tiêu đề và dùng màu chữ phụ.

Các tiêu đề còn lại dùng Helvetica Neue và cho phép thay phông khi thiếu ký tự. Đường dẫn trong ô chỉ đọc dùng chữ đơn cách. Khi đổi phông, kiểm tra dấu trong “Cài đặt Hub”, “Tạo máy Android” và tên thiết bị do người dùng nhập.

<a id="buttons"></a>

## Màu nút

Mỗi ô ghi **nền / chữ / viền**. Đây là kết quả từ các hàm `primary`, `pill` và `danger` khi chạy với hai theme Sáng và Tối của Hub. Iced tính một số màu từ bảng mở rộng. Cần đo lại nếu thay phiên bản Iced hoặc màu gốc.

| Loại và trạng thái | Sáng | Tối |
| --- | --- | --- |
| Chính | `#2563EB / #FFFFFF / #2563EB` | `#78AAFF / #000000 / #78AAFF` |
| Chính · rê chuột hoặc nhấn | `#5484EF / #000000 / #5484EF` | `#458AFF / #000000 / #458AFF` |
| Phụ | `#FFFFFF / #212429 / #CCCCCD` | `#181B21 / #ECEFF5 / #9EA0A5` |
| Phụ · rê chuột | `#ACB7F3 / #212429 / #CCCCCD` | `#6088CC / #000000 / #9EA0A5` |
| Phụ · nhấn | `#C6C6C7 / #212429 / #CCCCCD` | `#A5A7AC / #000000 / #9EA0A5` |
| Nguy hiểm | `#D2ACAC / #212429 / #AA2323` | `#CC7878 / #000000 / #FF9696` |
| Nguy hiểm · rê chuột hoặc nhấn | `#AA2323 / #FFFFFF / #AA2323` | `#FF9696 / #000000 / #FF9696` |
| Vô hiệu hóa · cả ba loại | `#E9EDF3 / #5A6678 / #212429 ở 20%` | `#2C323C / #B0BBCC / #ECEFF5 ở 20%` |

## Lớp phủ và trạng thái tương tác

| Vị trí | Màu và độ đậm |
| --- | --- |
| Viền ô nhập và danh sách chọn | Text 20%, rê chuột 35%, focus dùng Primary 100% |
| Nút phẳng | Nền trong suốt, rê chuột dùng Text 10%, nhấn dùng Primary 10% |
| Ngôn ngữ hoặc giao diện đang chọn | Dấu ✓ và nền Raised trên Panel |
| Chọn máy thu gọn | Khi rê chuột dùng Text 6%, mục đang chọn trong menu dùng Primary 12% |
| Nút đóng khi nhận focus | Primary 12% |
| Vòng focus bàn phím thông thường | Hai lớp trắng và đen để nổi trên cả hai nền |
| Che nền khi mở hộp thoại | `#05080D` gần đúng ở 45%. Giá trị gốc RGBA là (0.02, 0.03, 0.05, 0.45) |
| Viền tooltip | 1 pt, màu đặc `#D8DEE8` khi sáng và `#424852` khi tối, bo góc 8 pt, không đổ bóng |
| Bóng thông báo | Đen 12% |
| Biểu tượng bị vô hiệu hóa | Secondary |

Màu có độ trong suốt phụ thuộc nền phía dưới. Xem [focus](../../crates/desktop/src/app/ui/focus.rs), [biểu tượng](../../crates/desktop/src/app/ui/icons.rs) và [thông báo](../../crates/desktop/src/app/ui/feedback.rs).

<a id="audit"></a>

## Rà soát UI/UX · 15/12/2026

| Vấn đề | Thay đổi trên nhánh |
| --- | --- |
| Khó nhận biết ngôn ngữ và giao diện đang dùng | Dành sẵn 16 pt cho dấu ✓ để nhãn đứng yên khi đổi lựa chọn. |
| Lỗi trùng tên nằm dưới phiên bản Android | Hiện lỗi ngay dưới ô tên. Lỗi cấu hình và SDK có vị trí riêng. |
| Tooltip Lịch sử còn hiện sau khi nhấn ⌘N | Ẩn tooltip và menu phía sau hộp thoại. Menu bên trong vẫn mở được. |
| Khó đọc nhãn nút bị khóa | Độ tương phản sáng tăng từ 1,38∶1 lên 4,96∶1, tối từ 2,13∶1 lên 6,65∶1. |
| Tiêu đề hộp thoại dùng lẫn 20 và 22 pt | Dùng chung 20 pt. Nút tải lại cache SDK tăng từ 11 lên 13 pt. |

Độ tương phản tính từ độ chói tương đối sRGB. Kiểm thử áp dụng ngưỡng 4,5∶1 cho cả ba loại nút có nền ở trạng thái bật và khóa.

### Phạm vi kiểm tra

- **Lần rà soát này** · Bản QA 1000 × 640 với hai máy thử đã dừng. Kiểm tra Cài đặt Hub, dung lượng, chuyển sáng/Việt sang tối/Anh trong cùng phiên, danh sách lưu trữ trống, tạo máy trùng tên, chia đôi và bảng Dữ liệu. Không tạo, xóa hay khôi phục máy.
- **Kiểm tra tự động** · 110 test desktop đạt, gồm màu chữ, nút đang bật và bị khóa, ô nhập, cài đặt giao diện và thao tác bàn phím. Có thể chạy lại bằng `cargo test --locked -p android-hub`.
- **Bằng chứng trước đó** · [US-075](../stories/US-075-minimal-ui.md) ghi nhận form tạo máy, giữ bản nháp qua SDK và hành động lưu/hủy khi cuộn.
- **Chưa xác nhận trực tiếp** · Android đang chạy, thao tác trên hai màn hình thật, APK, tải và cấp phép SDK, lỗi kết nối, khôi phục, xóa, gỡ cài đặt, VoiceOver và tự chuyển theo macOS.

Khi đổi màu, cập nhật [mẫu SVG](../assets/design/theme.svg) và chạy lại `cargo test --locked -p android-hub semantic_text_and_buttons_keep_readable_contrast_in_both_palettes`.
