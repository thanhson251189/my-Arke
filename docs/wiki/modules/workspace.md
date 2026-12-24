# Workspace — cửa sổ, tab và các trang

`Workspace` là gốc nhìn của cửa sổ: khung (title row + sidebar) rồi tới các pane của tab đang hoạt động. Cửa sổ vẽ như một khung với một tờ giấy duy nhất: sidebar và top bar nằm trên khung, danh sách tệp là tờ giấy duy nhất ([workspace.rs:1-4](../../../crates/app/src/workspace.rs#L1-L4)).

## File chính

- [workspace.rs:5-7](../../../crates/app/src/workspace.rs#L5-L7) — một tab có một hoặc hai pane (dual pane kiểu Arc); mỗi pane là một `Explorer` độc lập với directory service, history, filter riêng; chỉ tab đang hoạt động được vẽ, tab nền vẫn theo dõi thư mục.
- [workspace.rs:9](../../../crates/app/src/workspace.rs#L9) — Ctrl+T mở location palette (`palette.rs`): Enter mở tab mới, Shift+Enter tách pane.
- `crates/app/src/workspace/` chứa ~50 file cấu thành cửa sổ: `tabs.rs`/`tabstrip.rs` (dải tab), `panes.rs` (dual pane), `sidebar.rs` + `rail.rs` (sidebar và bản thu gọn Ctrl+B), `pages.rs` (Home/Settings/Thùng rác là trang của *một tab*), `settings_panel.rs` + thư mục `settings_panel/` (trang Settings), `menu_editor.rs` (Customize menu order), `restore.rs`/`saved.rs`/`session_save.rs` (khôi phục phiên và duyệt đồng bộ), `follow_rename.rs` (tab đi theo thư mục bị đổi tên).
- [home.rs:1-5](../../../crates/app/src/home.rs#L1-L5) — trang Home: favorites dạng card lớn, ổ đĩa kèm dung lượng, vị trí mạng, tệp gần đây (đọc shortcut Windows ở nền, không chạm target); từng phần tắt được trong Settings và phần đã tắt không đọc gì cả ([home.rs:7-9](../../../crates/app/src/home.rs#L7-L9)).
- [recycle_bin.rs:1-8](../../../crates/app/src/recycle_bin.rs#L1-L8) — trang Thùng rác riêng của Arke: mọi ổ đĩa, tên + vị trí gốc + ngày xoá + dung lượng; restore/xoá vĩnh viễn/restore all/empty đều chạy nền, xoá vĩnh viễn luôn hỏi trước bằng dialog của Arke.
- [recycle_bin.rs:10-13](../../../crates/app/src/recycle_bin.rs#L10-L13) — thùng lớn (chục nghìn mục) liệt kê theo lô: hiện ngay phần đọc được, phần còn lại sort dần vài lần/giây; chỉ Restore all và Empty chờ đủ danh sách.
- [shelf.rs:1-9](../../../crates/app/src/shelf.rs#L1-L9) — kệ (Shelf): gom tệp từ mọi nơi để copy/move cùng lúc; chỉ lưu đường dẫn, không copy cho tới khi có lệnh; mục đã mất giữ nguyên trạng "missing" tới khi xoá tay; lưu `%APPDATA%\Arke\shelf.json` nền, ghi gộp sau 400 ms ([shelf.rs:22-24](../../../crates/app/src/shelf.rs#L22-L24)).
- `workspace/properties` và các trang phụ trợ trong cùng thư mục: cửa sổ Properties riêng, trang Welcome/Update/What's new/Report problem/Uninstall.

## Ranh giới và luồng

- Mỗi pane là một `Explorer` **độc lập**, cả directory service, history và filter riêng ([workspace.rs:6-7](../../../crates/app/src/workspace.rs#L6-L7)); **chỉ tab đang hoạt động vẽ**, tab nền vẫn theo dõi thư mục ([workspace.rs:5-7](../../../crates/app/src/workspace.rs#L5-L7)).
- Workspace không tự mở hệ thống tệp: mọi I/O của tab đi qua `Explorer` và [platform-glue](platform-glue.md); danh sách ổ đĩa/icon/vị trí mạng lấy từ `Shell`.
- Home/Settings/Thùng rác là trang của một tab, sống riêng qua đổi tab và chỉ đóng khi tab rời đi; ô tìm của title row trên các trang này lọc theo trang qua `page_filter.rs` ([home.rs:17-19](../../../crates/app/src/home.rs#L17-L19), [recycle_bin.rs:21-23](../../../crates/app/src/recycle_bin.rs#L21-L23)).
- Phím tắt của cửa sổ khai báo ở đây và `workspace.rs`, nhưng danh sách lệnh để palette/tìm kiếm và sửa phím tập trung ở [commands-menus](commands-menus.md).
- Restore phiên chỉ có thể chạy sau khi đọc xong settings ([restore.rs:1-2](../../../crates/app/src/workspace/restore.rs#L1-L2)); session chỉ ghi xuống ở các thời điểm an toàn của [app-bootstrap](app-bootstrap.md).

## Tab, pane, sidebar và khôi phục phiên

- [tabs.rs:1-2](../../../crates/app/src/workspace/tabs.rs#L1-L2) — mở/chuyển/đóng/mở lại tab (Ctrl+Shift+T), ghim và sắp xếp tab, mở thư mục bấm trong sidebar; tab đã đóng được nhớ tối đa 20 cái ([tabs.rs:14-15](../../../crates/app/src/workspace/tabs.rs#L14-L15)).
- [panes.rs:1-2](../../../crates/app/src/workspace/panes.rs#L1-L2) — dual pane: tách/gộp tab, bố cục pane, vùng dưới title row với divider và preview dùng chung; mỗi phía tối thiểu 420 px đã scale ([panes.rs:17-20](../../../crates/app/src/workspace/panes.rs#L17-L20)).
- [sidebar.rs:1-5](../../../crates/app/src/workspace/sidebar.rs#L1-L5) — favorite tile, pin, This PC dạng cây thư mục mở rộng được và tab; con của cây liệt kê ở luồng nền (`Fs::read_dir`), cây dưới This PC đi theo thư mục của pane đang hoạt động.
- [restore.rs:1-2](../../../crates/app/src/workspace/restore.rs#L1-L2) — khởi đầu cửa sổ: khôi phục tab của phiên trước và vị trí bắt đầu ngay khi settings đọc xong; tab đầu đã mở sẵn ở pane đầu của `session.tabs[0]` ([restore.rs:13-15](../../../crates/app/src/workspace/restore.rs#L13-L15)).
- [home.rs:11-15](../../../crates/app/src/home.rs#L11-L15) — bàn phím trang Home như File Explorer: Tab đưa tới trang thấy vòng chọn, phím mũi tên đi giữa các card của mục (tới cuối mục thì xuống mục sau), Enter mở, Shift+F10/Menu mở menu của card.
- [workspace.rs:29-32](../../../crates/app/src/workspace.rs#L29-L32) — cây module con của workspace khai ngay đầu file (`arrange`, `dialogs`, `drag_watch`, `edit_layout`…); muốn tìm việc gì thuộc cửa sổ thì đọc danh sách này trước.

## Quy ước riêng

- Hàng Settings thêm mới = một `Row` trong `settings_panel/registry.rs` + một hàm vẽ trong `settings_panel/<category>.rs`; nhãn và mô tả nằm trong `crates/app/locales/settings.yml` cho đủ mọi ngôn ngữ trong [formats-lang-notes](formats-lang-notes.md).
- Điều khiển vẽ lại dùng `arke_ui::components`, không viết control cục bộ ([components.rs:1-8](../../../crates/ui/src/components.rs#L1-L8)).
- Tính năng fork nối vào workspace/trang Settings phải theo mẫu module riêng + điểm `// FORK(...)` — xem [fork-features](fork-features.md).
- [tabs.rs:17-32](../../../crates/app/src/workspace/tabs.rs#L17-L32) — một tab đã đóng giữ đủ để mở lại nguyên vẹn: thư mục từng pane, vị trí của nó, pane đang hoạt động, tỉ lệ chia, ghim/tên ghim, trạng thái duyệt đồng bộ và trang nó đang hiện.
- [panes.rs:22-32](../../../crates/app/src/workspace/panes.rs#L22-L32) — gộp hai tab bằng cách kéo một tab lên tab kia (`merge_tabs`): phần riêng của tab bị kéo được giữ để đóng split thì trả cả hai tab về như cũ (#1300).
- [sidebar.rs:13-15](../../../crates/app/src/workspace/sidebar.rs#L13-L15) — favorite (tile hay dòng danh sách) bị kéo khỏi sidebar thì rời favorites như ứng dụng bị kéo khỏi Dock macOS, kèm Undo trên toast.
