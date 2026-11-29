# 2.1. Biến

## Biến là gì?

Biến là **cái tên gắn với một giá trị**, để dùng lại giá trị đó về sau.

```rust
fn main() {
    let age = 20;
    println!("Tuổi: {age}");
}
```

Kết quả:

```text
Tuổi: 20
```

Đọc dòng `let age = 20;` như sau:

| Phần | Ý nghĩa |
| --- | --- |
| `let` | từ khóa khai báo biến |
| `age` | tên biến |
| `=` | gán giá trị bên phải cho tên bên trái |
| `20` | giá trị |
| `;` | kết thúc câu lệnh |

## Ghi rõ kiểu

Rust tự đoán kiểu từ giá trị. Bạn cũng có thể ghi kiểu sau dấu `:`.

```rust
fn main() {
    let age: u8 = 20;
    let price: f64 = 9.5;
    let is_student: bool = true;
    println!("{age} {price} {is_student}");
}
```

Kết quả:

```text
20 9.5 true
```

## Mặc định không đổi được

```rust
// LỖI
fn main() {
    let score = 10;
    score = 20;
    println!("{score}");
}
```

Lỗi: `cannot assign twice to immutable variable`.

## `mut`: cho phép đổi

```rust
fn main() {
    let mut score = 10;
    println!("{score}");
    score = 20;
    score += 5;                 // giống score = score + 5
    println!("{score}");
}
```

Kết quả:

```text
10
25
```

**Vì sao mặc định không đổi?** Thấy không có `mut` là biết chắc giá trị không bị sửa ở đâu đó phía dưới. Chỉ thêm `mut` khi thật sự cần.

`mut` cho đổi **giá trị**, không cho đổi **kiểu**:

```rust
// LỖI
fn main() {
    let mut score = 10;
    score = "mười";
    println!("{score}");
}
```

## Shadowing: khai báo lại cùng tên

Dùng `let` lần nữa sẽ tạo một biến **mới** che biến cũ. Biến mới được phép khác kiểu.

```rust
fn main() {
    let input = "42";           // chuỗi
    let input = input.len();    // số: độ dài của chuỗi
    println!("{input}");
}
```

Kết quả:

```text
2
```

## Phạm vi của biến

Biến chỉ tồn tại trong cặp `{ }` nơi nó được khai báo.

```rust
fn main() {
    let a = 1;
    {
        let b = 2;
        println!("{a} {b}");    // bên trong thấy được bên ngoài
    }
    println!("{a}");            // ở đây không còn b
}
```

Kết quả:

```text
1 2
1
```

## Hằng số

```rust
const MAX_SCORE: u32 = 100;

fn main() {
    println!("{MAX_SCORE}");
}
```

Kết quả:

```text
100
```

| | `let` | `let mut` | `const` |
| --- | --- | --- | --- |
| Đổi được giá trị | Không | Có | Không |
| Bắt buộc ghi kiểu | Không | Không | Có |
| Khai báo ngoài hàm | Không | Không | Được |
| Cách đặt tên | `max_score` | `max_score` | `MAX_SCORE` |

## Bài tập

1. Khai báo tên và tuổi của bạn, in ra một câu giới thiệu.
2. Tạo biến đếm bằng 0, cộng 1 ba lần, in kết quả.

Tiếp theo: [Kiểu dữ liệu](02-2-kieu-du-lieu.md)
