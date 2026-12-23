# branding

### Đổi tên hiển thị thành "My Arke" — đã nối

- Mục đích: phân biệt rõ bản fork **My Arke** với bản gốc Arke ở tiêu đề cửa sổ, trang Settings ›
  About, thông tin tệp `.exe` (`FileDescription`/`ProductName`), khay hệ thống và bộ cài Inno Setup.
  Tên tệp `arke.exe`, thư mục dữ liệu (`%APPDATA%\Arke`, `%LOCALAPPDATA%\Arke`), `AppId` và
  `AppUserModelID` giữ nguyên để giữ dữ liệu cũ và đảm bảo tự cập nhật trơn tru.

- Cách chạy:
  - Giao diện & nền tảng (runtime): `fork::branding::app_name(cx)` và
    `fork::branding::window_title_for(prefix, cx)` đọc công tắc `Settings::fork_branding` (mặc định
    `true`). `fork::branding::follow(&store, cx)` đồng bộ tên này xuống `platform::tray::set_display_name`
    và `platform::sys::set_taskbar_display_name` ngay khi mở app và mỗi khi công tắc đổi. Khi tắt,
    tiêu đề cửa sổ, About, khay hệ thống và `PKEY_AppUserModel_RelaunchDisplayNameResource` đều quay
    về `"Arke"` như bản gốc.
  - Tài nguyên Windows (compile-time): `build.rs` đọc `ARKE_APP_NAME` (mặc định `"My Arke"`) và điền
    vào `@APP_NAME@` trong `arke.rc`. Khi build kênh non-fork qua `cargo xtask build stable|rc|nightly`,
    `xtask` truyền tường minh `ARKE_APP_NAME=Arke` và `/DAppName=Arke` `/DAppRepo=Koimsurai/Arke` để
    không rơi vào fallback `"My Arke"`.
  - Bộ cài Windows: `installer/arke.iss` dùng biến `AppName` (mặc định `"My Arke"`) và `AppRepo`
    (mặc định `"thanhson251189/my-Arke"`).

- File mới:
  - `crates/app/src/fork/branding.rs` — hằng số `FORK_APP_NAME`/`UPSTREAM_APP_NAME`, hàm đọc công
    tắc `enabled`, `app_name`, `window_title_for`, và 2 unit test.
  - `docs/fork/branding.md` — file này.

- Chỗ nối trong code gốc (trùng với "Bảng chỗ nối" trong `MY_CHANGES.md`, đánh dấu
  `FORK(branding)`):
  - `crates/app/src/fork.rs` — `pub(crate) mod branding;`.
  - `crates/app/src/settings.rs` — field `Settings::fork_branding` (mặc định `true`) trong struct và
    `impl Default`.
  - `crates/app/src/settings/read.rs` — thêm `fork_branding` vào `plain`.
  - `crates/app/src/app_windows.rs` — `title` khi mở cửa sổ gọi `fork::branding::app_name(cx)`.
  - `crates/app/src/workspace/pages.rs` — `window_title` gọi `fork::branding::window_title_for`.
  - `crates/app/src/explorer.rs` — field `DisplayPrefs::fork_branding` và đồng bộ 1 dòng trong
    `on_settings_changed` (hàm gốc từ 0.14.2 đã đủ 100 dòng nên hàm có thêm
    `#[expect(clippy::too_many_lines, reason = ...)]` đánh dấu `// FORK(branding)`).
  - `crates/app/src/explorer/navigation.rs` — `folder_title` fallback dùng
    `fork::branding::name_for(self.display.fork_branding)`.
  - `crates/app/src/workspace/settings_panel/about.rs` — `about_header` hiển thị `app_name(cx)` kèm
    `.id("about-app-name").a11y(gpui::Role::Heading, name)` và `.child(name)` (không bọc `readable`
    để tránh tạo node text con `row-text-about-header-0` trùng nhãn heading khi bật trình đọc màn hình,
    vì hàng `"about-header"` được vẽ trong `begin_texts`/`end_texts` của registry); thêm hàm
    `fork_branding` vẽ thẻ công tắc.
  - `crates/app/src/workspace/settings_panel/registry.rs` — dòng `Row` `fork-branding` tại
    `(P::About, G::AboutAdvanced, 5)`.
  - `crates/app/locales/settings.yml` — cuối file: `fork.setting_branding`,
    `fork.setting_branding_desc` (đủ 15 ngôn ngữ).
  - `crates/app/arke.rc` và `crates/app/build.rs` — thay `FileDescription` / `ProductName` bằng
    `@APP_NAME@` từ `ARKE_APP_NAME` (mặc định `"My Arke"`).
  - `crates/platform/src/windows/tray.rs` — `DISPLAY_NAME` động + `set_display_name` cập nhật
    tiêu đề cửa sổ thông điệp và tooltip khay hệ thống (mặc định `"Arke"` khi tắt).
  - `crates/platform/src/windows/app_id.rs` — giữ `DISPLAY_NAME = "Arke"`, thêm
    `DISPLAY_NAME_OVERRIDE` + `NOTIFIER` + `set_display_name`.
  - `crates/app/src/lib.rs`, `crates/app/src/platform/{tray,sys,windows}.rs` — nối
    `fork::branding::follow(&store, cx)` xuống tầng platform.
  - `installer/arke.iss` — `AppName`, `AppVerName`, `VersionInfoProductName`,
    `VersionInfoDescription`, `UninstallDisplayName`, shortcut và mô tả `[Run]`.
  - `crates/app/src/tests/page_filter.rs`, `crates/app/src/tests/place_names.rs`,
    `crates/app/src/tests/tabs.rs` — cập nhật kỳ vọng `" - My Arke"` và thêm test
    `fork_branding_toggle_switches_window_title_and_about_header`.

- Đã kiểm tra:
  - `cargo fmt --all` — sạch.
  - `cargo xtask i18n check` — sạch (đủ 15 ngôn ngữ).
  - `cargo lint` — sạch toàn workspace.
  - `cargo nextest run -p arke-app -p arke-platform -p xtask --no-fail-fast` — 3431/3436 qua;
    `home_menu_by_keyboard` qua khi chạy lại (flaky do tải CPU), 4 test Recycle Bin quá 30s là lỗi
    môi trường có sẵn. Toàn bộ `arke-app` (2894/2894) và `xtask` (56/56) đều qua.
  - `cargo nextest run --workspace --exclude arke-app --exclude arke-platform --exclude xtask --no-fail-fast`
    — 1289/1295 qua; 6 lỗi môi trường có sẵn (4 test `tar.exe` ở `arke-core`, 1 test COM ở
    `arke-indexd`, 1 test `rsa_key` ở `arke-remote`).
  - Build thử `release-fast` với `ARKE_RELEASES_REPO=thanhson251189/my-Arke`,
    `ARKE_APP_NAME="My Arke"`, `ARKE_VERSION=0.14.1-my.3`, `ARKE_CHANNEL=stable` — thành công;
    `VersionInfo` trả `ProductName = My Arke`, `FileDescription = My Arke`,
    `FileVersion = ProductVersion = 0.14.1-my.3`, và `arke.exe --version` in
    `arke 0.14.1-my.3 (8507f420)`.

- Cách gỡ bỏ:
  - Xóa `crates/app/src/fork/branding.rs` và dòng `pub(crate) mod branding;` trong `fork.rs`.
  - Hoàn tác các chỗ đánh dấu `FORK(branding)` trong bảng chỗ nối của `MY_CHANGES.md`.
  - Xóa 2 khóa `fork.setting_branding*` ở cuối `crates/app/locales/settings.yml`.

- Lưu ý:
  - Tên tệp `arke.exe`, thư mục cấu hình và `AppUserModelID` cố ý giữ nguyên để không làm mất cài
    đặt người dùng và giữ tương thích cơ chế thay tệp `.exe` khi tự cập nhật.
  - Không thêm dependency, không sửa `CHANGELOG.md`.
