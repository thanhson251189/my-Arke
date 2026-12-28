
## Mẫu ghi một tính năng

Khuôn cho file chi tiết `docs/fork/<tên>.md`:

### Tên tính năng — trạng thái (đã nối / một phần / chưa nối)

- Mục đích: tính năng này làm gì, vì sao cần.
- Cách chạy: luồng ngắn gọn (mấy gạch đầu dòng hoặc sơ đồ mũi tên) để nhìn
  là hiểu các mảnh ghép nối nhau thế nào.
- File mới: những file nào, mỗi file làm việc gì.
- Chỗ nối trong code gốc: file và vị trí đã sửa, hoặc "chưa có".
  Trùng với các dòng của bảng "Bảng chỗ nối" bên dưới — khi cập nhật từ
  repo gốc thì dò bảng đó, file này chỉ giải thích thêm.
- Đã kiểm tra: lệnh đã chạy và kết quả. Phần chưa kiểm tra thì ghi rõ là chưa.
- Cách gỡ bỏ: cần xóa những gì để app về như bản gốc.
- Lưu ý: giấy phép, hạn chế, việc còn dở (nếu có).


# Thay đổi của fork

Các tính năng fork thêm lên trên upstream Arke. Mỗi tính năng nằm trong module riêng, có công tắc
trong Settings; khi tắt công tắc, app chạy y như bản gốc.

## Tính năng

| Tính năng | Trạng thái | Công tắc (Settings) | Chi tiết |
| --- | --- | --- | --- |
| copy-names — "Copy name(s)" và "Copy basename(s)" trong menu chuột phải | đã nối | Context menu › Copy name(s) and basename(s) (`fork_copy_names`, mặc định bật) | [docs/fork/copy-names.md](docs/fork/copy-names.md) |
| copy-by-list — hộp thoại chọn/sao chép tệp theo danh sách tên dán từ clipboard | đã nối | Context menu › Copy by list (`fork_copy_by_list`, mặc định bật) | [docs/fork/copy-by-list.md](docs/fork/copy-by-list.md) |
| rename-by-list — hộp thoại đổi tên hàng loạt từ danh sách 2 cột dán từ clipboard | đã nối | Context menu › Rename by list (`fork_rename_by_list`, mặc định bật) | [docs/fork/rename-by-list.md](docs/fork/rename-by-list.md) |
| branding — đổi tên hiển thị thành "My Arke" (tiêu đề cửa sổ, About, metadata exe, tray, installer) | đã nối | About › Advanced › My Arke branding (`fork_branding`, mặc định bật) | [docs/fork/branding.md](docs/fork/branding.md) |
| updater — tự cập nhật có chữ ký số từ GitHub Releases của `thanhson251189/my-Arke` | đã nối | About › Advanced › My Arke update checks (`fork_updater`, mặc định bật) | [docs/fork/updater.md](docs/fork/updater.md) |

## Bảng chỗ nối

Khi cập nhật từ upstream, dò các dòng này. Mọi chỗ đều đánh dấu `// FORK(<tên>)`.

| Tính năng | File | Chỗ sửa |
| --- | --- | --- |
| copy-names | `crates/app/src/lib.rs` | khai báo `mod fork;` ngay sau `mod follow_settings;` |
| copy-names | `crates/app/src/explorer.rs` | mở rộng `mod menu;` lên `pub(crate)` cho `fork::menu` |
| copy-names | `crates/app/src/explorer/menu.rs` | 2 biến thể `MenuCommand::CopyNames`, `MenuCommand::CopyBasenames` sau `CopyPath`; mở rộng `mod access;`, `MenuItem::glyph`, `decorate`, `lab`, `item` lên `pub(crate)` |
| copy-names | `crates/app/src/menu_entries.rs` | nhánh `C::CopyNames | C::CopyBasenames => plain().glyph(Icon::CopyPath)` trong `others` của macro `menu_entries!` (`command_def`) |
| copy-names | `crates/app/src/explorer/menu/access.rs` | mở rộng `own_access` lên `pub(crate)` cho `fork::menu` |
| copy-names | `crates/app/src/explorer/menu/build.rs` | `make_context_menu`: giữ `as_set(entries, extended, None, cx)`, gọi `self.insert_fork_menu(&mut entries, &targets, cx)` ngay sau `as_set` để menu con không bị `menu_layout::arrange` kéo vào group chứa `copy_path` (triển khai ở `crates/app/src/fork/menu.rs`) |
| copy-names | `crates/app/src/explorer/menu/commands.rs` | `run_menu_command`: nhánh `C::CopyNames | C::CopyBasenames` gọi `fork::copy_names::copy` |
| copy-names | `crates/app/src/settings.rs` | field `Settings::fork_copy_names` (mặc định `true`) trong struct và `impl Default` |
| copy-names | `crates/app/src/settings/read.rs` | thêm `fork_copy_names` vào danh sách `plain` của macro `settings!` |
| copy-names | `crates/app/src/workspace/settings_panel/context_menu.rs` | hàm `fork_copy_names` vẽ thẻ công tắc `switch("fork-copy-names", ...)` |
| copy-names | `crates/app/src/workspace/settings_panel/registry.rs` | dòng `Row` mới `(P::ContextMenu, G::Menu, 9)`, key `fork-copy-names`, `on_off!(fork_copy_names)` |
| copy-names | `crates/app/locales/menus.yml` | cuối file: `menu.fork_copy_names`, `menu.fork_copy_basenames`, `access.copy_names`, `access.copy_basenames`, `menu.fork_tools`, `access.fork_tools` (đủ 15 ngôn ngữ) |
| copy-names | `crates/app/locales/settings.yml` | cuối file: `fork.setting_copy_names`, `fork.setting_copy_names_desc` (đủ 15 ngôn ngữ) |
| copy-names | `crates/app/locales/operations.yml` | cuối file: `fork.names_copied_one`, `fork.names_copied_other` (đủ 15 ngôn ngữ) |
| copy-names | `crates/app/src/tests/context_menu.rs` | cuối file: test `fork_copy_names_rows_copy_names_and_basenames` (đánh dấu `FORK(copy-names)` trong doc comment) |
| copy-by-list | `crates/app/src/fork.rs` | khai báo `pub(crate) mod copy_by_list;`, `pub(crate) mod list_dialog;`, `pub(crate) mod menu;`, `pub(crate) mod names;` |
| copy-by-list | `crates/app/src/explorer.rs` | `bind_keys`: gọi `fork::copy_by_list::dialog::bind_keys(cx)`; struct `Explorer`: field `fork_copy_list: DialogSlot<CopyByListState>` (khởi tạo `DialogSlot::default()`), mở rộng `events_tx` và `list_focus` lên `pub(crate)` |
| copy-by-list | `crates/app/src/explorer/selection.rs` | mở rộng `scroll_to_index` lên `pub(crate)` |
| copy-by-list | `crates/app/src/explorer/ops/clipboard.rs` | mở rộng `put_on_clipboard` lên `pub(crate)` |
| copy-by-list | `crates/app/src/explorer/view.rs` | `render_floating`: thêm `self.render_copy_by_list(window, cx)` |
| copy-by-list, rename-by-list | `crates/app/src/explorer/typing.rs` | `takes_typing`: thêm `&& !self.fork_dialog_open()` (thay `list_ime.rs::takes_composed_text` đã được upstream gộp từ 0.15.2) |
| copy-by-list, rename-by-list | `crates/app/src/fork.rs` | `impl Explorer { fork_dialog_open }`: gộp điều kiện "một trong hai dialog fork đang mở" thành một hàm để code gốc chỉ gọi một chỗ |
| copy-by-list, rename-by-list | `crates/app/src/explorer/view.rs` | `unless_asking`: thêm `&& !this.fork_dialog_open()`; nhánh `FocusOtherPane`: thêm `|| this.fork_dialog_open()` (đánh dấu `// FORK(copy-by-list, rename-by-list)`) để phím tắt pane không lọt ra sau dialog |
| copy-by-list, rename-by-list | `crates/app/src/explorer/selection.rs` | `space_preview_action` và `on_list_key_down`: thêm `\|\| self.fork_dialog_open()` (đánh dấu `// FORK(copy-by-list, rename-by-list)`) |
| copy-by-list | `crates/app/src/explorer/menu.rs` | biến thể `MenuCommand::CopyByList` |
| copy-by-list | `crates/app/src/menu_entries.rs` | nhánh `C::CopyByList => plain().glyph(Icon::Copy)` trong `others` của macro `menu_entries!` (`command_def`) |
| copy-by-list | `crates/app/src/explorer/menu/build.rs` | `insert_fork_menu`: thêm `CopyByList` vào menu con **Name & list ›** khi `self.model.is_some()`, `!self.search.mode`, `fork::copy_by_list::enabled(cx)` |
| copy-by-list | `crates/app/src/explorer/menu/commands.rs` | `run_menu_command`: nhánh `C::CopyByList` gọi `self.open_copy_by_list(window, cx)` |
| copy-by-list | `crates/app/src/settings.rs` | field `Settings::fork_copy_by_list` (mặc định `true`) trong struct và `impl Default` |
| copy-by-list | `crates/app/src/settings/read.rs` | thêm `fork_copy_by_list` vào danh sách `plain` của macro `settings!` |
| copy-by-list | `crates/app/src/workspace/settings_panel/context_menu.rs` | hàm `fork_copy_by_list` vẽ thẻ công tắc `switch("fork-copy-by-list", ...)` |
| copy-by-list | `crates/app/src/workspace/settings_panel/registry.rs` | dòng `Row` mới `(P::ContextMenu, G::Menu, 10)`, key `fork-copy-by-list`, `on_off!(fork_copy_by_list)` |
| copy-by-list | `crates/app/locales/menus.yml` | cuối file: `menu.fork_copy_by_list`, `access.copy_by_list` (đủ 15 ngôn ngữ) |
| copy-by-list | `crates/app/locales/settings.yml` | cuối file: `fork.setting_copy_by_list`, `fork.setting_copy_by_list_desc` (đủ 15 ngôn ngữ) |
| copy-by-list | `crates/app/locales/operations.yml` | cuối file: các khóa `fork.copy_list_*` (đủ 15 ngôn ngữ) |
| copy-by-list | `crates/app/src/tests/keyboard_reach.rs` | thêm `Surface` `"copy by list"` và test `copy_by_list_by_keyboard` |
| copy-by-list | `crates/app/src/tests/context_menu.rs` | cuối file: test `fork_copy_by_list_selects_and_copies_matched_files` |
| copy-by-list, rename-by-list | `crates/app/src/tests/context_menu.rs` | cuối file: test `fork_dialogs_own_the_keyboard`, `fork_dialogs_close_on_paste_after_pane_moved`, `fork_menu_stays_top_level_when_copy_path_is_grouped_or_hidden`; đánh dấu `// FORK(...)` cho `fork_submenu_items` |
| rename-by-list | `crates/app/src/fork.rs` | khai báo `pub(crate) mod rename_by_list;` |
| rename-by-list | `crates/app/src/explorer.rs` | `bind_keys`: gọi `fork::rename_by_list::dialog::bind_keys(cx)`; struct `Explorer`: field `fork_rename_list: DialogSlot<RenameByListState>` (khởi tạo `DialogSlot::default()`) |
| rename-by-list | `crates/app/src/explorer/ops/rename.rs` | thêm `Explorer::run_rename_many` sau `commit_batch_rename` |
| rename-by-list | `crates/app/src/explorer/navigation.rs` | mở rộng `refused_in_archive` lên `pub(crate)` |
| rename-by-list | `crates/app/src/explorer/view.rs` | `render_floating`: thêm `self.render_rename_by_list(window, cx)` |
| rename-by-list | `crates/app/src/explorer/menu.rs` | biến thể `MenuCommand::RenameByList` |
| rename-by-list | `crates/app/src/menu_entries.rs` | nhánh `C::RenameByList => plain().glyph(Icon::Rename)` trong `others` của macro `menu_entries!` (`command_def`) |
| rename-by-list | `crates/app/src/explorer/menu/build.rs` | `insert_fork_menu`: thêm `RenameByList` vào menu con **Name & list ›**; thêm `RenameByList` vào `renames` (`not_in_fixed_archive` của upstream tự gọi `renames`) |
| rename-by-list | `crates/app/src/explorer/menu/commands.rs` | `run_menu_command`: nhánh `C::RenameByList` gọi `self.open_rename_by_list(window, cx)` |
| rename-by-list | `crates/app/src/settings.rs` | field `Settings::fork_rename_by_list` (mặc định `true`) trong struct và `impl Default` |
| rename-by-list | `crates/app/src/settings/read.rs` | thêm `fork_rename_by_list` vào danh sách `plain` của macro `settings!` |
| rename-by-list | `crates/app/src/workspace/settings_panel/context_menu.rs` | hàm `fork_rename_by_list` vẽ thẻ công tắc `switch("fork-rename-by-list", ...)` |
| rename-by-list | `crates/app/src/workspace/settings_panel/registry.rs` | dòng `Row` mới `(P::ContextMenu, G::Menu, 11)`, key `fork-rename-by-list`, `on_off!(fork_rename_by_list)` |
| rename-by-list | `crates/app/locales/menus.yml` | cuối file: `menu.fork_rename_by_list`, `access.rename_by_list` (đủ 15 ngôn ngữ) |
| rename-by-list | `crates/app/locales/settings.yml` | cuối file: `fork.setting_rename_by_list`, `fork.setting_rename_by_list_desc` (đủ 15 ngôn ngữ) |
| rename-by-list | `crates/app/locales/operations.yml` | cuối file: các khóa `fork.rename_list_*` (đủ 15 ngôn ngữ) |
| rename-by-list | `crates/app/src/tests/keyboard_reach.rs` | thêm `Surface` `"rename by list"` và test `rename_by_list_by_keyboard` |
| rename-by-list | `crates/app/src/tests/context_menu.rs` | cuối file: test `fork_rename_by_list_validates_and_renames_matched_files`, `fork_rename_by_list_checks_collisions_across_filtered_out_entries` |
| rename-by-list | `crates/platform/src/windows/fileops/undo.rs` | vòng lặp `Undo::PutBack` duyệt ngược (`items.iter().rev()`) để hoàn tác đổi tên chuỗi (`b → d`, `a → b`) không đụng tên |
| rename-by-list | `crates/platform/src/linux/file_ops.rs` | vòng lặp `Undo::PutBack` duyệt ngược (`items.iter().rev()`) để hoàn tác đổi tên chuỗi không đụng tên |
| rename-by-list | `crates/platform/src/windows/fileops/tests.rs` | cuối file: test `fork_undo_put_back_replays_chained_renames_in_reverse_order` |
| branding | `crates/app/src/fork.rs` | khai báo `pub(crate) mod branding;` |
| branding | `crates/app/src/settings.rs` | field `Settings::fork_branding` (mặc định `true`) trong struct và `impl Default` |
| branding | `crates/app/src/settings/read.rs` | thêm `fork_branding` vào danh sách `plain` |
| branding | `crates/app/src/app_windows.rs` | `title` khi mở cửa sổ gọi `fork::branding::app_name(cx)` |
| branding | `crates/app/src/workspace/pages.rs` | `window_title` gọi `fork::branding::window_title_for` |
| branding | `crates/app/src/explorer.rs` | field `DisplayPrefs::fork_branding` (khởi tạo từ `settings.fork_branding` và đồng bộ 1 dòng `// FORK(branding)` trong `DisplayPrefs::follow`) |
| branding | `crates/app/src/explorer/navigation.rs` | `folder_title` fallback dùng `fork::branding::name_for(self.display.fork_branding)` |
| branding | `crates/app/src/workspace/settings_panel/about.rs` | `about_header` hiển thị `app_name(cx)` với `.id("about-app-name").a11y(gpui::Role::Heading, name)` và `.child(name)` (không bọc `readable` để tránh node text con trùng nhãn heading vì hàng `about-header` nằm trong `begin_texts` của registry); thêm hàm `fork_branding` |
| branding | `crates/app/src/workspace/settings_panel/registry.rs` | dòng `Row` mới `(P::About, G::AboutAdvanced, 5)`, key `fork-branding`, `on_off!(fork_branding)` |
| branding | `crates/app/locales/settings.yml` | cuối file: `fork.setting_branding`, `fork.setting_branding_desc` (đủ 15 ngôn ngữ) |
| branding | `crates/app/arke.rc` | thay `FileDescription` và `ProductName` bằng `@APP_NAME@` (đánh dấu `// FORK(branding)`) |
| branding | `crates/app/build.rs` | đọc `ARKE_APP_NAME` (mặc định `"My Arke"`) và thay `@APP_NAME@` |
| branding | `crates/app/src/lib.rs` | gọi `fork::branding::follow(&store, cx)` sau `follow_language_setting` |
| branding | `crates/app/src/platform/tray.rs` | thêm `set_display_name` chuyển tiếp sang `windows::tray::set_display_name` |
| branding | `crates/app/src/platform/windows.rs` | thêm `set_taskbar_display_name` chuyển tiếp sang `app_id::set_display_name` |
| branding | `crates/app/src/platform/sys.rs` | export `set_taskbar_display_name` (Windows dùng impl thật, non-Windows no-op) |
| branding | `crates/platform/src/windows/tray.rs` | `DISPLAY_NAME` động + `set_display_name` cập nhật tiêu đề message window và tooltip (mặc định `"Arke"` khi tắt) |
| branding | `crates/platform/src/windows/app_id.rs` | giữ `DISPLAY_NAME = "Arke"`, thêm `DISPLAY_NAME_OVERRIDE` + `NOTIFIER` + `set_display_name` cập nhật live window & notifier khi đổi công tắc |
| branding, updater | `installer/arke.iss` | định nghĩa `AppName` (mặc định `"My Arke"`) và `AppRepo` (mặc định `"thanhson251189/my-Arke"`) cho metadata, URL, shortcut, `[Run]` (đánh dấu `; FORK(...)`) |
| branding | `crates/app/src/tests/page_filter.rs` | kỳ vọng tiêu đề cửa sổ dùng `FORK_APP_NAME` |
| branding | `crates/app/src/tests/place_names.rs` | kỳ vọng tiêu đề cửa sổ `" - My Arke"` |
| branding | `crates/app/src/tests/tabs.rs` | kỳ vọng `" - My Arke"` và thêm test `fork_branding_toggle_switches_window_title_and_about_header` |
| updater | `crates/app/src/fork.rs` | khai báo `pub(crate) mod updater;` |
| updater | `crates/app/src/settings.rs` | field `Settings::fork_updater` (mặc định `true`) trong struct và `impl Default` |
| updater | `crates/app/src/settings/read.rs` | thêm `fork_updater` vào danh sách `plain` |
| updater | `crates/app/src/update_sig.rs` | `verify` dùng `fork::updater::verify_keys()` khi là bản fork |
| updater | `crates/app/src/update.rs` | `Version::channel` coi `my` là `Channel::Stable`; mở rộng `part_path` lên `pub(crate)`; `has_news`, `checked`, `start_download` (dùng `fork::updater::ManualDownloadMsg`, `begin_manual_download`, `discard_canceled_manual_download`, gọi `update_quiet::probe_install_folder`), `restart`, `update_as_admin`, `run_setup` (dùng `crate::ask::on_thread`, re-check `allowed_flag` sau verify chữ ký), `start_check`, `channel_changed`, `auto_changed`, `auto_check` kiểm tra `source_allowed`/`has_source` |
| updater | `crates/app/src/update_quiet.rs` | `enabled`, `on_report` (gọi `host.discard` khi `!source_allowed`), `forget` (xóa `restart_waiting`), `stop` (gọi `fork::updater::cancel_manual_download`), `on_quit`, `restart_now`, `restart_when_done` kiểm tra `source_allowed` |
| updater | `crates/app/src/tray.rs` | `TrayCommand::Update` và `observe_global::<UpdateState>` kiểm tra `fork::updater::source_allowed(cx)` |
| updater | `crates/app/src/lib.rs` | gọi `fork::updater::follow(&store, cx)` để bắt cả trường hợp reload `settings.json` |
| updater | `crates/app/src/workspace/update_page.rs` | `update_card` và `update_notice` kiểm tra thêm `source_allowed(cx)` |
| updater | `crates/app/src/workspace/whats_new_page.rs` | `update_action` kiểm tra `source_allowed(cx)`; ghi chú bản fork không gắn nhãn `Testing` |
| updater | `crates/app/src/whats_new.rs` | `this_build`, `key`, `on_startup` nối qua `fork::updater` để hiện ghi chú fork tiếng Anh, tránh lặp changelog upstream và nhận diện downgrade `-my.N` |
| updater | `crates/app/build.rs` | `mod build_fork;` gọi `build_fork::fork_notes()` nhúng `OUT_DIR/fork_notes.md` từ `ARKE_FORK_NOTES_FILE` hoặc `docs/fork/release-notes.md` |
| updater | `crates/app/src/workspace/settings_panel/about.rs` | hàm `fork_updater` gọi `fork::updater::on_toggle(cx)` khi bật/tắt |
| updater | `crates/app/src/workspace/settings_panel/registry.rs` | dòng `Row` mới `(P::About, G::AboutAdvanced, 6)`, key `fork-updater`, `on_off!(fork_updater)` |
| updater | `crates/app/locales/settings.yml` | cuối file: `fork.setting_updater`, `fork.setting_updater_desc` (đủ 15 ngôn ngữ) |
| copy-by-list, rename-by-list | `crates/app/src/tests/source_checks.rs` | đăng ký `fork/list_dialog.rs` (`uniform_list(`) vào `LIST_PARTS` (preview rows trong modal dialog) |
| updater | `crates/app/src/tests/source_checks.rs` | đăng ký `fork/updater.rs ManualDownload` vào `NOT_DRAWN` |
| updater | `crates/app/src/tests/quiet_update.rs` | test `fork_updater_toggle_off_cancels_background_download_and_blocks_apply` |
| branding, updater | `tools/xtask/src/main.rs` | `mod fork;` (chi tiết tách sang `tools/xtask/src/fork.rs`); `ARKE_RELEASES_REPO` override; kênh `fork`, bảng tải `download_table_for` bỏ cột ARM64 khi x64-only, `update_keys_file`, `build_brand_for` giữ non-fork là `"Arke"`, bỏ upload changelog upstream (`zh-TW`, `zh-CN`) khi publish `fork`, giữ fixed-name `latest` copies cho fork |
| updater | `.github/workflows/release.yml` | `tags: ["v*", "!v*-my.*"]` để nhường tag fork cho `fork-release.yml` |
| updater | `.github/workflows/fork-release.yml` | thêm trigger `workflow_call` (`ref`, `skip_nextest`) để `fork-upstream-sync.yml` gọi phát hành tự động |
| updater | `.github/workflows/fork-upstream-sync.yml` | tự động đồng bộ stable release mới của `Koimsurai/Arke` mỗi 6 giờ, kiểm tra `i18n`/`lint`/`nextest`, fast-forward `main`, merge vào `my-app` và phát hành `X.Y.Z-my.1` (mở Issue nếu conflict/lỗi) |
