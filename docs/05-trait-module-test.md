# 5. Trait, generic, lifetime, module, test

Chương này giúp tổ chức code khi chương trình lớn dần.

## 5.1. Trait: hành vi chung

`trait` là một "bản cam kết": kiểu nào cài đặt nó thì phải có những phương thức đã liệt kê. Giống interface ở Java hay C#.

```rust
trait Greet {
    fn name(&self) -> String;           // bắt buộc phải viết

    fn hello(&self) -> String {         // có sẵn cách làm mặc định
        format!("Xin chào, {}", self.name())
    }
}

struct User {
    full_name: String,
}

struct Robot;

impl Greet for User {
    fn name(&self) -> String {
        self.full_name.clone()
    }
}

impl Greet for Robot {
    fn name(&self) -> String {
        String::from("R2")
    }

    fn hello(&self) -> String {         // ghi đè bản mặc định
        String::from("bíp bíp")
    }
}

fn main() {
    let user = User { full_name: String::from("An") };
    println!("{}", user.hello());
    println!("{}", Robot.hello());
}
```

Kết quả:

```text
Xin chào, An
bíp bíp
```

`format!` giống `println!` nhưng trả về `String` thay vì in ra.

### derive

Một số trait phổ biến được tự sinh bằng `#[derive(...)]`:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a.clone();              // Clone: sao chép được
    println!("{a:?}");              // Debug: in bằng {:?}
    println!("{}", a == b);         // PartialEq: so sánh bằng ==
}
```

Kết quả:

```text
Point { x: 1, y: 2 }
true
```

## 5.2. Generic: viết một lần, dùng cho nhiều kiểu

Không có generic, bạn phải viết riêng hàm tìm số lớn nhất cho `i32`, cho `f64`, cho `char`.

```rust
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut best = list[0];
    for &item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 2]));
    println!("{}", largest(&['a', 'z', 'm']));
}
```

Kết quả:

```text
9
z
```

- `T` là kiểu "chưa biết", được điền khi gọi hàm.
- `PartialOrd + Copy` là yêu cầu: `T` phải so sánh lớn nhỏ được và sao chép được.
- Hàm này sẽ panic nếu danh sách rỗng. Bài tập hay: đổi nó trả về `Option<T>`.

## 5.3. Lifetime

Lifetime là khoảng thời gian một tham chiếu còn hợp lệ. Thường Rust tự suy ra. Đôi khi bạn phải ghi:

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("rust", "go"));
}
```

Kết quả:

```text
rust
```

**Vì sao cần?** Hàm trả về một tham chiếu, có thể là `a` hoặc `b`. Trình biên dịch cần biết kết quả được dùng đến bao giờ thì an toàn.

Đọc `'a` là: "kết quả chỉ hợp lệ khi **cả hai** đầu vào còn hợp lệ". Ghi lifetime không làm dữ liệu sống lâu hơn, chỉ mô tả quan hệ. Người mới chưa cần đào sâu.

## 5.4. Module: chia code thành phần

Module gom các hàm, kiểu liên quan lại. Mặc định mọi thứ là **private** (chỉ dùng bên trong), thêm `pub` để bên ngoài dùng được.

```rust
mod math {
    pub fn square(n: i32) -> i32 {
        multiply(n, n)
    }

    fn multiply(a: i32, b: i32) -> i32 {    // private
        a * b
    }
}

fn main() {
    println!("{}", math::square(4));
}
```

Kết quả:

```text
16
```

Khi file dài, tách ra:

`src/math.rs` (chỉ chứa phần **bên trong** `mod math`):

```text
pub fn square(n: i32) -> i32 {
    n * n
}
```

`src/main.rs`:

```text
mod math;

fn main() {
    println!("{}", math::square(4));
}
```

## 5.5. Test: để máy kiểm tra giúp

Test là hàm kiểm tra code có chạy đúng không.

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    println!("{}", add(2, 3));
}

#[cfg(test)]                // phần này chỉ biên dịch khi chạy test
mod tests {
    use super::*;           // dùng các hàm ở bên ngoài

    #[test]                 // đánh dấu đây là một test
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);   // báo lỗi nếu hai vế khác nhau
    }
}
```

Chạy `cargo test`, kết quả có dòng:

```text
test tests::adds_two_numbers ... ok
```

Thử đổi `5` thành `6` để xem test thất bại trông thế nào.

Tiếp theo: [Lộ trình, bài tập, tài liệu](06-lo-trinh.md)
