# Công cụ phát triển, lint và phát hành

Không gian làm việc Rust một `Cargo.toml` với 14 thành viên: 11 crate `crates/*` và 3 tool `tools/*` ([Cargo.toml:1-19](../../../Cargo.toml#L1-L19)). Hai binary mặc định là `arke` và `arke-indexd`; `third_party/` bị loại khỏi workspace vì đó là bản vá của crate ngoài ([Cargo.toml:18-20](../../../Cargo.toml#L18-L20)).

## Lệnh hay dùng

- Alias trong [.cargo/config.toml:6-11](../../../.cargo/config.toml#L6-L11): `cargo arke` (chạy app), `cargo lint` (`clippy --workspace --all-targets -- -D warnings`), `cargo xtask …` (bộ tool phát hành).
- Bốn lệnh kiểm tra trước khi commit: `cargo fmt --all`, `cargo lint`, `cargo nextest run --workspace`, chạy `typos` và `cargo shear` ([CONTRIBUTING.md:42-47](../../../CONTRIBUTING.md#L42-L47), [CONTRIBUTING.md:49-53](../../../CONTRIBUTING.md#L49-L53)).
- `rust-toolchain.toml` khoá `1.100.0` để một bản stable mới không phá build bằng lint mới ([rust-toolchain.toml:1-6](../../../rust-toolchain.toml#L1-L6)).
- Windows build với CRT tĩnh nên `arke.exe` chạy mà không cần VC++ redistributable ([.cargo/config.toml:1-4](../../../.cargo/config.toml#L1-L4)).

## Luật do máy kiểm tra

| Luật | Đặt ở đâu |
| --- | --- |
| `todo!`/`unimplemented!`/`dbg!`/`print_*` bị deny; mỗi `unsafe` block một thao tác kèm `// SAFETY:`; module là `foo.rs` bên cạnh `foo/`, không `mod.rs` | [Cargo.toml:190-196](../../../Cargo.toml#L190-L196) |
| Cấm lock của `std` — dùng `parking_lot` (không poisoning); cấm `image::load_from_memory*` để cả exe chỉ có một bản decoder ảnh | [clippy.toml:3-14](../../../clippy.toml#L3-L14) |
| Code UI chỉ dùng token theme, không màu/`radius`/cỡ chữ thô | [source_checks.rs:1-9](../../../crates/app/src/tests/source_checks.rs#L1-L9) |
| Mọi văn bản hiển thị đến từ locale; control đến từ `components`; `RemoteShell` hỏi từng path nằm ở đâu | [docs/architecture.md:132-138](../../../docs/architecture.md#L132-L138) |
| Test đánh dấu luồng test là UI thread nên I/O trên UI thread làm fail test ngay | [tests.rs:1-4](../../../crates/app/src/tests.rs#L1-L4) |

Mục "What checks this" liệt kê đủ những gì đã cơ giới hoá ở trên ([docs/architecture.md:126-143](../../../docs/architecture.md#L126-L143)).

## Crate ngoài đã vá và license

`[patch.crates-io]` trỏ GPUI (và windows/linux/wgpu của nó), `accesskit_windows`, `xim-ctext`, `nucleo-matcher` sang bản trong `third_party/`, mỗi chỗ có chú thích vì sao phải vá và khi nào bỏ được ([Cargo.toml:268-284](../../../Cargo.toml#L268-L284)). Thay đổi giữ dạng patch series chống lại bản gốc để nâng cấp thì re-apply và một lệnh check bắt được sửa chưa ghi lại ([third_party/README.md:1-8](../../../third_party/README.md#L1-L8), [gpui_patches.rs:1-6](../../../tools/xtask/src/gpui_patches.rs#L1-L6)) — chạy `cargo xtask gpui-patches check` khi đụng phần GPUI mà UI dựa vào.

`cargo deny` giữ allowlist giấy phép và chặn source: không dependency GPL, bốn target được khai báo để soi advisories ([deny.toml:1-14](../../../deny.toml#L1-L14)).

## xtask — đường phát hành

Header của tool ghi đủ usage cho từng lệnh: `change`, `status`, `version`, `release-version`, `i18n`, `licenses`, `build`, `publish`, `sign-check`, `gpui-patches` ([main.rs:1-40](../../../tools/xtask/src/main.rs#L1-L40)), và `fork-keygen` là lệnh fork thêm cho updater ([main.rs:1710](../../../tools/xtask/src/main.rs#L1710), [fork.rs:96](../../../tools/xtask/src/fork.rs#L96)). Repo nhận release đọc từ [release.toml:1-3](../../../release.toml#L1-L3); fork dùng repo riêng qua biến môi trường — xem [fork-features](fork-features.md).

- `cargo xtask build <stable|rc|nightly> [--arch x64|arm64] [--fast]` đóng exe + installer + `.sha256` + `.pdb` vào `dist/`; `--fast` là profile `release-fast` cho việc thử trên máy, không bao giờ được publish ([main.rs:22-27](../../../tools/xtask/src/main.rs#L22-L27), [Cargo.toml:265-266](../../../Cargo.toml#L265-L266)).
- `cargo xtask publish` upload lên GitHub Releases và ký mọi file Arke tự tải bằng `MINISIGN_SECRET_KEY` ([main.rs:28-33](../../../tools/xtask/src/main.rs#L28-L33)).

## CI

`.github/workflows/ci.yml` chạy trên push vào `main` và PR ([CONTRIBUTING.md:49-53](../../../CONTRIBUTING.md#L49-L53)) với các job: `changes` ([ci.yml:31](../../../.github/workflows/ci.yml#L31)), `typos` ([ci.yml:57](../../../.github/workflows/ci.yml#L57)), `lint` = fmt · shear · clippy ([ci.yml:70](../../../.github/workflows/ci.yml#L70)), `test` ([ci.yml:101](../../../.github/workflows/ci.yml#L101)), `portable crates (linux)` ([ci.yml:137](../../../.github/workflows/ci.yml#L137)), `live recycle bin` ([ci.yml:185](../../../.github/workflows/ci.yml#L185)), `coverage` ([ci.yml:215](../../../.github/workflows/ci.yml#L215)), `licenses · advisories · bans` ([ci.yml:254](../../../.github/workflows/ci.yml#L254)), `workflows · actionlint + zizmor` ([ci.yml:268](../../../.github/workflows/ci.yml#L268)), `conventional commits` ([ci.yml:286](../../../.github/workflows/ci.yml#L286)). Job Linux build app trên stand-ins của tầng platform; `build.rs` chặn nếu chưa đặt `ARKE_UNPORTED=1` ([crates/app/build.rs:291-294](../../../crates/app/build.rs#L291-L294)).

## Đóng gói

- Windows: installer Inno Setup cài cho user hiện tại (`%LOCALAPPDATA%\Programs\Arke`), updater của Arke chạy lại setup với `/VERYSILENT … /LAUNCH` ([installer/arke.iss:1-12](../../../installer/arke.iss#L1-L12)).
- Linux: một chương trình, nhiều wrapper — tarball + `install.sh` per-user, `.deb`/`.rpm`/Arch qua nFPM ([packaging/linux/README.md:1-8](../../../packaging/linux/README.md#L1-L8)).

## Tool phụ trợ

- `cargo run -p genicon` vẽ `arke.ico` và các PNG từ `arke.svg`/`arke-small.svg` ([tools/genicon/src/main.rs:1-10](../../../tools/genicon/src/main.rs#L1-L10)).
- `genfiles [count]` tạo hàng chục nghìn file test trong `%TEMP%`, có `--images` cho timing thumbnail ([tools/genfiles/src/main.rs:1-8](../../../tools/genfiles/src/main.rs#L1-L8)).

## Ranh giới

- Thêm dependency là quyết định có giấy phép đi kèm: qua `cargo deny` và `THIRD_PARTY_LICENSES.md` (`cargo xtask licenses`) — fork hạn chế thêm dependency theo [AGENTS.md](../../../AGENTS.md).
- Code chung không được gọi thẳng `windows` hay `platform::windows`; source checks chặn ([docs/architecture.md:132-133](../../../docs/architecture.md#L132-L133)).
