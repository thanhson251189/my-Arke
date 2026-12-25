# arke-formats, arke-lang, arke-notes

Ba crate lá không phụ thuộc gì của Arke cả — chúng được `arke-core`, app và xtask dùng chung. Gộp một module vì cả ba cùng nhỏ và cùng tính chất "dữ liệu + parser thuần".

## arke-formats — định dạng tệp

- [lib.rs:5-7](../../../crates/formats/src/lib.rs#L5-L7) — các định dạng Arke xem trước và đọc text từ: Office Open XML, Markdown, hướng EXIF, encoding text và lập chỉ mục dòng, highlight cú pháp, thumbnail file thiết kế mang theo.
- [lib.rs:9-10](../../../crates/formats/src/lib.rs#L9-L10) — mỗi module parse số byte được đưa cho; không module nào liệt kê thư mục, theo dõi file hay biết tới phần còn lại của Arke. `arke-core` re-export chúng dưới tên riêng (`arke_core::office`…).
- [lib.rs:23-33](../../../crates/formats/src/lib.rs#L23-L33) — danh sách module đúng với mô tả trên: `design`, `epub`, `exif`, `highlight`, `jxl`, `markdown`, `office`, `photo_header`, `raw`, `text`, `text_lines`.

## arke-lang — một danh sách ngôn ngữ duy nhất

- [lib.rs:5-11](../../../crates/lang/src/lib.rs#L5-L11) — mọi thứ từng lặp ở app, platform, test và `cargo xtask i18n` về một ngôn ngữ giờ là một field trong entry của nó: tên tự gọi, locale hệ thống đại diện, menu gạch chân phím truy cập hay viết sau chữ trong ngoặc, dạng số nhiều, và bố cục text. Thêm ngôn ngữ bằng `cargo xtask i18n add`; field không optional nào để compiler hỏi cho đủ từng field.
- [lib.rs:13-16](../../../crates/lang/src/lib.rs#L13-L16) — vài danh sách vẫn riêng và được test đặt tên kiểm tra chéo: ba ngôn ngữ changelog (`arke_notes::LANGS`), ngôn ngữ Inno Setup, link ngôn ngữ của README, rule `.typos` bỏ qua dòng locale.
- [lib.rs:18-19](../../../crates/lang/src/lib.rs#L18-L19) — `FALLBACK = "en"`: locale của text nguồn và mọi bản dịch rơi về đây (hiện có 17 ngôn ngữ giao diện, thêm `sk` và `cs` ở bản 0.15.0).

## arke-notes — ghi chú phát hành

- [lib.rs:5-7](../../../crates/notes/src/lib.rs#L5-L7) — release notes bằng tiếng Anh, zh-TW, zh-CN, định dạng changeset và các file `CHANGELOG*.md`; dùng chung bởi xtask (ghi) và trang What's new của Arke (đọc: `crates/app/src/whats_new.rs`) để hai bên khớp định dạng.
- [lib.rs:9-25](../../../crates/notes/src/lib.rs#L9-L25) — changeset: tiếng Anh trước, rồi một khối mỗi bản dịch ngăn bởi `<!-- zh-TW -->` / `<!-- zh-CN -->`, front matter `default: minor` ở đầu.
- [lib.rs:37-41](../../../crates/notes/src/lib.rs#L37-L41) — một thay đổi có thể là highlight của phiên bản (card đầu What's new): front matter cho chỗ (`highlight: 1`–`4`) và ảnh tuỳ chọn (`.changeset/media/<name>.webp` và bản `-dark`), mỗi khối ngôn ngữ bắt đầu bằng dòng `# Title` làm tiêu đề card; changelog chỉ giữ text và mục `### Highlights` đầu phiên bản (`section`).
- [lib.rs:50-53](../../../crates/notes/src/lib.rs#L50-L53) — `LANGS = ["en", "zh-TW", "zh-CN"]`: đây là ngôn ngữ của *notes*, không phải của giao diện; thêm ngôn ngữ giao diện không cần notes riêng, và có test kiểm mỗi ngôn ngữ ở đây đều nằm trong danh sách giao diện.

## Thêm ngôn ngữ / định dạng mới

- Thêm ngôn ngữ: chạy `cargo xtask i18n add` để sinh entry đầy đủ field; compiler sẽ hỏi từng field chưa điền vì không field nào optional ([lib.rs:10-11](../../../crates/lang/src/lib.rs#L10-L11)).
- Cách menu đặt phím truy cập của một ngôn ngữ là một field tường minh trong entry: gạch chân một chữ trong từ, hoặc viết sau chữ trong ngoặc như menu hệ thống của các hệ chữ Hán/Nhật/Hàn/Thái ([lib.rs:21-29](../../../crates/lang/src/lib.rs#L21-L29)).
- Cách đếm số nhiều cũng là field tường minh (`Plural`), vì thông điệp đếm (`tn!`) cần đúng dạng số của từng ngôn ngữ ([lib.rs:31-36](../../../crates/lang/src/lib.rs#L31-L36)).
- Thêm định dạng đọc mới: thêm module vào danh sách `pub mod` của `arke-formats` và để `arke-core` re-export lại ([lib.rs:23-33](../../../crates/formats/src/lib.rs#L23-L33)); parser chỉ nhận byte được đưa cho, không tự chạm đĩa.

## Ranh giới chung

- Ba crate này không phụ thuộc crate Arke nào ([architecture.md:11-13](../../../docs/architecture.md#L11-L13)) và chiều phụ thuộc chỉ đi xuống — đừng thêm dependency ngược vào chúng.
- Muốn app biết thêm định dạng/ngôn ngữ mới thì sửa đúng crate lá này rồi để tầng trên re-export/dùng; đừng chép parser vào `arke-core` hay app.
- Cấm sửa `CHANGELOG.md` cho việc của fork (quy ước trong `AGENTS.md` ở gốc repo); ghi chú phát hành fork có đường riêng trong [fork-features](fork-features.md).
- [formats/src/lib.rs:12-21](../../../crates/formats/src/lib.rs#L12-L21) — test của `arke-formats` được phép unwrap/panic để dừng ngay tại lỗi đầu, cùng thói quen với các crate lá khác.
- Trong danh sách module của `arke-formats` còn có `epub`, `jxl`, `photo_header`, `raw` và `text_lines` ([lib.rs:23-33](../../../crates/formats/src/lib.rs#L23-L33)) — đầu đọc ảnh/phần xử lý dòng text tách riêng khỏi các parser tài liệu chính.
- [notes/src/lib.rs:50-53](../../../crates/notes/src/lib.rs#L50-L53) — `LANGS` của notes có test riêng kiểm mỗi ngôn ngữ ở đây đều nằm trong danh sách ngôn ngữ giao diện của `arke-lang`.
- [formats/src/lib.rs:27](../../../crates/formats/src/lib.rs#L27) — `jxl` là module riêng không công khai trong `arke-formats`, khác các module parser còn lại đều `pub`.
- [content.rs:14-16](../../../crates/core/src/content.rs#L14-L16) — text của Office cho tìm nội dung đi qua `office::search_text` của crate này (core re-export), nên tìm trong tài liệu và xem trước tài liệu dùng chung một parser.
