# Học Rust từ đầu

Bộ tài liệu này dành cho người mới. Bạn không cần biết Rust, cũng không cần biết C hay C++.

## Mục lục

0. [Rust là gì và vì sao nên học](00-vi-sao-hoc-rust.md)
1. [Chương trình đầu tiên và cargo](01-cargo.md)
2. [Cú pháp nền tảng](02-cu-phap.md)
    - 2.1. [Biến](02-1-bien.md)
    - 2.2. [Kiểu dữ liệu](02-2-kieu-du-lieu.md)
    - 2.3. [Hàm](02-3-ham.md)
    - 2.4. [Điều kiện và vòng lặp](02-4-dieu-kien-vong-lap.md)
3. [Ownership và borrowing](03-ownership.md)
4. [Struct, enum, collection, xử lý lỗi](04-struct-enum-loi.md)
5. [Trait, generic, lifetime, module, test](05-trait-module-test.md)
6. [Lộ trình, bài tập, tài liệu](06-lo-trinh.md)

## Cách học

1. Đọc theo thứ tự. Chương sau dùng kiến thức của chương trước.
2. **Tự gõ** ví dụ thay vì sao chép. Gõ tay giúp nhớ cú pháp.
3. Dán ví dụ vào `src/main.rs` (thay toàn bộ nội dung cũ), rồi chạy `cargo run`.
4. So kết quả với phần **Kết quả** trong tài liệu.
5. Sửa thử vài chỗ, cố tình làm sai, rồi đọc thông báo lỗi.

Các ví dụ có dòng `// LỖI` ở đầu là ví dụ **cố ý không biên dịch được**, dùng để bạn làm quen với lỗi.

## Gặp chỗ khó thì sao?

Không cần hiểu hết ngay. Chương 3 và phần lifetime ở chương 5 thường phải đọc vài lần. Hiểu được ý chính, làm bài tập, rồi quay lại sau.
