# 2.2. Kiểu dữ liệu

Kiểu cho biết một giá trị là gì (số, chữ, đúng/sai...) và làm được gì với nó.

## Số nguyên

| Kiểu | Chứa được | Ghi chú |
| --- | --- | --- |
| `i32` | khoảng -2,1 tỷ đến 2,1 tỷ | mặc định, dùng khi chưa biết chọn gì |
| `i64` | số rất lớn, cả âm | |
| `u8` | 0 đến 255 | |
| `u32` | 0 đến khoảng 4,2 tỷ | |
| `usize` | số không âm | dùng cho độ dài, vị trí |

`i` là có dấu (có số âm), `u` là không dấu. Con số là số bit. Còn có `i8`, `i16`, `i128`, `isize`, `u16`, `u64`, `u128`.

## Số thực

`f64` (mặc định) và `f32`.

## Phép tính

```rust
fn main() {
    println!("{}", 7 + 2);
    println!("{}", 7 - 2);
    println!("{}", 7 * 2);
    println!("{}", 7 / 2);      // hai số nguyên: bỏ phần lẻ
    println!("{}", 7 % 2);      // chia lấy dư
    println!("{}", 7.0 / 2.0);  // số thực
}
```

Kết quả:

```text
9
5
14
3
1
3.5
```

## Đổi kiểu

Rust không tự đổi kiểu. Dùng `as`:

```rust
fn main() {
    let total: i32 = 7;
    let count: f64 = 2.0;
    println!("{}", total as f64 / count);
}
```

Kết quả:

```text
3.5
```

`as` có thể làm mất dữ liệu mà không báo, ví dụ `300_i32 as u8` ra `44`.

## Đúng/sai và ký tự

```rust
fn main() {
    let is_adult = 20 >= 18;    // bool
    let letter = 'ế';           // char: nháy đơn, đúng một ký tự
    println!("{is_adult} {letter}");
}
```

Kết quả:

```text
true ế
```

Toán tử so sánh: `==`, `!=`, `>`, `<`, `>=`, `<=`. Toán tử logic: `&&` (và), `||` (hoặc), `!` (không).

## Tuple: gộp nhiều kiểu

```rust
fn main() {
    let person = ("An", 20);
    let (name, age) = person;   // tách ra
    println!("{name} {age}");
    println!("{}", person.1);   // phần tử thứ hai
}
```

Kết quả:

```text
An 20
20
```

## Mảng: nhiều giá trị cùng kiểu

```rust
fn main() {
    let days = [31, 28, 31];
    println!("{}", days[0]);    // vị trí đếm từ 0
    println!("{}", days.len());
    println!("{days:?}");       // in cả mảng
}
```

Kết quả:

```text
31
3
[31, 28, 31]
```

Mảng có độ dài **cố định**. Cần thêm bớt phần tử thì dùng `Vec` ([chương 4](04-struct-enum-loi.md)).

## Chuỗi: `&str` và `String`

| | `&str` | `String` |
| --- | --- | --- |
| Sửa được | Không | Có (cần `mut`) |
| Tạo bằng | `"xin chào"` | `String::from("xin chào")` |
| Dùng khi | chỉ cần đọc | cần sở hữu, thêm bớt |

```rust
fn main() {
    let hello: &str = "Xin chào";
    let mut message = String::from(hello);
    message.push_str(", bạn");  // nối chuỗi
    message.push('!');          // thêm một ký tự

    println!("{message}");
    println!("{}", message.contains("bạn"));
}
```

Kết quả:

```text
Xin chào, bạn!
true
```

## Bài tập

1. Tính diện tích hình tròn bán kính 2.5 (`std::f64::consts::PI`).
2. Đổi 135 phút thành giờ và phút bằng `/` và `%`.

Tiếp theo: [Hàm](02-3-ham.md)
