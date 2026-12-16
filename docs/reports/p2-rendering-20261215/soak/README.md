# P2.4 · Kiểm tra 30 phút trên Android Hub

Ba khoảng 10 phút, 120 mẫu mỗi khoảng, lấy mẫu 5 giây một lần. [Biểu đồ tương tác](charts.html) mở được ngoại tuyến. Các giá trị trong bảng là trung bình cộng theo mẫu.

| Trạng thái | CPU Hub | CPU từng QEMU | RSS Hub | FPS nhận mỗi máy | FPS UI lấy mỗi ô |
|---|---:|---:|---:|---:|---:|
| [Một máy](single.csv) | 39,59% | 91,87% | 71,69 MiB | 59,37 | 34,14 |
| [Hai máy](dual.csv) | 55,59% | 66,08% và 108,49% | 84,41 MiB | 58,48 và 58,36 | 33,38 và 33,41 |
| [Hai máy thu nhỏ](hidden.csv) | 1,26% | 57,14% và 62,67% | 48,51 MiB | 0 và 0 | 0 và 0 |

## Cách đo và giới hạn

- Apple M2, Android 16 Google Play ARM64, mỗi máy 4 vCPU, 3072 MiB, 720 × 1280, cấu hình 120 FPS. Fixture chuyển động ngoại tuyến, giữ màn hình Android sáng. Bản đo dùng giao diện Hub thực, có thêm bộ điều khiển thử nghiệm trong bản sao tạm. Bật các cờ QA P2.3 và ghi số liệu. Các bản app đã cài không thay đổi.
- Lấy 10 phút đầu sau làm nóng của lượt một máy. Trình thu gặp lỗi đọc dòng JSON chưa ghi xong ở phút 28, ngoài khoảng chọn. Không nối dữ liệu từ phiên khác. Đã dừng lượt chạy lại khi rút ngắn bài đo. Một lần chuẩn bị chia đôi bị lỗi điều phối lệnh trước khi thu. Sau khi sửa, hai lượt cuối dùng cùng PID của Hub và hai QEMU. Mỗi lượt lấy 600 giây đầu sau 30 giây ổn định. Bộ thu engine kiểm tra được hơn 605 giây đồng thời ở mỗi lượt hai máy.
- CPU tính từ thay đổi thời gian CPU chia cho thời gian thực, 100% tương ứng một lõi. RSS tính riêng từng tiến trình, không bao gồm đầy đủ GPU và bộ nhớ dùng chung. Swap-in/out là số MiB tích lũy trên toàn macOS trong từng lượt. Không gán toàn bộ swap cho Hub.
- FPS UI đếm ảnh UI lấy, chưa xác nhận tốc độ GPU trình bày. gap_p95_ms là trung vị các p95 một giây trong mỗi khoảng 5 giây. [Độ trễ](taps.csv) tính từ DeviceInput đến khi UI lấy khung hình đổi màu. Thời gian elapsed_s của thao tác tính từ khi mở bản đo tương ứng. Số mẫu nhỏ nên chỉ báo trung vị.

## Kết quả chính

1. Cả 60 lần chạm định kỳ đều có phản hồi. Trung vị 63,27 ms ở một máy, 66,59 và 67,80 ms ở hai máy. Không ghi nhận lỗi luồng ảnh hay đổi phiên trong từng khoảng đo.
2. Khi thu nhỏ hai máy, CPU riêng Hub giảm 97,7% so với lúc hiển thị hai máy. Hai QEMU vẫn tiêu thụ tổng cộng khoảng 120% CPU. Đây là so sánh trạng thái cửa sổ trong cùng bản thử, chưa đo chênh lệch với develop.
3. RSS Hub khi chia đôi đạt đỉnh 111,09 MiB. Trung vị phút đầu và cuối là 80,33 và 94,90 MiB. Sau khi thu nhỏ, trung vị phút cuối còn 43,20 MiB. Trong lúc chia đôi hệ thống ghi 937,5 MiB swap-out. Hai khoảng còn lại không tăng swap-out. Dữ liệu ngắn chưa đủ để kết luận rò rỉ bộ nhớ.
4. Sau khi mở lại, ảnh mới đầu tiên tới từng ô sau 199,61 và 259,16 ms. Ô thứ hai vượt mốc 250 ms ở lần quan sát này. Chỉ mở lại một lần nên chưa đánh giá được p95 qua 30 lần theo kế hoạch. Hai thao tác sau khi mở lại đều có phản hồi.
5. Ưu tiên đo thời gian kiểm tra PID, mở lại stream và chờ ảnh đầu khi hai ô khôi phục đồng thời. Khi hiển thị, cần tách thời gian UI xử lý và GPU trình bày để hiểu vì sao mỗi ô lấy khoảng 33 trong 58 ảnh mỗi giây. Không tự giảm FPS của ô ít được thao tác khi chưa có đối chứng.
6. Sau 10 chu kỳ chuyển từ hai ô về một rồi quay lại, 10/10 lần chạm kiểm tra đều có phản hồi. Hai phiên đầu và 10 phiên tạo lại lần lượt ngừng ghi khi rời bố cục, chỉ phiên 11 và 12 còn ghi ở cuối lượt. Đây là dấu hiệu các phiên cũ đã ngừng hoạt động, chưa chứng minh toàn bộ tài nguyên đã được giải phóng. Xem [mẫu khôi phục](restore.csv). Chỉ số guest 0 và 1 tương ứng máy 1 và 2.
