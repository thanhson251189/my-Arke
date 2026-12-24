# App bootstrap, Settings và phiên làm việc

Crate `arke-app` là một thư viện; `main.rs` chỉ gọi `arke_app::run` để test và benchmark đi qua đúng code của bản phát hành ([main.rs:1-9](../../../crates/app/src/main.rs#L1-L9)). Module này gồm phân nhánh lệnh-line, tiến trình thường trú, lưu settings và phiên làm việc — phần còn lại của app nằm trong các module [explorer](explorer.md), [workspace](workspace.md), [platform-glue](platform-glue.md).

## Điểm vào

- `run()` đọc command line và xử lý những chế độ phải chạy *trước* khi khởi tạo GPU/log/window: `--version`, `--indexd` (chuyển sang `arke_indexd::cli::run`), `--uninstall`, `--check-listing`, `--api` ([lib.rs:229-244](../../../crates/app/src/lib.rs#L229-L244)).
- Khi được shell trao quyền mở thư mục, đường dẫn được phân loại qua `arke_core::takeover::route_argument`; cái Arke không hiển thị được trả lại File Explorer ngay, chưa khởi tạo gì cả ([lib.rs:279-319](../../../crates/app/src/lib.rs#L279-L319)).
- Bảng mô tả đầy đủ các cờ nằm ở doc comment đầu file, cũng là tài liệu cho CLI ([lib.rs:1-43](../../../crates/app/src/lib.rs#L1-L43)).
- Bàn phím và mã lỗi hiển thị cho người dùng đến từ các bảng YAML nhúng lúc biên dịch, qua backend `texts::Packed` ([lib.rs:182-188](../../../crates/app/src/lib.rs#L182-L188)).

## Thường trú và nhiều cửa sổ

- Tiến trình đầu tiên tạo một named pipe và ở lại sau khi cửa sổ cuối đóng; lượt khởi động sau chỉ gửi đường dẫn sang rồi thoát, bỏ qua khởi tạo GPU (~260 ms) ([instance.rs:1-14](../../../crates/app/src/instance.rs#L1-L14)).
- Pipe chỉ nhận client cục bộ và tên pipe chứa user + session + debug/release, nên các bản không lẫn vào nhau; transport là của hệ điều hành, app chỉ lấy qua `platform::sys` ([instance.rs:31-35](../../../crates/app/src/instance.rs#L31-L35)).
- Mọi chờ đợi đều có timeout: chờ ack 8 s, chờ handing-over 9 s, toàn bộ trao đổi của phía gửi 3 s — quá hạn thì tự mở cửa sổ riêng ([instance.rs:25-29](../../../crates/app/src/instance.rs#L25-L29)).
- `quit_with_last_window` quyết định tắt hẳn hay ở lại nền theo setting "Keep running in background" ([resident_service.rs:15-19](../../../crates/app/src/resident_service.rs#L15-L19)).

## Settings và phiên

- `%APPDATA%\Arke\settings.json`, không dùng registry; đọc/ghi ở luồng nền, khởi động vẽ bằng giá trị mặc định rồi cập nhật một lần ([settings.rs:1-9](../../../crates/app/src/settings.rs#L1-L9)).
- Ghi gộp sau `SAVE_DELAY` 500 ms và ghi ra file tạm rồi rename, để một lần crash không để lại file hỏng; các hằng số gom ở đầu file ([settings.rs:26-33](../../../crates/app/src/settings.rs#L26-L33)).
- Những thứ *không phải* setting (thư mục gần đây, tab của phiên trước, vị trí cửa sổ) nằm riêng trong `session.json`, chỉ ghi khi có nguy cơ ngừng dùng — khoá phiên, tắt, ngủ, hoặc sắp panic ([session_state.rs:1-12](../../../crates/app/src/session_state.rs#L1-L12)).
- Danh sách field thật của `Settings` là nguồn duy nhất; macro `settings!` trong `settings/read.rs` quyết định field nào được đọc thẳng từ JSON.
- Preset onboarding chỉ gán lại các field Settings đang tồn tại theo mặc định của một trình duyệt tệp khác, không thêm setting riêng ([onboarding.rs:1-11](../../../crates/app/src/onboarding.rs#L1-L11)).

## Ranh giới

- `crates/app/src/lib.rs` khai báo mọi `mod` của app — thêm module mới là sửa chỗ này ([lib.rs:67-177](../../../crates/app/src/lib.rs#L67-L177)).
- App không tự gọi Win32: những gì cần hệ điều hành đi qua [platform-glue](platform-glue.md); những gì cần hiển thị đi qua [ui-crate](ui-crate.md).
- Số hiệu bản xây và repo phát hành được bơm lúc biên dịch qua `build.rs` → `build_info.rs`; `brand.rs` giữ mark đa màu của app ([brand.rs:1-5](../../../crates/app/src/brand.rs#L1-L5)). Fork override một phần cơ chế này — xem [fork-features.md](fork-features.md).
