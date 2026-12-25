# my-Arke — Repo Wiki

_Chế độ: `lite` · Modules: 0/15._

- [Kiến trúc tổng quan](ARCHITECTURE.md)

## Modules

- [App bootstrap, Settings và phiên làm việc](modules/app-bootstrap.md) — _stale_ — Điểm vào arke.exe, điều phối tiến trình thường trú, lưu settings debounce và phiên làm việc.
- [Explorer — một tab duyệt tệp](modules/explorer.md) — _stale_ — Pane GPUI vẽ danh sách ảo hoá, xem trước, tường ảnh và menu ngữ cảnh của một tab.
- [Workspace — cửa sổ, tab và các trang](modules/workspace.md) — _stale_ — Gốc nhìn của cửa sổ: khung, dải tab, sidebar và những trang phủ lên tab (Home, Settings, Thùng rác).
- [Lớp nối nền tảng trong app (Shell, sys, host)](modules/platform-glue.md) — _stale_ — Ranh giới app-hệ-điều-hành: trait Shell, sys, các facade và tiến trình host chạy ngoài app.
- [Lệnh, bố cục menu và khay hệ thống](modules/commands-menus.md) — _stale_ — Sổ đăng ký lệnh dùng chung cho palette và trình sửa phím tắt, bố cục menu ngữ cảnh và icon khay.
- [Thumbnail, icon và các host media ngoài tiến trình](modules/media-and-hosts.md) — _stale_ — Cache ảnh thu nhỏ/icon của app cùng giao thức và tiến trình tách riêng để giải mã video/audio/điện thoại.
- [Tính năng của fork (My Arke)](modules/fork-features.md) — _stale_ — Năm tính năng fork thêm lên upstream (mỗi cái có công tắc Settings, chỗ nối đánh dấu FORK(...)), kèm workflow phát hành và đồng bộ upstream tự động.
- [arke-core — mô hình thư mục và dịch vụ nền](modules/core-directory-model.md) — _stale_ — Cổng Fs, mô hình DirModel, sắp xếp/lọc, dịch vụ liệt kê và theo dõi thư mục chạy nền.
- [arke-core — chỉ mục và tìm kiếm toàn máy](modules/core-index-search.md) — _stale_ — Chỉ mục tên tệp kiểu Everything, tìm fuzzy trong cây thư mục, tìm nội dung và daemon indexd.
- [arke-core — nén và lưu trữ dưới dạng thư mục](modules/core-archive.md) — _stale_ — Đọc zip/tar/7z/RAR, đường dẫn archive:// và cổng Fs cho vị trí bên trong file nén.
- [arke-platform — tầng hệ điều hành](modules/platform-crate.md) — _stale_ — Toàn bộ lời gọi OS nằm sau kiểu trung lập, tách theo hệ: windows/ và linux/.
- [arke-ui — design system và widget GPUI](modules/ui-crate.md) — _stale_ — Token theme, các control dùng chung, chrome cửa sổ, popup, motion và a11y.
- [arke-remote — SFTP, WebDAV, FTP và điện thoại](modules/remote-crate.md) — _stale_ — Các nguồn tệp từ xa đứng sau Fs, hub giữ kết nối và RoutingFs phân luồng đĩa/máy chủ/archive.
- [arke-formats, arke-lang, arke-notes](modules/formats-lang-notes.md) — _stale_ — Ba crate lá: phân tích định dạng tệp, danh sách ngôn ngữ và định dạng release notes.
- [Công cụ, CI và đóng gói](modules/tooling-and-release.md) — _stale_ — Workspace Cargo, alias, xtask, test nguồn, CI, packaging Linux và installer Inno Setup.

_Tự sinh bằng `scripts/sync_index.py` — không sửa tay._
