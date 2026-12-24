# Explorer — một tab duyệt tệp

`Explorer` là nội dung của một pane: toolbar (back/forward/up/refresh, path bar, filter box), sidebar của riêng nó, danh sách tệp ảo hoá (hoặc kết quả tìm thư mục con) và status bar; dải tab nằm ở [workspace](workspace.md) ([explorer.rs:1-3](../../../crates/app/src/explorer.rs#L1-L3)). Mỗi tab có một hay hai `Explorer`, mỗi cái mang `DirService`, history và filter riêng.

## File chính

- [explorer.rs:14-17](../../../crates/app/src/explorer.rs#L14-L17) — các kiểu `arke-core` mà pane thật sự dùng (`DirModel`, `DirService`, `SearchService`, `Selection`, `SortSpec`, `TypeAhead`).
- [explorer.rs:23-24](../../../crates/app/src/explorer.rs#L23-L24) — `mod menu` được mở rộng lên `pub(crate)` cho `fork::menu` (điểm nối fork, xem [fork-features](fork-features.md)).
- [view.rs:1-8](../../../crates/app/src/explorer/view.rs#L1-L8) — bố cục vẽ: top bar trên khung (trong suốt), "paper" cho danh sách; chỉ được dùng token `theme`.
- [ops.rs:1-6](../../../crates/app/src/explorer/ops.rs#L1-L6) — copy/cut/paste/delete/rename/new folder; luồng UI chỉ quyết định, việc thật chạy nền qua `Shell`, danh sách cập nhật qua watcher.
- [preview.rs:1-10](../../../crates/app/src/explorer/preview.rs#L1-L10) — pane xem trước và Quick Look: ảnh giải mã nền tối đa 1600 px cạnh dài; text/code 64 KB đầu với dò encoding; markdown parse kiểu GitHub.
- [preview.rs:11-18](../../../crates/app/src/explorer/preview.rs#L11-L18) — PDF do Windows render, SVG bằng renderer của GPUI (resvg), `.gz` đơn lẻ chỉ đọc header + 64 KB đầu.
- [preview.rs:19-29](../../../crates/app/src/explorer/preview.rs#L19-L29) — archive liệt kê nội dung không giải nén; Office Open XML tự parse (Word/Excel/PowerPoint) không qua handler bên thứ ba.
- [photos.rs:1-11](../../../crates/app/src/explorer/photos.rs#L1-L11) — tường ảnh masonry: cột điền trái→phải không crop, kích thước theo header ảnh đọc nền (chưa đọc giữ chỗ 4:3), thanh timeline theo tháng/năm.
- [folder_views.rs:1-6](../../../crates/app/src/folder_views.rs#L1-L6) — trí nhớ view theo thư mục (mode, cỡ icon, sort, grouping, cột Details); thư mục chưa đặt lấy theo thư mục cha gần nhất đã đặt.
- [prefs.rs:1-5](../../../crates/app/src/prefs.rs#L1-L5) — tuỳ chọn hiển thị toàn app kiểu theme: ngày ngắn/dài, cột hiển thị + rộng cột + thứ tự, độ rộng preview pane kéo tay.
- `crates/app/src/explorer/` còn có các thư mục con `menu/`, `preview/`, `photos/`, `view/`, `ops/`, `dnd/` và khoảng 60 file lẻ theo việc (điều hướng, chọn lọc, kéo-thả, tìm kiếm, cột, nhóm…); muốn biết việc gì ở đâu thì đọc danh sách `mod` trong `explorer.rs`.
- [global_search.rs:1-8](../../../crates/app/src/global_search.rs#L1-L8) — phía app của tìm toàn máy: chỉ bật khi setting cho phép, index ổ cứng cục bộ vào `%LOCALAPPDATA%\Arke\index.bin`, đi nền độ ưu tiên I/O thấp nhất.

## Ranh giới và luồng

- **Không I/O trong file này:** code ở đây chạy trên luồng UI và không được chạm hệ thống tệp hay Shell; liệt kê đi qua `DirService`, tìm kiếm qua `SearchService`, gọi Shell chạy luồng nền, kết quả về qua kênh `flume` rồi xử lý trong `handle_event` ([explorer.rs:5-7](../../../crates/app/src/explorer.rs#L5-L7)).
- Op trên tệp xong thì danh sách tự cập nhật qua watcher, lựa chọn được bám theo *tên* nên mục mới xuất hiện sẽ được chọn đúng ([ops.rs:3-6](../../../crates/app/src/explorer/ops.rs#L3-L6)).
- `Fs` có guard bắt lỗi ngay tại chỗ: sau `mark_ui_thread`, mọi call `Fs` trên luồng UI panic ([fs.rs:1-6](../../../crates/core/src/fs.rs#L1-L6)) — chi tiết ở [core-directory-model](core-directory-model.md).
- Muốn biết một đường dẫn có thuộc đĩa hay không thì hỏi `arke_core::site`, không tự so prefix ([site.rs:7-10](../../../crates/core/src/site.rs#L7-L10)).
- Menu ngữ cảnh vẽ bằng GPUI ngay frame vừa nhấn chuột phải, không chờ hệ điều hành; phần menu của chương trình khác đọc trong tiến trình host riêng — xem [platform-glue](platform-glue.md).
- Tường ảnh chỉ vẽ phần trên màn hình bằng `uniform_list` của các dải mỏng ([photos.rs:12-15](../../../crates/app/src/explorer/photos.rs#L12-L15)).

## Kéo-thả và điểm nối fork

- [dnd.rs:7-14](../../../crates/app/src/explorer/dnd.rs#L7-L14) — mọi chỗ nhận kéo-thả đi qua cùng một chính sách drop (`drop_policy`): nơi nhận tự mô tả (`DropPlace` qua `TakesDrops::drop_target`), module này hỏi `policy::decide` ở mỗi lần di chuyển và lúc thả (có nhận không, highlight, dòng của thẻ kéo, con trỏ, đếm lò xo); chuyển tệp thật chạy `IFileOperation` ở luồng nền.
- Điểm nối fork trong pane nằm ở các field dialog và chỗ mở rộng quyền truy cập nội bộ — [explorer.rs:400-402](../../../crates/app/src/explorer.rs#L400-L402) và [view.rs:207-209](../../../crates/app/src/explorer/view.rs#L207-L209) là hai ví dụ nhìn thấy được trong nguồn; danh sách đầy đủ ở [fork-features](fork-features.md).
- Test cho dialog fork nằm ở `crates/app/src/tests/` (`context_menu.rs`, `keyboard_reach.rs`) — [MY_CHANGES.md:74-76](../../../MY_CHANGES.md#L74-L76) liệt kê các test `copy_by_list_by_keyboard`, `rename_by_list_by_keyboard`, `fork_dialogs_own_the_keyboard`.

## Quy ước riêng

- Màu và kích thước chỉ lấy từ token `theme` ([view.rs:8](../../../crates/app/src/explorer/view.rs#L8)); có test nguồn cưỡng chế như [tooling-and-release](tooling-and-release.md) mô tả.
- Mọi thao tác chạm tệp đều rời luồng UI; thêm việc mới vào đây phải tự hỏi "có đọc/ghi đĩa không" trước khi viết.
- Tính năng fork thêm vào pane này phải nằm trong `crate::fork::*` và chỉ nối bằng các điểm `// FORK(...)` nhỏ — xem [fork-features](fork-features.md).
- [explorer.rs:29-32](../../../crates/app/src/explorer.rs#L29-L32) — cây file con của pane khai ngay đầu `explorer.rs` (`ahead`, `asked_sizes`, `bar_layout`, `bin_ask`…), là mục lục nhanh nhất để tìm việc trước khi grep.
