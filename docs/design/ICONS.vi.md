# Android Hub · Bộ icon giao diện

[Icon::ALL](../../crates/desktop/src/app/ui/icons.rs) khai báo 29 biểu tượng, gồm `Camera` cho thao tác chụp màn hình. `Minus` có trong bộ nguồn nhưng chưa thấy nút gọi trực tiếp. Bảng SVG bên dưới là bản minh họa trước khi thêm `Camera`.

![Icon Android Hub trên nền sáng và tối, nhóm theo vị trí sử dụng](../assets/design/icons.svg)

[Mở bảng SVG](../assets/design/icons.svg) · [Màu và kiểu chữ](THEME.vi.md) · [Mã nguồn icon](../../crates/desktop/src/app/ui/icons.rs)

## Rotate · Xoay thiết bị

![Rotate trên nền sáng và tối, kích thước 20 pt và phóng to 4 lần](../assets/design/rotate.svg)

Điện thoại nghiêng 45° giữa hai mũi tên cong. Trên mỗi nền, mẫu bên trái giữ kích thước 20 × 20 pt của [thanh điều khiển Android](../../crates/desktop/src/app/ui/workspace.rs), mẫu bên phải phóng to 4 lần để xem nét và khoảng cách.

## Thay icon ở đâu?

Sửa hình trong `Icon::source()` tại [icons.rs](../../crates/desktop/src/app/ui/icons.rs). Mỗi ô trong bảng SVG có `id` trùng tên trong mã. Hai mẫu sáng và tối dùng chung một hình. Khi đổi hình, cập nhật cả hai mẫu trong [ICONS.svg](../assets/design/icons.svg).

| Vị trí | Icon | Nơi sử dụng |
| --- | --- | --- |
| Danh sách máy | `Plus`, `Search`, `Device`, `More` | [ui.rs](../../crates/desktop/src/app/ui.rs) |
| Thanh công cụ | `Sidebar`, `SingleView`, `SplitView`, `Focus`, `History` | [ui.rs](../../crates/desktop/src/app/ui.rs) |
| Cài đặt Hub và cấu hình từng máy | `Settings` | [ui.rs](../../crates/desktop/src/app/ui.rs) |
| Máy nhận bàn phím và nút dừng máy | `Keyboard`, `Stop` | [Thanh công cụ ở chế độ đơn](../../crates/desktop/src/app/ui.rs) và [từng máy khi chia đôi](../../crates/desktop/src/app/ui/workspace.rs) |
| Nhật ký và nút đóng | `Terminal`, `Close` | [logs.rs](../../crates/desktop/src/app/ui/logs.rs) và [nút đóng dùng chung](../../crates/desktop/src/app/ui/panels.rs) |
| Quay lại | `Back` | [Điều hướng Android](../../crates/desktop/src/app/ui/workspace.rs) và [quay lại từ màn hình xem xét SDK](../../crates/desktop/src/app/ui/sdk.rs) |
| Điều hướng và thao tác trên máy | `Home`, `Recent`, `Rotate`, `Clipboard`, `InstallApk` | [workspace.rs](../../crates/desktop/src/app/ui/workspace.rs) |
| Chụp màn hình | `Camera` | [Máy ảo](../../crates/desktop/src/app/ui/workspace.rs) và [điện thoại USB](../../crates/desktop/src/app/ui/phones.rs) |
| Thông báo | `Success`, `Info`, `Error`, `Warning` | [feedback.rs](../../crates/desktop/src/app/ui/feedback.rs) |
| Âm lượng | `VolumeDown`, `VolumeUp`, `VolumeMute` | [workspace.rs](../../crates/desktop/src/app/ui/workspace.rs) |

**Khi thay cả bộ**, giữ khung 20 × 20 pt, nét 1,6 pt, đầu nét và góc nối tròn. `Back`, `Home`, `Recent` và ba chấm của `More` dùng hình đặc. Iced tô màu khi hiển thị theo `rendered_icon()`. Mặc định dùng màu chữ, `enabled_icon(..., false)` dùng màu chữ phụ. Khi được chọn, `SingleView`, `SplitView` và `Focus` dùng màu chữ tương phản trên nền chính.

## Các dấu cần rà riêng

Đổi SVG trong `icons.rs` sẽ không thay các dấu dưới đây.

| Dấu | Ý nghĩa và vị trí |
| --- | --- |
| `+` / `−` | Mở hoặc thu gọn trong [Tạo máy](../../crates/desktop/src/app/ui/creation.rs) và [Cấu hình](../../crates/desktop/src/app/ui/settings.rs). Có thể dùng lại `Plus` và `Minus` nếu muốn đồng bộ với nút tạo máy. |
| `✓` | Lựa chọn hiện tại trong [Cài đặt Hub](../../crates/desktop/src/app/ui/preferences.rs) và [danh sách chọn máy](../../crates/desktop/src/app/ui/workspace.rs). |
| `✓` / `○` | Giấy phép đã hoặc chưa được chấp nhận trong [thiết lập SDK](../../crates/desktop/src/app/ui/sdk.rs). |
| `•` | Dấu chưa đọc đặt cạnh [History](../../crates/desktop/src/app/ui.rs). |
| Mũi tên danh sách và dấu tích hộp kiểm | Do các widget [pick_list và checkbox của Iced](../../crates/desktop/src/app/ui/focus.rs) hiển thị. |

### Logo ứng dụng

<img src="../../crates/desktop/assets/android-hub.png" width="64" height="64" alt="Logo chim ruồi của Android Hub">

[Logo chim ruồi dạng SVG](../../crates/desktop/assets/android-hub.svg) có [bản PNG 1024 × 1024](../../crates/desktop/assets/android-hub.png) dùng cho thanh bên và để tạo `AndroidHub.icns` trên macOS. Khi đổi logo, [xuất lại PNG](../../crates/desktop/assets/README.md) trước khi đóng gói.
