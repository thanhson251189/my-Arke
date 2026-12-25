# arke-platform — tầng hệ điều hành

Mọi lời gọi hệ điều hành của Arke nằm sau các kiểu trung lập ở đây, để app và test không cần biết đang chạy trên Windows hay Linux.

## Bố cục

- [lib.rs:5-12](../../../crates/platform/src/lib.rs#L5-L12) — phần trung lập dùng cho mọi hệ: dữ liệu hai bên truyền cho nhau (`types`, `menu_handler`), lỗi của lời gọi (`error`, `http`), nơi Arke giữ file (`paths`), yêu cầu hệ thống (`takeover`, `tray`), và escape đối số Windows Terminal (`terminal`); chữ hiển thị cho tất cả là của app.
- [lib.rs:14-15](../../../crates/platform/src/lib.rs#L14-L15) — crate **không bao giờ phụ thuộc** `arke-app` hay GPUI; thứ cần từ chúng (settings, chữ đã dịch, version, hook kéo-thả của GPUI) được truyền vào.
- [lib.rs:27-42](../../../crates/platform/src/lib.rs#L27-L42) — danh sách module công khai gồm `disc`, `drive_look`, `env_sync`, `error`, `hotkey`, `http`, `locale`, `memory`, `menu_handler`, `op_summary`, `paths`, `shell_new`, `tag_mark`, `takeover`, `terminal`, `tray`… cộng `linux` chỉ khi target là Linux.
- [types.rs:5-8](../../../crates/platform/src/types.rs#L5-L8) — dữ liệu thuần hai bên truyền nhau: thao tác tệp và tiến trình của nó, bản ghi undo, mục Recycle Bin, menu ngữ cảnh của hệ thống, thất bại và lỗi hệ thống; không hành vi ngoài helper nhỏ, chữ cho người dùng là của app (`shell.rs`).
- [types.rs:16-21](../../../crates/platform/src/types.rs#L16-L21) — `WindowRef` bọc HWND: code chung chỉ nhận một cái và truyền tiếp, riêng tầng nền tảng đọc giá trị thô của nó để gắn dialog đúng cửa sổ.
- Địa vị trong workspace: `arke-platform` đứng trên `arke-core` và `arke-remote`, dưới `arke-app` ([architecture.md:17-21](../../../docs/architecture.md#L17-L21)).

## Hai phía của ranh giới

- Phía app ([platform-glue](platform-glue.md)) giữ phần cần app: impl `Shell`, facade, và phần của từng hệ dùng settings/giao thức instance/text đã dịch/GPUI. Crate chỉ giữ phần hệ điều hành thuần.
- App lúc khởi tạo truyền User-Agent, nhãn đã dịch, settings đọc theo nhu cầu và hook kéo-thả vào; crate không tự đọc settings hay nối cửa sổ GPUI nào ([platform.rs:23-25](../../../crates/app/src/platform.rs#L23-L25)).
- Lỗi của crate mang mã/kiểu, còn câu chữ cho người dùng dịch ở app — sửa thông điệp lỗi thì sửa phía app, không sửa ở đây.

## Các module trung lập còn lại

Danh sách `pub mod` ở đầu crate là bản đồ nhanh của tầng này ([lib.rs:27-42](../../../crates/platform/src/lib.rs#L27-L42)):

- `disc`, `env_sync`, `error`, `hotkey`, `http` — đĩa/phương tiện, đồng bộ biến môi trường, kiểu lỗi của lời gọi nền tảng, phím tắt toàn hệ thống và HTTP (kiểm tra cập nhật, tải xuống).
- `locale`, `memory`, `menu_handler`, `op_summary` — locale hệ thống, bộ nhớ/quyền ưu tiên tiến trình, trình xử lý mục menu hệ thống, và tóm tắt thao tác.
- `paths` là nơi Arke giữ file ([lib.rs:7-10](../../../crates/platform/src/lib.rs#L7-L10)); `shell_new` là dữ liệu các loại dưới mục "New" của shell ([shell.rs:32-33](../../../crates/app/src/shell.rs#L32-L33)); mới ở 0.15.0 gồm [drive_look.rs:5-10](../../../crates/platform/src/drive_look.rs#L5-L10), [tag_mark.rs:5-10](../../../crates/platform/src/tag_mark.rs#L5-L10) và [terminal.rs:5-7](../../../crates/platform/src/terminal.rs#L5-L7).
- `takeover` và `tray` là yêu cầu hệ thống gửi ("Open folders in Arke" và icon khay) — facade phía app khai báo chúng ở [platform.rs:13-16](../../../crates/app/src/platform.rs#L13-L16).
- Mỗi hệ có thư mục riêng `windows/` và `linux/` dưới `crates/platform/src/`; phần chưa port của Linux đứng sau facade cùng tên ở phía app ([platform.rs:29-31](../../../crates/app/src/platform.rs#L29-L31)).

## Quy ước riêng

- Kiểu mới truyền qua ranh giới phải là dữ liệu thuần (struct/enum nhẹ, `Serialize` khi cần qua tiến trình con) và khai ở tầng trung lập trước khi có bản Windows/Linux.
- Thêm lời gọi hệ điều hành mới: viết bản Windows trong `windows/`, bản Linux vào `linux/` nếu đã port, và khai báo ở tầng facade trung lập; trong lúc chưa port, phía app dùng bản thay `unported` cùng tên.
- Không thêm dependency vào GPUI/app để "tiện" — truyền thứ cần qua tham số khởi tạo như các hook sẵn có.
- [types.rs:35-36](../../../crates/platform/src/types.rs#L35-L36) — kiểu trung lập còn gồm thứ thanh tiến trình taskbar hiển thị của cửa sổ đang có việc (#895, trên Windows là thanh xanh dưới icon).
- [lib.rs:17-26](../../../crates/platform/src/lib.rs#L17-L26) — test của crate được phép unwrap/panic để dừng ngay tại lỗi đầu, và khai báo module đi kèm các `#[cfg]` theo hệ ngay trong danh sách.
- [lib.rs:27-42](../../../crates/platform/src/lib.rs#L27-L42) — các module công khai kể cả `env_sync`, `locale` và `op_summary` đều nằm trong một danh sách duy nhất đầu crate, là nơi đầu tiên cần nhìn khi tìm một lời gọi hệ thống mới.
- [types.rs:19-21](../../../crates/platform/src/types.rs#L19-L21) — `WindowRef` có `Serialize`/`Deserialize` (transparent quanh giá trị thô), nên tham chiếu cửa sổ truyền qua ranh giới tiến trình con được.
- [lib.rs:33-34](../../../crates/platform/src/lib.rs#L33-L34) — module `linux` của crate chỉ biên dịch khi target là Linux; code dùng chung không được giả định nó luôn tồn tại.
- [shell.rs:22-26](../../../crates/app/src/shell.rs#L22-L26) — phía app re-export lỗi của crate và `DiscMedia` để một chỗ giữ câu chữ hiển thị cho người dùng của chúng.
