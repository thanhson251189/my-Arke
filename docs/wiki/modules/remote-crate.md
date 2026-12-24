# arke-remote — SFTP, WebDAV, FTP và điện thoại

Các nguồn tệp từ xa (SFTP, WebDAV, FTP, điện thoại qua WPD) đứng sau trait `Fs` của `arke-core`, để Explorer duyệt/thao tác chúng như thư mục thường ([lib.rs:1-7](../../../crates/remote/src/lib.rs#L1-L7)).

## File chính

- [lib.rs:1-2](../../../crates/remote/src/lib.rs#L1-L2) — phạm vi crate: remote location sau `arke_core::Fs`; một thư mục từ xa là một path chứa URL của nó.
- [lib.rs:4-7](../../../crates/remote/src/lib.rs#L4-L7) — `RoutingFs` gửi path từ xa tới `Remotes` (nơi giữ kết nối); thao tác tệp (copy vào/ra, rename, delete) là method trên `Remotes`. Mọi thứ đều blocking nên phải chạy luồng nền, và mỗi bước mạng đều có timeout.
- [lib.rs:21-32](../../../crates/remote/src/lib.rs#L21-L32) — danh sách module: `creds`, `dav`, `error`, `ftp`, `hub`, `known_hosts`, `mtp`, `redirect` (và `http` trên Windows). `sftp`/`wpd` là backend tương ứng cho SFTP và Windows Portable Devices.
- [routing.rs:1-5](../../../crates/remote/src/routing.rs#L1-L5) — `RoutingFs` là `Fs` của app: URL từ xa đi `Remotes`, chỗ trong archive đi `ArchiveFs`, còn lại đi đĩa cục bộ; thứ chỉ trông giống một trong hai loại kia thì không đi đâu cả. Thư mục từ xa không được watcher thông báo thay đổi (SFTP/WebDAV không có), Arke liệt kê lại sau thao tác của chính nó và khi F5; thư mục trong archive liệt kê lại khi file archive đổi.
- [routing.rs:22-32](../../../crates/remote/src/routing.rs#L22-L32) — `RoutingFs` giữ ba đầu: `local: Arc<dyn Fs>`, `remotes: Arc<Remotes>`, `archives: Arc<dyn ArchiveFs>`; archive chỉ hiện như thư mục khi gọi `with_archives`.
- [hub.rs:1-4](../../../crates/remote/src/hub.rs#L1-L4) — `Remotes`: một API blocking duy nhất cho luồng nền, giữ một kết nối SFTP cho mỗi máy chủ (nối lại một lần nếu đứt) và các kết nối điều khiển nhàn của FTP, mật khẩu đã gõ trong phiên, và cache tải xuống cho preview/file mở.
- [hub.rs:26-31](../../../crates/remote/src/hub.rs#L26-L31) — hằng số chặn mạng: một request SFTP tối đa 60 s, một chunk chuyển tối đa 30 s chờ, chunk 256 KiB.

## Ranh giới và luồng

- Phân loại đường dẫn ở đây chỉ quyết "đọc bằng code nào"; câu hỏi "path có ở đĩa không" thuộc `arke_core::site` ở [core-directory-model](core-directory-model.md) — đừng rẽ nhánh theo prefix tự chế.
- Mọi I/O mạng chặn nên chỉ được gọi từ luồng nền; luồng UI không được chờ `Remotes` như nguyên tắc chung của `Fs` ([fs.rs:4-6](../../../crates/core/src/fs.rs#L4-L6)).
- Archive trên máy chủ/điện thoại **không** có đường dẫn `archive://` (xem [core-archive](core-archive.md)): nó được mở như file thường ở đó, hoặc chép về đây trước.
- Phần app của remote nằm trong [platform-glue](platform-glue.md) (`RemoteShell` bọc các call dính URL từ xa để thao tác tệp của Explorer chạy được cả trên máy chủ).

## Backend và thành phần hub

Nhìn vào các `use` đầu `hub.rs` là thấy đủ mảnh ghép của tầng này ([hub.rs:16-22](../../../crates/remote/src/hub.rs#L16-L22)):

- `creds::SecretStore` giữ bí mật đăng nhập, `known_hosts::KnownHosts` giữ khoá máy chủ đã biết (HostKey) cho SFTP.
- `dav::{DavClient, Transport}` là WebDAV; `sftp::{SftpConn, SshAuth}` là SFTP; `ftp` là FTP với kết nối điều khiển nhàn riêng.
- `mtp::{AccessBook, Device, Portable}` là điện thoại qua WPD/MTP — phía app, thiết bị được với tới qua tiến trình `--phone-host` riêng ở [media-and-hosts](media-and-hosts.md).
- `error::{HostKey, RemoteError, RemoteResult}` là kiểu lỗi dùng chung của hub; phân loại trước khi vào backend nằm ở `RoutingFs::new` — archive không hiện như thư mục nếu chưa gọi `with_archives` ([routing.rs:29-32](../../../crates/remote/src/routing.rs#L29-L32)).

## Quy ước riêng

- Thêm giao thức mới: một backend implements cùng giao diện hub đang dùng + đăng ký scheme vào phân loại URL; phải có timeout cho mọi bước mạng như [lib.rs:6-7](../../../crates/remote/src/lib.rs#L6-L7) yêu cầu.
- Bí mật đăng nhập qua `creds`/khoá đã biết (`known_hosts`); không log mật khẩu hay token vào bất cứ đâu.
- Test được phép unwrap/panic để dừng ngay tại lỗi đầu ([lib.rs:9-17](../../../crates/remote/src/lib.rs#L9-L17)).
- [routing.rs:11-20](../../../crates/remote/src/routing.rs#L11-L20) — `RoutingFs` dùng đúng các kiểu của core (`Entry`, tập trait `Fs` gồm `DirIter`/`Listed`/`Stale`, `site::{Site, off_disk, site_of}`) và đầu `Remotes` của chính crate này.
- [lib.rs:24](../../../crates/remote/src/lib.rs#L24) — backend FTP là module riêng không công khai (`mod ftp`), chỉ đi qua hub như các giao thức khác.
- [lib.rs:29-30](../../../crates/remote/src/lib.rs#L29-L30) — crate có `live_tests` riêng cho các backend sống (chạy thật với máy chủ/thiết bị) tách khỏi test thuần.
- [lib.rs:19](../../../crates/remote/src/lib.rs#L19) — crate có thư mục `locales` riêng với fallback `en`, cùng cơ chế `rust_i18n` như core.
- [hub.rs:24](../../../crates/remote/src/hub.rs#L24) — phần điện thoại của hub tách ở submodule `phone` cùng file với hub.
