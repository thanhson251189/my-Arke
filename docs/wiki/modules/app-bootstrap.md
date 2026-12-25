# App bootstrap, Settings và phiên làm việc

Crate `arke-app` là một thư viện; `main.rs` chỉ gọi `arke_app::run` để test và benchmark đi qua đúng code của bản phát hành ([main.rs:5-13](../../../crates/app/src/main.rs#L5-L13)). Module này gồm phân nhánh command-line, tiến trình thường trú, lưu settings và phiên làm việc — phần còn lại của app nằm trong [explorer](explorer.md), [workspace](workspace.md), [platform-glue](platform-glue.md).

## Điểm vào

- Bảng mô tả đầy đủ các cờ nằm ở doc comment đầu file, cũng là tài liệu cho CLI ([lib.rs:5-40](../../../crates/app/src/lib.rs#L5-L40)).
- `run()` xử lý những chế độ phải chạy *trước* mọi khởi tạo GPU/log/window: `--version`, `--indexd` (chuyển sang `arke_indexd::cli::run`, không mở cửa sổ), rồi mới tới `--uninstall`, `--check-listing`, `--api` ([lib.rs:242-269](../../../crates/app/src/lib.rs#L242-L269)).
- `arke.exe --api <json>` hỏi tiến trình đang chạy và in JSON trả lời rồi thoát; `--api -` đọc request từ stdin vì PowerShell 5.1 làm rớt dấu ngoặc kép khi truyền đối số ([lib.rs:270-288](../../../crates/app/src/lib.rs#L270-L288)).
- Các helper một-lần của nền tảng (hộp chọn tệp, helper admin trên Linux) cũng được hỏi trước khi mở cửa sổ ([lib.rs:289-293](../../../crates/app/src/lib.rs#L289-L293)).
- `cli.rs` giữ các cờ `arke.exe` đọc và đối số thư mục do shell truyền; struct `Args` gom mỗi cờ thành một field ([cli.rs:5-6](../../../crates/app/src/cli.rs#L5-L6), [cli.rs:29-36](../../../crates/app/src/cli.rs#L29-L36)).

## Thường trú và nhiều cửa sổ

- Tiến trình đầu tiên tạo một named pipe và ở lại sau khi cửa sổ cuối đóng; lượt khởi động sau chỉ gửi đường dẫn sang rồi thoát, bỏ qua khởi tạo GPU (~260 ms) ([instance.rs:5-10](../../../crates/app/src/instance.rs#L5-L10)).
- Pipe chỉ nhận client cục bộ và tên pipe chứa user + session + debug/release, nên các bản không lẫn vào nhau ([instance.rs:15-17](../../../crates/app/src/instance.rs#L15-L17)).
- Mọi chờ đợi đều có timeout: chờ ack 8 s, chờ bàn giao 9 s, toàn bộ trao đổi của phía gửi 3 s — quá hạn thì tự mở cửa sổ riêng ([instance.rs:25-33](../../../crates/app/src/instance.rs#L25-L33)).
- Ở chế độ nền không cửa sổ (chỉ khay, hoặc autostart lúc đăng nhập), Arke trả lại bộ nhớ không cần: giải phóng cache thả được, hạ memory priority, bật EcoQoS; cache thumbnail trên đĩa giữ nguyên để cửa sổ sau lấy lại nhanh ([resident.rs:5-12](../../../crates/app/src/resident.rs#L5-L12)).

## Settings và phiên

- `%APPDATA%\Arke\settings.json`, không dùng registry; đọc/ghi ở luồng nền, khởi động vẽ bằng giá trị mặc định rồi cập nhật một lần ([settings.rs:5-13](../../../crates/app/src/settings.rs#L5-L13)).
- Ghi gộp sau `SAVE_DELAY` 500 ms và ghi ra file tạm rồi rename, để một lần crash không để lại file hỏng ([settings.rs:33-34](../../../crates/app/src/settings.rs#L33-L34)).
- Phần đọc settings nằm trong `mod read` cùng thư mục ([settings.rs:29](../../../crates/app/src/settings.rs#L29)); field nào của `Settings` được đọc thẳng từ JSON do macro/vùng liệt kê ở đó quyết định.
- Giới hạn ghi sẵn ở đầu file: tối đa 20 cửa sổ khôi phục, 50 thư mục gần đây ([settings.rs:35-39](../../../crates/app/src/settings.rs#L35-L39)).
- Những thứ *không phải* setting (thư mục gần đây, tab của phiên trước, vị trí cửa sổ, vị trí cửa sổ Properties) nằm riêng trong `session.json`, chỉ ghi khi có nguy cơ ngừng dùng — khoá phiên, tắt, ngủ, hoặc sắp panic — chứ không ghi theo từng thay đổi ([session_state.rs:5-15](../../../crates/app/src/session_state.rs#L5-L15)).
- Từ bản trước 0.14.2, chính dữ liệu phiên này nằm trong `settings.json` khiến mỗi lần mở thư mục phải viết lại file; lần chạy đầu của bản mới chuyển nó ra ngoài ([session_state.rs:17-19](../../../crates/app/src/session_state.rs#L17-L19)).

## File phụ trợ của tiến trình

- [resident_service.rs:19-33](../../../crates/app/src/resident_service.rs#L19-L33) — đóng cửa sổ cuối: chỉ tắt hẳn khi không ở chế độ resident kèm setting "Keep running in background"; ngược lại tiến trình ở lại nền để lượt mở sau khỏi khởi tạo GPU.
- [onboarding.rs:5-13](../../../crates/app/src/onboarding.rs#L5-L13) — preset chào mừng ("Where are you coming from?") chỉ gán lại các field Settings sẵn có theo mặc định của trình duyệt tệp khác mà người dùng chuyển từ; thêm ngôn ngữ mới vào đó không thêm setting riêng nào.
- [build_info.rs:5-12](../../../crates/app/src/build_info.rs#L5-L12) — `VERSION`, `COMMIT`, `RELEASES_REPO` được `build.rs` bơm từ biến môi trường; `RELEASES_REPO` rỗng thì tắt kiểm tra cập nhật. Văn bản giấy phép crate thứ ba đóng gói sẵn để trang About hiển thị ([build_info.rs:20-27](../../../crates/app/src/build_info.rs#L20-L27)).
- [brand.rs:5-8](../../../crates/app/src/brand.rs#L5-L8) — mark của app ở sidebar (16 px) và trang About là PNG đa màu do `genicon` render từ SVG ở 2x, không phải SVG một màu như icon UI.
- [crashlog.rs:5-12](../../../crates/app/src/crashlog.rs#L5-L12) — log ghi ở luồng nền vào `%LOCALAPPDATA%\Arke\arke.log`, quá 512 KB thì xoay thành `arke.old.log`; panic được ghi kèm tên luồng, trước khi chết writer chờ một nhịp để xả hàng đợi.
- [json_store.rs:5-10](../../../crates/app/src/json_store.rs#L5-L10) — nền đọc/ghi file JSON của người dùng (shelf, saved workspaces) trên luồng riêng, phân biệt file chưa có với file lỗi để không mất dữ liệu.
- [system_look.rs:5-10](../../../crates/app/src/system_look.rs#L5-L10) — chuyển icon file/thư mục/ổ đĩa sang icon hệ thống thay cho bộ icon Arke (Settings › Appearance › File icons).

## Ranh giới

- `crates/app/src/lib.rs` khai báo mọi `mod` của app — thêm module mới là sửa chỗ này; các khai báo fork nằm ngay trong danh sách đó, xem [fork-features](fork-features.md).
- App không tự gọi Win32: phần cần hệ điều hành đi qua [platform-glue](platform-glue.md); phần cần hiển thị đi qua [ui-crate](ui-crate.md).
- Số hiệu bản xây và repo phát hành được bơm lúc biên dịch qua `build.rs`; fork ghi đè một phần cơ chế này — xem [fork-features](fork-features.md).
