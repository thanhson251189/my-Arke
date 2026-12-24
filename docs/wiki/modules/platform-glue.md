# Lớp nối nền tảng trong app (Shell, sys, host)

Ranh giới giữa Arke và hệ điều hành có ba khe, khai báo ngay đầu file ([platform.rs:1-27](../../../crates/app/src/platform.rs#L1-L27)):

| Khe | Là gì | Dùng khi |
| --- | --- | --- |
| `crate::shell::Shell` | trait cho mọi thứ test thay bằng fake | thao tác tệp, menu hệ thống, nơi/chỗ, icon ([platform.rs:5-6](../../../crates/app/src/platform.rs#L5-L6)) |
| `platform::sys` | hàm thường, cùng chữ ký trên mọi hệ | truy vấn hệ thống test không cần thay ([sys.rs:1-3](../../../crates/app/src/platform/sys.rs#L1-L3)) |
| Facade | `takeover`, `tray`, `http`, `context_menu` | mảnh lớn có kiểu trung lập riêng ([platform.rs:9-12](../../../crates/app/src/platform.rs#L9-L12)) |

## File chính

- [platform.rs:30-58](../../../crates/app/src/platform.rs#L30-L58) — chọn theo `cfg`: `windows`, `linux`, hay `unported` đứng sau cùng tên facade.
- [shell.rs:1-4](../../../crates/app/src/shell.rs#L1-L4) — tài liệu của trait; [shell.rs:1090](../../../crates/app/src/shell.rs#L1090) — `trait Shell: Send + Sync + 'static`.
- [platform/windows.rs:1-3](../../../crates/app/src/platform/windows.rs#L1-L3) — `SystemShell`: known folders, ổ đĩa, `ShellExecuteExW`, định dạng thời gian; code Windows thuần nằm ở [arke-platform](platform-crate.md) và được re-export lại đây.
- [platform/unported.rs:1-3](../../../crates/app/src/platform/unported.rs#L1-L3) — hệ chưa port trả "không hỗ trợ" để code chung không âm thầm phụ thuộc Windows; [platform/linux.rs:1-3](../../../crates/app/src/platform/linux.rs#L1-L3) thay dần từng cái.
- [child_hosts.rs:1-3](../../../crates/app/src/child_hosts.rs#L1-L3) — khởi động các tiến trình phụ ẩn (menu, thumb, video).
- [host_pipe.rs:1-3](../../../crates/app/src/host_pipe.rs#L1-L3) — giao thức chung với host: một JSON mỗi dòng trên stdin/stdout, frame `Out::Bytes` cho dữ liệu lớn.
- [remote_shell.rs:1-4](../../../crates/app/src/remote_shell.rs#L1-L4) — `RemoteShell` bọc shell Windows và nhận mọi call dính URL từ xa, nên copy/rename/delete và clipboard chạy được cả trên máy chủ.
- [uninstall.rs:1-2](../../../crates/app/src/uninstall.rs#L1-L2) — gỡ Arke khỏi máy, cả từ CLI cho package manager.

## Shell host — vì sao menu ngữ cảnh chạy ở tiến trình khác

Menu "More options" của Windows được đọc và gọi trong `arke.exe --shell-host`; Arke không bao giờ nạp shell extension của bên thứ ba vào tiến trình mình ([shell_host.rs:1-5](../../../crates/app/src/shell_host.rs#L1-L5)). Cơ chế đã kiểm chứng trong file đó:

- Một host standby ấm sẵn, cộng một *spare* ấm ở mức ưu tiên thấp bằng đúng các loại mục vừa bị click phải ([shell_host.rs:24-31](../../../crates/app/src/shell_host.rs#L24-L31)); cái learn được lưu lại cho lần khởi động sau ([shell_host/learned.rs:1-2](../../../crates/app/src/shell_host/learned.rs#L1-L2)).
- Không trả lời sau `QUERY_TIMEOUT` ⇒ host kẹt, bị diệt và thay ([shell_host.rs:11-16](../../../crates/app/src/shell_host.rs#L11-L16)); menu chậm được mô tả trong log và submenu để hở được điền ngay sau khi menu hiện ([shell_host.rs:17-20](../../../crates/app/src/shell_host.rs#L17-L20)).
- Host bị thay sau `RECYCLE_AFTER` lượt đọc vì một số extension bỏ lại thread mỗi lần nạp ([shell_host.rs:34-37](../../../crates/app/src/shell_host.rs#L34-L37)).
- Khi không còn cửa sổ và người dùng đang vắng (khoá máy, tắt màn hình, ngủ), host standby/spare/retired bị dừng và dựng lại trước khi họ quay lại ([shell_host.rs:39-42](../../../crates/app/src/shell_host.rs#L39-L42), [shell_host/away.rs:1-3](../../../crates/app/src/shell_host/away.rs#L1-L3)).

## Ranh giới

- Code chỉ tồn tại trên Windows theo bản chất (uninstaller, legacy tools, host menu) khai báo dưới `#[cfg(windows)]` và được gọi thẳng `arke_platform::windows`; còn lại đi qua facade ([docs/architecture.md:55-58](../../../docs/architecture.md#L55-L58)).
- Platform cần gì của app (setting, từ đã dịch, version) thì app *truyền vào*; [arke-platform](platform-crate.md) không được phụ thuộc ngược lại ([platform.rs:14-21](../../../crates/app/src/platform.rs#L14-L21)).
- Text hiển thị cho lỗi hệ thống thuộc về app: `PlatformError` đổi thành `ShellError` ([docs/architecture.md:51-53](../../../docs/architecture.md#L51-L53)).
