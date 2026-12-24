# Workspace — cửa sổ, tab và các trang

`Workspace` là gốc nhìn của một cửa sổ: khung (title row + sidebar) rồi tới các pane của tab đang hoạt động. Cửa sổ vẽ như một khung với một tờ giấy: sidebar và top bar vẽ trên khung, danh sách tệp là tờ giấy duy nhất ([workspace.rs:1-9](../../../crates/app/src/workspace.rs#L1-L9)).

## File chính

- [workspace.rs:412](../../../crates/app/src/workspace.rs#L412) — `struct Workspace`; [workspace.rs:32-60](../../../crates/app/src/workspace.rs#L32-L60) — danh sách module con (~45 file, mỗi file một việc của cửa sổ).
- [render.rs:1-2](../../../crates/app/src/workspace/render.rs#L1-L2) — vẽ khung, cột sidebar, trang hoặc pane, overlay và dải tab.
- [tabs.rs:1-2](../../../crates/app/src/workspace/tabs.rs#L1-L2) — mở/đóng/đổi/mở lại (Ctrl+Shift+T), pin và sắp lại tab.
- [panes.rs:1-2](../../../crates/app/src/workspace/panes.rs#L1-L2) — dual pane: tách/ghộp pane trong một tab, kẻ chia và vùng preview dùng chung dưới title row.
- [saved.rs:1-8](../../../crates/app/src/workspace/saved.rs#L1-L8) — phần nhìn nhiều pane/tab cùng lúc: **synchronized browsing** (Ctrl+Shift+S) lặp thao tác tương đối sang pane kia, **compare folders** (Ctrl+Shift+D) đánh dấu item chỉ một bên có hoặc khác size, và workspace đã lưu.
- [sidebar.rs:1-3](../../../crates/app/src/workspace/sidebar.rs#L1-L3) — tile yêu thích, pins, This PC (cây thư mục mở rộng), tabs; cây được liệt kê ở luồng nền.
- [rail.rs:1-6](../../../crates/app/src/workspace/rail.rs#L1-L6) — sidebar thu gọn (Ctrl+B): cột icon hẹp, rê chuột sát mép trái cửa sổ thì mở tạm lại thành bản đầy đủ.
- [pages.rs:1-2](../../../crates/app/src/workspace/pages.rs#L1-L2) — Home / Settings / Recycle Bin là trang của *một tab*, sống sót qua đổi tab và chỉ đóng khi tab rời đi.
- [settings_panel.rs:1-3](../../../crates/app/src/workspace/settings_panel.rs#L1-L3) — trang Settings (Ctrl+,) và [registry.rs](../../../crates/app/src/workspace/settings_panel/registry.rs) — bảng khai báo từng hàng setting; [menu_editor.rs:1-6](../../../crates/app/src/workspace/menu_editor.rs#L1-L6) — trang "Customize menu order" vẽ menu đúng như right-click hiện ra rồi kéo xếp ([commands-menus](commands-menus.md)).
- [session_save.rs:1-6](../../../crates/app/src/workspace/session_save.rs#L1-L6) — tab đổi là ghi vào session trong bộ nhớ, vị trí/size cửa sổ cập nhật khi di chuyển; cả hai giữ trong bộ nhớ và chỉ ghi xuống đĩa ở những thời điểm `session_state.rs` điểm tên.
- [restore.rs:1-2](../../../crates/app/src/workspace/restore.rs#L1-L2) — khởi động cửa sổ: tab của phiên trước + vị trí bắt đầu, sau khi đọc xong settings.
- [follow_rename.rs:1-3](../../../crates/app/src/workspace/follow_rename.rs#L1-L3) — thư mục bị đổi tên thì tab/pane đang show nó (hoặc con của nó) đi theo path mới (#690), favorite cũng theo.
- [home.rs:1-2](../../../crates/app/src/home.rs#L1-L2) — nội dung trang Home: favorites, drive kèm dung lượng, nơi mạng, tệp gần đây.
- [properties.rs:1-3](../../../crates/app/src/properties.rs#L1-L3) — cửa sổ Properties riêng (Alt+Enter), dựng như cửa sổ chính; các thẻ ở [properties/](../../../crates/app/src/properties/).
- [welcome.rs](../../../crates/app/src/workspace/welcome.rs), [update_page.rs](../../../crates/app/src/workspace/update_page.rs), [whats_new_page.rs](../../../crates/app/src/workspace/whats_new_page.rs), [report_page.rs](../../../crates/app/src/workspace/report_page.rs), [uninstall_page.rs](../../../crates/app/src/workspace/uninstall_page.rs) — các trang nhất thời.

## Ranh giới và luồng

- Mỗi pane là một `Explorer` **độc lập**, có directory service, history và filter riêng ([workspace.rs:5-6](../../../crates/app/src/workspace.rs#L5-L6)); **chỉ tab đang hoạt động vẽ**, tab nền vẫn theo dõi thư mục ([workspace.rs:6-7](../../../crates/app/src/workspace.rs#L6-L7)).
- Ctrl+T mở palette vị trí (`palette.rs`): Enter mở tab mới, Shift+Enter mở pane tách ([workspace.rs:8-9](../../../crates/app/src/workspace.rs#L8-L9)).
- Dải tab nằm ở title bar hay sidebar do `Settings::tab_strip_place` quyết, và title row đổi theo ([title_bar.rs:1-6](../../../crates/app/src/workspace/title_bar.rs#L1-L6)).
- Workspace không tự đọc hệ thống tệp: mọi I/O của tab đi qua `Explorer` và [platform-glue](platform-glue.md); danh sách drive/icon/nơi mạng lấy từ `Shell`.
- `fresh.rs` chỉ tồn tại cho test, để quên những gì pane nhớ về lần vẽ trước ([fresh.rs:1](../../../crates/app/src/workspace/fresh.rs#L1)).

## Quy ước riêng

- Hàng Settings thêm mới = một `Row` trong `settings_panel/registry.rs` (category, group, thứ tự) + một hàm vẽ trong `settings_panel/<category>.rs`; nhãn và mô tả nằm trong `crates/app/locales/settings.yml` cho đủ mọi ngôn ngữ trong [formats-lang-notes](formats-lang-notes.md).
- Điều khiển vẽ lại dùng `arke_ui::components`, không viết control cục bộ ([ui-crate.md](ui-crate.md)).
- Keys: hành động khai báo ở đây nhưng bản ghi lệnh tập trung nằm ở [commands-menus.md](commands-menus.md).
