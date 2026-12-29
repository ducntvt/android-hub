# Architecture

## Stack hiện tại

Rust workspace với Iced 0.13.1 (wgpu/Metal) cho Android Hub trên macOS Apple Silicon. Android Emulator dùng chung cho Google Play ARM64 Android 12–16 (API 31/33/34/35/36); không có dependency hoặc checkout AVO trong source đang dùng. Nghiên cứu engine trước đây chỉ còn trong báo cáo lịch sử. Không có HTTP backend riêng.

## Ranh giới

- `crates/domain`: Profile, Runtime và kiểm tra dữ liệu; không I/O hay UI.
- `crates/infrastructure`: registry JSON, khóa thao tác, SDK/ADB, quản lý process và launcher macOS; phụ thuộc domain.
- `crates/desktop`: Iced state/update/view; gọi Backend qua tác vụ nền. Không chạy lệnh shell từ widget.
- `tools/metrics`: sampler hiệu năng riêng, không thuộc workspace Cargo app. Dữ liệu nằm ngoài source theo ADR 0054.

Đây là phạm vi manager theo [ADR 0004](../decisions/0004-rust-device-hub-manager.md). Các lớp application/interface riêng chưa cần tách trong bản đầu. Xem [phạm vi sản phẩm](../product/PLAN.md) và [lộ trình](../product/ROADMAP.md).

## Dữ liệu và vòng đời

Registry `~/Library/Application Support/Android Hub/hub-profiles.json` lưu cấu hình mong muốn, kiểm tra ID/port duy nhất và ghi qua rename. Schema 1 bọc `profiles` và lưu image identity bất biến theo [ADR 0056](../decisions/0056-immutable-android-image-per-device.md). Registry array cũ được sao lưu trước migration metadata; máy chưa xác định được image giữ trạng thái chưa xác định, không tự gán Android 16. `hub.lock` khóa các thao tác thay đổi giữa những process Hub. Mỗi AVD có dữ liệu riêng trong `emulator-avds`; không sao chép tài khoản.

Chỉ sửa cấu hình khi engine dừng và port rảnh. Mở máy truyền RAM/CPU/FPS và kích thước framebuffer qua các flags SDK rồi spawn engine headless làm process con; không ghi lại `config.ini` của máy cũ để áp dụng các thông số này. Tạo máy mới vẫn chuẩn hóa config.ini với đọc có timeout. Dừng máy kiểm tra tên AVD từ ADB và PID lần nữa trước `emu kill`; không cưỡng bức kill. Theo ADR 0039, đóng cửa sổ hoặc Quit dừng các engine đã đăng ký rồi mới thoát; chờ tác vụ ghi hiện tại và giữ UI mở nếu dừng thất bại. Desktop chặn AppKit terminate: để Cmd+Q/menu/Dock đi qua cùng luồng async; không thay delegate Winit. Force Quit/crash nằm ngoài bảo đảm này.

## Image Android theo phiên bản

Theo [ADR 0056](../decisions/0056-immutable-android-image-per-device.md), catalog cố định
Android 12–16 và mỗi máy giữ package/revision/fingerprint đã xác minh. Tải image
là plan riêng trên SDK dùng chung; consent gắn với nội dung license của plan.
Creation recheck identity dưới lock trước khi tạo AVD. Không nâng/hạ image tại chỗ.
Theo [ADR 0058](../decisions/0058-optional-avd-target.md), AVD có thể thiếu `target`;
`image.sysdir.1` vẫn bắt buộc thuộc catalog, `target` nếu có phải khớp API.
Các kiểm tra SDK/revision/fingerprint và ABI/flavor vẫn giữ nguyên.
Gỡ image chỉ dành cho SDK do Hub quản lý, kiểm tra registry/AVD/backup/archive và
journal; SDK bên ngoài chỉ đọc. Lock theo thứ tự SDK-image rồi Hub, publish/remove
có journal và kiểm tra lại identity. Bảng kết quả từng phiên bản và giới hạn xem
[báo cáo nghiệm thu](../reports/android/versions/android-versions-qualification-20261118.md).

## Quan sát và giới hạn

Theo [ADR 0063](../decisions/0063-native-display-resolution.md), stream giữ độ phân
giải gốc của profile ở cả hai chiều; giới hạn cạnh, tổng pixel và byte RGBA được
kiểm tra trước khi nhận frame. Theo [ADR 0065](../decisions/0065-automatic-host-display-fit.md),
workspace luôn Fit, bỏ manual zoom. Desktop đọc DPI/vùng khả dụng của màn hình
host trước Start và khi cửa sổ đổi kích thước/vị trí; không thay cấu hình guest.

US-041 đã triển khai theo [ADR 0052](../decisions/0052-guest-connectivity-probe.md): kiểm tra kết nối theo yêu cầu dùng helper Java trong guest, trả mã mạng/DNS/HTTPS có giới hạn thời gian. Subscription riêng gắn máy/PID/boot/epoch, hủy khi đóng cấu hình hoặc đổi đích; không dùng lock mutation hay hàng đợi input. Không đổi cấu hình mạng, không suy kết nối mọi ứng dụng từ một endpoint. Native guest smoke đã trả Interface/DNS/HTTPS Passed; giới hạn kiểm chứng được ghi trong report US-041.

Khi mở Chẩn đoán trên máy đã boot, Hub đọc qua ADB khoảng mỗi 3 giây. CPU là tỷ lệ thời gian bận trên tất cả lõi ảo từ hai mẫu /proc/stat cách nhau 0,5 giây (loại idle và iowait). RAM hiển thị MemTotal − MemAvailable trên MemTotal từ /proc/meminfo. Khi thiếu số liệu, Hub hiển thị dấu gạch ngang. UI phân biệt engine xuất hiện với Android boot xong. Lỗi được hiển thị trong Hub, log engine nằm ở `<ANDROID_HUB_ROOT>/<id>.log` hoặc trực tiếp trong thư mục dữ liệu mặc định. Không thu thập mật khẩu Google hoặc nội dung game.

## Hiển thị và điều khiển

Máy ảo chạy với `-no-window`. [Display](../../crates/infrastructure/src/display.rs)
dùng gRPC có token trên localhost, cổng console ADB cộng 3000. Desktop dùng
canvas wgpu, tọa độ từ sự kiện và focus theo máy. Khi máy không còn hiển thị,
Hub đóng session. Xem [cách đo tài nguyên](METRICS.md).

Theo ADR 0006, UI nhận thông báo frame/error thay vì poll 33 ms; mỗi session giữ một thông báo chờ và một frame mới nhất. Nhịp nhận thông báo được giới hạn theo FPS đã lưu (15/30/60/90/120); subscription gồm ID, PID và FPS để thay đổi đúng session, không chạy theo draft chưa lưu. Đồng bộ session khi trạng thái/lựa chọn đổi.

### Điện thoại USB

[Mirror](../../crates/infrastructure/src/mirror.rs) theo dõi điện thoại qua ADB,
lọc thiết bị USB và xác minh đích khi kết nối. Hub chạy scrcpy-server 5.2 tạm
thời để nhận H.264 và chuyển lệnh điều khiển. [Desktop](../../crates/desktop/src/app/mirror.rs)
quản lý một phiên chiếu. Khi chia đôi, điện thoại ở bên trái và máy ảo ở bên phải.
Dừng chiếu không tắt điện thoại. Gửi clipboard theo thao tác của người dùng.
Hub không truyền âm thanh điện thoại.

### Sao lưu, khôi phục và xóa

Theo [ADR 0051](../decisions/0051-data-catalog-and-usage-presentation.md), catalog backup chỉ cung cấp metadata (kèm tên máy nguồn), không tuyên bố checksum/restore đã đạt. Dung lượng trả category có kiểu và thời điểm đo, nhận diện máy đang quản lý từ registry; archive, dữ liệu trước restore và staging được tách. UI phân biệt lỗi đọc với danh sách rỗng. Luồng chính hiện có xóa máy trực tiếp với xác nhận và tùy chọn sao lưu trước; archive cũ vẫn có thể khôi phục hoặc xóa trong Cài đặt Hub. Backend giữ journal/recovery và không tự tiếp tục xóa khi khởi động.

Backup ngoại tuyến dùng thư mục quyền `0700`, payload AVD và manifest SHA-256.
Hub kiểm tra nguồn và bản sao trước khi công bố bằng rename. Schema 2 bổ sung
fingerprint image và đường dẫn SDK/AVD chuẩn hóa. Schema 1 vẫn có thể kiểm tra
payload nhưng không đủ điều kiện khôi phục tự động (ADR 0008–0009).

Restore theo ADR 0010: lock Hub + stopped gate, stage/verify/sync, journal pending trước rename directory/registry, marker committed trước archive receipt. Lock thao tác và initialize tự recovery journal khi máy dừng; stop dùng khóa thô để có thể dừng guest mở ngoài Hub đang chặn recovery. Dữ liệu cũ giữ trong `.previous-*`; không tự xóa sau commit. Recovery kiểm tra inode/device và profile, từ chối ghi đè thay đổi ngoài Hub. UI đọc ba biên nhận gần nhất sau initialize/restore, hiển thị lịch sử committed/rollback. [US-009](../stories/US-009-restore-recovery.md) ghi kết quả thử giao diện khôi phục,
hủy và phục hồi khi mở lại bằng dữ liệu thử. Các phép thử này không chứng minh
khả năng phục hồi sau mọi trường hợp mất điện.

Theo ADR 0011, backup/restore kiểm tra dung lượng khả dụng filesystem đích trước copy. Ước lượng dùng kích thước logic làm tròn block + 256 MiB dự phòng, không giả định APFS clone/sparse. Lỗi báo lượng cần/còn; không tự xóa dữ liệu. Preflight không giữ riêng dung lượng, nên lỗi copy vẫn qua cleanup/rollback.

## Tạo máy

Backend chuẩn bị AVD_HOME trước avdmanager để đăng ký đúng nơi.

Tạo máy theo ADR 0019: journal preparing trước SDK, ready sau configure và fingerprint metadata. Lock/initialize phục hồi đăng ký ready khi registry/data còn khớp và guest dừng. Preparing giữ nguyên file SDK, chuyển intent thành biên nhận incomplete; chưa có UI dọn dữ liệu tạo dở. Không tuyên bố bảo đảm payload khi host mất điện.

Tạo AVD mới kiểm tra available space trên filesystem AVD trước journal/SDK (ADR 0020): tối thiểu 12 GiB cho profile hiện tại. Đây là admission floor, không reserve disk hoặc bảo đảm dung lượng cho game về sau.

## Input và clipboard

Hàng đợi input có giới hạn và chặn thao tác khi kết nối lại. Gate mở sau khi
hoàn tất handshake và release. Mỗi release chờ xử lý gắn với generation của
phiên gốc (ADR 0013). Clipboard dùng cùng gate.

Theo ADR 0036, wheel dùng helper Java DEX nhỏ qua một kênh adb shell/app_process
cho mỗi display session; ACTION_SCROLL mang tọa độ guest và cả hai trục. Touch,
key và clipboard vẫn qua gRPC. Input xử lý tuần tự trong future riêng với nhận frame;
setup/ack có timeout và không replay sau reconnect. Kênh cố định transport ID,
boot ID và kiểm tra engine PID; helper không mở cổng mạng, không cần root.
Cache DEX publish atomic, upload staging riêng từng lần. Native QA đã đạt cuộn dọc,
đúng vùng/hai máy/outside, touch sau wheel và teardown/reconnect; người dùng xác nhận
trackpad ngang đổi bộ đếm H. Giới hạn kiểm chứng còn lại xem US-011 và ADR 0036.

## Tổ chức source

Theo [ADR 0053](../decisions/0053-rust-module-conventions.md), nối tiếp ADR 0040, desktop có entry point nhỏ và root `app.rs`; các module con tách state/event, bootstrap/subscriptions, SDK handler, update, UI, screen và tests. Infrastructure tách xử lý snapshot và tổng hợp tiến độ tắt máy khỏi facade. Mã SDK nằm trong `crates/infrastructure/src/sdk/`. Bản kê SDK và danh mục image nằm trong `crates/infrastructure/resources/`. Build không đọc từ `docs/reports/`. Manifest workspace quản lý version/dependencies dùng chung. Xem [development](DEVELOPMENT.md) cho cấu trúc và lệnh kiểm tra.

Theo ADR 0042, metadata runtime cục bộ đã chuyển sang Android Hub và bỏ alias VM. Engine headless được spawn làm process con của Hub để tránh lỗi quyền Desktop của helper LaunchServices độc lập; thread riêng reap process, logic dừng/quit vẫn kiểm tra danh tính như trước.

Theo [ADR 0043](../decisions/0043-adaptive-device-workspace.md), desktop giữ hai slot
hiển thị độc lập session map và fit màn hình theo constraint stage thực. Pointer-down
đổi inspector bằng metadata-only path, không tăng input epoch. Sidebar và cặp máy
chỉ lưu trong phiên; engine/backend và tốc độ stream không đổi.

Theo [ADR 0044](../decisions/0044-observe-boot-and-shutdown-progress.md), readiness
là observation async riêng, gắn ID/PID/ADB transport/boot ID và có timeout. Desktop
hủy subscription khi guest kết thúc, bỏ kết quả cũ theo epoch, chỉ gọi sẵn sàng
khi boot hoàn tất và display/input gate cùng đạt. Shutdown phát tiến độ từng máy
nhưng vẫn cần snapshot cuối không còn engine trước khi thoát.

Theo [ADR 0061](../decisions/0061-start-scoped-android-display-defaults.md), chỉ Start
thành công mới yêu cầu đặt Display size/Font size Android về nấc nhỏ nhất sau boot.
API ghi riêng kiểm tra PID/AVD/transport/boot và đọc lại kết quả; observation vẫn
chỉ đọc. Attach/reconnect không áp dụng lại, lỗi cài đặt tách khỏi lỗi boot.

Theo [ADR 0045](../decisions/0045-modal-feedback-and-confirmed-stop.md), notification
và modal nằm trên stack độc lập kích thước stage. Modal chặn input ở cả widget
và update; tác vụ nền đang chạy vẫn trả kết quả. Xác nhận dừng giữ ID/PID và
backend kiểm tra PID kỳ vọng sau khi lấy lock. Thông báo lỗi/kết quả chưa rõ
giữ đến khi đóng; sao chép lỗi chỉ lấy tóm tắt không chứa raw diagnostics.

Theo [ADR 0046](../decisions/0046-settings-drafts-and-optimistic-save.md), draft giữ
profile gốc riêng. Poll chỉ cập nhật draft sạch; xung đột không bị ghi đè. Desktop
giữ navigation intent có kiểu và chỉ tiếp tục sau save thành công. Backend
`save_if_unchanged` so profile gốc dưới Hub lock trước các stopped/write guard.

Theo [ADR 0047](../decisions/0047-create-request-and-registered-result.md), tạo máy
nhận CreateRequest có tên/thông số và phiên bản Android, backend tự cấp ID/port dưới lock.
CreatedDevice giữ profile đã đăng ký độc lập lỗi snapshot/biên nhận; desktop
chỉ khởi động đúng ID trả về khi người dùng chọn trước. Preview môi trường
chỉ đọc thành phần SDK/Java và filesystem; không tạo journal hay tải phần mềm.

Theo [ADR 0048](../decisions/0048-native-apk-picker-and-explicit-drop-target.md),
picker APK dùng AppKit qua rfd, tạo future trên UI thread rồi chờ bất đồng bộ.
Picker và drop cùng kiểm tra file/xác nhận; drop hỏi máy nhận vì Iced không cung
cấp tọa độ đáng tin. Xác nhận giữ ID/PID/command epoch và lựa chọn gốc; cancel
hoặc đổi phiên bỏ kết quả cũ, backend vẫn giữ lock/AVD/boot gates. Clipboard
chỉ báo thành công sau ACK và nhắc người dùng dán trong Android.

Theo [ADR 0049](../decisions/0049-host-appearance-and-semantic-palette.md), theme Hub
lưu riêng `ui-appearance` (System/Light/Dark/Gundam). AppKit effectiveAppearance được
đọc trên main thread trong Tick 3 giây sẵn có; không helper hay đổi setting macOS.
Palette và vector icon thuộc desktop, không thay stream/session/profile Android.

Theo [ADR 0050](../decisions/0050-keyboard-focus-and-scroll-reveal.md), control Hub
chia sẻ focus operation với text input. Tab release input Android rồi chuyển focus;
form tạo máy giới hạn traversal trong modal. Kích hoạt bằng key release chỉ giữ
khi action identity còn khớp; focus reveal chỉ cuộn các panel Hub liên quan.

Theo [ADR 0054](../decisions/0054-app-owned-data-root.md), data root không còn phụ thuộc
source checkout. `ANDROID_HUB_ROOT` được hiểu là thư mục dữ liệu trực tiếp, dùng
cho QA. Backend và UI preferences dùng chung root; initialize tạo registry rỗng,
không tự nhập AVD ngoài registry. Máy mới dùng tiền tố `hub-`. Các ID đã lưu được giữ nguyên vì đường dẫn AVD, bản sao lưu và nhật ký phục hồi dùng chung ID. Runtime cũ được reset theo yêu cầu, không migrate AVD/backup.

## Cập nhật ứng dụng

[Trình kiểm tra bản phát hành](../../crates/desktop/src/app/releases.rs) truy vấn GitHub
Releases và kiểm tra gói ZIP. Khi đủ điều kiện cập nhật, Hub dừng máy ảo.
[Tiến trình cập nhật](../../crates/desktop/src/updater/swap.rs) chờ Hub thoát,
hoán đổi hai bundle trên cùng ổ đĩa và thử khôi phục nếu bản mới không mở được.
Xem [điều kiện truy cập bản phát hành](RELEASING.md).

## Gỡ cài đặt

Theo [ADR 0059](../decisions/0059-confirmed-app-uninstall.md), Settings có luồng gỡ
cài đặt với preview đường dẫn/dung lượng và xác nhận DELETE. Chỉ chấp nhận app
đang chạy trong Applications với data root mặc định, hoặc bundle QA trong thư mục
tạm và `data/` kế bên. Desktop dùng shutdown hiện có rồi chuyển plan sang helper
Rust sao chép tạm qua pipe. Helper giữ lock, kiểm tra tiến trình/identity, đợi parent
thoát rồi xóa dữ liệu đã xác nhận và app sau cùng. Marker chặn mutation; không
tự tiếp tục xóa sau crash. Backup có thể giữ nguyên đường dẫn, SDK/Java bên ngoài
không thuộc phạm vi xóa. Lỗi sau khi thoát mở báo cáo văn bản; dữ liệu đã xóa không
rollback được. Không dùng trình gỡ để kiểm thử trên app/dữ liệu chính.
