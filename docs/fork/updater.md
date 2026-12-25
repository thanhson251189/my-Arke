# updater

### Kiểm tra và tự cập nhật có chữ ký số từ `thanhson251189/my-Arke` — đã nối

- Mục đích: tận dụng toàn bộ hệ thống tự cập nhật sẵn có của Arke (`update.rs`, `update_quiet.rs`,
  `update_sig.rs`, `update_page.rs`) để bản **My Arke** kiểm tra, tải nền, kiểm tra SHA-256 + chữ
  ký minisign, tự thay thế `arke.exe` (hoặc chạy installer) và khởi động lại từ GitHub Releases của
  chính fork `thanhson251189/my-Arke` thay vì repo gốc.

- Cách chạy:
  - Release workflow `.github/workflows/fork-release.yml` chạy song song `test` (`arke-app`,
    `arke-platform`, `xtask` + `sign-check` + `i18n check`) và `build` (mặc định chỉ `x64`, có tùy
    chọn `include_arm64: true`) → `publish` ký toàn bộ file bằng `MINISIGN_SECRET_KEY` và đăng lên
    GitHub Releases với `ARKE_RELEASES_REPO=thanhson251189/my-Arke`.
    - Khuyên dùng `workflow_dispatch` trên nhánh `my-app` để tái sử dụng `rust-cache` giữa các lần
      phát hành; job `publish` tự tạo tag `v<version>` trỏ đúng commit `my-app`. Vẫn hỗ trợ đẩy tag
      `v*-my.*` trực tiếp.
  - Runtime: `fork::updater` nhận diện bản build của fork qua `build_info::RELEASES_REPO == FORK_REPO`.
    Khi đúng bản fork:
    - `update_sig::verify` dùng khóa công khai `FORK_PUBLIC_KEY` thay vì khóa gốc của Arke.
    - `Version::channel` coi tiền tố pre-release `my` (`0.14.1-my.3`) là `Channel::Stable` để người
      dùng kênh Stable nhận cập nhật fork tự động.
    - Công tắc `Settings::fork_updater` (mặc định `true`) trong Settings › About › Advanced cho
      phép tắt kiểm tra/tải cập nhật từ fork; khi tắt, giao diện và luồng cập nhật nền coi như không
      có nguồn cập nhật.
  - Workflow gốc `.github/workflows/release.yml` thêm `"!v*-my.*"` để không chạy trùng với tag fork.

- File mới:
  - `crates/app/src/fork/updater.rs` — hằng số `FORK_REPO`, `FORK_PUBLIC_KEY`, `FORK_PRE_TAG`,
    `ManualDownload` global (quản lý hủy & generation token của manual download thay vì gá vào
    `update_quiet::Quiet`), các hàm `is_fork_build`, `enabled`, `source_allowed_for`,
    `source_allowed`, `has_source`, `begin_manual_download`, `cancel_manual_download`,
    `allowed_flag`, `discard_canceled_manual_download` (dọn file & rollback bản portable trên luồng
    nền `"update-discard"`), `on_toggle`, `follow`, `verify_keys`, `is_fork_prerelease`,
    `is_fork_version` (chỉ nhận số nguyên dương không số 0 đầu), `whats_new_key`,
    `is_fork_downgrade` (coi `X.Y.Z -> X.Y.Z-my.1` là nâng cấp lên fork, không phải downgrade),
    `this_build_notes` và 8 unit test.
  - `crates/app/build_fork.rs` — nhúng `docs/fork/release-notes.md` (hoặc `ARKE_FORK_NOTES_FILE`,
    có `cargo:rerun-if-changed` và báo lỗi rõ nếu đọc hỏng) thành `OUT_DIR/fork_notes.md`.
  - `docs/fork/release-notes.md` — nguồn release notes tiếng Anh dùng chung giữa `build_fork.rs`
    và `tools/xtask/src/fork.rs`.
  - `tools/xtask/src/fork.rs` — helper phát hành fork (`build_brand_for`, `validate_fork_version`,
    `release_notes`, `cmd_fork_keygen`, 3 unit test).
  - `.github/workflows/fork-release.yml` — pipeline build, ký số và phát hành cho tag `v*-my.*`,
    `workflow_dispatch` và `workflow_call` (có `ref`, `skip_nextest`).
  - `.github/workflows/fork-upstream-sync.yml` — cron mỗi 6 giờ tự động theo dõi bản stable
    release mới nhất của `Koimsurai/Arke`, test-merge, chạy `i18n check` / `cargo lint` /
    `cargo nextest` trên Windows, fast-forward `main`, merge vào `my-app` và gọi
    `fork-release.yml` để phát hành `X.Y.Z-my.1` (mở/cập nhật GitHub Issue nếu có conflict hoặc
    lỗi).
  - `docs/fork/updater.md` — file này.

- Chỗ nối trong code gốc (trùng với "Bảng chỗ nối" trong `MY_CHANGES.md`, đánh dấu
  `FORK(updater)`):
  - `crates/app/src/fork.rs` — `pub(crate) mod updater;`.
  - `crates/app/src/settings.rs` — field `Settings::fork_updater` (mặc định `true`) trong struct và
    `impl Default`.
  - `crates/app/src/settings/read.rs` — thêm `fork_updater` vào `plain`.
  - `crates/app/src/update_sig.rs` — `verify` chuyển sang `verify_keys()` khi là bản fork.
  - `crates/app/src/update.rs` — `Version::channel` map `my` → `Channel::Stable`; mở rộng
    `part_path` lên `pub(crate)`; kiểm tra `source_allowed` / `has_source` trong `has_news`,
    `checked`, `start_check`, `start_download` (dùng `fork::updater::ManualDownloadMsg`,
    `begin_manual_download`, `discard_canceled_manual_download` — không bao giờ xóa tệp trên UI
    thread và rollback bản portable nếu `install` vừa kịp swap), `restart`, `run_setup` (kiểm tra
    lại `allowed_flag` sau khi verify chữ ký), `channel_changed`, `auto_changed`, `auto_check`.
  - `crates/app/src/update_quiet.rs` — `enabled`, `on_report` (gọi `host.discard` khi
    `!source_allowed`), `forget` (xóa `restart_waiting`), `stop` (gọi
    `fork::updater::cancel_manual_download`), `on_quit`, `restart_now`, `restart_when_done` kiểm
    tra `source_allowed(cx)`.
  - `crates/app/src/tray.rs` — `TrayCommand::Update` và `observe_global::<UpdateState>` kiểm tra
    `fork::updater::source_allowed(cx)`.
  - `crates/app/src/lib.rs` — gọi `fork::updater::follow(&store, cx)` để bắt cả trường hợp reload
    `settings.json`.
  - `crates/app/src/workspace/update_page.rs` — `update_card` và `update_notice` kiểm tra thêm
    `source_allowed(cx)`.
  - `crates/app/src/workspace/whats_new_page.rs` — `update_action` kiểm tra `source_allowed(cx)`;
    ghi chú bản fork không gắn nhãn `Testing`.
  - `crates/app/src/whats_new.rs` — `this_build`, `key`, `on_startup` nối qua `fork::updater` để
    hiện ghi chú fork tiếng Anh, tránh lặp changelog upstream và nhận diện đúng `X.Y.Z -> X.Y.Z-my.1`
    cũng như downgrade `-my.N`.
  - `crates/app/build.rs` — `mod build_fork;` gọi `build_fork::fork_notes()`.
  - `crates/app/src/tests/source_checks.rs` — đăng ký `fork/updater.rs ManualDownload` trong
    `NOT_DRAWN`.
  - `crates/app/src/tests/quiet_update.rs` — test
    `fork_updater_toggle_off_cancels_background_download_and_blocks_apply`.
  - `crates/app/src/workspace/settings_panel/about.rs` — hàm `fork_updater` vẽ thẻ công tắc và gọi
    `fork::updater::on_toggle(cx)`.
  - `crates/app/src/workspace/settings_panel/registry.rs` — dòng `Row` `fork-updater` tại
    `(P::About, G::AboutAdvanced, 6)`.
  - `crates/app/locales/settings.yml` — cuối file: `fork.setting_updater`,
    `fork.setting_updater_desc` (đủ 15 ngôn ngữ).
  - `tools/xtask/src/main.rs` — `mod fork;` (logic tách sang `tools/xtask/src/fork.rs`); đọc
    `ARKE_RELEASES_REPO` trước `release.toml`; kênh `fork`, `update_keys_file`, bảng tải
    `download_table_for` bỏ cột ARM64 khi phát hành chỉ x64, `build_brand_for` giữ build non-fork
    là `"Arke"`, giữ fixed-name `latest` copies cho kênh `fork`, và bỏ upload changelog
    upstream (`zh-TW`, `zh-CN`) không có mục fork.
  - `installer/arke.iss` — mặc định `AppRepo = "thanhson251189/my-Arke"`.
  - `.github/workflows/release.yml` — `tags: ["v*", "!v*-my.*"]`.

- Đã kiểm tra:
  - Sau merge upstream `0.15.0` (`v0.15.0`) vào `my-app` (ngày 2026-12-25):
    đã xử lý 13 file conflict (kèm thêm bản dịch `sk` và `cs` cho toàn bộ khóa fork — tổng 17 ngôn
    ngữ), thêm header SPDX/AGPL/NOTICE bằng `cargo xtask headers` cho 14 file Rust fork, và thêm
    guard `source_allowed` vào `update::update_as_admin`.
    `cargo fmt --all`, `cargo xtask i18n check` (17 ngôn ngữ), `cargo lint` (0 cảnh báo) sạch;
    `cargo nextest run -p xtask` **64/64** qua (gồm `headers::tests::every_source_file_has_the_header`),
    `cargo nextest run -p arke-platform` (`fork`/`app_id`/`tray`) qua, và
    `cargo nextest run -p arke-app` (`fork`/`source_checks`/`keyboard_reach`/`access_tests`/`quiet_update`/`tabs`/`context_menu`/`update`)
    **455/455** qua.
  - Sau merge upstream `0.14.2` (`a272bf9b`) vào `my-app` (ngày 2026-12-23):
    `cargo fmt --all` và `cargo xtask i18n check` sạch, `cargo lint` sạch toàn workspace,
    31/31 test gắn nhãn `fork` qua. `cargo nextest run --workspace --no-fail-fast` đạt 4977/4986
    (cộng 3 timeout); phần không qua gồm 4 test `tar.exe` RAR ở `arke-core` (máy dùng GNU tar trong
    Git Bash và lỗi libarchive/`tar.exe` của Windows 10 build 19041), 1 test `power` ở `arke-indexd`
    (`HRESULT 0x80070057`, chạy riêng vẫn fail), 3 test Recycle Bin timeout 30s (chạy riêng vẫn
    timeout), và 1 test thumbnail pass khi chạy riêng. Các file trong `crates/core` giống hệt
    upstream 0.14.2. Các hook `update.rs`/`update_quiet.rs` được git tự ghép và đã soát tay lại.
  - Tạo cặp khóa minisign qua `cargo xtask fork-keygen`, tải khóa bí mật lên GitHub Secret
    `MINISIGN_SECRET_KEY` của `thanhson251189/my-Arke`, xóa ngay file tạm chứa khóa bí mật.
  - `cargo fmt --all` — sạch.
  - `cargo xtask i18n check` — sạch (đủ 15 ngôn ngữ).
  - `cargo lint` — sạch toàn workspace.
  - `cargo nextest run -p arke-app -p xtask --no-fail-fast` — 2934/2937 qua (3 flaky tải CPU:
    `home_menu_by_keyboard`, `attributes_can_reach_the_items_inside`,
    `content_search_on_an_indexed_share_uses_the_index`, đã chạy lại kiểm chứng). Toàn bộ
    `arke-app` (2897/2897) và `xtask` (56/56) qua, gồm `fork::updater::tests`,
    `fork_canceled_manual_download_cleanup_only_deletes_while_disabled`,
    `fork_updater_toggle_off_cancels_background_download_and_blocks_apply`, và
    `validates_fork_versions`.

- Cách gỡ bỏ:
  - Xóa `crates/app/src/fork/updater.rs`, `.github/workflows/fork-release.yml` và dòng
    `pub(crate) mod updater;` trong `fork.rs`.
  - Hoàn tác các chỗ đánh dấu `FORK(updater)` trong bảng chỗ nối của `MY_CHANGES.md`.
  - Xóa 2 khóa `fork.setting_updater*` ở cuối `crates/app/locales/settings.yml`.

- Lưu ý:
  - Khóa bí mật `MINISIGN_SECRET_KEY` không bao giờ lưu trong repo; chỉ khóa công khai
    `RWTz9bJOMACj7lkl8nFu8nPphoFWAxhXRDvrfiesBPm9bF9l9nQnCnlj` nằm trong `fork/updater.rs`.
  - Các bản release cũ theo tag `my-v0.14.1-1` / `my-v0.14.1-2` không đúng định dạng SemVer
    `vX.Y.Z-my.N` và không có `.minisig`, nên updater tự động bỏ qua chúng một cách an toàn.
  - `ARKE_RELEASES_REPO` vẫn để trống mặc định khi chạy `cargo build` / `cargo test` cục bộ để các
    test upstream (như `update.no_source`) giữ nguyên hành vi.
  - Không thêm dependency, không sửa `CHANGELOG.md`, không sửa `release.toml`.
  - `fork-upstream-sync.yml` dùng `secrets.UPSTREAM_SYNC_TOKEN` (nếu đã cấu hình PAT có quyền
    `repo` + `workflow`) để push cả khi upstream sửa `.github/workflows/*`; nếu chưa cấu hình thì
    dùng `github.token` mặc định (vẫn đồng bộ tốt các commit không đụng workflow).
