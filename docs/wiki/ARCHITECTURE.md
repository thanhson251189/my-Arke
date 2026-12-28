# my-Arke — Kiến trúc tổng quan

Repo là fork của [Arke](https://github.com/Koimsurai/Arke): trình duyệt tệp cho Windows (Linux đang port) viết bằng Rust trên GPUI, theo đuổi nguyên tắc "không bao giờ treo" — mọi I/O tệp nằm ngoài luồng UI. `arke.exe` chỉ gọi `arke_app::run` ([main.rs:5-13](../../crates/app/src/main.rs#L5-L13)), toàn bộ logic nằm trong thư viện để test và benchmark dùng chung một code. Nhánh `my-app` thêm năm tính năng fork sau module riêng có công tắc, tắt là chạy y hệt upstream ([fork.rs:5-6](../../crates/app/src/fork.rs#L5-L6)).

Workspace Cargo gồm 12 crate + 3 tool ([Cargo.toml:1-20](../../Cargo.toml#L1-L20)); `default-members` là `arke-app` và `arke-indexd` (từ 0.15.2 thêm `crates/channel` / `arke-channel` bọc `flume`).

## Bản đồ module

| Module | Nhiệm vụ | Phụ thuộc | Chi tiết |
| --- | --- | --- | --- |
| App bootstrap, Settings và phiên | Điểm vào, tiến trình thường trú, `settings.json` + `session.json` | core, ui, platform-glue | [app-bootstrap.md](modules/app-bootstrap.md) |
| Explorer — một tab duyệt tệp | Danh sách ảo hoá, xem trước, tường ảnh, menu ngữ cảnh | core, ui, platform-glue, media | [explorer.md](modules/explorer.md) |
| Workspace — cửa sổ, tab, trang | Khung cửa sổ, dải tab, sidebar, Home/Settings/Thùng rác | explorer, ui, commands | [workspace.md](modules/workspace.md) |
| Lớp nối nền tảng trong app | Trait `Shell`, `sys`, facade, các tiến trình host | arke-platform, core, remote | [platform-glue.md](modules/platform-glue.md) |
| Lệnh, bố cục menu và khay | Sổ đăng ký lệnh, layout menu ngữ cảnh, icon khay | app-bootstrap, ui | [commands-menus.md](modules/commands-menus.md) |
| Thumbnail, icon và host media | Cache ảnh thu nhỏ + tiến trình video/thumb/phone tách riêng | core, formats, platform | [media-and-hosts.md](modules/media-and-hosts.md) |
| Tính năng của fork | copy-names / copy-by-list / rename-by-list / branding / updater + đồng bộ upstream | explorer, workspace, tooling | [fork-features.md](modules/fork-features.md) |
| arke-core — mô hình thư mục | `Fs`, `DirModel`, sắp xếp/lọc, `DirService`, theo dõi thư mục | formats | [core-directory-model.md](modules/core-directory-model.md) |
| arke-core — chỉ mục & tìm kiếm | Chỉ mục toàn máy, fuzzy, tìm nội dung, daemon `indexd` | core model | [core-index-search.md](modules/core-index-search.md) |
| arke-core — nén | zip/tar/7z/RAR, đường dẫn `archive://` | core model | [core-archive.md](modules/core-archive.md) |
| arke-platform | Mọi lời gọi OS sau kiểu trung lập | core, remote, lang | [platform-crate.md](modules/platform-crate.md) |
| arke-ui | Design token, control, chrome, popup, motion | core | [ui-crate.md](modules/ui-crate.md) |
| arke-remote | SFTP/WebDAV/FTP/WPD sau `Fs` | core | [remote-crate.md](modules/remote-crate.md) |
| arke-formats, -lang, -notes | Ba crate lá: định dạng tệp, danh sách ngôn ngữ, release notes | (không) | [formats-lang-notes.md](modules/formats-lang-notes.md) |
| Công cụ, CI và đóng gói | xtask, alias, source check, workflow, packaging | (toàn repo) | [tooling-and-release.md](modules/tooling-and-release.md) |

## Chiều phụ thuộc crate

Theo bảng crate trong [docs/architecture.md:9-21](../../docs/architecture.md#L9-L21); mũi tên chỉ "phụ thuộc vào", dependency chỉ đi xuống, không crate nào phụ thuộc `arke-app` ([docs/architecture.md:26-27](../../docs/architecture.md#L26-L27)).

```mermaid
graph TD
    APP["arke-app"] --> CORE["arke-core"]
    APP --> UI["arke-ui"]
    APP --> PLAT["arke-platform"]
    APP --> REM["arke-remote"]
    APP --> IDX["arke-indexd"]
    APP --> VID["arke-video"]
    APP --> LANG["arke-lang / arke-notes"]
    UI --> CORE
    PLAT --> CORE
    PLAT --> REM
    PLAT --> LANG
    REM --> CORE
    IDX --> CORE
    CORE --> FMT["arke-formats"]
    VHOST["arke-video-host"] --> VID
```

Chỉ `arke-app` và `arke-ui` được phụ thuộc GPUI ([docs/architecture.md:26-27](../../docs/architecture.md#L26-L27)); `arke-video-host` là chương trình riêng trên Linux để `arke` khởi động được ở máy chưa cài GStreamer ([video/src/lib.rs:8-11](../../crates/video/src/lib.rs#L8-L11)).

## Luồng chính

1. Người dùng mở một thư mục → `Explorer` (một tab) gửi yêu cầu cho `DirService`, dịch vụ này tạo luồng nền riêng cho từng lượt liệt kê và báo về qua kênh `flume` ([explorer.rs:9-11](../../crates/app/src/explorer.rs#L9-L11)).
2. Kết quả vào `DirModel` dạng delta tăng dần, UI chỉ vẽ lại theo revision counter ([model.rs:16-33](../../crates/core/src/model.rs#L16-L33)).
3. Mọi đường dẫn đi qua `arke_core::site` để biết nó ở đĩa, trên máy chủ hay trong archive ([site.rs:5-17](../../crates/core/src/site.rs#L5-L17)); `RoutingFs` quyết định đọc bằng code nào ([routing.rs:5-9](../../crates/remote/src/routing.rs#L5-L9)).
4. Tìm toàn máy dùng chỉ mục riêng, nạp cache trước rồi mới rebuild nền ([index_service.rs:7-9](../../crates/core/src/index_service.rs#L7-L9)); trên Windows thay đổi được lấy từ USN journal qua daemon `arke --indexd` ([journal.rs:7-14](../../crates/core/src/journal.rs#L7-L14)).

## Điểm vào và lệnh

- Điểm vào người dùng: `arke [path]`, cùng các chế độ nội bộ `--shell-host`, `--thumb-host`, `--video-host`, `--phone-host`, `--overlay-host`, `--api <json>`, `--indexd` ([lib.rs:5-40](../../crates/app/src/lib.rs#L5-L40)).
- Đơn vị thứ hai: `arke.exe --api <json>` nói chuyện với tiến trình thường trú qua named pipe ([instance.rs:7-10](../../crates/app/src/instance.rs#L7-L10)).
- Chạy dev: `cargo arke`. Kiểm tra: `cargo fmt --all`, `cargo lint`, `cargo nextest run --workspace` ([alias](../../.cargo/config.toml#L6-L11), [CONTRIBUTING.md:40-46](../../CONTRIBUTING.md#L40-L46)).
- Quy ước ranh giới crate còn lại: [docs/architecture.md](../../docs/architecture.md) — bản wiki này chỉ tóm lại và trỏ vào dòng code.

## Ranh giới của fork

`main` chỉ fast-forward theo upstream; mọi sửa đổi nằm trên `my-app`, mỗi tính năng một module riêng có công tắc trong Settings ([MY_CHANGES.md:20-23](../../MY_CHANGES.md#L20-L23)) và đánh dấu `// FORK(<tên>)` tại chỗ nối (hơn 160 chỗ trong `crates/`). Trước khi sửa code gốc, đọc bảng chỗ nối trong [MY_CHANGES.md:35-55](../../MY_CHANGES.md#L35-L55) và chi tiết trong `docs/fork/`.
