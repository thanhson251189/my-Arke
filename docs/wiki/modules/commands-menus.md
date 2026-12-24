# Lệnh, bố cục menu và khay hệ thống

Một danh sách lệnh duy nhất cho cả command palette (Ctrl+Shift+P) lẫn trình sửa phím tắt trong Settings ([commands.rs:1-2](../../../crates/app/src/commands.rs#L1-L2)). Mỗi lệnh = một action đã tồn tại + tên (khoá locale) + nơi binds + phím mặc định.

## File chính

- [commands.rs:4-6](../../../crates/app/src/commands.rs#L4-L6) — phím mặc định vẫn bind nơi action khai báo (`explorer.rs`, `workspace.rs`…); có test đối chiếu danh sách này với bind thật.
- [commands.rs:8-11](../../../crates/app/src/commands.rs#L8-L11) — `Settings::shortcuts` chỉ lưu phần bị đổi; khi đổi phím, key map dựng lại: bỏ bind mặc định của lệnh bị đổi rồi bind phím mới đúng nơi cũ. Phím của ô text bind sâu hơn mọi lệnh nên vẫn hoạt động bất kể gán gì.
- [commands.rs:23-34](../../../crates/app/src/commands.rs#L23-L34) — các bối cảnh bind (`Workspace`, `Explorer`, trang phủ tab, `FileList`) quyết định lệnh được bind ở đâu.
- [palette.rs:1-6](../../../crates/app/src/palette.rs#L1-L6) — Ctrl+T "go to": ứng viên là thư mục gần đây, vị trí đã biết và tab đang mở, fuzzy theo path; **không chạm filesystem**, đường dẫn lạ thì điều hướng tự xử lý.
- [palette.rs:8-9](../../../crates/app/src/palette.rs#L8-L9) — Enter mở tab mới (hoặc chuyển tới tab đã mở), Shift+Enter tách pane, Esc đóng.
- [palette.rs:11-15](../../../crates/app/src/palette.rs#L11-L15) — palette vị trí phân biệt với ô tìm: tìm tệp (kể cả "this PC") là việc của search box, ở đây chỉ có địa điểm; gõ `>` (Ctrl+Shift+P) chuyển sang tìm lệnh.
- [menu_layout.rs:11-15](../../../crates/app/src/menu_layout.rs#L11-L15) — thứ tự hàng của menu ngữ cảnh lưu trong `Settings::menu_layout` dưới dạng token: khoá entry, `icon:<key>`, `-` cho kẻ phân cách, `pin:<key>` cho lệnh của chương trình khác.
- [menu_layout.rs:17-22](../../../crates/app/src/menu_layout.rs#L17-L22) — **một thứ tự duy nhất cho mọi menu** (file, thư mục, nền trống…): mỗi menu chỉ có vài hàng trong đó, hàng phân cách nào không kẹp hàng nào của menu thì bị bỏ, và không có kẻ ở hai đầu; chỗ ngồi tính một lần khi setting đổi chứ không tính theo từng menu.
- [tray.rs:1](../../../crates/app/src/tray.rs#L1) — icon khay và menu của nó; chỉ tồn tại khi đang residency để gọi Arke lại khi đã đóng hết cửa sổ, `ARKE_NO_TRAY` tắt hẳn cho test tự động ([tray.rs:12-14](../../../crates/app/src/tray.rs#L12-L14)).
- [global_hotkey.rs:1-4](../../../crates/app/src/global_hotkey.rs#L1-L4) — một phím toàn hệ thống "đưa Arke ra trước và tìm this PC": không bind mặc định, ghi phím xong đăng ký với hệ điều hành; module này giữ đăng ký khớp setting và nhớ lý do đăng ký thất bại để hàng setting báo được ([global_hotkey.rs:6-9](../../../crates/app/src/global_hotkey.rs#L6-L9)).
- [global_hotkey.rs:22-23](../../../crates/app/src/global_hotkey.rs#L22-L23) — phím nằm trong `Settings::shortcuts` dưới id lệnh `global_search`, nhưng không bind trong key map vì không dành cho cửa sổ Arke.

## Ranh giới và luồng

- Module này *không* tự bind GPUI action cho từng view; action thuộc về view (`explorer.rs`, `workspace.rs`), còn ở đây là siêu dữ liệu để tìm, đổi phím và vẽ palette ([commands.rs:4-6](../../../crates/app/src/commands.rs#L4-L6)).
- Row fork thêm vào menu ngữ cảnh không nằm trong layout mặc định của upstream; fork chèn bằng `Explorer::insert_fork_menu` ([fork/menu.rs:1-2](../../../crates/app/src/fork/menu.rs#L1-L2)) — xem [fork-features](fork-features.md).
- `Settings::menu_layout` để trống khi menu vẫn như lúc dựng, nên menu kiểu đó vẽ y hệt code gốc ([menu_layout.rs:11-13](../../../crates/app/src/menu_layout.rs#L11-L13)).
- Token lạ (từ bản mới hơn, hoặc sửa tay) bị bỏ qua; entry không được nhắc tới chen ngay sau entry đứng trước trong layout mặc định, lệnh ghim chưa được đặt chỗ nằm ngay trên "More options" ([menu_layout.rs:12-15](../../../crates/app/src/menu_layout.rs#L12-L15)).

## Menu của chương trình khác và phím ghim

- [menu_names.rs:1-3](../../../crates/app/src/menu_names.rs#L1-L3) — tên tệp trong nhãn của mục chương trình khác (`Add to "report.zip"`) bị cắt ra, để một hàng là hàng như nhau với mọi tệp, và để phần lưu trên đĩa **không chứa tên tệp/thư mục của người dùng**.
- [menu_rows.rs:1-4](../../../crates/app/src/menu_rows.rs#L1-L4) — ảnh nhớ menu của chương trình khác theo từng *kind* (`.zip`, thư mục, nền trống): menu mở ngay bằng bản nhớ rồi hàng thật thay dần (`explorer/menu/recall.rs`).
- [menu_rows.rs:6-11](../../../crates/app/src/menu_rows.rs#L6-L11) — thứ giữ lại của một mục là chữ nó nói, icon và phím truy cập của nó (tên tệp đã cắt ở trên); mục không quay lại thì quên ngay, chỉ một con số từ text của nó ở lại một lúc để nhận ra nó đến/đi; trần theo số kind, số hàng và bytes icon, trên đĩa khoảng 1 MB tối đa.
- [menu_pin_looks.rs:1-5](../../../crates/app/src/menu_pin_looks.rs#L1-L5) — icon và hình dạng (cả submenu hay một hàng) của lệnh Windows đã ghim cũng lưu đĩa, nên menu đầu tiên sau khi mở Arke đã có icon (#278); chỉ ghi khi thật sự đổi, sau một lúc, trên luồng riêng.
- [menu_order.rs:1-3](../../../crates/app/src/menu_order.rs#L1-L3) — thứ tự kéo-thả của Arke ≤ 0.13 giờ chỉ được đọc để dựng layout tương đương khi nâng `Settings` (version 3, `menu_layout::from_old_order`); khoá lạ bị bỏ qua, entry không được nhắc giữ đúng chỗ mặc định ([menu_order.rs:5-7](../../../crates/app/src/menu_order.rs#L5-L7)).
- [global_hotkey.rs:25-32](../../../crates/app/src/global_hotkey.rs#L25-L32) — phần đăng ký với hệ thống đứng sau trait `Backend` (`SystemBackend` thật, fake trong test); giá trị trả về giữ phím khi chưa drop.
- [tray.rs:26-32](../../../crates/app/src/tray.rs#L26-L32) — icon khay thêm/gỡ theo setting ngay khi settings đổi, và vì chạy ở mỗi lần lưu setting nên trạng thái không đổi thì không làm gì, không log gì.

## Quy ước riêng

- Thêm lệnh mới: khai báo action ở view sở hữu nó, thêm một dòng vào danh sách ở đây kèm locale key và ngữ cảnh bind; test nguồn sẽ bắt nếu lệch.
- [tray.rs:15-25](../../../crates/app/src/tray.rs#L15-L25) — `install_tray` nhận `(cx, services, store)`, thoát sớm khi có `ARKE_NO_TRAY`, và im lặng bỏ qua khi nền tảng không cho tạo icon khay.
- Menu/layout lưu trên đĩa không được chứa tên tệp/thư mục của người dùng (token chỉ là khoá hàng), vì layout được chia sẻ qua export/backup setting.
