# Explorer — một tab duyệt tệp

`Explorer` là nội dung của một pane: toolbar, sidebar của riêng nó, danh sách tệp ảo hoá (hoặc kết quả tìm thư mục con) và status bar; dải tab nằm ở [workspace](workspace.md) ([explorer.rs:1-7](../../../crates/app/src/explorer.rs#L1-L7)). Mỗi tab có một hay hai `Explorer`, mỗi cái mang `DirService`, history và filter riêng.

## File chính

- [explorer.rs:1072](../../../crates/app/src/explorer.rs#L1072) — khai báo `struct Explorer`; [explorer.rs:435-442](../../../crates/app/src/explorer.rs#L435-L442) — `Services`: bộ ba `fs` / `shell` / `remotes` được clone và trao cho nơi cần dùng.
- [explorer.rs:14-17](../../../crates/app/src/explorer.rs#L14-L17) — các kiểu `arke-core` mà pane thật sự dùng (`DirModel`, `DirService`, `SearchService`, `Selection`, `SortSpec`, `TypeAhead`).
- [explorer.rs:23-70](../../../crates/app/src/explorer.rs#L23-L70) — cây module con; đây là danh sách chính xác để biết việc gì nằm ở file nào.
- [view.rs:1-7](../../../crates/app/src/explorer/view.rs#L1-L7) — bố cục vẽ: top bar trên khung, "paper" cho danh sách.
- [ops.rs:1-4](../../../crates/app/src/explorer/ops.rs#L1-L4) — copy/cut/paste/delete/rename/new folder (file lớn nhất module, 5058 dòng).
- [menu.rs:1-3](../../../crates/app/src/explorer/menu.rs#L1-L3) + [menu/build.rs](../../../crates/app/src/explorer/menu/build.rs) — menu ngữ cảnh vẽ bằng GPUI ngay frame vừa nhấn chuột phải, không chờ hệ điều hành.
- [selection.rs:1-2](../../../crates/app/src/explorer/selection.rs#L1-L2) — chọn bằng phím/con trỏ, view mode, mở mục.
- [dnd.rs:1-3](../../../crates/app/src/explorer/dnd.rs#L1-L3), [drop_policy.rs:43-44](../../../crates/app/src/explorer.rs#L43-L44) — một chính sách drop duy nhất cho mọi chỗ nhận kéo-thả.
- [preview.rs:1-15](../../../crates/app/src/explorer/preview.rs#L1-L15) — pane xem trước và Quick Look: ảnh, text/markdown, PDF, SVG.
- [photos.rs:1-15](../../../crates/app/src/explorer/photos.rs#L1-L15) — tường ảnh masonry kèm thanh timeline.
- [path_bar.rs:1-2](../../../crates/app/src/explorer/path_bar.rs#L1-L2), [columns.rs:1-2](../../../crates/app/src/explorer/columns.rs#L1-L2), [search.rs:1-3](../../../crates/app/src/explorer/search.rs#L1-L3) — breadcrumb/cột Finder/ô tìm kiếm.
- [prefs.rs:1-2](../../../crates/app/src/prefs.rs#L1-L2) — tuỳ chọn hiển thị theo thư mục (cột, rộng cột, kiểu ngày).

## Ranh giới và luồng

- **Không I/O trong file này:** code ở đây chạy trên luồng UI và không được chạm hệ thống tệp hay Shell; liệt kê đi qua `DirService`, tìm kiếm qua `SearchService`, gọi Shell chạy luồng nền, kết quả về qua kênh `flume` rồi xử lý trong `handle_event` ([explorer.rs:1-7](../../../crates/app/src/explorer.rs#L1-L7)).
- `Fs` có guard bắt lỗi ngay tại chỗ: sau `mark_ui_thread`, mọi call `Fs` trên luồng UI panic ([fs.rs:1-6](../../../crates/core/src/fs.rs#L1-L6)).
- Muốn biết một đường dẫn có thuộc đĩa hay không thì hỏi `arke_core::site`, không tự so prefix ([site.rs:1-32](../../../crates/core/src/site.rs#L1-L32)).
- Thư mục nào cũng là một `Site`: đĩa, máy chủ/điện thoại, hay bên trong archive — pane không tự phân biệt, `RoutingFs` lo ([routing.rs:1-7](../../../crates/remote/src/routing.rs#L1-L7)).
- Vẽ chỉ đọc state: `render` không gọi hệ thống, không ghi file, không dựng bản sao state để so với frame trước; muốn biết đã đổi thì so revision counter ([docs/architecture.md:118-124](../../../docs/architecture.md#L118-L124)).

## Quy ước riêng

- Chỉ dùng token của `theme`; test `ui_code_uses_theme_tokens` chặn màu/kính thước literal ngoài `theme.rs` ([view.rs:6-7](../../../crates/app/src/explorer/view.rs#L6-L7)).
- Danh sách dài dùng `Arc<[T]>`/`Rc<[T]>` hay borrow, không clone mỗi frame ([docs/architecture.md](../../../docs/architecture.md) phần Rendering).
- Hành vi mới của fork nối vào đây qua dấu `// FORK(...)` — xem [fork-features.md](fork-features.md).
