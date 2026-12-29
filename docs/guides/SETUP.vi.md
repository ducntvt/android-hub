# Thiết lập Android Hub

[English](SETUP.md) · Tiếng Việt

Cài Hub theo [README](../../README.vi.md). Máy ảo cần SDK và ảnh hệ thống tải riêng. Nếu đã có điện thoại Android, xem [chiếu qua USB](#chiếu-điện-thoại-qua-usb).

## Thiết lập lần đầu trên Apple Silicon

Khi chưa có máy Android và thiếu công cụ, Hub mở trình thiết lập. Nếu chọn **Để sau**, nhấn **⌘N** rồi **Cài đặt môi trường Android** để mở lại. Hub tìm SDK đã cấu hình, SDK do Hub quản lý hoặc `ANDROID_HOME` và kiểm tra Java ARM64 17+ từ cấu hình, JBR, Java riêng của Hub, `JAVA_HOME`, macOS và Homebrew.

Xem từng điều khoản và đánh dấu nếu đồng ý. Chỉ khi bạn nhấn **Cài đặt môi trường Android**, Hub mới tải phần cần thiết. Hub cài Eclipse Temurin 21 vào `managed-java/` nếu thiếu Java. Nếu SDK chưa đủ công cụ, Hub chuẩn bị bộ SDK riêng trong `managed-sdks/`, giữ nguyên SDK bên ngoài. Tổng tải khi thiếu cả hai khoảng 636 MB. Hub kiểm tra rồi lưu lựa chọn và đưa bạn về màn hình tạo máy. Ảnh Google Play được tải riêng theo phiên bản.

Có thể hủy và thử lại. Hub giữ bộ nhớ đệm SDK và tải lại tệp Java nếu bị gián đoạn. Khi có dữ liệu máy hoặc bản lưu gắn với SDK cũ, hãy khôi phục SDK đó trong **Thiết lập SDK**. Luồng cài mới và khởi động trên máy Mac trống vẫn cần kiểm thử thực tế.

## Thành phần cần có

Hub mặc định đọc SDK ở `~/Library/Android/sdk`. Có thể dùng `ANDROID_SDK_ROOT` khi khởi chạy từ môi trường có biến này. App mở từ Finder không tự kế thừa biến trong cấu hình shell.

Nếu muốn cài thủ công bằng Android Studio, mở SDK Manager và chọn các mục sau.

- Android Emulator (`emulator/emulator`).
- Android SDK Platform-Tools (`platform-tools/adb`).
- Android SDK Command-line Tools (latest), cung cấp `cmdline-tools/latest/bin/avdmanager`.
- Google Play ARM64 của phiên bản muốn dùng: Android 12/13/14/15/16 tương ứng API 31/33/34/35/36; package `system-images;android-<API>;google_apis_playstore;arm64-v8a`.

Tạo máy ưu tiên `ANDROID_HUB_JAVA_HOME` trong môi trường khởi chạy Hub, sau đó Java home đã lưu trong Thiết lập SDK, cuối cùng JBR mặc định tại `/Applications/Android Studio.app/Contents/jbr/Contents/Home`. Mở máy đã tạo không cần avdmanager/Java.

Hub kiểm tra file tồn tại, không rỗng và quyền execute cho công cụ. Kiểm tra này không chạy binary để chứng nhận phiên bản, không bảo đảm SDK/image không hỏng và không thay thế kiểm tra boot. Nếu SDK Manager yêu cầu chấp nhận license, người dùng tự xem và chấp nhận trong công cụ đó.

## Sử dụng bản app hiện tại

Mở `Android Hub.app` đã build. Dữ liệu nằm trực tiếp ở `~/Library/Application Support/Android Hub`, độc lập với thư mục source. Nút `+` tạo AVD sạch, không sao chép tài khoản. Chọn máy, cấu hình khi máy đã dừng, lưu rồi khởi động. Đăng nhập Play Store trực tiếp trong Android. Muốn dùng hai máy, tạo máy thứ hai rồi chọn chế độ **2 máy**.

Nếu thiếu thành phần, chọn **Cài đặt môi trường Android** khi tạo máy. Mở tùy chọn nâng cao để xem thông tin kỹ thuật.

## Dữ liệu

Dữ liệu nằm trực tiếp tại `~/Library/Application Support/Android Hub` (hoặc `ANDROID_HUB_ROOT` khi chạy QA); không xóa thư mục này để sửa lỗi SDK. Mỗi máy có AVD riêng. Đóng cửa sổ Hub hoặc Cmd+Q sẽ dừng các máy đã đăng ký trước khi thoát; nếu dừng thất bại, Hub giữ cửa sổ mở để xử lý. Force Quit/crash không chạy được luồng này.

Backup/restore cần máy đã dừng, SDK image tương thích và dung lượng cho bản sao. Backup nằm ở `backups/` trong thư mục dữ liệu; dữ liệu trước restore được giữ trong `.previous-*`. Chưa có giao diện dọn các bản dữ liệu cũ.

## Chọn phiên bản và quản lý image

Bấm **+**, chọn Android 12–16 (mặc định 16). Android 12/13/14/15/16 tương ứng
API 31/33/34/35/36; không gồm 12L, preview, x86 hoặc Android 17+. Chỉ tải image
cần dùng. Các máy chia sẻ công cụ/image nhưng có disk ghi riêng.

Image sẵn sàng thì **Tạo máy**; nếu thiếu, chọn **Tải và tạo máy**, xem package,
dung lượng và tự xác nhận điều khoản. Hủy giữ form/cache để thử lại, không tạo
máy trùng. Cài image cần phần archive còn thiếu + 6 GiB giải nén + 12 GiB dành
cho máy mới + 256 MiB dự phòng; Hub kiểm tra lại trước publish/tạo máy.

Phiên bản, revision và fingerprint cố định theo máy, kể cả sau restart/restore.
Muốn Android khác hãy tạo máy mới; không nâng/hạ OS tại chỗ. Registry cũ được
sao lưu rồi migration metadata; image chưa xác định không bị tự gán Android 16.

**Cài đặt Hub → Thiết lập SDK → Phiên bản Android** hiển thị image đã cài,
dung lượng và tham chiếu. Chỉ gỡ image do Hub quản lý, đã xác minh và không còn
máy, backup, archive hoặc thao tác dở tham chiếu. Máy đã dừng vẫn giữ tham chiếu.
SDK ngoài chỉ đọc trong mục này. Gỡ image giữ archive tải về, không xóa disk máy
hay công cụ SDK dùng chung. Nếu gián đoạn, cần chủ động tiếp tục gỡ; không tự xóa
khi mở lại. Không chia sẻ SDK riêng do Hub quản lý giữa các data root độc lập hoặc
sửa bằng công cụ khác.

Hub không tự nâng engine/thay revision. Nếu SDK ngoài bị thay image, hãy phục hồi
đúng image/revision đã gắn với máy; sửa trường version không phải cách phục hồi.
Play Store mở được không bảo đảm mọi ứng dụng và dịch vụ đều tương thích.

## Đổi cấu hình máy ảo

Khi máy dừng, mở **Cấu hình** để đổi tên hoặc hướng màn hình. Mở **Cấu hình nâng cao** để chỉnh CPU, RAM, giới hạn FPS hoặc độ phân giải được hỗ trợ. Thu gọn mục này vẫn giữ các thay đổi chưa lưu.

## Nếu tạo máy bị gián đoạn

`config.ini` có thể thiếu `target` khi đường dẫn image, ABI và loại Google Play
hợp lệ. Nếu có, `target` phải khớp API của image. Giữ nguyên SDK và dữ liệu
trong khi kiểm tra nguyên nhân xung đột.

Hub báo ID và hai đường dẫn có thể còn dữ liệu dở (`ID.avd`, `ID.ini`) khi avdmanager/configuration/ghi registry thất bại. Các file được giữ lại để kiểm tra. US-019 đã có journal recovery: máy đã chuẩn bị xong được hoàn tất đăng ký khi registry/data còn khớp; file tạo dở chưa sẵn sàng được giữ và ghi biên nhận incomplete. Chưa tự thu hồi file dở. Không xóa toàn bộ runtime hoặc chạy avdmanager với tùy chọn ghi đè để thử lại.

Nếu registry đã ghi thành công nhưng refresh thất bại, thông báo sẽ ghi “Đã tạo máy … nhưng chưa đọc lại được trạng thái”. Khi đó làm mới/mở lại Hub để xem máy, không cần tạo lại. Hub từ chối tạo vào tên có directory, registration hoặc symlink đã tồn tại.

## Dung lượng tạo máy

Hub yêu cầu ít nhất 12 GiB trống trên filesystem chứa AVD trước khi tạo máy mới. Đây là ngưỡng tối thiểu cho cấu hình máy hiện tại, không phải dung lượng cấp phát ngay hoặc cam kết đủ chỗ cho ứng dụng về sau. Hub không xóa dữ liệu để lấy chỗ. Máy cũ không bị đổi kích thước disk bởi kiểm tra này.

## Log engine

Chọn máy rồi bấm **Logs** ở góc dưới bên trái vùng máy ảo để mở hoặc đóng bảng nhật ký.
**Máy ảo** hiển thị cuối tệp log hiện tại, kể cả khi máy đã dừng. Khi máy đang chạy
và kết nối được ADB, chọn **Crash** để xem lỗi trong bộ đệm crash của Android
hoặc **Logcat** để xem thêm các sự kiện hệ thống và ứng dụng.
Hub đọc lại tối đa 200 dòng gần nhất (64 KiB) sau mỗi 3 giây khi bảng mở.
Dùng **Tạm dừng** để đọc và **Sao chép** để lấy nội dung đang hiển thị.
Kiểm tra thông tin riêng tư trước khi chia sẻ. Hub không lưu bản sao Logcat xuống đĩa.

Hub ghi stdout/stderr engine vào data-root/<id>.log. Trước lần khởi động tiếp theo, nếu file đạt 8 MiB, Hub chuyển nó thành .log.1, dịch bản cũ sang .log.2/.log.3 và xóa .log.3 cũ nhất. Tối đa ba archive được giữ cho mỗi máy; sao chép log ra ngoài trước lần mở máy tiếp theo nếu cần giữ lịch sử lâu dài. Không xoay hoặc cắt log khi engine đang chạy, nên một phiên dài vẫn có thể tạo log lớn hơn 8 MiB. Panel Dung lượng dữ liệu tính cả archive vào Log engine.

## Chọn SDK trong Hub

Mở **Đường dẫn và thông số** ở đầu **Thiết lập SDK** để chỉnh đường dẫn SDK hoặc Java. Khi xác minh thất bại, Hub tự mở mục này.

Mở **Thiết lập SDK**, nhập đường dẫn tuyệt đối tới SDK đã cài, rồi bấm **Kiểm tra và lưu SDK** khi tất cả máy đã dừng. Hub kiểm tra Emulator, Platform-Tools, Command-line Tools, metadata image đã chọn và Java hiện có; không tải hay cài thành phần mới.

Lựa chọn lưu trong data-root/hub-settings.json, áp dụng lần mở sau. ANDROID_SDK_ROOT được ưu tiên cao hơn; nếu biến này đang đặt, bỏ override và mở lại app trước khi lưu từ UI. Khi runtime còn AVD/archive, chỉ chọn lại đúng SDK hiện tại: migration sang SDK khác chưa được hỗ trợ. File cấu hình lỗi cần phục hồi đúng SDK cũ nếu đã có dữ liệu; runtime trống có thể lưu lại từ panel.

## Chọn Java trong Hub

Trong **Thiết lập SDK**, nhập Java home (thư mục chứa `bin/java`) và bấm **Kiểm tra và lưu Java** khi tất cả máy đã dừng. Hub kiểm tra Java 17+ ARM64 và chạy version/list device của SDK hiện tại trong home tạm riêng trước khi lưu. Không tải Java, không khởi động guest. Lựa chọn được giữ qua restart và khi lưu SDK; `ANDROID_HUB_JAVA_HOME` ưu tiên cao hơn và khóa nút lưu khi đang đặt.

Kiểm tra lỗi giữ nguyên lựa chọn cũ và báo bước thất bại. Panel Java và backend đã qua kiểm tra trên runtime QA riêng; xem US-026 cho bằng chứng. Không thay SDK/Java của máy thật chỉ để kiểm thử.

## Tìm SDK do Hub chuẩn bị

Mục **SDK do Hub chuẩn bị** trong Thiết lập SDK đọc các thư mục SDK đã hoàn tất trong data-root/managed-sdks. Bấm **Làm mới danh sách** để đọc lại. **Kiểm tra và sử dụng** kiểm tra lại SDK/Java rồi lưu cả hai cùng lúc; không chọn tự động sau restart. SDK cài dở hoặc receipt/payload thiếu không được đưa vào danh sách dùng được, dữ liệu vẫn được giữ.

Cần dừng mọi máy và bỏ environment overrides trước khi chọn. Nếu runtime còn AVD/archive gắn SDK khác, thao tác vẫn bị chặn. Luồng tải/chuẩn bị SDK có trong màn hình bản kê; danh sách này chỉ tìm SDK đã được backend assembly hoàn tất. Native panel mới chưa qua smoke trực tiếp.

## Xem bản kê SDK và điều khoản

**Thiết lập SDK → Xem bản kê cài SDK** hiển thị ba package công cụ dùng chung đã cố định, tổng download và nguyên văn điều khoản áp dụng. Xem và tự chấp nhận từng bộ điều khoản, nhập Java home đã cài, rồi bấm **Tải và chuẩn bị SDK**. Checkbox không chọn sẵn và không lưu qua đóng/mở review. Chỉ mở màn hình không tải gì.

Trong lúc chuẩn bị SDK, panel hiển thị phase và số bytes, có nút **Hủy chuẩn bị SDK**. Hủy chờ thao tác hiện tại kết thúc; archive/partial được giữ. Có thể bấm bắt đầu lại để retry từ cache. Nếu cache checksum sai hoặc thiếu validator resume, chọn **Tải lại cache gói này** ở đúng package rồi xác nhận. Hub giữ cache cũ trong quarantine; bấm bắt đầu setup riêng để tải lại. Cache cũ vẫn chiếm dung lượng, không tự xóa.

Trước download, cần chỗ trống cho archive còn thiếu + 6 GiB headroom. Đây là admission policy; từng ZIP vẫn được kiểm tra dung lượng thực tế trước giải nén. SDK hoàn tất không được chọn tự động: xem lại trong danh sách rồi chọn **Kiểm tra và sử dụng**. Màn hình xem bản kê thủ công cần Java 17+ ARM64 có sẵn. Trình thiết lập lần đầu có thể tải Java riêng. Xem phần kiểm chứng còn thiếu trong [US-025](../stories/US-025-managed-sdk-installer.md).

Nếu reset bị gián đoạn, lần tải tiếp theo phục hồi intent trước khi dùng cache. Nếu file đã bị sửa bên ngoài, Hub dừng và báo đường dẫn để kiểm tra thay vì ghi đè. Chưa có UI xóa/undo quarantine.

## Chiếu điện thoại qua USB

Bật gỡ lỗi USB, kết nối bằng cáp truyền dữ liệu và cho phép Mac truy cập trên
điện thoại. Chọn điện thoại rồi nhấn **Bắt đầu chiếu**. Nếu không thấy thiết bị,
kiểm tra cáp, quyền gỡ lỗi, chính sách USB và máy chủ ADB cục bộ. Nếu không mở
được ở độ phân giải gốc, thử **Mượt** (cạnh dài tối đa 1920 px). Nội dung được
bảo vệ có thể hiện màu đen. Dừng chiếu không tắt điện thoại. Tắt gỡ lỗi USB khi
dùng xong. Xem [phạm vi kiểm thử USB](../reports/android/usb/usb-mirror-20261223.md).

## Đóng gói bản QA tách dữ liệu

Làm theo [hướng dẫn QA](../development/DEVELOPMENT.md#desktop-qa) để đóng gói đúng binary
của nhánh đang kiểm tra. Không di chuyển thư mục QA sau khi tạo AVD vì thông
tin đăng ký máy có đường dẫn tuyệt đối.

## Xử lý lỗi thường gặp

- **Không clone được repo**: tài khoản GitHub cần được mời vào repo private; xem [GitHub](../development/GITHUB.md).
- **Không tạo được máy**: kiểm tra SDK/Java trong panel, đủ 12 GiB trống và không có biến môi trường đang ghi đè lựa chọn.
- **Không kết nối được màn hình**: thử kiểm tra lại trạng thái; khi cần restart, dừng đúng máy từ Hub rồi mở lại. Không xóa disk để thử sửa.
- **Một app báo lỗi HTTP**: dùng kiểm tra kết nối trong cấu hình thiết bị; kết quả endpoint kiểm tra không bảo đảm mọi dịch vụ và ứng dụng đều hoạt động.
- **Icon Dock mặc định**: chạy lại script build để cập nhật bundle/đăng ký icon, rồi mở lại app khi thuận tiện. Không cần xóa dữ liệu Android.
- **Cần báo lỗi**: ghi tag/commit, macOS/chip, phiên bản SDK/image, bước tái hiện và lỗi đã che thông tin riêng; không gửi mật khẩu, token hay userdata.

### Máy ảo mất tiếng khi đang phát

Nếu log Android liên tục báo `pcm_writei failed`, thử dừng phát 10 giây rồi phát lại.
Để chuyển âm thanh qua scrcpy tới đầu ra mặc định của Mac, chạy công cụ Rust
trong Terminal. Giảm âm lượng tai nghe và thay `emulator-5588` bằng
serial của máy Hub trong `adb devices`.

```bash
"/Applications/Android Hub.app/Contents/MacOS/android-hub" --emulator-audio emulator-5588
```

Công cụ dùng dữ liệu Android Hub theo mặc định. Đặt `ANDROID_HUB_ROOT`
nếu dùng thư mục dữ liệu khác. Công cụ chạy riêng, không lưu âm thanh.
Nếu tiếng quá nhỏ, thêm `--boost` sau serial để tăng tín hiệu yếu và giới hạn
đỉnh. Thêm `--levels` để xem mức đỉnh đầu ra mỗi giây. Giá trị 0 liên tục
nghĩa là luồng đang im lặng, kể cả khi bộ đếm khung vẫn tăng.
Nhấn `Ctrl+C` để ngắt và trả âm thanh về máy ảo.

## Gỡ cài đặt

Vào **Cài đặt Hub → Môi trường và dữ liệu → Gỡ cài đặt Android Hub…** trước khi
xóa app trong Finder. Chờ thao tác ghi/tải hoàn tất hoặc hủy nó trước. Xem danh
sách đường dẫn và dung lượng, chọn **Giữ lại backup** nếu cần, nhập đúng `DELETE`
rồi xác nhận. Đổi tùy chọn backup sẽ xóa nội dung xác nhận. Hub dừng máy Android,
chuẩn bị helper rồi thoát trước khi xóa. Nếu còn Hub/engine khác đang chạy, việc
gỡ bị chặn.

Chỉ gỡ app đang chạy trong `/Applications/Android Hub.app` hoặc
`~/Applications/Android Hub.app` với data root mặc định. Bản chạy từ source,
đường dẫn dữ liệu tùy ý và app bị translocation bị từ chối. Bundle QA riêng trong
thư mục tạm cũng được hỗ trợ. SDK/Java bên ngoài, Android Studio, source, DMG đã
tải và các bản app khác vẫn được giữ. Nếu giữ backup, `backups/` còn ở vị trí cũ;
khôi phục về sau vẫn cần SDK/image tương thích. Dung lượng đã cấp phát không bảo
đảm số dung lượng thực tế thu hồi trên APFS.

Không xin quyền quản trị và không tự tiếp tục xóa. Lỗi sau khi Hub thoát sẽ mở
báo cáo văn bản trong thư mục tạm riêng của helper; một phần dữ liệu đã xác nhận
có thể đã bị xóa. App được xóa sau cùng nhưng lỗi ở bước này cũng có thể để lại
bundle dở. Nếu crash để lại `uninstall-pending.json`, các thao tác ghi bị chặn để
kiểm tra; không chạy lại helper hoặc xóa thư mục khác một cách tùy tiện. Kéo app
vào Trash không kích hoạt luồng này và vẫn để lại dữ liệu.
