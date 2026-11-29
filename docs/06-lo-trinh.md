# 6. Lộ trình, bài tập và tài liệu

Làm xong bài tập của chặng này rồi mới sang chặng sau. Thời gian là ước lượng nếu học khoảng 1 giờ mỗi ngày; chậm hơn cũng không sao.

## Lộ trình và bài tập

### Tuần 1: chương 0, 1, 2

- [ ] **Đổi độ C sang độ F.** Công thức: `F = C * 9 / 5 + 32`. Gợi ý: dùng `f64`.
- [ ] **FizzBuzz từ 1 đến 100.** Chia hết cho 3 in `Fizz`, cho 5 in `Buzz`, cho cả hai in `FizzBuzz`, còn lại in số. Gợi ý: kiểm tra trường hợp cả hai trước.
- [ ] **Số Fibonacci thứ n.** Dãy 0, 1, 1, 2, 3, 5, 8... Gợi ý: hai biến `mut` và một vòng `for`.

### Tuần 2: chương 3

- [ ] **Từ đầu tiên của câu.** Viết `fn first_word(s: &str) -> &str`. Gợi ý: `split_whitespace().next()`.
- [ ] **Đảo ngược chuỗi.** Trả về `String`. Gợi ý: `chars().rev().collect()`.

### Tuần 3: chương 4

- [ ] **Todo trên terminal:** thêm, liệt kê, đánh dấu xong, thoát. Gợi ý: `struct Task`, `Vec<Task>`, `loop`, `match` trên lệnh người dùng nhập.

### Tuần 4: chương 4

- [ ] **Đếm tần suất từ trong một file.** Gợi ý: `std::fs::read_to_string`, `HashMap`, trả `Result` và dùng `?`.

### Tuần 5: chương 5

- [ ] Tách todo thành module, thêm trait và viết test.

### Tuần 6 trở đi

- [ ] Làm một công cụ dòng lệnh dùng thư viện `clap`.
- [ ] Tìm hiểu iterator, closure, smart pointer (`Box`, `Rc`), thread và `async`.

## Khi bị kẹt

1. Đọc kỹ lỗi đầu tiên, kể cả phần `help:`.
2. Chạy `rustc --explain <mã lỗi>`.
3. Rút code về đoạn nhỏ nhất vẫn còn lỗi.
4. Tra [tài liệu thư viện chuẩn](https://doc.rust-lang.org/std/).

## Tài liệu đọc thêm

- [The Rust Programming Language](https://doc.rust-lang.org/book/): sách chính thức, nên đọc song song.
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/): học qua ví dụ.
- [Rustlings](https://github.com/rust-lang/rustlings): bài tập sửa lỗi nhỏ, rất hợp người mới.
- [Tài liệu thư viện chuẩn](https://doc.rust-lang.org/std/): tra cứu kiểu và hàm.

Quay lại: [Mục lục](README.md)
