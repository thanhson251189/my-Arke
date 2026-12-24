# arke-platform — tầng hệ điều hành

Mọi lời gọi hệ điều hành của Arke nằm sau các kiểu trung lập ở đây, để app và test không cần biết đang chạy trên Windows hay Linux.

## Bố cục

- [lib.rs:1-7](../../../crates/platform/src/lib.rs#L1-L7) — phần trung lập dùng cho mọi hệ: dữ liệu hai bên truyền cho nhau (`types`, `menu_handler`), lỗi của lời gọi (`error`, `http`), nơi Arke giữ file (`paths`), và yêu cầu hệ thống gửi (`takeover`, `tray`); chữ hiển thị cho tất cả là của app.
- [lib.rs:9-10](../../../crates/platform/src/lib.rs#L9-L10) — crate **không bao giờ phụ thuộc** `arke-app` hay GPUI; thứ cần từ chúng (settings, chữ đã dịch, version, hook kéo-thả của GPUI) được truyền vào.
- [lib.rs:22-32](../../../crates/platform/src/lib.rs#L22-L32) — danh sách module công khai cho thấy chiều này: `disc`, `env_sync`, `error`, `hotkey`, `http`, `locale`, `memory`, `menu_handler`, `op_summary`… cộng `linux` chỉ khi target là Linux; mỗi hệ có module riêng (`windows`, phần Linux đã port).
- [types.rs:1-4](../../../crates/platform/src/types.rs#L1-L4) — dữ liệu thuần hai bên truyền nhau: thao tác tệp và tiến trình của nó, bản ghi undo, mục Recycle Bin, menu ngữ cảnh của hệ thống, thất bại và lỗi hệ thống; không hành vi ngoài helper nhỏ, chữ cho người dùng là của app (`shell.rs`).
- [types.rs:12-17](../../../crates/platform/src/types.rs#L12-L17) — `WindowRef` bọc HWND: code chung chỉ nhận một cái và truyền tiếp, riêng tầng nền tảng đọc giá trị thô của nó để gắn dialog đúng cửa sổ.
- Địa vị trong workspace: `arke-platform` đứng trên `arke-core` và `arke-remote`, dưới `arke-app` ([architecture.md:17-21](../../../docs/architecture.md#L17-L21)).

## Hai phía của ranh giới

- Phía app ([platform-glue](platform-glue.md)) giữ phần cần app: impl `Shell`, facade, và phần của từng hệ dùng settings/giao thức instance/text đã dịch/GPUI. Crate chỉ giữ phần hệ điều hành thuần.
- App lúc khởi tạo truyền User-Agent, nhãn đã dịch, settings đọc theo nhu cầu và hook kéo-thả vào; crate không tự đọc settings hay nối cửa sổ GPUI nào ([platform.rs:19-21](../../../crates/app/src/platform.rs#L19-L21)).
- Lỗi của crate mang mã/kiểu, còn câu chữ cho người dùng dịch ở app — sửa thông điệp lỗi thì sửa phía app, không sửa ở đây.

## Các module trung lập còn lại

Danh sách `pub mod` ở đầu crate là bản đồ nhanh của tầng này ([lib.rs:22-31](../../../crates/platform/src/lib.rs#L22-L31)):

- `disc`, `env_sync`, `error`, `hotkey`, `http` — đĩa/phương tiện, đồng bộ biến môi trường, kiểu lỗi của lời gọi nền tảng, phím tắt toàn hệ thống và HTTP (kiểm tra cập nhật, tải xuống).
- `locale`, `memory`, `menu_handler`, `op_summary` — locale hệ thống, bộ nhớ/quyền ưu tiên tiến trình, trình xử lý mục menu hệ thống, và tóm tắt thao tác.
- `paths` được nhắc ngay trong mô tả crate là nơi Arke giữ file ([lib.rs:3-6](../../../crates/platform/src/lib.rs#L3-L6)); `shell_new` là dữ liệu các loại dưới mục "New" của shell mà app tiêu thụ lại ([shell.rs:24-25](../../../crates/app/src/shell.rs#L24-L25)).
- `takeover` và `tray` là yêu cầu hệ thống gửi ("Open folders in Arke" và icon khay) — facade phía app khai báo chúng ở [platform.rs:9-12](../../../crates/app/src/platform.rs#L9-L12).
- Mỗi hệ có thư mục riêng `windows/` và `linux/` dưới `crates/platform/src/`; phần chưa port của Linux đứng sau facade cùng tên ở phía app ([platform.rs:25-27](../../../crates/app/src/platform.rs#L25-L27)).

## Quy ước riêng

- Kiểu mới truyền qua ranh giới phải là dữ liệu thuần (struct/enum nhẹ, `Serialize` khi cần qua tiến trình con) và khai ở tầng trung lập trước khi có bản Windows/Linux.
- Thêm lời gọi hệ điều hành mới: viết bản Windows trong `windows/`, bản Linux vào `linux/` nếu đã port, và khai báo ở tầng facade trung lập; trong lúc chưa port, phía app dùng bản thay `unported` cùng tên.
- Không thêm dependency vào GPUI/app để "tiện" — truyền thứ cần qua tham số khởi tạo như các hook sẵn có.
- [types.rs:31-32](../../../crates/platform/src/types.rs#L31-L32) — kiểu trung lập còn gồm thứ thanh tiến trình taskbar hiển thị của cửa sổ đang có việc (#895, trên Windows là thanh xanh dưới icon).
- [lib.rs:12-21](../../../crates/platform/src/lib.rs#L12-L21) — test của crate được phép unwrap/panic để dừng ngay tại lỗi đầu, và khai báo module đi kèm các `#[cfg]` theo hệ ngay trong danh sách.
- [lib.rs:22-31](../../../crates/platform/src/lib.rs#L22-L31) — các module công khai kể cả `env_sync`, `locale` và `op_summary` đều nằm trong một danh sách duy nhất đầu crate, là nơi đầu tiên cần nhìn khi tìm một lời gọi hệ thống mới.
- [types.rs:15-17](../../../crates/platform/src/types.rs#L15-L17) — `WindowRef` có `Serialize`/`Deserialize` (transparent quanh giá trị thô), nên tham chiếu cửa sổ truyền qua ranh giới tiến trình con được.
- [lib.rs:27-28](../../../crates/platform/src/lib.rs#L27-L28) — module `linux` của crate chỉ biên dịch khi target là Linux; code dùng chung không được giả định nó luôn tồn tại.
- [shell.rs:18-22](../../../crates/app/src/shell.rs#L18-L22) — phía app re-export lỗi của crate và `DiscMedia` để một chỗ giữ câu chữ hiển thị cho người dùng của chúng.
