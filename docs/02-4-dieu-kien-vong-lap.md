# 2.4. Điều kiện và vòng lặp

## `if`: rẽ nhánh

```rust
fn main() {
    let score = 7;

    if score >= 8 {
        println!("Giỏi");
    } else if score >= 5 {
        println!("Đạt");
    } else {
        println!("Chưa đạt");
    }
}
```

Kết quả:

```text
Đạt
```

- Rust xét từ trên xuống, chạy nhánh **đầu tiên** đúng.
- Điều kiện không cần `()`.
- Điều kiện phải là `bool`. Viết `if score { }` là lỗi.

## `if` trả về giá trị

```rust
fn main() {
    let score = 7;
    let result = if score >= 5 { "đậu" } else { "rớt" };
    println!("{result}");
}
```

Kết quả:

```text
đậu
```

Hai nhánh phải cùng kiểu.

## `for`: đi qua một dãy

```rust
fn main() {
    for i in 1..4 {             // không gồm 4
        println!("{i}");
    }

    for i in 1..=2 {            // gồm cả 2
        println!("gồm cuối {i}");
    }

    for fruit in ["táo", "cam"] {
        println!("{fruit}");
    }
}
```

Kết quả:

```text
1
2
3
gồm cuối 1
gồm cuối 2
táo
cam
```

## `while`: lặp khi điều kiện còn đúng

```rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}");
        n -= 1;                 // quên dòng này sẽ lặp mãi
    }
}
```

Kết quả:

```text
3
2
1
```

Lỡ chạy phải vòng lặp vô tận, bấm `Ctrl+C` trong terminal.

## `loop`: lặp đến khi `break`

```rust
fn main() {
    let mut n = 0;
    let found = loop {
        n += 1;
        if n == 5 {
            break n * 10;       // thoát và trả giá trị
        }
    };
    println!("{found}");
}
```

Kết quả:

```text
50
```

## `break` và `continue`

```rust
fn main() {
    for i in 1..=10 {
        if i == 2 {
            continue;           // bỏ qua lượt này
        }
        if i == 4 {
            break;              // dừng hẳn vòng lặp
        }
        println!("{i}");
    }
}
```

Kết quả:

```text
1
3
```

## Chọn vòng lặp nào?

| Tình huống | Dùng |
| --- | --- |
| Biết trước dãy cần đi qua | `for` |
| Lặp theo điều kiện | `while` |
| Lặp đến khi tự quyết định dừng (ví dụ menu) | `loop` |

## Bài tập

1. In bảng cửu chương 5.
2. Tính tổng từ 1 đến 100.
3. FizzBuzz từ 1 đến 100 ([đề bài ở chương 6](06-lo-trinh.md)).

Tiếp theo: [Ownership và borrowing](03-ownership.md)
