# Lớp nối nền tảng trong app (Shell, sys, host)

Đây là ranh giới app–hệ điều hành ở phía app: những gì cần hệ điều hành đều qua đây trước khi xuống crate [platform-crate](platform-crate.md). Ba loại seam: `Shell` (test thay bằng fake được), `sys` (hàm thường, cùng chữ ký mọi hệ), và facade cho mảnh lớn có kiểu trung lập riêng ([platform.rs:4-12](../../../crates/app/src/platform.rs#L4-L12)).

## File chính

- [platform.rs:14-21](../../../crates/app/src/platform.rs#L14-L21) — code của hệ điều hành tự nó nằm trong crate `arke-platform` (không phụ thuộc app); phần ở lại đây là keo cần app: impl `Shell`, các facade, và phần của từng hệ dùng settings/giao thức instance/text đã dịch/GPUI. Crate cần gì từ app thì truyền vào (User-Agent, nhãn đã dịch, settings đọc theo nhu cầu, hook kéo-thả của GPUI).
- [shell.rs:1-4](../../../crates/app/src/shell.rs#L1-L4) — tài liệu của trait `Shell`; impl thật là `SystemShell` ở `platform/windows.rs`, test dùng fake. Method chặn hoặc chạy code bên thứ ba (`load_places`, `open`) phải gọi ngoài luồng UI; method thuần (`expand_env`, `format_time`) gọi trên luồng UI được.
- `crates/app/src/platform/` chọn theo `cfg`: thư mục con `windows/`, `linux/`, `unported/` đứng sau facade cùng tên (`sys.rs`, `takeover.rs`, `tray.rs`, `http.rs`, `context_menu.rs`, `hotkey.rs`). Hệ chưa port trả "không hỗ trợ" để code chung không âm thầm phụ thuộc Windows ([platform.rs:23-27](../../../crates/app/src/platform.rs#L23-L27)).
- [child_hosts.rs:1-3](../../../crates/app/src/child_hosts.rs#L1-L3) — khởi động các tiến trình phụ ẩn (menu, thumb, video, phone); mỗi host không cửa sổ, không residency, không settings ([child_hosts.rs:12-16](../../../crates/app/src/child_hosts.rs#L12-L16)).
- [host_pipe.rs:1-3](../../../crates/app/src/host_pipe.rs#L1-L3) — giao thức chung với host: một JSON mỗi dòng trên stdin/stdout của host, frame byte thô cho dữ liệu lớn.
- [remote_shell.rs:1-6](../../../crates/app/src/remote_shell.rs#L1-L6) — `RemoteShell` bọc shell Windows và nhận mọi call dính URL từ xa, nên copy/rename/delete/clipboard chạy được cả trên máy chủ.
- [lib.rs:246-250](../../../crates/app/src/lib.rs#L246-L250) — gỡ cài đặt chạy ngay từ CLI trước `app_main`, không cần cửa sổ: gỡ Arke khỏi máy cho cả package manager.

## Shell host — vì sao menu ngữ cảnh chạy ở tiến trình khác

Menu "More options" của Windows được đọc và gọi trong `arke.exe --shell-host`; Arke không bao giờ nạp shell extension của bên thứ ba vào tiến trình mình, nên extension crash/treo không kéo sập Arke ([shell_host.rs:1-5](../../../crates/app/src/shell_host.rs#L1-L5)). Cơ chế đã kiểm chứng trong file đó:

- Một host standby ấm sẵn từ nền, cộng một *spare* ấm ở mức ưu tiên thấp bằng đúng các loại mục vừa bị click phải; cái học được lưu lại cho lần khởi động sau.
- Không trả lời sau `QUERY_TIMEOUT` ⇒ host kẹt, bị diệt và thay ở request sau; menu đọc trọn từng cái một nên thời gian chờ phía sau menu khác không tính vào hạn ([shell_host.rs:11-16](../../../crates/app/src/shell_host.rs#L11-L16)).
- Menu chậm được mô tả trong log (chờ host bao lâu, extension thêm mục bao lâu, submenu nào chậm) và submenu để hở được điền ngay sau khi menu hiện.
- Item được gọi chạy trong chính host đã đọc nó, host đó rồi nghỉ hưu (không nhận request mới, thoát khi cửa sổ của nó đóng đủ lâu) và spare thế chỗ ngay.
- Khi không còn cửa sổ và người dùng đang vắng (khoá máy, tắt màn hình, ngủ), host standby/spare bị dừng và dựng lại trước khi họ quay lại — cùng quy tắc với GPU ở [app-bootstrap](app-bootstrap.md).

## Host phụ và gỡ cài đặt

- [uninstall.rs:1-7](../../../crates/app/src/uninstall.rs#L1-L7) — gỡ Arke khỏi máy đi từng bước và báo từng bước, bước hỏng không dừng các bước còn lại: tắt tiến trình thường trú, gỡ search service nếu có, trả thư mục về File Explorer, xoá shortcut…; gọi được cả từ Settings › About › "Remove Arke from this PC" lẫn `arke --uninstall` cho package manager.
- [shell_host.rs:17-20](../../../crates/app/src/shell_host.rs#L17-L20) — menu đọc chậm từ 1 s trở lên được mô tả trong log (chờ host bao lâu, extension thêm mục bao lâu, submenu nào điền lâu) và các submenu đó từ đó được để hở rồi điền sau, như File Explorer.
- [shell_host.rs:21-23](../../../crates/app/src/shell_host.rs#L21-L23) — mục được gọi chạy trong chính host đã đọc menu (vài lệnh mở dialog hoặc chạy nền tiếp), host đó rồi nghỉ hưu không nhận request mới và thoát khi cửa sổ của nó đóng đủ lâu.
- [shell_host.rs:24-31](../../../crates/app/src/shell_host.rs#L24-L31) — spare ấm ở ưu tiên thấp bằng đúng loại mục vừa click phải lần trước (học được lưu cho lần khởi động sau): lần đầu đọc menu thường tốn 2,5–9,4 s trên máy dev nếu không ấm, còn spare ấm chỉ chậm hơn host nóng vài mili giây; loại nào nó treo/chết thì bị loại khỏi danh sách ấm từ đó.
- [child_hosts.rs:8-10](../../../crates/app/src/child_hosts.rs#L8-L10) — phía app của ba host trên Windows (thumb, phone, shell) và video host được nạp cùng chỗ này; host Linux không có menu/thumb host.

## Ranh giới

- **Không gọi ngược:** `crates/platform/` không được biết tới app hay GPUI; cần gì từ app thì app truyền vào lúc khởi tạo ([platform.rs:14-21](../../../crates/app/src/platform.rs#L14-L21)).
- Chữ hiển thị cho người dùng của lỗi nền tảng nằm ở phía app (`shell.rs`), không nằm trong crate.
- Module chỉ khai báo trên Windows (`uninstall`, legacy tools) gọi thẳng `crate::platform::windows` ([platform.rs:23-24](../../../crates/app/src/platform.rs#L23-L24)); muốn thêm tính năng chỉ-Windows thì theo đúng mẫu này, đừng rò Win32 ra code chung.
- Thay một mảnh `unported` bằng bản Linux thật làm trong `platform/linux.rs` rồi chuyển tiếp, giữ nguyên chữ ký facade ([platform.rs:25-27](../../../crates/app/src/platform.rs#L25-L27)).
- [platform.rs:29-31](../../../crates/app/src/platform.rs#L29-L31) — facade `context_menu` chỉ khai báo trên Windows vì chỉ menu host đọc nó; hệ khác không có mảnh này.
- [child_hosts.rs:26-32](../../../crates/app/src/child_hosts.rs#L26-L32) — `run_video_host` không bị khoá `cfg(windows)` như hai host còn lại: cả hai hệ đều có tiến trình phát video riêng, khác nhau ở decoder phía dưới.
