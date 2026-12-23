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
  - `crates/app/src/fork/updater.rs` — hằng số `FORK_REPO`, `FORK_PUBLIC_KEY`, `FORK_PRE_TAG`, các
    hàm kiểm tra `is_fork_build`, `enabled`, `source_allowed`, `has_source`, `verify_keys`,
    `is_fork_prerelease` và 4 unit test.
  - `.github/workflows/fork-release.yml` — pipeline build, ký số và phát hành cho tag `v*-my.*`.
  - `docs/fork/updater.md` — file này.

- Chỗ nối trong code gốc (trùng với "Bảng chỗ nối" trong `MY_CHANGES.md`, đánh dấu
  `FORK(updater)`):
  - `crates/app/src/fork.rs` — `pub(crate) mod updater;`.
  - `crates/app/src/settings.rs` — field `Settings::fork_updater` (mặc định `true`) trong struct và
    `impl Default`.
  - `crates/app/src/settings/read.rs` — thêm `fork_updater` vào `plain`.
  - `crates/app/src/update_sig.rs` — `verify` chuyển sang `verify_keys()` khi là bản fork.
  - `crates/app/src/update.rs` — `Version::channel` map `my` → `Channel::Stable`; kiểm tra
    `source_allowed` / `has_source` trong `has_news`, `checked`, `start_check`, `start_download`
    (đổi `download` nhận callback `-> bool`, dùng `ManualDownloadMsg` +
    `finish_canceled_manual_download` / `cleanup_canceled_manual_download` để chỉ xóa `.part`/file
    trên luồng UI khi `source_allowed` vẫn tắt, tránh race xóa nhầm lượt tải mới và không xóa
    `current_exe()`), `restart`, `channel_changed`, `auto_changed`, `auto_check`.
  - `crates/app/src/update_quiet.rs` — `enabled`, `on_report`, `forget` (xóa `restart_waiting`),
    `stop` / `track_manual_download` (lưu `manual_stop`), `on_quit`, `restart_now` kiểm tra
    `source_allowed(cx)`.
  - `crates/app/src/workspace/update_page.rs` — `update_card` và `update_notice` kiểm tra thêm
    `source_allowed(cx)`.
  - `crates/app/src/workspace/whats_new_page.rs` — `update_action` kiểm tra `source_allowed(cx)`;
    ghi chú bản fork không gắn nhãn `Testing`.
  - `crates/app/src/whats_new.rs` — `this_build`, `key`, `on_startup` nối qua `fork::updater` để
    hiện ghi chú fork, tránh lặp changelog upstream và nhận diện downgrade `-my.N`.
  - `crates/app/build.rs` — thêm `fork_notes()` nhúng `OUT_DIR/fork_notes.md`.
  - `crates/app/src/workspace/settings_panel/about.rs` — hàm `fork_updater` vẽ thẻ công tắc và gọi
    `fork::updater::on_toggle(cx)`.
  - `crates/app/src/workspace/settings_panel/registry.rs` — dòng `Row` `fork-updater` tại
    `(P::About, G::AboutAdvanced, 6)`.
  - `crates/app/locales/settings.yml` — cuối file: `fork.setting_updater`,
    `fork.setting_updater_desc` (đủ 15 ngôn ngữ).
  - `tools/xtask/src/main.rs` — đọc `ARKE_RELEASES_REPO` trước `release.toml`; thêm kênh `fork`,
    `validate_fork_version`, `fork_release_notes`, `fork_app_name`, `update_keys_file` (đọc
    `crates/app/src/fork/updater.rs` khi `ARKE_FORK_RELEASE=1`), lệnh `fork-keygen`, bảng tải
    `download_table_for` bỏ cột ARM64 khi phát hành chỉ x64, truyền `/DAppName` và `/DAppRepo` vào
    Inno Setup, thêm 3 unit test.
  - `installer/arke.iss` — mặc định `AppRepo = "thanhson251189/my-Arke"`.
  - `.github/workflows/release.yml` — `tags: ["v*", "!v*-my.*"]`.

- Đã kiểm tra:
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
