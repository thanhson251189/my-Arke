# arke-core — nén và mở archive như thư mục

zip, tar, tar.gz và 7z giải mã bằng Rust thuần; RAR và tar.xz/.bz2/.zst mượn libarchive của chính Windows (`archiveint.dll`, hoặc `tar.exe` trên bản cũ) — lý do: license UnRAR không tương thích AGPL, nên không có decoder RAR nào được liên kết vào Arke ([archive.rs:1-5](../../../crates/core/src/archive.rs#L1-L5)).

## File chính

- [archive.rs:1-10](../../../crates/core/src/archive.rs#L1-L10) — cửa vào đọc archive; `read_tree` cho phép xem archive như một cây thư mục mà không đọc lại từng lần (#515); mọi định dạng đi chung `safe_relative_path` và `write_new_file` nên luật an toàn (gồm Mark of the Web) như nhau.
- [archive.rs:6-7](../../../crates/core/src/archive.rs#L6-L7) — archive chia phần (`x.7z.001`, `x.zip` + `x.z01`) được đọc như một file.
- [archive_path.rs:1-31](../../../crates/core/src/archive_path.rs#L1-L31) — dạng chuẩn `archive://C:/docs/pack.zip!/photos/a.jpg`, luật escape `!`, archive-lồng-archive, và vì sao chỉ archive *trên đĩa* mới có đường dẫn kiểu này.
- [archive_fs.rs:1-4](../../../crates/core/src/archive_fs.rs#L1-L4) — `ArchiveFs`: phần `Fs` cần để liệt kê/đọc vị trí trong archive; `RoutingFs` gọi tới đây ([routing.rs:1-7](../../../crates/remote/src/routing.rs#L1-L7)).
- [archive_service.rs:1-2](../../../crates/core/src/archive_service.rs#L1-L2) — `Archives`: những archive đang mở như thư mục và việc extracting item ra khỏi chúng.
- [gzip.rs:1-2](../../../crates/core/src/gzip.rs#L1-L2) — `.gz` đơn lẻ (không phải `.tar.gz`), preview lấy tên + size chưa nén từ header.
- [archive_password.rs:1-2](../../../crates/app/src/archive_password.rs#L1-L2) — hộp thoại mật khẩu zip/7z khi extract, mở, copy ra hoặc xem (#346, #515).

## Dependency định hình khả năng

| Crate | Vai trò | Nguồn |
| --- | --- | --- |
| `zip` với deflate/deflate64/bzip2/lzma/xz/ppmd/aes | mọi method mà 7-Zip, WinRAR, Bandizip ghi được + mật khẩu ZipCrypto/AES | [Cargo.toml:88](../../../Cargo.toml#L88) |
| `ruzstd` + `crc32fast` | entry zip nén zstd giải bằng Rust thuần, không cần zstd-sys | [Cargo.toml:90](../../../Cargo.toml#L90) |
| `sevenz-rust2` (ppmd/bzip2/deflate/aes256) | 7z thuần Rust: tên Unicode chuẩn, tiến độ theo byte, huỷ được, chạy cả trên Windows 10 | [Cargo.toml:105](../../../Cargo.toml#L105) |
| `tar` | `.tar` | [Cargo.toml:96](../../../Cargo.toml#L96) |

## Ranh giới và luồng

- Archive I/O nặng: **chỉ luồng nền** ([archive.rs:2](../../../crates/core/src/archive.rs#L2)).
- Đường dẫn trong archive *không* phải đường dẫn hệ thống; code tự tách path hoặc đưa cho Windows/phương tiện khác phải hỏi `site::off_disk` trước ([site.rs:1-9](../../../crates/core/src/site.rs#L1-L9)).
- Người dùng nhìn và gõ theo kiểu thường `C:\docs\pack.zip\photos\a.jpg`; dạng `archive://` chỉ tồn tại bên trong Arke ([archive_path.rs:5-8](../../../crates/core/src/archive_path.rs#L5-L8)).
- Ở `Path::parent`/`file_name` phía dưới gốc archive vẫn đúng luật, nhưng ngay tại gốc thì không — phải dùng helper trong `crate::path` ([archive_path.rs:18-20](../../../crates/core/src/archive_path.rs#L18-L20)).
- Thư mục trong archive được liệt kê lại khi file archive thay đổi, vì không có notification ([routing.rs:4-6](../../../crates/remote/src/routing.rs#L4-L6)).
