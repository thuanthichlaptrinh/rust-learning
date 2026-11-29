# 0. Rust là gì và vì sao nên học

## Rust là gì?

Rust là ngôn ngữ lập trình **biên dịch** (compiled) và **kiểu tĩnh** (statically typed):

- **Biên dịch:** code được chuyển thành file chạy (`.exe` trên Windows) trước khi chạy. Máy chạy trực tiếp file đó nên rất nhanh.
- **Kiểu tĩnh:** kiểu của mọi biến được xác định lúc biên dịch. Cộng một số với một chuỗi sẽ bị báo lỗi ngay, không đợi đến lúc chạy.

Bản ổn định đầu tiên (1.0) ra mắt năm 2015. Dự án khởi đầu được Mozilla hỗ trợ, nay do Rust Foundation và cộng đồng phát triển.

## Rust giải quyết vấn đề gì?

Chương trình nào cũng dùng bộ nhớ, và bộ nhớ dùng xong phải được trả lại. Có hai cách phổ biến:

| Cách | Ngôn ngữ ví dụ | Ưu điểm | Nhược điểm |
| --- | --- | --- | --- |
| Lập trình viên tự quản lý | C, C++ | Nhanh, kiểm soát chi tiết | Dễ sai: dùng vùng nhớ đã giải phóng, giải phóng hai lần |
| Bộ dọn rác (garbage collector) | Java, C#, Go, JavaScript, Python | Dễ viết, an toàn hơn | Tốn thêm tài nguyên, có lúc chương trình khựng lại để dọn |

Rust chọn cách thứ ba: **ownership** (quyền sở hữu). Trình biên dịch kiểm tra các quy tắc sở hữu và tự chèn lệnh giải phóng bộ nhớ đúng chỗ. Bạn có tốc độ gần với C/C++ mà tránh được phần lớn lỗi bộ nhớ, không cần garbage collector.

## Vì sao nên học Rust?

1. **An toàn.** Nhiều lỗi chỉ lộ ra khi chạy ở ngôn ngữ khác thì Rust chặn ngay lúc biên dịch. Rust không có `null`, nên không có lỗi "null pointer" kiểu thường gặp.
2. **Nhanh.** Hợp với phần mềm cần hiệu năng cao hoặc ít tốn bộ nhớ.
3. **Đa luồng đỡ rủi ro.** Trình biên dịch ngăn hai luồng cùng sửa dữ liệu một cách không an toàn (data race).
4. **Công cụ tốt.** `cargo` lo việc tạo project, tải thư viện, biên dịch, test và định dạng code.
5. **Thông báo lỗi dễ hiểu.** Trình biên dịch thường chỉ đúng dòng sai và gợi ý cách sửa.
6. **Được dùng thật.** Ví dụ: một phần của Linux kernel và Firefox, công cụ Firecracker của AWS, nhiều dịch vụ tại Cloudflare và Discord.
7. **Làm bạn hiểu máy tính hơn.** Học Rust giúp hiểu bộ nhớ, tham chiếu và đa luồng, hữu ích cả khi viết ngôn ngữ khác.

## Rust dùng để làm gì?

- Công cụ dòng lệnh (CLI).
- Backend và API (thư viện phổ biến: `axum`, `actix-web`).
- Lập trình hệ thống, thiết bị nhúng.
- WebAssembly (chạy code hiệu năng cao trên trình duyệt).
- Game, ứng dụng desktop.

## Khó khăn cần biết trước

- **Khó lúc đầu.** Ownership và borrowing là cách nghĩ mới. Bạn sẽ bị trình biên dịch từ chối nhiều lần, đó là chuyện bình thường.
- **Biên dịch chậm hơn** so với nhiều ngôn ngữ khác, nhất là project lớn.
- **Viết dài và chặt chẽ hơn** Python hay JavaScript. Với script nhỏ dùng một lần, Rust thường không phải lựa chọn nhanh nhất.

Nên coi thông báo lỗi là người hướng dẫn: nó đang chỉ ra một lỗi mà bạn có thể đã gặp lúc chạy thật.

Tiếp theo: [Chương trình đầu tiên và cargo](01-cargo.md)
