# 1. Chương trình đầu tiên và cargo

## Ba công cụ bạn đã cài

| Công cụ | Vai trò |
| --- | --- |
| `rustc` | Trình biên dịch: đổi code Rust thành file chạy |
| `cargo` | Quản lý project: tạo, biên dịch, chạy, test, tải thư viện |
| `rustup` | Cài và cập nhật Rust |

Hằng ngày bạn chủ yếu dùng `cargo`, nó tự gọi `rustc` giúp bạn.

## Cấu trúc project

Lệnh `cargo init` đã tạo ra:

```text
rust-learning/
├── Cargo.toml      thông tin project và thư viện cần dùng
├── src/
│   └── main.rs     code của bạn
└── target/         kết quả biên dịch (xuất hiện sau lần build đầu)
```

Không cần sửa gì trong `target/`.

File `Cargo.toml`:

```toml
[package]
name = "rust-learning"   # tên project
version = "0.1.0"        # phiên bản
edition = "2024"         # "đời" cú pháp Rust đang dùng

[dependencies]           # thư viện bên ngoài, hiện chưa có
```

## Chương trình đầu tiên

```rust
fn main() {
    println!("Hello, world!");
}
```

Kết quả:

```text
Hello, world!
```

Giải thích từng phần:

- `fn` là từ khóa khai báo hàm (function).
- `main` là hàm đặc biệt: chương trình bắt đầu chạy từ đây.
- `()` chứa tham số. `main` ở đây không có tham số.
- `{ }` bao quanh thân hàm.
- `println!` in một dòng ra màn hình. Dấu `!` cho biết đây là **macro**, không phải hàm thường. Hiện chỉ cần nhớ: gọi `println!` thì phải có `!`.
- `;` kết thúc một câu lệnh.

## In giá trị ra màn hình

```rust
fn main() {
    let name = "An";
    let age = 20;

    println!("Tên: {name}, tuổi: {age}");   // chèn thẳng tên biến
    println!("Năm sau: {}", age + 1);       // {} nhận giá trị phía sau
}
```

Kết quả:

```text
Tên: An, tuổi: 20
Năm sau: 21
```

Dùng `{name}` khi in một biến, dùng `{}` khi in một biểu thức. Các kiểu phức tạp như danh sách dùng `{:?}`.

## Lệnh thường dùng

| Lệnh | Tác dụng | Khi nào dùng |
| --- | --- | --- |
| `cargo run` | Biên dịch và chạy | Muốn xem kết quả |
| `cargo check` | Chỉ kiểm tra lỗi, nhanh hơn | Đang viết dở |
| `cargo build --release` | Biên dịch bản tối ưu | Làm bản phát hành |
| `cargo test` | Chạy các bài test | Sau khi sửa code |
| `cargo fmt` | Tự canh lề, định dạng | Trước khi lưu lại thành quả |
| `cargo clippy` | Gợi ý cách viết tốt hơn | Muốn học cách viết chuẩn |
| `cargo add rand` | Thêm thư viện (ví dụ `rand`) | Cần dùng code người khác viết |

## Cách đọc thông báo lỗi

Thử đoạn sau:

```rust
// LỖI
fn main() {
    println!("{score}");
}
```

Trình biên dịch báo (rút gọn):

```text
error[E0425]: cannot find value `score` in this scope
 --> src/main.rs:3:16
```

Đọc như sau:

1. `E0425` là mã lỗi. Chạy `rustc --explain E0425` để xem giải thích.
2. `cannot find value` nghĩa là không tìm thấy biến `score`.
3. `src/main.rs:3:16` là file, dòng 3, cột 16.

Khi có nhiều lỗi, **sửa lỗi đầu tiên trước** rồi chạy lại. Các lỗi sau có thể chỉ là hệ quả.

## Mỗi bài tập một file

Tạo file `src/bin/bai01.rs` (có `fn main`), rồi chạy:

```powershell
cargo run --bin bai01
```

Cách này giữ lại được mọi bài đã làm. Nên cài thêm extension **rust-analyzer** trong VS Code để thấy lỗi ngay khi gõ.

Tiếp theo: [Cú pháp nền tảng](02-cu-phap.md)
