# 2. Cú pháp nền tảng

Chương này chia thành bốn bài, học theo thứ tự:

1. [Biến](02-1-bien.md): `let`, `mut`, shadowing, phạm vi, `const`
2. [Kiểu dữ liệu](02-2-kieu-du-lieu.md): số, `bool`, `char`, tuple, mảng, chuỗi
3. [Hàm](02-3-ham.md): tham số, giá trị trả về, `return`
4. [Điều kiện và vòng lặp](02-4-dieu-kien-vong-lap.md): `if`, `for`, `while`, `loop`

## Tự kiểm tra sau khi học xong

1. `let x = 5; x = 6;` sai ở đâu? Sửa thế nào?
2. `7 / 2` bằng mấy? Làm sao để ra `3.5`?
3. `1..5` gồm những số nào?

<details>
<summary>Đáp án</summary>

1. `x` không đổi được. Sửa thành `let mut x = 5;`.
2. Bằng `3`. Viết `7.0 / 2.0`.
3. 1, 2, 3, 4.

</details>

Tiếp theo: [Ownership và borrowing](03-ownership.md)
