# arke-core — nén và lưu trữ dưới dạng thư mục

Đọc zip/tar/7z/RAR và mở file nén như một thư mục: danh sách, xem trước từng mục, trích xuất và cả sửa zip. Chỉ chạy trên luồng nền vì toàn I/O nặng ([archive.rs:1-2](../../../crates/core/src/archive.rs#L1-L2)).

## Định dạng và cách đọc

- [archive.rs:1-2](../../../crates/core/src/archive.rs#L1-L2) — zip, tar và tar.gz đọc bằng Rust; 7z bằng `sevenz`; RAR và tar.xz/.bz2/.zst qua libarchive của chính Windows (`archiveint.dll`, hoặc `tar.exe` ở hệ cũ).
- [archive.rs:4-6](../../../crates/core/src/archive.rs#L4-L6) — không liên kết decoder RAR nào vào Arke vì giấy phép UnRAR không tương thích AGPL; chỉ dùng bản đọc RAR của libarchive mà Windows tự phát hành. File nén tách bộ (`x.7z.001`, `x.zip` + `x.z01`…) đọc như một file.
- [archive.rs:10-12](../../../crates/core/src/archive.rs#L10-L12) — mở như thư mục (#515): `read_tree` liệt kê tất cả một lần, `extract_items`/`read_item` lấy từng mục, `change_zip` sửa một zip đã có.
- Tên file: UTF-8 hợp lệ giữ nguyên, còn lại dùng bộ giải mã legacy của người gọi (code page ANSI hệ thống trên Windows) nên zip cũ không phải UTF-8 vẫn đọc được tên ([archive.rs:22-23](../../../crates/core/src/archive.rs#L22-L23)).

## Đường dẫn `archive://`

- [archive_path.rs:1-8](../../../crates/core/src/archive_path.rs#L1-L8) — một chỗ trong archive đi qua Arke như `PathBuf` thường: `archive://C:/docs/pack.zip!/photos/a.jpg` là `photos\a.jpg` trong `C:\docs\pack.zip`; history, tab, favorite và directory service mang nó không đổi. Người dùng gõ/thấy dạng `C:\docs\pack.zip\photos\a.jpg`.
- [archive_path.rs:12-14](../../../crates/core/src/archive_path.rs#L12-L14) — dạng chuẩn: `archive://` + đường dẫn file archive (cách nhau bằng `/`) + `!` + chỗ trong đó; chính file archive như một thư mục kết thúc bằng `!`.
- [archive_path.rs:15-20](../../../crates/core/src/archive_path.rs#L15-L20) — dấu `!` tự thân cũng là ký tự tên file hợp lệ: tên kết thúc bằng `!` phía trước dấu phân tách được viết gấp đôi, nên dấu phân tách thật là tên đầu tiên kết thúc bằng số lẻ dấu `!`; các hàm của `crate::path` xử lý gốc vì `Path::parent` ở gốc không đúng nữa.
- [archive_path.rs:21-23](../../../crates/core/src/archive_path.rs#L21-L23) — archive trong archive có thêm một `archive://` mỗi cấp, để phân biệt với thư mục chỉ mang tên giống đuôi archive.
- [archive_path.rs:25-29](../../../crates/core/src/archive_path.rs#L25-L29) — chỉ archive trên đĩa này (gồm share) mới có đường dẫn như vậy; archive trên máy chủ/điện thoại không có vì WebDAV/điện thoại phải gửi cả file trước khi hiện thư mục đầu, và không ai báo khi nó đổi.

## Cổng Fs cho vị trí trong archive

- [archive_fs.rs:1-3](../../../crates/core/src/archive_fs.rs#L1-L3) — `ArchiveFs` cung cấp phần `Fs` cần để hiện archive thành thư mục (liệt kê, đọc); `RoutingFs` bên remote chuyển các đường dẫn trong archive về đây.
- [archive_fs.rs:19-32](../../../crates/core/src/archive_fs.rs#L19-L32) — `ItemFacts` bổ sung thứ danh sách thư mục không có: dung lượng đã giải nén của cả cây dưới một thư mục, dung lượng trong archive, số file/thư mục con, trạng thái cần mật khẩu, thời gian sửa.

## Quy tắc an toàn khi trích xuất

Mọi định dạng đều qua cùng `safe_relative_path` và `write_new_file`, nên quy tắc giống nhau ([archive.rs:7-8](../../../crates/core/src/archive.rs#L7-L8)):

- Đường dẫn tuyệt đối, `..` và ổ đĩa bị từ chối (zip slip) ([archive.rs:14-16](../../../crates/core/src/archive.rs#L14-L16)).
- Ký tự Windows cấm thành `_`; tên dự trữ (CON, NUL…) thêm tiền tố `_`.
- **Không bao giờ ghi đè file sẵn có**: trùng tên bị bỏ qua và đếm số ([archive.rs:17-18](../../../crates/core/src/archive.rs#L17-L18)).
- Symlink, hard link và device file bị bỏ qua.
- Huỷ được bất cứ lúc nào; file đã trích giữ nguyên như Explorer và người gọi báo cáo phần đó ([archive.rs:19-20](../../../crates/core/src/archive.rs#L19-L20)).

- Xem trước một mục trong archive chỉ đọc central directory qua `Fs` (`ReadSeek`), không phải giải nén cả file ([fs.rs:22-23](../../../crates/core/src/fs.rs#L22-L23)).
- Phần việc chữ thuần của đường dẫn archive (tìm vị trí, tách đoạn) nằm riêng trong `archive_path` ở mức text ([archive_path.rs:31](../../../crates/core/src/archive_path.rs#L31)) — chạm đĩa thật thì qua `site`/`ArchiveFs` ở trên.

## Ranh giới

- Nhận/trả đường dẫn archive là việc của văn bản thuần (text work) trong `archive_path`; chạm đĩa để phân biệt thật/giả thì phải qua `site` ở [core-directory-model](core-directory-model.md).
- Thêm định dạng mới phải đi qua cùng hai hàm an toàn trên; không viết đường tắt trích xuất riêng cho một định dạng.
