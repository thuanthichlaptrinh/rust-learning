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