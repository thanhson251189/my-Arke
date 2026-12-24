# Lệnh, bố cục menu và khay hệ thống

Một danh sách lệnh duy nhất cho cả command palette (Ctrl+Shift+P) lẫn trình sửa phím tắt trong Settings ([commands.rs:1-11](../../../crates/app/src/commands.rs#L1-L11)). Mỗi lệnh = một action đã tồn tại + tên (khoá locale) + nơi binds + phím mặc định.

## File chính

- [commands.rs:23-34](../../../crates/app/src/commands.rs#L23-L34) — các bối cảnh bind (`Workspace`, `Explorer`, `FileList`, tab stops) quyết định lệnh được bind ở đâu.
- [commands.rs:4-6](../../../crates/app/src/commands.rs#L4-L6) — phím mặc định vẫn bind nơi action khai báo (`explorer.rs`, `workspace.rs`); có test đối chiếu danh sách này với bind thật, và `Settings::shortcuts` chỉ lưu cái bị đổi.
- [menu_layout.rs:1-12](../../../crates/app/src/menu_layout.rs#L1-L12) — thứ tự hàng của menu ngữ cảnh, lưu trong `Settings::menu_layout` dưới dạng token: khoá entry, `icon:<key>`, `-` cho kẻ phân cách, `pin:<key>` cho lệnh của chương trình khác (`Settings::menu_pinned`).
- [menu_layout.rs:4-7](../../../crates/app/src/menu_layout.rs#L4-L7) — **một thứ tự duy nhất cho mọi menu** (file, thư mục, nền trống…): mỗi menu chỉ có vài hàng trong đó, hàng phân cách nào không kẹp hàng nào của menu thì bị bỏ, và không có kẻ ở hai đầu.
- [menu_order.rs:1-5](../../../crates/app/src/menu_order.rs#L1-L5) — thứ tự kiểu kéo-thả của Arke ≤0.13, giờ chỉ đọc để dựng layout tương đương khi nâng `Settings` (version 3, `menu_layout::from_old_order`).
- [menu_rows.rs:1-11](../../../crates/app/src/menu_rows.rs#L1-L11) — ảnh nhớ menu của chương trình khác theo từng *kind* (`.zip`, thư mục, nền trống): menu mở ngay bằng bản nhớ rồi hàng thật thay dần (`explorer/menu/recall.rs`), có trần `KINDS`/`ROWS`/`PICTURES`.
- [menu_names.rs:1-4](../../../crates/app/src/menu_names.rs#L1-L4) — cắt tên tệp khỏi nhãn (`Add to "report.zip"`) để một hàng là hàng như nhau với mọi tệp, và để phần lưu trên đĩa **không chứa tên tệp/thư mục của người dùng**.
- [menu_pin_looks.rs:1-5](../../../crates/app/src/menu_pin_looks.rs#L1-L5) — icon và hình dạng của hàng ghim cũng lưu đĩa, nên menu đầu tiên sau khi bật Arke đã có icon (#278); chỉ ghi khi thực sự đổi, trên luồng riêng.
- [tray.rs:1](../../../crates/app/src/tray.rs#L1), [tray.rs:11-12](../../../crates/app/src/tray.rs#L11-L12) — icon khay chỉ tồn tại khi đang residency, để gọi Arke lại khi đã đóng hết cửa sổ.
- [palette.rs:1-12](../../../crates/app/src/palette.rs#L1-L12) — Ctrl+T "go to": ứng viên là thư mục gần đây, vị trí đã biết và tab đang mở, fuzzy theo path; **không chạm filesystem**, Enter mở tab, Shift+Enter tách pane.

## Ranh giới và luồng

- Module này *không* tự bind GPUI action cho từng view; action thuộc về view, còn ở đây là siêu dữ liệu để tìm, đổi phím và vẽ palette.
- Palette vị trí phân biệt với ô tìm: tìm tệp (kể cả "this PC") là việc của search box (`explorer/scope.rs`), ở đây chỉ có địa điểm ([palette.rs:10-12](../../../crates/app/src/palette.rs#L10-L12)).
- Row fork thêm vào menu ngữ cảnh không nằm trong layout mặc định của upstream; fork chèn bằng `Explorer::insert_fork_menu` ([fork/menu.rs:68](../../../crates/app/src/fork/menu.rs#L68), gọi tại [explorer/menu/build.rs:312](../../../crates/app/src/explorer/menu/build.rs#L312)) — xem [fork-features.md](fork-features.md).
- Phím của ô text được bind *sâu hơn* mọi lệnh nên vẫn hoạt động bất kể gán gì ([commands.rs:10-11](../../../crates/app/src/commands.rs#L10-L11)).
- Khi phím tắt đổi, key map được dựng lại: bỏ bind mặc định của lệnh bị đổi rồi bind phím mới đúng nơi cũ ([commands.rs:8-9](../../../crates/app/src/commands.rs#L8-L9)).
- `Settings::menu_layout` để trống khi menu vẫn như lúc dựng, nên menu kiểu đó vẽ y hệt code gốc ([menu_layout.rs:11-12](../../../crates/app/src/menu_layout.rs#L11-L12)).
