# 3. Ownership và borrowing

Đây là phần làm Rust khác các ngôn ngữ khác, và cũng là phần khó nhất lúc đầu. Đọc chậm.

## 3.1. Stack và heap

Bộ nhớ chương trình có hai vùng bạn cần biết:

- **Stack:** chứa dữ liệu có kích thước cố định (số, `bool`, `char`). Rất nhanh, tự dọn khi hàm kết thúc.
- **Heap:** chứa dữ liệu có kích thước thay đổi được (`String`, `Vec`). Phải xin cấp phát, và phải có ai đó trả lại.

Ownership là bộ quy tắc trả lời câu hỏi: **ai chịu trách nhiệm trả lại bộ nhớ?**

## 3.2. Ba quy tắc

1. Mỗi giá trị có một chủ sở hữu (owner).
2. Tại một thời điểm chỉ có một owner.
3. Khi owner ra khỏi phạm vi `{ }`, giá trị bị giải phóng.

```rust
fn main() {
    {
        let s = String::from("hello");  // s là owner
        println!("{s}");
    }                                   // s hết phạm vi, bộ nhớ được trả
}
```

Bạn không phải viết lệnh giải phóng nào.

## 3.3. Move: chuyển quyền sở hữu

Có thể hình dung như một cuốn sách. Đưa sách cho người khác thì bạn không còn giữ nó.

```rust
// LỖI
fn main() {
    let a = String::from("hello");
    let b = a;              // quyền sở hữu chuyển từ a sang b
    println!("{a} {b}");    // a không còn dùng được
}
```

Lỗi: `borrow of moved value: a`.

**Vì sao?** Nếu cả `a` và `b` cùng sở hữu một vùng nhớ, khi kết thúc vùng đó sẽ bị giải phóng hai lần.

Cách sửa nếu cần hai bản: dùng `clone()` để sao chép dữ liệu.

```rust
fn main() {
    let a = String::from("hello");
    let b = a.clone();
    println!("{a} {b}");
}
```

Kết quả:

```text
hello hello
```

### Kiểu Copy

Kiểu đơn giản nằm trên stack được sao chép tự động, không bị move:

```rust
fn main() {
    let x = 5;
    let y = x;
    println!("{x} {y}");
}
```

Kết quả:

```text
5 5
```

Các kiểu số, `bool`, `char` đều là Copy. `String` và `Vec` thì không.

### Truyền vào hàm cũng là move

```rust
// LỖI
fn consume(s: String) {
    println!("{s}");
}

fn main() {
    let name = String::from("An");
    consume(name);          // name đã được chuyển vào hàm
    println!("{name}");     // lỗi
}
```

Phải trả giá trị về thì rất phiền. Vì vậy có borrowing.

## 3.4. Borrowing: mượn mà không lấy

Giống cho bạn xem sách: sách vẫn là của bạn. Dùng `&` để tạo tham chiếu (reference).

```rust
fn length(s: &str) -> usize {
    s.len()
}

fn main() {
    let name = String::from("An");
    let n = length(&name);          // chỉ cho mượn
    println!("{name} dài {n} byte"); // name vẫn dùng được
}
```

Kết quả:

```text
An dài 2 byte
```

### Mượn để sửa: `&mut`

```rust
fn shout(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut message = String::from("hi");   // biến gốc phải là mut
    shout(&mut message);                    // ghi rõ cho mượn để sửa
    println!("{message}");
}
```

Kết quả:

```text
hi!
```

## 3.5. Quy tắc mượn

Tại một thời điểm, chỉ được chọn một trong hai:

- **Nhiều** tham chiếu chỉ đọc `&T`, hoặc
- **Đúng một** tham chiếu sửa được `&mut T`.

(`T` là ký hiệu cho "một kiểu bất kỳ".)

Hình dung một tài liệu: nhiều người cùng đọc thì được. Đã có người sửa thì không ai khác được đọc hay sửa cùng lúc.

```rust
// LỖI
fn main() {
    let mut s = String::from("hi");
    let reader = &s;            // đang cho mượn đọc
    s.push('!');                // muốn sửa
    println!("{reader}");       // người đọc vẫn còn dùng
}
```

Sửa bằng cách dùng xong người đọc rồi mới sửa:

```rust
fn main() {
    let mut s = String::from("hi");
    let reader = &s;
    println!("{reader}");       // lần dùng cuối của reader
    s.push('!');                // giờ sửa được
    println!("{s}");
}
```

Kết quả:

```text
hi
hi!
```

Ngoài ra, tham chiếu không được sống lâu hơn dữ liệu nó trỏ tới. Rust kiểm tra điều này giúp bạn.

## 3.6. Slice: mượn một đoạn

```rust
fn main() {
    let s = String::from("hello world");
    let first = &s[0..5];           // byte 0 đến 4

    let numbers = [10, 20, 30, 40];
    let middle = &numbers[1..3];    // vị trí 1 và 2

    println!("{first}");
    println!("{middle:?}");
}
```

Kết quả:

```text
hello
[20, 30]
```

Chuỗi được cắt theo **byte**, không theo ký tự. Chữ tiếng Việt có dấu chiếm nhiều byte, cắt vào giữa một chữ sẽ làm chương trình dừng (panic). Khi cần đi từng chữ, dùng `s.chars()`.

## Khi gặp lỗi ownership, hãy hỏi

1. Ai đang sở hữu giá trị này?
2. Tôi cần **lấy hẳn**, chỉ **đọc** (`&`), hay **sửa** (`&mut`)?
3. Còn tham chiếu nào đang được dùng phía dưới không?

Trong tham số hàm, nếu chỉ đọc chuỗi thì nhận `&str`: dùng được với cả `String` lẫn chữ trong `"..."`.

Tiếp theo: [Struct, enum, collection, xử lý lỗi](04-struct-enum-loi.md)
