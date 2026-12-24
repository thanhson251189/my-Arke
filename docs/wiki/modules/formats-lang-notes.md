# arke-formats, arke-lang, arke-notes

Ba crate lá, không phụ thuộc gì khác của Arke ([formats Cargo.toml](../../../crates/formats/Cargo.toml), [lang](../../../crates/lang/Cargo.toml), [notes](../../../crates/notes/Cargo.toml)) — đây là tầng dưới cùng của workspace, nên CI và app đều thấy chúng trước tiên.

## arke-formats — định dạng tệp

Mỗi module parse byte được đưa cho nó; không module nào liệt kê thư mục, watch file hay biết phần còn lại của Arke ([formats/lib.rs:1-6](../../../crates/formats/src/lib.rs#L1-L6)).

- [design.rs](../../../crates/formats/src/design.rs) — thumbnail mà PSD/PSB/AI mang theo ([lib.rs:19](../../../crates/formats/src/lib.rs#L19)).
- [office.rs](../../../crates/formats/src/office.rs) — Office Open XML; reader XML stream, tắt DTD/entity expansion để tránh bombs ([quick-xml](../../../Cargo.toml#L98)).
- [markdown.rs](../../../crates/formats/src/markdown.rs), [epub.rs](../../../crates/formats/src/epub.rs), [highlight.rs](../../../crates/formats/src/highlight.rs), [text.rs](../../../crates/formats/src/text.rs) + [text_lines.rs](../../../crates/formats/src/text_lines.rs) — preview văn bản, đánh dấu highlight, index dòng cho file lớn.
- [exif.rs](../../../crates/formats/src/exif.rs), [photo_header.rs](../../../crates/formats/src/photo_header.rs), [raw.rs](../../../crates/formats/src/raw.rs), [jxl.rs](../../../crates/formats/src/jxl.rs) — header ảnh: orientation, kích thước, RAW, JPEG XL.
- `arke-core` re-export nguyên path cũ dưới tên `arke_core::office`, `::markdown`, … ([core/lib.rs:95-98](../../../crates/core/src/lib.rs#L95-L98)) để không phải sửa hàng trăm chỗ gọi.

## arke-lang — danh sách ngôn ngữ

`LANGS` là danh sách duy nhất về ngôn ngữ Arke có bản dịch, thay cho những gì app/platform/tests/xtask từng lặp lại: tên bản ngữ, system locale tương ứng, kiểu menu đặt access key, dạng số nhiều, layout chữ ([lang/lib.rs:1-7](../../../crates/lang/src/lib.rs#L1-L7)). Mọi thứ từng liệt kê ngôn ngữ một (setting, danh sách trong Settings, test, tầng platform) đều đọc danh sách này ([CONTRIBUTING.md:114-119](../../../CONTRIBUTING.md#L114-L119)).

- Locale fallback là `"en"` — nguồn của mọi bản dịch ([lang/lib.rs:14-15](../../../crates/lang/src/lib.rs#L14-L15)); app khai báo cùng fallback với backend bảng text riêng ([app/lib.rs:182-188](../../../crates/app/src/lib.rs#L182-L188)).
- Thêm ngôn ngữ bằng `cargo xtask i18n add`, lệnh viết entry và hỏi từng field thay để compiler không phải đoán ([lang/lib.rs:6-7](../../../crates/lang/src/lib.rs#L6-L7), [CONTRIBUTING.md:121-124](../../../CONTRIBUTING.md#L121-L124)).
- Vài danh sách vẫn nằm riêng và được `cargo xtask i18n check` đối chiếu: changelog ba ngôn ngữ, ngôn ngữ của installer, dòng ngôn ngữ trong README ([lang/lib.rs:9-12](../../../crates/lang/src/lib.rs#L9-L12), [CONTRIBUTING.md:132-135](../../../CONTRIBUTING.md#L132-L135)).

## arke-notes — release notes

Định dạng changeset + các file `CHANGELOG*.md`, dùng chung cho xtask (người viết) và trang What's new của app (người đọc) để hai bên không lệch nhau ([notes/lib.rs:1-5](../../../crates/notes/src/lib.rs#L1-L5)): một changeset là tiếng Anh trước, rồi một block mỗi bản dịch `<!-- zh-TW -->` ([notes/lib.rs:7-18](../../../crates/notes/src/lib.rs#L7-L18)).

- `highlight: 1..4` và `media: name` trong front matter biến một thay đổi thành card nổi bật đầu trang What's new ([notes/lib.rs:20-22](../../../crates/notes/src/lib.rs#L20-L22)).
- App đọc qua [crates/app/src/whats_new.rs](../../../crates/app/src/whats_new.rs); fork nối thêm ghi chú của mình qua [fork-features](fork-features.md) ([build_fork.rs:8](../../../crates/app/build_fork.rs#L8)).

## Ranh giới

- Không được đưa logic I/O thư mục hay UI vào `arke-formats`: hợp đồng của tầng này là "cho byte, trả cấu trúc" ([formats/lib.rs:5-6](../../../crates/formats/src/lib.rs#L5-L6)).
- Muốn biết một ngôn ngữ Arke hỗ trợ, hỏi `arke_lang::LANGS`, đừng đếm file trong `crates/app/locales/`.
