# Workspace — cửa sổ, tab và các trang

`Workspace` là gốc nhìn của cửa sổ: khung (title row + sidebar) rồi tới các pane của tab đang hoạt động. Cửa sổ vẽ như một khung với một tờ giấy duy nhất: sidebar và top bar nằm trên khung, danh sách tệp là tờ giấy duy nhất ([workspace.rs:5-8](../../../crates/app/src/workspace.rs#L5-L8)).

## File chính

- [workspace.rs:9-11](../../../crates/app/src/workspace.rs#L9-L11) — một tab có một hoặc hai pane (dual pane kiểu Arc); mỗi pane là một `Explorer` độc lập với directory service, history, filter riêng; chỉ tab đang hoạt động được vẽ, tab nền vẫn theo dõi thư mục.
- [workspace.rs:13](../../../crates/app/src/workspace.rs#L13) — Ctrl+T mở location palette (`palette.rs`): Enter mở tab mới, Shift+Enter tách pane.
- `crates/app/src/workspace/` chứa các file cấu thành cửa sổ: `tabs.rs`/`tabstrip.rs` (dải tab), `panes.rs` & [sides.rs:5-10](../../../crates/app/src/workspace/sides.rs#L5-L10) (dual pane và hai dải tab độc lập khi tab nằm trên), `sidebar.rs` + `sidebar/` (`foot.rs`, `groups.rs`) + `rail.rs`, `pages.rs` (Home/Settings/Thùng rác), `settings_panel/` (gồm `own_commands.rs`), `menu_editor/` (gồm [menu_editor/groups.rs:5-10](../../../crates/app/src/workspace/menu_editor/groups.rs#L5-L10) cho group menu), `workspace_card.rs`, `restore.rs`/`saved.rs`/`session_save.rs`, `follow_rename.rs`.
- [home.rs:5-9](../../../crates/app/src/home.rs#L5-L9) — trang Home: favorites dạng card lớn, ổ đĩa kèm dung lượng, vị trí mạng, tệp gần đây (đọc shortcut Windows ở nền, không chạm target); từng phần tắt được trong Settings và phần đã tắt không đọc gì cả ([home.rs:11-14](../../../crates/app/src/home.rs#L11-L14)).
- [recycle_bin.rs:5-12](../../../crates/app/src/recycle_bin.rs#L5-L12) — trang Thùng rác riêng của Arke: mọi ổ đĩa, tên + vị trí gốc + ngày xoá + dung lượng; restore/xoá vĩnh viễn/restore all/empty đều chạy nền, xoá vĩnh viễn luôn hỏi trước bằng dialog của Arke.
- [recycle_bin.rs:14-17](../../../crates/app/src/recycle_bin.rs#L14-L17) — thùng lớn (chục nghìn mục) liệt kê theo lô: hiện ngay phần đọc được, phần còn lại sort dần vài lần/giây; chỉ Restore all và Empty chờ đủ danh sách.
- [shelf.rs:5-14](../../../crates/app/src/shelf.rs#L5-L14) — kệ (Shelf): gom tệp từ mọi nơi để copy/move cùng lúc; chỉ lưu đường dẫn, không copy cho tới khi có lệnh; mục đã mất giữ nguyên trạng "missing" tới khi xoá tay; lưu `%APPDATA%\Arke\shelf.json` nền qua `json_store.rs` ([shelf.rs:30-32](../../../crates/app/src/shelf.rs#L30-L32)).
- [workspace_icon.rs:5-8](../../../crates/app/src/workspace_icon.rs#L5-L8) & [workspace_card.rs:5-9](../../../crates/app/src/workspace/workspace_card.rs#L5-L9) — Workspaces đã lưu ở hàng đáy sidebar ([sidebar/foot.rs:5-9](../../../crates/app/src/workspace/sidebar/foot.rs#L5-L9)), mỗi workspace có tên/icon/màu riêng và nhớ tập tab của nó.
- [sidebar/groups.rs:5-10](../../../crates/app/src/workspace/sidebar/groups.rs#L5-L10) — nhóm favorites có thể đặt tên, gập gọn và kéo-thả sắp xếp.
- `workspace/properties` và các trang phụ trợ trong cùng thư mục: cửa sổ Properties riêng, trang Welcome/Update/What's new/Report problem/Uninstall.

## Ranh giới và luồng

- Mỗi pane là một `Explorer` **độc lập**, cả directory service, history và filter riêng ([workspace.rs:10-11](../../../crates/app/src/workspace.rs#L10-L11)); **chỉ tab đang hoạt động vẽ**, tab nền vẫn theo dõi thư mục ([workspace.rs:9-11](../../../crates/app/src/workspace.rs#L9-L11)).
- Workspace không tự mở hệ thống tệp: mọi I/O của tab đi qua `Explorer` và [platform-glue](platform-glue.md); danh sách ổ đĩa/icon/vị trí mạng lấy từ `Shell`.
- Home/Settings/Thùng rác là trang của một tab, sống riêng qua đổi tab và chỉ đóng khi tab rời đi; ô tìm của title row trên các trang này lọc theo trang qua `page_filter.rs` ([home.rs:24-26](../../../crates/app/src/home.rs#L24-L26), [recycle_bin.rs:25-27](../../../crates/app/src/recycle_bin.rs#L25-L27)).
- Phím tắt của cửa sổ khai báo ở đây và `workspace.rs`, nhưng danh sách lệnh để palette/tìm kiếm và sửa phím tập trung ở [commands-menus](commands-menus.md).
- Restore phiên chỉ có thể chạy sau khi đọc xong settings ([restore.rs:5-6](../../../crates/app/src/workspace/restore.rs#L5-L6)); session chỉ ghi xuống ở các thời điểm an toàn của [app-bootstrap](app-bootstrap.md).

## Tab, pane, sidebar và khôi phục phiên

- [tabs.rs:5-6](../../../crates/app/src/workspace/tabs.rs#L5-L6) — mở/chuyển/đóng/mở lại tab (Ctrl+Shift+T), ghim và sắp xếp tab, mở thư mục bấm trong sidebar; tab đã đóng được nhớ tối đa 20 cái ([tabs.rs:19-20](../../../crates/app/src/workspace/tabs.rs#L19-L20)).
- [panes.rs:5-6](../../../crates/app/src/workspace/panes.rs#L5-L6) — dual pane: tách/gộp tab, bố cục pane, vùng dưới title row với divider và preview dùng chung; mỗi phía tối thiểu 420 px đã scale ([panes.rs:22-25](../../../crates/app/src/workspace/panes.rs#L22-L25)).
- [sidebar.rs:5-9](../../../crates/app/src/workspace/sidebar.rs#L5-L9) — favorite tile, pin, This PC dạng cây thư mục mở rộng được và tab; con của cây liệt kê ở luồng nền (`Fs::read_dir`), cây dưới This PC đi theo thư mục của pane đang hoạt động.
- [restore.rs:5-6](../../../crates/app/src/workspace/restore.rs#L5-L6) — khởi đầu cửa sổ: khôi phục tab của phiên trước và vị trí bắt đầu ngay khi settings đọc xong; tab đầu đã mở sẵn ở pane đầu của `session.tabs[0]` ([restore.rs:17-19](../../../crates/app/src/workspace/restore.rs#L17-L19)).
- [home.rs:16-22](../../../crates/app/src/home.rs#L16-L22) — bàn phím trang Home như File Explorer: Tab đưa tới trang thấy vòng chọn, phím mũi tên đi giữa các card của mục (tới cuối mục thì xuống mục sau), Enter mở, Shift+F10/Menu mở menu của card.
- [workspace.rs:33-36](../../../crates/app/src/workspace.rs#L33-L36) — cây module con của workspace khai ngay đầu file (`arrange`, `dialogs`, `drag_watch`, `edit_layout`…); muốn tìm việc gì thuộc cửa sổ thì đọc danh sách này trước.

## Quy ước riêng

- Hàng Settings thêm mới = một `Row` trong `settings_panel/registry.rs` + một hàm vẽ trong `settings_panel/<category>.rs`; nhãn và mô tả nằm trong `crates/app/locales/settings.yml` cho đủ mọi ngôn ngữ trong [formats-lang-notes](formats-lang-notes.md).
- Điều khiển vẽ lại dùng `arke_ui::components`, không viết control cục bộ ([components.rs:5-12](../../../crates/ui/src/components.rs#L5-L12)).
- Tính năng fork nối vào workspace/trang Settings phải theo mẫu module riêng + điểm `// FORK(...)` — xem [fork-features](fork-features.md).
- [tabs.rs:22-33](../../../crates/app/src/workspace/tabs.rs#L22-L33) — `KeptPane` giữ trạng thái một pane khi mở lại hoặc chuyển cửa sổ: đường dẫn, lịch sử Back/Forward, trang đang phủ (`NavPage`), cờ hiển thị Shelf và truy vấn tìm kiếm.
- [panes.rs:27-37](../../../crates/app/src/workspace/panes.rs#L27-L37) — gộp hai tab bằng cách kéo một tab lên tab kia (`merge_tabs`): phần riêng của tab bị kéo được giữ để đóng split thì trả cả hai tab về như cũ (#1300).
- [sidebar.rs:17-19](../../../crates/app/src/workspace/sidebar.rs#L17-L19) — favorite (tile hay dòng danh sách) bị kéo khỏi sidebar thì rời favorites như ứng dụng bị kéo khỏi Dock macOS, kèm Undo trên toast.
