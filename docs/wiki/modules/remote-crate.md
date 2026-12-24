# arke-remote — SFTP, WebDAV, FTP và điện thoại

Toàn bộ nguồn tệp từ xa đứng sau chính trait [`arke_core::Fs`](core-directory-model.md), nên app không có nhánh code "từ xa" rải rác ([lib.rs:1-7](../../../crates/remote/src/lib.rs#L1-L7)). Một thư mục từ xa chỉ là `PathBuf` chứa URL (`sftp://me@host/docs`); [hub.rs](../../../crates/remote/src/hub.rs) giữ kết nối, thao tác tệp (copy ra/vào, rename, delete) là method trên `Remotes` ([lib.rs:4-7](../../../crates/remote/src/lib.rs#L4-L7)).

## File chính

- [hub.rs:1-4](../../../crates/remote/src/hub.rs#L1-L4) — `Remotes`: một kết nối SFTP mỗi server (rớt thì thử reconnect **một lần**), connection điều khiển idle của FTP, mật khẩu nhập trong phiên này, và cache tải trước cho preview/mở tệp; [hub.rs:70](../../../crates/remote/src/hub.rs#L70) khai báo, [hub.rs:54](../../../crates/remote/src/hub.rs#L54) `RemotesConfig`; API re-export ở [lib.rs:48](../../../crates/remote/src/lib.rs#L48).
- [routing.rs:1-7](../../../crates/remote/src/routing.rs#L1-L7) — `RoutingFs` là `Fs` của app: URL từ xa → `Remotes`, chỗ trong archive → `ArchiveFs`, đĩa → file system cục bộ, và "trông giống" nhưng không phải → không đâu cả; [routing.rs:23](../../../crates/remote/src/routing.rs#L23) struct, [routing.rs:88](../../../crates/remote/src/routing.rs#L88) `impl Fs for RoutingFs`.
- [dav.rs:1-7](../../../crates/remote/src/dav.rs#L1-L7) — WebDAV theo RFC 4918 (PROPFIND depth 1, GET/PUT/MKCOL/MOVE/DELETE) qua trait `Transport` (WinHTTP trong Arke ⇒ dùng cert store và proxy của Windows), **chỉ Basic và chỉ qua HTTPS** hoặc tới chính máy này.
- [ftp.rs:1-12](../../../crates/remote/src/ftp.rs#L1-L12) — FTP trên socket thô, **không mã hoá** và người dùng được báo trước lần nối đầu; chỉ passive (EPSV rồi PASV); kết nối dữ liệu luôn tới host của kết nối điều khiển bất kể server khai báo địa chỉ nào; đọc thư mục bằng MLSD, không có thì LIST (Unix/DOS); tên UTF-8, không hợp lệ thì GBK và ghi lại đúng như đã đọc.
- [sftp.rs:1-3](../../../crates/remote/src/sftp.rs#L1-L3) — SFTP qua `russh`: timeout ở từng bước, host key đối chiếu known_hosts, đăng nhập bằng key file, mật khẩu hoặc SSH agent đang chạy (OpenSSH của Windows hoặc Pageant).
- [mtp.rs:1-10](../../../crates/remote/src/mtp.rs#L1-L10) — điện thoại `mtp://<device>/<path>` qua WPD thuần Windows: object chỉ có id nên phải liệt kê mới biết con; backend nhớ id theo path để khỏi list lại chuỗi thư mục cha; ghi chỉ tới giới hạn device cho phép (storage read-only, lệnh có/không).
- [creds.rs:1-3](../../../crates/remote/src/creds.rs#L1-L3) — mật khẩu đã lưu nằm trong Windows Credential Manager (`Arke:<scheme>://<user>@<host>:<port>`), chỉ ghi khi user tick "Remember", **không** bao giờ nằm trong settings hay file nào của Arke.
- [known_hosts.rs:1-6](../../../crates/remote/src/known_hosts.rs#L1-L6) — host key theo format OpenSSH nhưng ở `%APPDATA%\Arke\known_hosts`, không đụng `~/.ssh`; dòng hashed `|1|` và `@revoked` bỏ qua chứ không viết lại.
- [redirect.rs:1-8](../../../crates/remote/src/redirect.rs#L1-L8) — redirect cùng server thì theo nguyên request kể cả sign-in; sang server khác chỉ khi user đã cho phép location đó (#381, #1404) và **không** mang theo sign-in, vì mật khẩu chỉ thuộc server của location đó; ngoài ra là hỏi user; https → http không bao giờ theo.
- `testing*` modules và `live_tests.rs` chỉ tồn tại khi `test`/`test-support` ([lib.rs:29-43](../../../crates/remote/src/lib.rs#L29-L43)) để app và CI giả server.

## Ranh giới và luồng

- **Tất cả blocking**: phải chạy trên luồng nền, và mỗi bước mạng đều có timeout ([lib.rs:6-7](../../../crates/remote/src/lib.rs#L6-L7)).
- Thư mục từ xa **không được watch** (SFTP/WebDAV không có notification) ⇒ Arke tự liệt kê lại sau thao tác của mình và khi F5; thư mục trong archive reload khi file archive đổi ([routing.rs:3-6](../../../crates/remote/src/routing.rs#L3-L6)).
- Chỉ đường dẫn trên đĩa mới được xuống hệ thống — `RemoteShell` (app) chặn phần còn lại ([docs/architecture.md:83-84](../../../docs/architecture.md#L83-L84)); phía app, `RemoteShell` bọc shell Windows để copy/rename/delete/clipboard chạy được cả trên server ([remote_shell.rs:1-4](../../../crates/app/src/remote_shell.rs#L1-L4)).
- `is_remote` chỉ trả lời "có ở server không" ở những nơi đúng là câu hỏi đó; "không" **không** nghĩa là ở đĩa ([site.rs:11-13](../../../crates/core/src/site.rs#L11-L13)).
- Khác với `PlatformError`, `RemoteError` tự mang chữ hiển thị cho user qua bảng locale riêng của crate ([error.rs:1-7](../../../crates/remote/src/error.rs#L1-L7), [lib.rs:19](../../../crates/remote/src/lib.rs#L19)).
- WPD/MTP không chạy trong tiến trình Arke mà qua `--phone-host` ([media-and-hosts.md](media-and-hosts.md)).
- Crate chỉ phụ thuộc `arke-core` ([Cargo.toml:10](../../../crates/remote/Cargo.toml#L10)); `arke-platform` mới phụ thuộc nó ([Cargo.toml:14-16](../../../crates/platform/Cargo.toml#L14-L16)).
