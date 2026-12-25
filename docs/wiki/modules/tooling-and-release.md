# Công cụ, CI và đóng gói

Mọi thứ quanh code: cấu hình workspace, alias lệnh, xtask phát hành/i18n, test nguồn, workflow GitHub, packaging Linux và installer Windows. Module này không chứa tính năng cho người dùng cuối trừ kênh phát hành của fork (ở [fork-features](fork-features.md)).

## File chính

- [Cargo.toml:1-19](../../../Cargo.toml#L1-L19) — workspace 14 member: 11 crate trong `crates/` + 3 tool trong `tools/` (`genfiles`, `genicon`, `xtask`); `default-members` là `crates/app` và `crates/indexd` nên `cargo build` mặc định chỉ hai nhị phân đó.
- [Cargo.toml:20-21](../../../Cargo.toml#L20-L21) — `third_party/` bị exclude khỏi workspace: GPUI và platform của nó là bản vá của crate trên crates.io, thay đổi giữ dưới dạng patch và `cargo xtask gpui-patches check` đối chiếu.
- [Cargo.toml:23-31](../../../Cargo.toml#L23-L31) — version workspace `0.15.0`, edition 2024, rust-version tối thiểu 1.100, AGPL-3.0-only; chỉ crate dùng version (arke-app, arke-indexd) mới phải build lại khi version đổi.
- [config.toml:3-11](../../../.cargo/config.toml#L3-L11) — CRT tĩnh cho Windows MSVC (để `arke.exe` chạy không cần VC++ redistributable) và alias: `cargo arke` chạy app, `cargo lint` = clippy cả workspace `-D warnings`, `cargo xtask` chạy qua `-p xtask`.
- [CONTRIBUTING.md:40-46](../../../CONTRIBUTING.md#L40-L46) — bộ lệnh chuẩn của dự án: `cargo arke`, `cargo nextest run --workspace`, `cargo lint`, `cargo fmt --all`; CI chạy thêm typos, cargo-shear và `cargo deny`.
- [Cargo.toml của app:10-20](../../../crates/app/Cargo.toml#L10-L20) — `arke-app` là library (`arke_app`, `doctest = false`) với một bin mỏng `arke` trỏ vào `main.rs`; doc comment trong Cargo là văn xuôi, không doctest.
- [architecture.md:26-29](../../../docs/architecture.md#L26-L29) — luật workspace được Cargo cưỡng chế: dependency chỉ xuống bảng crate, không ai phụ thuộc `arke-app`, chỉ `arke-app` và `arke-ui` phụ thuộc GPUI.

## Công cụ trong repo

- `tools/xtask/` — việc phát hành: changeset/version/publish, `i18n` thêm/kiểm ngôn ngữ, `gpui-patches`, [headers.rs:5-8](../../../tools/xtask/src/headers.rs#L5-L8) (`cargo xtask headers` bắt buộc header bản quyền AGPL-3.0/NOTICE 3 dòng trên mọi file `.rs` thuộc `crates/` và `tools/`), và phần của fork ở `src/fork.rs` — xem [fork-features](fork-features.md).
- `tools/genfiles`, `tools/genicon` — sinh file/icon lúc build (nằm trong workspace members, [Cargo.toml:15-17](../../../Cargo.toml#L15-L17)).
- `tools/*.ps1`, `tools/*.sh` — script phụ trợ một lần (uia-scan, window-shots, gen-pinyin, check-commit-msg) chạy tay khi cần đo/kiểm, không nằm trong đường build thường.
- Test nguồn nằm trong `crates/app/src/tests/` (kiểm token theme, danh sách lệnh khớp bind thật, source check cho `is_remote`, keyboard reach…) — tức là nhiều "luật" của wiki này được cưỡng chế bằng test đọc source, không chỉ bằng review.
- `.github/workflows/` gồm 16 workflow: `ci`, nightly/perf/uia-scan/window-shots (đo hiệu năng), release thường, và hai workflow của fork là `fork-release.yml`, `fork-upstream-sync.yml` ([fork-release.yml:1-3](../../../.github/workflows/fork-release.yml#L1-L3)).

## Đóng gói

- `packaging/linux/`: bundle qua nfpm (deb/rpm/arch), script `bundle.sh`/`install.sh`/`smoke-test.sh`, metainfo và icon các cỡ — đường đóng gói Linux đi cùng repo dù app còn đang port.
- `installer/arke.iss`: Inno Setup cho Windows, gồm khai báo `AppName`/`AppRepo` của fork (mặc định "My Arke" / `thanhson251189/my-Arke`) trong cùng file với bản upstream.
- `.changeset/` + crate [formats-lang-notes](formats-lang-notes.md) lo phần ghi chú phiên bản; nhánh fork không sửa `CHANGELOG.md` mà đi đường ghi chú riêng ở [fork-features](fork-features.md).

## CI

- [ci.yml:1-9](../../../.github/workflows/ci.yml#L1-L9) — workflow `ci` chạy khi push `main`, mở pull request, theo lịch nightly (cron 19:00 UTC tìm advisory mới và ghi coverage) và chạy tay.
- [ci.yml:11-16](../../../.github/workflows/ci.yml#L11-L16) — quyền tối thiểu (`contents: read`) và huỷ các lần chạy cũ của cùng ref để tiết kiệm runner; workflow đồng bộ upstream của fork cũng tự giới hạn `contents: read` ở job kiểm tra ([fork-upstream-sync.yml:20-25](../../../.github/workflows/fork-upstream-sync.yml#L20-L25)).
- Chạy cùng bộ kiểm tra ở máy dev bằng đúng các lệnh trong `CONTRIBUTING.md` ở trên (thêm `typos` và `cargo shear` nếu đã cài) — CI và máy dev không dùng hai bộ lệnh khác nhau.

## Quy ước riêng

- Lệnh kiểm tra của dự án lấy từ repo (alias + CONTRIBUTING + CI), không bịa lệnh riêng: trước khi xong việc đáng kể chạy `cargo fmt --all`, `cargo lint`, `cargo nextest run --workspace` và báo kết quả thật.
- Thêm dependency mới phải cân nhắc kỹ (fork hạn chế thêm); dependency không dùng bị `cargo-shear` bắt ở CI.
- Workflow mới của fork đặt cạnh workflow upstream trong `.github/workflows/`, đánh dấu `FORK(updater)` ở đầu file như `fork-release.yml:1`.
- [ci.yml:18-20](../../../.github/workflows/ci.yml#L18-L20) — CI chỉ giữ số dòng cho panic chứ không full debuginfo, vì full debuginfo chiếm phần lớn thời gian link và dung lượng cache trên runner Windows.
