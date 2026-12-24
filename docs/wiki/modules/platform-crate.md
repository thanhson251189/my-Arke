# arke-platform — tầng hệ điều hành

Mọi thứ gọi hệ điều hành nằm ở đây, sau các kiểu trung lập; app không tự chạm Win32 ([lib.rs:1-7](../../../crates/platform/src/lib.rs#L1-L7)). Crate **không** phụ thuộc arke-app và cũng không phụ thuộc GPUI: cài đặt, từ đã dịch, version, hook kéo-thả của GPUI đều được truyền vào ([lib.rs:9-10](../../../crates/platform/src/lib.rs#L9-L10)).

## Bố cục

- Phần trung lập dùng chung mọi hệ: `types`, `menu_handler`, `error`, `http`, `paths`, `takeover`, `tray`, `disc`, `hotkey`, `locale`, `memory`, `op_summary`, `shell_new`, `env_sync` ([lib.rs:22-37](../../../crates/platform/src/lib.rs#L22-L37)) — `types`/`menu_handler` là dữ liệu hai bên trao nhau, `paths` là nơi Arke giữ file ([lib.rs:3-5](../../../crates/platform/src/lib.rs#L3-L5)).
- Mỗi hệ một module riêng gated bằng `cfg`: `windows` ([lib.rs:38-39](../../../crates/platform/src/lib.rs#L38-L39)) và `linux` ([lib.rs:27-28](../../../crates/platform/src/lib.rs#L27-L28)); Windows là bản đầy đủ, Linux mới port một phần ([linux.rs:1-3](../../../crates/platform/src/linux.rs#L1-L3)).
- [windows.rs:1-60](../../../crates/platform/src/windows.rs#L1-L60) — Win32, COM, WinRT giấu sau kiểu trung lập; mỗi module bọc **một** mảnh hệ thống (`recycle`, `bin_usage`, `fast_recycle`, `menu`/`menu_parts`, `share`/`net`, `devnotify`/`shell_notify`, `fast_copy`/`fast_move`, `elevation`, `bitlocker`, `cloud`, `optical`, `jumplist`, `long_path`, `registry`, `redirection_guard`, `stuck_io`, `packaged`, `open_with*`, `icons`, `media_info`, `pdf`, `picker`), các query hệ thống thuần nằm ngay ở đầu file.
- [linux.rs:1-56](../../../crates/platform/src/linux.rs#L1-L56) — phần đã port (`admin`, `apps`, `bookmarks`, `clipboard`, `dav`, `desktop_entry`, `disks`, `ffprobe`, `file_actions`, `file_chooser`, `file_details`, `file_manager`, `file_ops`, `folder_handler`, …); cái chưa port thì app lấy stand-in ([platform-glue](platform-glue.md)).
- Dependency thật: core + lang + remote ([Cargo.toml:14-16](../../../crates/platform/Cargo.toml#L14-L16)).

## Helper dùng chung bắt buộc

- `spawn_thread(name, f)`: luồng nền **có tên**; không spawn được thì log lại rồi bỏ `f` thay vì im lặng ([lib.rs:41-46](../../../crates/platform/src/lib.rs#L41-L46)).
- `os_code(err)`: mã lỗi hệ thống cho một dòng log (`"5"`), `"none"` khi lỗi không đến từ hệ thống — cho tiến trình con không khởi động được, vì message đã nói *cái gì*, log cần *mã nào* ([lib.rs:48-54](../../../crates/platform/src/lib.rs#L48-L54)).
- `paths`: thư mục Arke dưới `%APPDATA%`/`%LOCALAPPDATA%` (XDG config/state/cache ở hệ khác) — helper dùng chung bắt buộc theo [docs/architecture.md:93-94](../../../docs/architecture.md#L93-L94).
- Test của crate được phép `unwrap`/`panic` nhờ `#![cfg_attr(test, expect(...))]`: test fail phải dừng tại chỗ ([lib.rs:12-21](../../../crates/platform/src/lib.rs#L12-L21)).

## Ranh giới và luồng

- Văn bản hiển thị cho lỗi thuộc về app: `PlatformError` chỉ mang mã, app đổi sang `ShellError` có câu chữ theo locale ([docs/architecture.md:51-53](../../../docs/architecture.md#L51-L53)).
- App nhìn crate này qua [platform-glue](platform-glue.md) (`Shell`, `sys`, facade), không import thẳng module hệ thống — trừ code khai báo `#[cfg(windows)]` ([docs/architecture.md:55-58](../../../docs/architecture.md#L55-L58)).
- Port thêm hệ mới = thêm module bên cạnh, không sửa code chung ([lib.rs:5-7](../../../crates/platform/src/lib.rs#L5-L7)).
- `DriveEvent` là đường thiết bị báo lên UI thread ([lib.rs:67-91](../../../crates/platform/src/lib.rs#L67-L91)): `Leaving` (drive sắp bị rút — tab đang show thì rời đi), `Changed` (cắm/rút USB, đọc lại danh sách drive #330), `Dismounted` (image bị chương trình khác eject #1782), `Phones` (đọc lại danh sách điện thoại #292), `Icons` (chương trình báo icon/file type đổi #2364), `Renamed { from, to }` (thư mục đổi tên ngoài Arke thì tab theo tới path mới).
- CI build và test crate này trên Linux để Windows-only code không lọt vào phần chung ([docs/architecture.md:139-143](../../../docs/architecture.md#L139-L143)).

## Lệnh đặc thù

- `cargo nextest run -p arke-platform` — thử riêng layer này mà không dựng app; crate nằm trong nhóm portable nên CI còn chạy nó trên Linux ([docs/architecture.md:139-141](../../../docs/architecture.md#L139-L141)).
