# Explorer — một tab duyệt tệp

`Explorer` là nội dung của một pane: toolbar (back/forward/up/refresh, path bar, filter box), sidebar của riêng nó, danh sách tệp ảo hoá (hoặc kết quả tìm thư mục con) và status bar; dải tab nằm ở [workspace](workspace.md) ([explorer.rs:5-7](../../../crates/app/src/explorer.rs#L5-L7)). Mỗi tab có một hay hai `Explorer`, mỗi cái mang `DirService`, history và filter riêng.

## File chính

- [explorer.rs:18-21](../../../crates/app/src/explorer.rs#L18-L21) — các kiểu `arke-core` mà pane thật sự dùng (`DirModel`, `DirService`, `SearchService`, `Selection`, `SortSpec`, `TypeAhead`).
- [explorer.rs:27-28](../../../crates/app/src/explorer.rs#L27-L28) — `mod menu` được mở rộng lên `pub(crate)` cho `fork::menu` (điểm nối fork, xem [fork-features](fork-features.md)).
- [view.rs:5-12](../../../crates/app/src/explorer/view.rs#L5-L12) — bố cục vẽ: top bar trên khung (trong suốt), "paper" cho danh sách; chỉ được dùng token `theme`.
- [ops.rs:5-10](../../../crates/app/src/explorer/ops.rs#L5-L10) — copy/cut/paste/delete/rename/new folder; luồng UI chỉ quyết định, việc thật chạy nền qua `Shell`, danh sách cập nhật qua watcher (từ 0.15.2 tách các phần con vào `ops/clipboard.rs`, `ops/rename.rs`, `ops/create.rs`, `ops/undo.rs`).
- [typing.rs:5-15](../../../crates/app/src/explorer/typing.rs#L5-L15) — gõ phím nhảy mục và nhập IME cho cả thư mục lẫn Thùng rác (thay `list_ime.rs` cũ).
- [preview.rs:5-14](../../../crates/app/src/explorer/preview.rs#L5-L14) — pane xem trước và Quick Look: ảnh giải mã nền tối đa 1600 px cạnh dài; text/code 64 KB đầu với dò encoding; markdown parse kiểu GitHub.
- [preview.rs:15-22](../../../crates/app/src/explorer/preview.rs#L15-L22) — PDF do Windows render, SVG bằng renderer của GPUI (resvg), `.gz` đơn lẻ chỉ đọc header + 64 KB đầu.
- [preview.rs:23-33](../../../crates/app/src/explorer/preview.rs#L23-L33) — archive liệt kê nội dung không giải nén; Office Open XML tự parse (Word/Excel/PowerPoint) không qua handler bên thứ ba.
- [photos.rs:5-15](../../../crates/app/src/explorer/photos.rs#L5-L15) — tường ảnh masonry: cột điền trái→phải không crop, kích thước theo header ảnh đọc nền (chưa đọc giữ chỗ 4:3), thanh timeline theo tháng/năm.
- [folder_views.rs:5-14](../../../crates/app/src/folder_views.rs#L5-L14) — trí nhớ view theo thư mục (mode, cỡ icon, sort, grouping, cột Details); từ 0.15.0 mặc định chỉ áp cho chính thư mục đó trừ khi bật "Also apply to subfolders".
- [prefs.rs:5-9](../../../crates/app/src/prefs.rs#L5-L9) — tuỳ chọn hiển thị toàn app kiểu theme: ngày ngắn/dài, cột hiển thị + rộng cột + thứ tự, độ rộng preview pane kéo tay.
- `crates/app/src/explorer/` còn có các thư mục con `menu/`, `preview/`, `photos/`, `view/`, `ops/`, `dnd/`, `tagging/` và khoảng 60 file lẻ theo việc (điều hướng, chọn lọc, kéo-thả, tìm kiếm, cột, nhóm, tip khi rê chuột, dấu Git/SVN và overlay…); xem danh sách `mod` trong `explorer.rs`.
- [tags.rs:5-10](../../../crates/app/src/tags.rs#L5-L10) & [tagging.rs:5-10](../../../crates/app/src/explorer/tagging.rs#L5-L10) — gắn nhãn màu cho file/thư mục (`%APPDATA%\Arke\tags.jsonl` đọc/ghi nền) và menu con [menu/tags.rs:5-10](../../../crates/app/src/explorer/menu/tags.rs#L5-L10).
- [version_marks.rs:5-10](../../../crates/app/src/explorer/version_marks.rs#L5-L10) & [program_marks.rs:5-10](../../../crates/app/src/explorer/program_marks.rs#L5-L10) — dấu trạng thái Git/Subversion và overlay từ chương trình ngoài (đọc nền, `overlay_host.rs`).
- [hover_info.rs:5-8](../../../crates/app/src/explorer/hover_info.rs#L5-L8) — tip chi tiết dưới con trỏ khi rê lên mục (loại, kích thước, ngày, nhãn, tên đầy đủ nếu bị cắt).
- [menu/submenus.rs:5-7](../../../crates/app/src/explorer/menu/submenus.rs#L5-L7) — dựng các submenu nhóm do người dùng tự đặt trong Settings › Context menu › Customize menu order.
- [global_search.rs:5-12](../../../crates/app/src/global_search.rs#L5-L12) — phía app của tìm toàn máy: chỉ bật khi setting cho phép, index ổ cứng cục bộ vào `%LOCALAPPDATA%\Arke\index.bin`, đi nền độ ưu tiên I/O thấp nhất.

## Ranh giới và luồng

- **Không I/O trong file này:** code ở đây chạy trên luồng UI và không được chạm hệ thống tệp hay Shell; liệt kê đi qua `DirService`, tìm kiếm qua `SearchService`, gọi Shell chạy luồng nền, kết quả về qua kênh `flume` rồi xử lý trong `handle_event` ([explorer.rs:9-11](../../../crates/app/src/explorer.rs#L9-L11)).
- Op trên tệp xong thì danh sách tự cập nhật qua watcher, lựa chọn được bám theo *tên* nên mục mới xuất hiện sẽ được chọn đúng ([ops.rs:7-10](../../../crates/app/src/explorer/ops.rs#L7-L10)).
- `Fs` có guard bắt lỗi ngay tại chỗ: sau `mark_ui_thread`, mọi call `Fs` trên luồng UI panic ([fs.rs:5-10](../../../crates/core/src/fs.rs#L5-L10)) — chi tiết ở [core-directory-model](core-directory-model.md).
- Muốn biết một đường dẫn có thuộc đĩa hay không thì hỏi `arke_core::site`, không tự so prefix ([site.rs:11-14](../../../crates/core/src/site.rs#L11-L14)).
- Menu ngữ cảnh vẽ bằng GPUI ngay frame vừa nhấn chuột phải, không chờ hệ điều hành; phần menu của chương trình khác đọc trong tiến trình host riêng — xem [platform-glue](platform-glue.md).
- Tường ảnh chỉ vẽ phần trên màn hình bằng `uniform_list` của các dải mỏng ([photos.rs:16-19](../../../crates/app/src/explorer/photos.rs#L16-L19)).

## Kéo-thả và điểm nối fork

- [dnd.rs:11-18](../../../crates/app/src/explorer/dnd.rs#L11-L18) — mọi chỗ nhận kéo-thả đi qua cùng một chính sách drop (`drop_policy`): nơi nhận tự mô tả (`DropPlace` qua `TakesDrops::drop_target`), module này hỏi `policy::decide` ở mỗi lần di chuyển và lúc thả (có nhận không, highlight, dòng của thẻ kéo, con trỏ, đếm lò xo); chuyển tệp thật chạy `IFileOperation` ở luồng nền.
- Điểm nối fork trong pane nằm ở các field dialog và chỗ mở rộng quyền truy cập nội bộ — [explorer.rs:425-427](../../../crates/app/src/explorer.rs#L425-L427) và [view.rs:212-214](../../../crates/app/src/explorer/view.rs#L212-L214) là hai ví dụ nhìn thấy được trong nguồn; danh sách đầy đủ ở [fork-features](fork-features.md).
- Test cho dialog và menu fork nằm ở `crates/app/src/tests/` (`context_menu.rs`, `keyboard_reach.rs`) — [MY_CHANGES.md:74-76](../../../MY_CHANGES.md#L74-L76) liệt kê các test `copy_by_list_by_keyboard`, `fork_copy_by_list_selects_and_copies_matched_files`, `fork_dialogs_own_the_keyboard`, `fork_dialogs_close_on_paste_after_pane_moved` và `fork_menu_stays_top_level_when_copy_path_is_grouped_or_hidden`.

## Quy ước riêng

- Màu và kích thước chỉ lấy từ token `theme` ([view.rs:12](../../../crates/app/src/explorer/view.rs#L12)); có test nguồn cưỡng chế như [tooling-and-release](tooling-and-release.md) mô tả.
- Mọi thao tác chạm tệp đều rời luồng UI; thêm việc mới vào đây phải tự hỏi "có đọc/ghi đĩa không" trước khi viết.
- Tính năng fork thêm vào pane này phải nằm trong `crate::fork::*` và chỉ nối bằng các điểm `// FORK(...)` nhỏ — xem [fork-features](fork-features.md).
- [explorer.rs:35-38](../../../crates/app/src/explorer.rs#L35-L38) — cây file con của pane khai ngay đầu `explorer.rs` (`ahead`, `asked_sizes`, `bar_layout`, `bin_ask`…), là mục lục nhanh nhất để tìm việc trước khi grep.
