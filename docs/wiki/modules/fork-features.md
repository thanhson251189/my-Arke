# Tính năng của fork (My Arke)

Fork thêm năm tính năng lên upstream Arke. Quy tắc bất biến: mỗi tính năng ở module riêng, có công tắc trong Settings, và **khi tắt thì app chạy y hệt bản gốc** ([fork.rs:1-2](../../../crates/app/src/fork.rs#L1-L2)). Mọi chỗ chạm code gốc đánh dấu `// FORK(<tên>)`.

## Module

| Tính năng | Module | Công tắc `Settings` | Việc |
| --- | --- | --- | --- |
| copy-names | [fork/copy_names.rs:1-5](../../../crates/app/src/fork/copy_names.rs#L1-L5) | `fork_copy_names` | "Copy name(s)" / "Copy basename(s)", mỗi tên một dòng `\r\n` |
| copy-by-list | [fork/copy_by_list.rs:1-5](../../../crates/app/src/fork/copy_by_list.rs#L1-L5) | `fork_copy_by_list` | Chọn/sao chép tệp theo danh sách tên dán từ clipboard |
| rename-by-list | [fork/rename_by_list.rs:1-2](../../../crates/app/src/fork/rename_by_list.rs#L1-L2) | `fork_rename_by_list` | Đổi tên hàng loạt từ danh sách 2 cột, kiểm tra cả mục bị quick filter ẩn và xếp thứ tự an toàn |
| branding | [fork/branding.rs:1-5](../../../crates/app/src/fork/branding.rs#L1-L5) | `fork_branding` | Hiện tên "My Arke" ở UI, tray và taskbar (`follow`); tên file, thư mục dữ liệu, AppId GUID và AppUserModelID **giữ nguyên** |
| updater | [fork/updater.rs:1-6](../../../crates/app/src/fork/updater.rs#L1-L6) | `fork_updater` | Update có chữ ký từ release của `thanhson251189/my-Arke`; tag `<base>-my.<N>` (`N >= 1`) coi là `Channel::Stable` |

Module dùng chung nội bộ của fork: [fork/names.rs:1-3](../../../crates/app/src/fork/names.rs#L1-L3) (cắt ngoặc kép, lấy tên file, stem, `NameIndex`), [fork/list_dialog.rs:1-3](../../../crates/app/src/fork/list_dialog.rs#L1-L3) (`DialogSlot` kèm `motion::Leaving`, `folder_entries`, `info_toggle_button` có tooltip, `help_box`, `status_view`, `preview_table`, `copy_text_background`), và [fork/menu.rs:68](../../../crates/app/src/fork/menu.rs#L68) (`Explorer::insert_fork_menu`).

Field settings khai báo cạnh nhau tại [settings.rs:1306-1321](../../../crates/app/src/settings.rs#L1306-L1321); `fork.rs` cũng là chỗ định nghĩa `Explorer::fork_dialog_open` để code gốc chỉ gọi một điều kiện gộp ([fork.rs:24](../../../crates/app/src/fork.rs#L24)).

## Chỗ nối vào code gốc

- [lib.rs:100-101](../../../crates/app/src/lib.rs#L100-L101) — `mod fork;`; [lib.rs:622](../../../crates/app/src/lib.rs#L622) `fork::branding::follow`, [lib.rs:624](../../../crates/app/src/lib.rs#L624) `fork::updater::follow`.
- Menu: [explorer/menu/build.rs:312](../../../crates/app/src/explorer/menu/build.rs#L312) gọi `self.insert_fork_menu(&mut entries, &targets, cx)` (triển khai ở [fork/menu.rs:68](../../../crates/app/src/fork/menu.rs#L68)); mở rộng `menu`, `access`, `decorate`, `lab`, `item`, `own_access` lên `pub(crate)`.
- Pane: [explorer.rs:399-402](../../../crates/app/src/explorer.rs#L399-L402) — `bind_keys` của pane gọi thêm phím cho hai dialog fork; [explorer.rs:1234](../../../crates/app/src/explorer.rs#L1234) giữ `DialogSlot`; [explorer.rs:1365](../../../crates/app/src/explorer.rs#L1365) và [explorer.rs:1783](../../../crates/app/src/explorer.rs#L1783) nối branding vào `DisplayPrefs`; [explorer/view.rs:207-210](../../../crates/app/src/explorer/view.rs#L207-L210) vẽ dialog trong `render_floating`.
- Updater & tray: [update.rs:1426](../../../crates/app/src/update.rs#L1426) (`start_download` dùng `ManualDownload` của `fork::updater`, dọn file & rollback bản portable trên luồng nền), [update_quiet.rs:336](../../../crates/app/src/update_quiet.rs#L336) (`on_report` discard file khi tắt), [update_quiet.rs:687](../../../crates/app/src/update_quiet.rs#L687) (`restart_when_done`), [tray.rs:81](../../../crates/app/src/tray.rs#L81) và [tray.rs:117](../../../crates/app/src/tray.rs#L117).
- Branding tầng platform: [platform/windows/tray.rs:249](../../../crates/platform/src/windows/tray.rs#L249) và [platform/windows/app_id.rs:66](../../../crates/platform/src/windows/app_id.rs#L66) nhận `set_display_name`, nối qua [platform/tray.rs:13](../../../crates/app/src/platform/tray.rs#L13), [platform/windows.rs:406](../../../crates/app/src/platform/windows.rs#L406) và [platform/sys.rs:130](../../../crates/app/src/platform/sys.rs#L130).
- Trang Settings: [workspace/settings_panel/registry.rs:1314-1332](../../../crates/app/src/workspace/settings_panel/registry.rs#L1314-L1332) ba hàng công tắc menu, [:1462-1471](../../../crates/app/src/workspace/settings_panel/registry.rs#L1462-L1471) hai hàng branding/updater.
- Nhãn cho đủ 15 ngôn ngữ nằm cuối `crates/app/locales/{menus,settings,operations}.yml` theo nhóm `fork.*`.

## Nối lúc biên dịch và phát hành

- [build.rs:22](../../../crates/app/build.rs#L22) và [build.rs:338](../../../crates/app/build.rs#L338) gọi [build_fork.rs:8](../../../crates/app/build_fork.rs#L8) nhúng [docs/fork/release-notes.md](../../../docs/fork/release-notes.md) (hoặc `ARKE_FORK_NOTES_FILE`) thành `OUT_DIR/fork_notes.md`.
- [build.rs:308](../../../crates/app/build.rs#L308) `ARKE_RELEASES_REPO`, [build.rs:366](../../../crates/app/build.rs#L366) `ARKE_APP_NAME` mặc định `"My Arke"` — thay `@APP_NAME@` trong [arke.rc:18-24](../../../crates/app/arke.rc#L18-L24) (FileDescription/ProductName).
- [installer/arke.iss:48](../../../installer/arke.iss#L48) `AppName`, [:51](../../../installer/arke.iss#L51) `AppRepo` — xtask truyền tường minh qua [tools/xtask/src/fork.rs:35](../../../tools/xtask/src/fork.rs#L35) (`build_brand_for`, giữ non-fork là `"Arke"`).
- `cargo xtask fork-keygen` sinh cặp khoá minisign cho updater ([tools/xtask/src/main.rs:1710](../../../tools/xtask/src/main.rs#L1710), [tools/xtask/src/fork.rs:96](../../../tools/xtask/src/fork.rs#L96)).
- CI phát hành và đồng bộ upstream: [fork-release.yml:1-3](../../../.github/workflows/fork-release.yml#L1-L3) build/ký/publish khi push tag `v*-my.*`, chạy tay trên `my-app` hoặc gọi qua `workflow_call`; [fork-upstream-sync.yml:1-4](../../../.github/workflows/fork-upstream-sync.yml#L1-L4) tự động sync stable release của `Koimsurai/Arke`, kiểm tra CI, cập nhật `main`/`my-app` và phát hành; workflow upstream loại trừ đúng nhãn tag fork ([release.yml:11-12](../../../.github/workflows/release.yml#L11-L12)).

## Khi merge upstream

Bảng chỗ nối đầy đủ, kèm cách gỡ bỏ từng tính năng, nằm trong [MY_CHANGES.md:35-37](../../../MY_CHANGES.md#L35-L37) và chi tiết ở `docs/fork/*.md` (mỗi file theo khuôn Mục đích / Cách chạy / File mới / Chỗ nối / Đã kiểm tra / Cách gỡ bỏ / Lưu ý). Quy tắc repo: `main` chỉ fast-forward theo upstream, phát triển trên `my-app`; nếu một tính năng buộc sửa nhiều code gốc thì dừng lại hỏi trước ([AGENTS.md](../../../AGENTS.md)).
