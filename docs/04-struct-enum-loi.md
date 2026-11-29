# 4. Struct, enum, collection và xử lý lỗi

## 4.1. Struct: gom dữ liệu liên quan

Một hình chữ nhật có rộng và cao. Thay vì giữ hai biến rời, gom chúng thành một kiểu mới.

```rust
struct Rect {
    width: u32,
    height: u32,
}

impl Rect {
    // hàm liên kết: gọi bằng Rect::new
    fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    // phương thức: gọi bằng rect.area()
    fn area(&self) -> u32 {
        self.width * self.height
    }

    // muốn sửa dữ liệu thì dùng &mut self
    fn grow(&mut self) {
        self.width += 1;
    }
}

fn main() {
    let mut rect = Rect::new(3, 4);
    println!("{}", rect.area());
    rect.grow();
    println!("{}", rect.area());
}
```

Kết quả:

```text
12
16
```

- `struct` mô tả dữ liệu gồm những gì.
- `impl` chứa các hàm của kiểu đó.
- `Self` là chính kiểu đang viết (`Rect`).
- `&self` mượn để đọc, `&mut self` mượn để sửa, đúng như chương 3.

## 4.2. Enum và match

`enum` dùng khi giá trị là **một trong vài trường hợp**. Mỗi trường hợp có thể kèm dữ liệu riêng.

```rust
enum Shape {
    Circle(f64),            // kèm bán kính
    Rectangle(f64, f64),    // kèm rộng, cao
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r) => std::f64::consts::PI * r * r,
        Shape::Rectangle(w, h) => w * h,
    }
}

fn main() {
    println!("{:.2}", area(&Shape::Circle(1.0)));   // 2 chữ số thập phân
    println!("{:.2}", area(&Shape::Rectangle(2.0, 3.0)));
}
```

Kết quả:

```text
3.14
6.00
```

`match` so giá trị với từng nhánh và **bắt buộc đủ mọi trường hợp**. Nếu sau này thêm `Triangle` mà quên xử lý, trình biên dịch sẽ báo. Dùng `_` cho "các trường hợp còn lại":

```rust
fn main() {
    let day = 6;
    match day {
        1..=5 => println!("ngày đi làm"),
        6 | 7 => println!("cuối tuần"),
        _ => println!("không hợp lệ"),
    }
}
```

Kết quả:

```text
cuối tuần
```

## 4.3. Collection

Collection chứa được nhiều giá trị, số lượng thay đổi lúc chạy.

### Vec: danh sách

```rust
fn main() {
    let mut numbers = vec![1, 2, 3];
    numbers.push(4);                    // thêm vào cuối

    for n in &numbers {                 // & : chỉ mượn, không lấy mất
        println!("{n}");
    }

    let evens: Vec<i32> = numbers
        .iter()                         // đi qua từng phần tử
        .copied()                       // lấy giá trị thay vì tham chiếu
        .filter(|n| n % 2 == 0)         // giữ số chẵn
        .collect();                     // gom thành Vec mới

    println!("{evens:?}");
}
```

Kết quả:

```text
1
2
3
4
[2, 4]
```

`|n| n % 2 == 0` là **closure**, một hàm ngắn không tên: nhận `n`, trả về đúng nếu `n` chẵn.

### HashMap: tra theo khóa

```rust
use std::collections::HashMap;

fn main() {
    let mut count = HashMap::new();

    for word in "táo cam táo".split_whitespace() {
        // lấy ô của từ này, chưa có thì tạo với giá trị 0, rồi cộng 1
        *count.entry(word).or_insert(0) += 1;
    }

    println!("{}", count["táo"]);
    println!("{}", count["cam"]);
}
```

Kết quả:

```text
2
1
```

`use` đưa một kiểu từ thư viện vào để dùng. Dấu `*` nghĩa là sửa giá trị mà tham chiếu đang trỏ tới. `HashMap` không giữ thứ tự thêm vào.

## 4.4. Option: có hoặc không có

Rust không có `null`. Khi một giá trị có thể vắng mặt, kiểu của nó là `Option`:

- `Some(giá_trị)`: có.
- `None`: không có.

```rust
fn main() {
    let numbers = [10, 20];

    match numbers.get(0) {
        Some(n) => println!("có {n}"),
        None => println!("không có"),
    }

    // if let: viết gọn khi quan tâm một trường hợp
    if let Some(n) = numbers.get(5) {
        println!("có {n}");
    } else {
        println!("không có");
    }
}
```

Kết quả:

```text
có 10
không có
```

**Lợi ích:** trình biên dịch buộc bạn xử lý trường hợp không có trước khi dùng giá trị.

## 4.5. Result: thành công hoặc lỗi

Rust không dùng exception. Hàm có thể thất bại trả về `Result`:

- `Ok(giá_trị)`: thành công.
- `Err(lỗi)`: thất bại.

```rust
use std::num::ParseIntError;

fn double(text: &str) -> Result<i32, ParseIntError> {
    let n: i32 = text.trim().parse()?;  // lỗi thì trả về ngay
    Ok(n * 2)
}

fn main() {
    for input in ["21", "abc"] {
        match double(input) {
            Ok(v) => println!("{v}"),
            Err(e) => println!("lỗi: {e}"),
        }
    }
}
```

Kết quả:

```text
42
lỗi: invalid digit found in string
```

Toán tử `?` nghĩa là: nếu `Ok` thì lấy giá trị ra và đi tiếp; nếu `Err` thì thoát hàm và đưa lỗi cho nơi gọi. Chỉ dùng được trong hàm trả về `Result` hoặc `Option`.

### unwrap và expect

`unwrap()` lấy giá trị ra, gặp `None` hoặc `Err` thì chương trình dừng (panic). `expect("lời nhắn")` giống vậy nhưng kèm thông báo của bạn. Tiện khi tập viết, nhưng trong code thật nên dùng `match` hoặc `?`.

## Đọc dữ liệu từ bàn phím

Bạn sẽ cần đoạn này cho bài tập:

```rust
use std::io;

fn main() {
    println!("Nhập một số:");

    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .expect("không đọc được");

    match line.trim().parse::<i32>() {
        Ok(n) => println!("Bình phương: {}", n * n),
        Err(_) => println!("Đó không phải số"),
    }
}
```

`trim()` bỏ ký tự xuống dòng ở cuối. Thiếu nó thì `parse` sẽ luôn lỗi.

Tiếp theo: [Trait, generic, lifetime, module, test](05-trait-module-test.md)
