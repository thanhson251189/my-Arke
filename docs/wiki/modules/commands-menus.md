# Lệnh, bố cục menu và khay hệ thống

Một danh sách lệnh duy nhất cho cả command palette (Ctrl+Shift+P) lẫn trình sửa phím tắt trong Settings ([commands.rs:5-6](../../../crates/app/src/commands.rs#L5-L6)). Mỗi lệnh = một action đã tồn tại + tên (khoá locale) + nơi binds + phím mặc định.

## File chính

- [commands.rs:8-10](../../../crates/app/src/commands.rs#L8-L10) — phím mặc định vẫn bind nơi action khai báo (`explorer.rs`, `workspace.rs`…); có test đối chiếu danh sách này với bind thật.
- [commands.rs:12-15](../../../crates/app/src/commands.rs#L12-L15) — `Settings::shortcuts` chỉ lưu phần bị đổi; khi đổi phím, key map dựng lại: bỏ bind mặc định của lệnh bị đổi rồi bind phím mới đúng nơi cũ. Phím của ô text bind sâu hơn mọi lệnh nên vẫn hoạt động bất kể gán gì.
- [commands.rs:28-39](../../../crates/app/src/commands.rs#L28-L39) — các bối cảnh bind (`Workspace`, `Explorer`, trang phủ tab, `FileList`) quyết định lệnh được bind ở đâu.
- [palette.rs:5-10](../../../crates/app/src/palette.rs#L5-L10) — Ctrl+T "go to": ứng viên là thư mục gần đây, vị trí đã biết và tab đang mở, fuzzy theo path; **không chạm filesystem**, đường dẫn lạ thì điều hướng tự xử lý.
- [palette.rs:12-13](../../../crates/app/src/palette.rs#L12-L13) — Enter mở tab mới (hoặc chuyển tới tab đã mở), Shift+Enter tách pane, Esc đóng.
- [palette.rs:15-19](../../../crates/app/src/palette.rs#L15-L19) — palette vị trí phân biệt với ô tìm: tìm tệp (kể cả "this PC") là việc của search box, ở đây chỉ có địa điểm; gõ `>` (Ctrl+Shift+P) chuyển sang tìm lệnh.
- [menu_layout.rs:13-24](../../../crates/app/src/menu_layout.rs#L13-L24) — thứ tự hàng của menu ngữ cảnh lưu trong `Settings::menu_layout` dưới dạng token: khoá entry, `icon:<key>` (mọi lệnh 1 cú nhấp có icon đều đặt lên hàng icon được), `-` cho kẻ phân cách, `pin:<key>` cho lệnh của chương trình khác.
- [menu_entries.rs:5-14](../../../crates/app/src/menu_entries.rs#L5-L14) — bảng khai báo duy nhất cho các entry và lệnh menu ngữ cảnh (`ENTRY_DEFS`, `command_def` sinh bằng macro).
- [menu_layout.rs:26-35](../../../crates/app/src/menu_layout.rs#L26-L35) & [custom_commands.rs:5-13](../../../crates/app/src/custom_commands.rs#L5-L13) — hỗ trợ lệnh tuỳ chỉnh (`cmd:<id>`) và submenu nhóm tự đặt (`group:<id>:<name>` ... `/group`).
- [menu_layout.rs:37-42](../../../crates/app/src/menu_layout.rs#L37-L42) — **một thứ tự duy nhất cho mọi menu** (file, thư mục, nền trống…): mỗi menu chỉ có vài hàng trong đó, hàng phân cách nào không kẹp hàng nào của menu thì bị bỏ, và không có kẻ ở hai đầu; chỗ ngồi tính một lần khi setting đổi chứ không tính theo từng menu.
- [tray.rs:5](../../../crates/app/src/tray.rs#L5) — icon khay và menu của nó; chỉ tồn tại khi đang residency để gọi Arke lại khi đã đóng hết cửa sổ, `ARKE_NO_TRAY` tắt hẳn cho test tự động ([tray.rs:32-34](../../../crates/app/src/tray.rs#L32-L34)).
- [global_hotkey.rs:5-8](../../../crates/app/src/global_hotkey.rs#L5-L8) — một phím toàn hệ thống "đưa Arke ra trước và tìm this PC": không bind mặc định, ghi phím xong đăng ký với hệ điều hành; module này giữ đăng ký khớp setting và nhớ lý do đăng ký thất bại để hàng setting báo được ([global_hotkey.rs:10-13](../../../crates/app/src/global_hotkey.rs#L10-L13)).
- [global_hotkey.rs:26-27](../../../crates/app/src/global_hotkey.rs#L26-L27) — phím nằm trong `Settings::shortcuts` dưới id lệnh `global_search`, nhưng không bind trong key map vì không dành cho cửa sổ Arke.

## Ranh giới và luồng

- Module này *không* tự bind GPUI action cho từng view; action thuộc về view (`explorer.rs`, `workspace.rs`), còn ở đây là siêu dữ liệu để tìm, đổi phím và vẽ palette ([commands.rs:8-10](../../../crates/app/src/commands.rs#L8-L10)).
- Row fork thêm vào menu ngữ cảnh không nằm trong layout mặc định của upstream; fork chèn `"Name & list ›"` bằng `Explorer::insert_fork_menu` **sau** `as_set` để không bị kéo vào group chứa `copy_path` ([fork/menu.rs:5-6](../../../crates/app/src/fork/menu.rs#L5-L6)) — xem [fork-features](fork-features.md).
- `Settings::menu_layout` để trống khi menu vẫn như lúc dựng, nên menu kiểu đó vẽ y hệt code gốc ([menu_layout.rs:18-19](../../../crates/app/src/menu_layout.rs#L18-L19)).
- Token lạ (từ bản mới hơn, hoặc sửa tay) bị bỏ qua; entry không được nhắc tới chen ngay sau entry đứng trước trong layout mặc định, lệnh ghim chưa được đặt chỗ nằm ngay trên "More options" ([menu_layout.rs:19-22](../../../crates/app/src/menu_layout.rs#L19-L22)).

## Menu của chương trình khác và phím ghim

- [menu_names.rs:5-7](../../../crates/app/src/menu_names.rs#L5-L7) — tên tệp trong nhãn của mục chương trình khác (`Add to "report.zip"`) bị cắt ra, để một hàng là hàng như nhau với mọi tệp, và để phần lưu trên đĩa **không chứa tên tệp/thư mục của người dùng**.
- [menu_rows.rs:5-8](../../../crates/app/src/menu_rows.rs#L5-L8) — ảnh nhớ menu của chương trình khác theo từng *kind* (`.zip`, thư mục, nền trống): menu mở ngay bằng bản nhớ rồi hàng thật thay dần (`explorer/menu/recall.rs`).
- [menu_rows.rs:10-15](../../../crates/app/src/menu_rows.rs#L10-L15) — thứ giữ lại của một mục là chữ nó nói, icon và phím truy cập của nó (tên tệp đã cắt ở trên); mục không quay lại thì quên ngay, chỉ một con số từ text của nó ở lại một lúc để nhận ra nó đến/đi; trần theo số kind, số hàng và bytes icon, trên đĩa khoảng 1 MB tối đa.
- [menu_pin_looks.rs:5-9](../../../crates/app/src/menu_pin_looks.rs#L5-L9) — icon và hình dạng (cả submenu hay một hàng) của lệnh Windows đã ghim cũng lưu đĩa, nên menu đầu tiên sau khi mở Arke đã có icon (#278); chỉ ghi khi thật sự đổi, sau một lúc, trên luồng riêng.
- [menu_order.rs:5-7](../../../crates/app/src/menu_order.rs#L5-L7) — thứ tự kéo-thả của Arke ≤ 0.13 giờ chỉ được đọc để dựng layout tương đương khi nâng `Settings` (version 3, `menu_layout::from_old_order`); khoá lạ bị bỏ qua, entry không được nhắc giữ đúng chỗ mặc định ([menu_order.rs:9-11](../../../crates/app/src/menu_order.rs#L9-L11)).
- [global_hotkey.rs:29-36](../../../crates/app/src/global_hotkey.rs#L29-L36) — phần đăng ký với hệ thống đứng sau trait `Backend` (`SystemBackend` thật, fake trong test); giá trị trả về giữ phím khi chưa drop.
- [tray.rs:46-52](../../../crates/app/src/tray.rs#L46-L52) — icon khay thêm/gỡ theo setting ngay khi settings đổi, và vì chạy ở mỗi lần lưu setting nên trạng thái không đổi thì không làm gì, không log gì.

## Quy ước riêng

- Thêm lệnh mới: khai báo action ở view sở hữu nó, thêm một dòng vào danh sách ở đây kèm locale key và ngữ cảnh bind; test nguồn sẽ bắt nếu lệch.
- [tray.rs:35-45](../../../crates/app/src/tray.rs#L35-L45) — `install_tray` nhận `(cx, services, store)`, thoát sớm khi có `ARKE_NO_TRAY`, và im lặng bỏ qua khi nền tảng không cho tạo icon khay.
- Menu/layout lưu trên đĩa không được chứa tên tệp/thư mục của người dùng (token chỉ là khoá hàng), vì layout được chia sẻ qua export/backup setting.
