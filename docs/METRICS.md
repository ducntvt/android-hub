# Đo tài nguyên khi dùng Hub

Mở máy/game bằng Hub trước. Xác nhận PID qemu đúng AVD/port bằng process inventory; không dùng PID của process Hub hoặc ADB. Không đổi máy/PID giữa một lượt đo. Công cụ chỉ đọc process, không tương tác tài khoản/game hoặc thay dữ liệu guest.

```bash
cargo build --locked --manifest-path tools/metrics/Cargo.toml --bin engine-metrics
python3 scripts/collect-android-hub-metrics.py \
  --pid PID_A --pid PID_B --duration 3600 --interval 5 \
  --output docs/reports/my-dual-game-run \
  --configuration 'A/B: 3 GiB RAM, 2 CPU, 720x1280, 30 FPS; Hub Hai máy visible' \
  --workload 'Top Heroes trên A, Hunt Royale trên B; ghi rõ chơi hay idle và các khoảng tạm ngưng'
```

Thay PID_A/PID_B bằng số thực. Output phải chưa tồn tại. Collection mặc định lấy thêm một khoảng 5 giây để có ít nhất 60 phút chồng nhau; độ lệch khởi chạy quá lớn vẫn bị từ chối. Ctrl-C hoặc SIGTERM dừng sampler, giữ trace chưa hoàn tất; engine tiếp tục chạy. Nếu máy ngủ gây khoảng trống lớn, process đổi hoặc kết thúc, kết quả không được tính là một lượt đạt.

`collection.json` ghi trạng thái và tóm tắt; `engine-*.jsonl` là trace, `sampler-*.log` ghi lỗi. Không resume nối hai PID hay hai phiên khác nhau. Lượt một máy dùng một `--pid`; lượt minimized cần tự thu nhỏ Hub và mô tả đúng trạng thái trong configuration. Mỗi lượt dùng thư mục mới.

Để đưa vào gate P0, tham chiếu các file trace tương đối trong measurements.json của thư mục report chung theo docs/evidence-templates. Vẫn cần đủ lượt single, dual, dual_minimized và bằng chứng acceptance riêng. `complete` của collection không có nghĩa game mượt hoặc gate P0 pass. CPU là ước lượng `ps %cpu`, RSS chỉ gồm process engine; chưa gồm helpers/GPU, frame presentation, audio hoặc memory pressure.

## Bản Develop trên macOS

Đóng gói từ commit develop đã kiểm tra bằng các lệnh sau. Dùng cùng thư mục target cho cả hai lệnh.

```bash
cargo build --locked -p android-hub
python3 scripts/build-android-hub-qa.py --develop "$(mktemp -d)/stage"
```

Launcher Develop bật sẵn điều chỉnh hiển thị khi thu nhỏ, ngắt stream ảnh khi phù hợp, gộp sự kiện kéo, texture trực tiếp và MMAP. Dữ liệu nằm ở `~/Library/Application Support/Android Hub Develop`. Để đối chiếu gRPC, thoát Develop rồi chạy `ANDROID_HUB_MMAP=0 "/Applications/Android Hub Develop.app/Contents/MacOS/qa"`. VSync giữ mặc định. Ghi chỉ số theo frame vẫn cần bật riêng.

## Hiển thị P2 trên macOS

Bản QA thống nhất dùng `/Applications/Android Hub QA P2.app` và dữ liệu ở `~/Library/Application Support/Android Hub QA P2`. Bản này bật tối ưu khi thu nhỏ, tạm dừng stream, gộp sự kiện kéo và texture trực tiếp. Giữ VSync mặc định của Iced. Tạo gói mới trên nhánh P2 bằng các lệnh sau. Thư mục đầu ra phải chưa tồn tại.

```bash
cargo build --locked -p android-hub
python3 scripts/build-android-hub-qa.py --p2 "$(mktemp -d)/stage"
```

Bản `--p2` luôn dùng thư mục dữ liệu P2 kể cả khi đặt gói trong thư mục tạm. Để chạy phép đo tách biệt, gọi `package(destination, source, window_size)` với binary debug và cấu hình các biến môi trường cho phép đo.

Với binary debug của nhánh P2, dùng thư mục dữ liệu QA mới. Mở máy Android trong Hub và thu nhỏ bằng nút vàng. Mất focus vẫn giữ nhịp hiển thị. Bỏ biến `ANDROID_HUB_ADAPTIVE_RENDERING` để đo đối chứng. Bản release bỏ qua cả hai cờ.

```bash
qa_root="$(mktemp -d)"
ANDROID_HUB_ROOT="$qa_root/data" ANDROID_HUB_FRAME_METRICS=1 \
  ANDROID_HUB_ADAPTIVE_RENDERING=1 target/debug/android-hub \
  2>"$qa_root/metrics.log"
```

Mỗi dòng `FRAME_METRICS` chứa JSON theo session và PID engine, khoảng lấy mẫu `ms` và trạng thái thu nhỏ cuối khoảng. Dùng `received`, `bytes`, `taken` chia cho thời gian thực để tính tốc độ. `sequence` đếm dồn ảnh hợp lệ. `replaced` là số ảnh bị ghi đè trong ô chờ UI. `pending` cho biết cuối khoảng còn ảnh chưa đọc. `errors` tính cả lần thử kết nối lúc boot. `recoveries` đếm ảnh đầu sau lỗi.

Các trường `*_us` dùng micro giây. `age` đo từ khi nhận ảnh hợp lệ tới lúc UI lấy, `gap` đo khoảng cách giữa hai lần lấy ảnh, `rpc` đo thao tác gửi thành công trong worker input, kể cả giải phóng con trỏ. Các phân vị tính riêng từng khoảng, thiếu mẫu trả về null. `restore_fresh_us` liệt kê thời gian từ khi Hub nhận biết mở lại đến khi UI lấy ảnh có sequence mới hơn. Màn hình tĩnh có thể chưa phát ảnh mới. Các số này chưa đo lúc GPU trình bày ảnh hay phản hồi đầu cuối của thao tác.

### Thử ngắt luồng ảnh gRPC khi thu nhỏ

Thêm `ANDROID_HUB_SUSPEND_STREAM=1` cùng `ANDROID_HUB_ADAPTIVE_RENDERING=1` vào lệnh trên để đo chế độ adaptive. Giữ riêng cờ adaptive để đối chứng với chế độ pause. Cả hai chế độ chỉ áp dụng khi Hub phát hiện cửa sổ thực sự thu nhỏ. Khi kết nối mới, Hub luôn chờ ảnh hợp lệ đầu tiên. Ở chế độ adaptive, nếu nhận ít nhất 6 ảnh hợp lệ trong một khoảng 250 ms khi thu nhỏ, Hub đóng riêng RPC ảnh. Khoảng đo bắt đầu khi nhận ảnh đầu, bắt đầu lại khi quá 250 ms hoặc đổi trạng thái cửa sổ. Ảnh thưa vẫn đi qua RPC, chỉ giữ ảnh mới nhất. Kênh input vẫn hoạt động ở cả hai trường hợp. Khi mở lại, Hub kiểm tra PID, cổng và token trước khi yêu cầu ảnh mới. Nếu kiểm tra thất bại, RPC lỗi hoặc quá 8 giây vẫn chưa nhận được ảnh hợp lệ, Hub đi qua quy trình kết nối lại thông thường.

Fixture `tests/android-input` có hai chế độ thay đổi màu dải giữa màn hình mỗi lần nhận ACTION_DOWN. Chạy trên đúng AVD QA đã cài APK từ `scripts/build-input-qa-apk.sh`. Dùng `--ez motion true` để vẽ chuyển động liên tục hoặc `--ez probe true` để chỉ vẽ lại khi chạm.

```bash
adb -s "$QA_SERIAL" shell am start -S -W -n local.androidhub.inputqa/.InputActivity --ez motion true
```

Chỉ dùng vùng đổi màu để đo với fixture này. Bộ đếm tích hợp không đọc màu pixel và không ghi hình. Để đo khôi phục không kèm thao tác, mở lại cửa sổ mà không chạm và kiểm tra trường `restore_fresh_us` cùng `received`.

### P2.3 · Độ trễ kéo thả

Trong bản debug, đặt `ANDROID_HUB_COALESCE_DRAG=1` để thay các điểm di chuyển liên tiếp đang chờ bằng điểm mới nhất. Bỏ biến này để đo FIFO. Chỉ áp dụng với Input::Drag của một phiên khi đã nhận nhấn. Lệnh nhấn, thả, cuộn, phím và xoay không bị gộp. Không chờ timer.

Bật `ANDROID_HUB_FRAME_METRICS=1` để lấy `queue_p50_us` và `queue_p95_us` (thời gian từ lúc vào hàng đợi đến khi worker nhận), `merged_moves` (số điểm đã thay trước khi gửi) và các trường `rpc_*`. Tính trên lệnh gửi thành công trong khoảng lấy mẫu. Đối với điểm gộp, tính thời gian chờ từ điểm cuối. Không ghi tọa độ, ký tự hay dữ liệu clipboard.

Lệnh dưới đây yêu cầu thư mục QA dùng một lần có marker `allow-input-probe`, một AVD dọc 720 × 1280 đang chạy, đã cài APK mới từ `scripts/build-input-qa-apk.sh`. Dùng đúng SDK, thư mục và ID của máy QA. Lệnh khởi động lại ứng dụng fixture.

```bash
ANDROID_HUB_ROOT="$QA_ROOT" ANDROID_SDK_ROOT="$HOME/Library/Android/sdk" \
ANDROID_HUB_FRAME_METRICS=1 ANDROID_HUB_COALESCE_DRAG=1 \
cargo run --locked -p android-hub-infrastructure --example device-qa -- drag-probe "$QA_ID"
```

Mỗi dòng `DRAG,pattern,index,us` đo từ lúc gửi thả vào hàng đợi tới lúc nhận ảnh đổi màu ở tâm khung hình. Fixture chỉ đổi màu sau một chuỗi nhấn bên trái, di chuyển qua vùng đích và thả. Mỗi lượt thử 50 lần kéo theo nhịp và 50 lần gửi dồn. Thu ít nhất hai lượt mỗi chế độ. Thời gian chưa bao gồm trình bày ảnh trên cửa sổ Hub. Xem [báo cáo](reports/p2-rendering-20261215/input/README.md).

### P2.5 · Tải ảnh trực tiếp lên GPU

Trên bản debug, đặt `ANDROID_HUB_DIRECT_TEXTURE=1` khi khởi chạy Hub để thử một texture riêng cho mỗi ô. Bỏ biến này rồi mở lại để đối chiếu với Canvas. Cả hai lần cần dùng cùng cấu hình máy và các cờ P2 khác. Chỉ áp dụng cho ảnh RGBA đủ dữ liệu, mỗi cạnh từ 1 đến 2048 pixel. Các trường hợp còn lại dùng Canvas.

`FRAME_METRICS` đo tới khi UI lấy ảnh. Để đo sâu hơn, xem [các điểm đặt đồng hồ trong bản đo tạm](reports/p2-rendering-20261215/renderer/README.md). Không suy ra FPS vật lý của màn hình từ số lần lấy ảnh hoặc gọi present.

### P2.6 · VSync trên macOS

Khi đóng gói QA, truyền `present_mode="vsync"` hoặc `present_mode="no_vsync"` vào hàm `package` của `scripts/build-android-hub-qa.py`. CLI có tùy chọn tương ứng `--present-mode`. Bỏ tùy chọn này để giữ hành vi launcher cũ. Với bản nhánh, dùng binary debug đã build từ nhánh và thư mục QA mới.

Để so sánh trên cùng dữ liệu QA P2 đã cài, thoát app QA giữa hai lệnh. Không chạy hai bản cùng lúc trên cùng thư mục dữ liệu.

```bash
ICED_PRESENT_MODE=vsync "/Applications/Android Hub QA P2.app/Contents/MacOS/qa"
ICED_PRESENT_MODE=no_vsync "/Applications/Android Hub QA P2.app/Contents/MacOS/qa"
```

Đây là lựa chọn AutoVsync và AutoNoVsync của Iced. Backend có thể chọn VSync nếu không hỗ trợ chế độ khác. [Báo cáo Metal](reports/p2-rendering-20261215/surface/README.md) có thêm lượt thử ba bộ đệm trong bản đo tạm.

## P4 · Tách tải QEMU và Hub

[Báo cáo ngày 16/12/2026](reports/p4-qemu-20261216/README.md) so sánh cùng AVD khi đóng phiên hiển thị, chỉ nhận stream và vẽ đầy đủ. Báo cáo gồm số liệu theo lượt và kết quả thử yêu cầu ảnh ở kích thước gốc.

### P4 · MMAP trên macOS

Launcher QA P2 bật `ANDROID_HUB_MMAP=1` mặc định. Thoát QA trước khi đổi chế độ. Để so sánh bằng cùng dữ liệu với gRPC inline, chạy lệnh dưới đây. Mở lại từ Finder để trở về cấu hình QA mặc định.

```bash
ANDROID_HUB_MMAP=0 "/Applications/Android Hub QA P2.app/Contents/MacOS/qa"
```

Bản release bỏ qua cờ này. [Kết quả MMAP và dữ liệu 48 lượt](reports/p4-mmap-20261216/README.md).
