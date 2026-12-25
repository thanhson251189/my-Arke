# arke-remote — SFTP, WebDAV, FTP và điện thoại

Các nguồn tệp từ xa (SFTP, WebDAV, FTP, điện thoại qua WPD) đứng sau trait `Fs` của `arke-core`, để Explorer duyệt/thao tác chúng như thư mục thường ([lib.rs:5-11](../../../crates/remote/src/lib.rs#L5-L11)).

## File chính

- [lib.rs:5-6](../../../crates/remote/src/lib.rs#L5-L6) — phạm vi crate: remote location sau `arke_core::Fs`; một thư mục từ xa là một path chứa URL của nó.
- [lib.rs:8-11](../../../crates/remote/src/lib.rs#L8-L11) — `RoutingFs` gửi path từ xa tới `Remotes` (nơi giữ kết nối); thao tác tệp (copy vào/ra, rename, delete) là method trên `Remotes`. Mọi thứ đều blocking nên phải chạy luồng nền, và mỗi bước mạng đều có timeout.
- [lib.rs:25-36](../../../crates/remote/src/lib.rs#L25-L36) — danh sách module: `creds`, `dav`, `error`, `ftp`, `hub`, `known_hosts`, `mtp`, `redirect` (và `http` trên Windows). `sftp`/`wpd` là backend tương ứng cho SFTP và Windows Portable Devices.
- [routing.rs:5-9](../../../crates/remote/src/routing.rs#L5-L9) — `RoutingFs` là `Fs` của app: URL từ xa đi `Remotes`, chỗ trong archive đi `ArchiveFs`, còn lại đi đĩa cục bộ; thứ chỉ trông giống một trong hai loại kia thì không đi đâu cả. Thư mục từ xa không được watcher thông báo thay đổi (SFTP/WebDAV không có), Arke liệt kê lại sau thao tác của chính nó và khi F5; thư mục trong archive liệt kê lại khi file archive đổi.
- [routing.rs:26-36](../../../crates/remote/src/routing.rs#L26-L36) — `RoutingFs` giữ ba đầu: `local: Arc<dyn Fs>`, `remotes: Arc<Remotes>`, `archives: Arc<dyn ArchiveFs>`; archive chỉ hiện như thư mục khi gọi `with_archives`.
- [hub.rs:5-8](../../../crates/remote/src/hub.rs#L5-L8) — `Remotes`: một API blocking duy nhất cho luồng nền, giữ một kết nối SFTP cho mỗi máy chủ (nối lại một lần nếu đứt) và các kết nối điều khiển nhàn của FTP, mật khẩu đã gõ trong phiên, và cache tải xuống cho preview/file mở.
- [hub.rs:30-35](../../../crates/remote/src/hub.rs#L30-L35) — hằng số chặn mạng: một request SFTP tối đa 60 s, một chunk chuyển tối đa 30 s chờ, chunk 256 KiB.

## Ranh giới và luồng

- Phân loại đường dẫn ở đây chỉ quyết "đọc bằng code nào"; câu hỏi "path có ở đĩa không" thuộc `arke_core::site` ở [core-directory-model](core-directory-model.md) — đừng rẽ nhánh theo prefix tự chế.
- Mọi I/O mạng chặn nên chỉ được gọi từ luồng nền; luồng UI không được chờ `Remotes` như nguyên tắc chung của `Fs` ([fs.rs:8-10](../../../crates/core/src/fs.rs#L8-L10)).
- Archive trên máy chủ/điện thoại **không** có đường dẫn `archive://` (xem [core-archive](core-archive.md)): nó được mở như file thường ở đó, hoặc chép về đây trước.
- Phần app của remote nằm trong [platform-glue](platform-glue.md) (`RemoteShell` bọc các call dính URL từ xa để thao tác tệp của Explorer chạy được cả trên máy chủ).

## Backend và thành phần hub

Nhìn vào các `use` đầu `hub.rs` là thấy đủ mảnh ghép của tầng này ([hub.rs:20-26](../../../crates/remote/src/hub.rs#L20-L26)):

- `creds::SecretStore` giữ bí mật đăng nhập, `known_hosts::KnownHosts` giữ khoá máy chủ đã biết (HostKey) cho SFTP.
- `dav::{DavClient, Transport}` là WebDAV; `sftp::{SftpConn, SshAuth}` là SFTP; `ftp` là FTP với kết nối điều khiển nhàn riêng.
- `mtp::{AccessBook, Device, Portable}` là điện thoại qua WPD/MTP — phía app, thiết bị được với tới qua tiến trình `--phone-host` riêng ở [media-and-hosts](media-and-hosts.md).
- `error::{HostKey, RemoteError, RemoteResult}` là kiểu lỗi dùng chung của hub; phân loại trước khi vào backend nằm ở `RoutingFs::new` — archive không hiện như thư mục nếu chưa gọi `with_archives` ([routing.rs:33-36](../../../crates/remote/src/routing.rs#L33-L36)).

## Quy ước riêng

- Thêm giao thức mới: một backend implements cùng giao diện hub đang dùng + đăng ký scheme vào phân loại URL; phải có timeout cho mọi bước mạng như [lib.rs:10-11](../../../crates/remote/src/lib.rs#L10-L11) yêu cầu.
- Bí mật đăng nhập qua `creds`/khoá đã biết (`known_hosts`); không log mật khẩu hay token vào bất cứ đâu.
- Test được phép unwrap/panic để dừng ngay tại lỗi đầu ([lib.rs:13-21](../../../crates/remote/src/lib.rs#L13-L21)).
- [routing.rs:15-24](../../../crates/remote/src/routing.rs#L15-L24) — `RoutingFs` dùng đúng các kiểu của core (`Entry`, tập trait `Fs` gồm `DirIter`/`Listed`/`Stale`, `site::{Site, off_disk, site_of}`) và đầu `Remotes` của chính crate này.
- [lib.rs:28](../../../crates/remote/src/lib.rs#L28) — backend FTP là module riêng không công khai (`mod ftp`), chỉ đi qua hub như các giao thức khác.
- [lib.rs:33-34](../../../crates/remote/src/lib.rs#L33-L34) — crate có `live_tests` riêng cho các backend sống (chạy thật với máy chủ/thiết bị) tách khỏi test thuần.
- [lib.rs:23](../../../crates/remote/src/lib.rs#L23) — crate có thư mục `locales` riêng với fallback `en`, cùng cơ chế `rust_i18n` như core.
- [hub.rs:28](../../../crates/remote/src/hub.rs#L28) — phần điện thoại của hub tách ở submodule `phone` cùng file với hub.
