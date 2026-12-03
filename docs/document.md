## Rust
## Variable 
- Mặc định của Biến trong Rust là bất biến (immutable)

```rust
// mutable variable
    let mut x = 10; 
    println!("x = {}", x);
    x = 20; // ghi đè
    println!("x = {}", x);

    // constant variable
    const HANG_SO: u128 = 100_000_000_000; 
    println!("HANG_SO = {}", HANG_SO);
```

```result
x = 10
x = 20
HANG_SO = 100000000000
```

## Shadowing
```rust
fn main() {
    // Shadowing example
    let outer = 10;
    {
        let inner = 200;
        println!("Inner value: {}", inner);
        let outer = 300;
        println!("Outer value: {}", outer);
    }
    println!("Outer = {}", outer);
}
```

```result 
Inner value: 200
Outer value: 300
Outer = 10
```

## Data Types
### Scalar Data
- Biến đơn, ví dụ: let x: u32 = 100;
#### Interger
```rust
let x: u32 = 100;
```
#### Character
```rust
let c = 'z';
```
#### Bolean
```rust 
let t = true;
let f: bool = false;
```
#### Float
```rust
fn main() {
    let _f = 2.0;
    let _g = 3.0;

    let sum = 3 + 4;
    let subtraction = 10 - 5;
    let multiplication = 4 * 5;
    let division = 40.4 / 20.4;
    let remainder = 43 % 4;

    println!("sum: {}", sum);
    println!("subtraction: {}", subtraction);
    println!("multiplication: {}", multiplication);
    println!("division: {}", division);
    println!("remainder: {}", remainder);
}
```

### Compound Data
#### Tuple
- Một dạng dữ liệu kết hợp với nhiều kiểu dữ liệu trong một tuple
```rust
let tup = ("hello", 100_000);

println!("{}", tup.1);
println!("{:?}", tup);
```

#### Array
- Là một danh sách có kích thước cố định và các dữ liệu trong đó đồng nhất 1 dữ liệu.
```rust
let number = [100, 200, 300];
    println!("{}", number[1]);
```

### Ownership, Borrowing & Reference
#### Ownership
- Có thể kiểm soát bộ nhớ
- Không có lỗi
- Chương trình chạy nhanh hơn
- Dung lượng file nhỏ hơn
- Viết code lâu, các học và viết code hơi khác.

### Stack & Heap
- mỗi giá trị trong rust chỉ có 1 biến được gọi là chủ sở hữu (one variable one owner)
- chỉ có 1 owner tại một thời điểm (cho nên mooojt biến không thể có 2 owner tại một thời điểm)
- Khi owner đi ra khỏi phạm vi hoạt động, value sẽ bị drop  

### Struct
```rust
struct Member {
    username: String,
    email: String,
    age: u64,
    active: bool,
}

fn main() {
    let member1 = Member {
        username: String::from("JohnDoe"),
        email: String::from("Thuan@gmail.com"),
        age: 30,
        active: true,
    };

    println!("User Name: {}", member1.username);
}
```