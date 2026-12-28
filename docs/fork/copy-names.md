# copy-names

### Copy name(s) và Copy basename(s) — đã nối

- Mục đích: thêm hai dòng vào menu chuột phải của danh sách file để chép tên mục đang chọn thay
  vì chép cả file (`Copy`) hay đường dẫn (`Copy path`):
  - **Copy name(s)**: tên đầy đủ cả đuôi (`abc.pdf`, `def.pdf`).
  - **Copy basename(s)**: tên bỏ đuôi (`abc`, `def`).
  - Mỗi tên một dòng (ngăn bằng `\r\n` như `Copy path`) để dán vào Excel ra mỗi dòng một ô.
  - Quy tắc: thư mục giữ nguyên tên kể cả có dấu chấm (`v1.2` → `v1.2`); file nhiều dấu chấm chỉ
    bỏ đuôi cuối (`archive.tar.gz` → `archive.tar`); file không đuôi (`README`) và file ẩn kiểu
    `.gitignore` giữ nguyên; tên trong file nén / ổ mạng lấy theo tên hiển thị, cùng hàm
    `shown_name` với `Copy path`.
  - Chỉ có trong menu chuột phải khi đang chọn mục trong danh sách file; menu nền trống và menu
    sidebar/place không có.

- Cách chạy:
  - `build.rs::make_context_menu`: `build_menu` dựng menu → gọi `self.insert_fork_menu(&mut entries,
    &targets, cx)` để gom các lệnh fork đang bật (`CopyNames`, `CopyBasenames`, `CopyByList`,
    `RenameByList`) vào menu con **Name & list ›** (`Icon::Bolt`) ngay sau dòng `CopyPath` (hoặc
    sau `CopyRelativePath` khi bật cây thư mục), chạy `decorate(&mut children)` để gán đầy đủ icon
    cho mọi dòng con → `as_set` xếp lại theo bố cục menu đã tùy chỉnh (menu con đi kèm `copy_path`,
    kiểu `Slot::Follow`).
  - Bấm dòng → `commands.rs::run_menu_command` gọi `fork::copy_names::copy(shell, tx, targets,
    basenames)` → dựng chuỗi bằng `text()` / `name_of()` → ghi clipboard ở luồng nền `copy-names`
    → gửi `AppEvent::Notice` với `tn!("fork.names_copied", count)`.
  - Công tắc: Settings › Context menu đọc/ghi `Settings::fork_copy_names` qua
    `switch("fork-copy-names", ...)`; lưu cùng `settings.json`.

- File mới:
  - `crates/app/src/fork.rs` — khai báo module fork (chỗ chứa các tính năng fork sau này).
  - `crates/app/src/fork/copy_names.rs` — đọc công tắc (`enabled`), dựng chuỗi tên/không đuôi
    (`text`, `name_of`), gọi `fork::names::file_stem` và `fork::list_dialog::copy_text_background`,
    3 unit test.
  - `crates/app/src/fork/names.rs` — helper dùng chung (`strip_outer_quotes`, `entry_name`,
    `file_stem`, `entry_stem`, `NameIndex`).
  - `crates/app/src/fork/menu.rs` — `Explorer::insert_fork_menu` gom menu con **Name & list ›**.
  - `docs/fork/copy-names.md` — file này.
  - `MY_CHANGES.md` — mục lục tính năng và bảng chỗ nối.

- Chỗ nối trong code gốc (trùng với "Bảng chỗ nối" trong `MY_CHANGES.md`, đều đánh dấu
  `// FORK(copy-names)`):
  - `crates/app/src/lib.rs` — `mod fork;`.
  - `crates/app/src/explorer/menu.rs` — 2 biến thể `MenuCommand::CopyNames`,
    `MenuCommand::CopyBasenames`; mở rộng `MenuItem::glyph`, `decorate`, `lab`, `item` lên
    `pub(crate)`.
  - `crates/app/src/menu_entries.rs` — thêm `C::CopyNames | C::CopyBasenames => plain().glyph(Icon::CopyPath)`
    vào `others` của macro `menu_entries!` (`command_def`).
  - `crates/app/src/explorer/menu/access.rs` — mở rộng `own_access` lên `pub(crate)`.
  - `crates/app/src/explorer/menu/build.rs` — giữ `as_set(entries, extended, None, cx)`, gọi
    `self.insert_fork_menu(&mut entries, &targets, cx)`.
  - `crates/app/src/explorer/menu/commands.rs` — nhánh `C::CopyNames | C::CopyBasenames` trong
    `run_menu_command`.
  - `crates/app/src/settings.rs` — field `Settings::fork_copy_names` (mặc định `true`) trong
    struct và `impl Default`.
  - `crates/app/src/settings/read.rs` — thêm `fork_copy_names` vào danh sách `plain` của macro
    `settings!`.
  - `crates/app/src/workspace/settings_panel/context_menu.rs` — hàm `fork_copy_names` vẽ thẻ
    công tắc.
  - `crates/app/src/workspace/settings_panel/registry.rs` — dòng `Row` `fork-copy-names`
    (`(P::ContextMenu, G::Menu, 9)`, `on_off!(fork_copy_names)`).
  - `crates/app/locales/menus.yml` — cuối file: `menu.fork_copy_names`, `menu.fork_copy_basenames`,
    `access.copy_names`, `access.copy_basenames`, `menu.fork_tools`, `access.fork_tools`.
  - `crates/app/locales/settings.yml` — cuối file: `fork.setting_copy_names`,
    `fork.setting_copy_names_desc`.
  - `crates/app/locales/operations.yml` — cuối file: `fork.names_copied_one`,
    `fork.names_copied_other`.
  - `crates/app/src/tests/context_menu.rs` — cuối file: test tích hợp
    `fork_copy_names_rows_copy_names_and_basenames`.

- Đã kiểm tra:
  - `cargo fmt --all` — sạch.
  - `cargo lint` (clippy `-D warnings` toàn workspace) — sạch.
  - `cargo xtask i18n check` — sạch (đủ 15 ngôn ngữ).
  - `cargo nextest run -p arke-app` — 2854/2854 qua, gồm unit test `fork::copy_names::tests`,
    test tích hợp `tests::context_menu::fork_copy_names_rows_copy_names_and_basenames` (bật/tắt
    công tắc, nội dung clipboard), `keyboard_reach` (phím tắt và điều hướng bàn phím của menu),
    `access_tests`, `tree_copy_relative_path`.
  - `cargo nextest run -p xtask` — 54/54 qua.
  - `cargo nextest run --workspace` — 4695 qua, 10 lỗi/timeout ở các crate không đụng tới và do
    môi trường: 4 test nén/tar của `arke-core` (`tar.exe` crash, mã `-1073741819`), 1 test
    `arke-indexd::power` (COM `HRESULT 0x80070057`), 4 test Recycle Bin của `arke-platform` quá
    30 giây ("Windows may be showing a dialog").
  - Chưa kiểm tra: chưa bấm thử tay trên app thật (chỉ test GPUI tự động); bản dịch 13 ngôn ngữ
    ngoài tiếng Anh/tiếng Việt do tự dịch, chưa có người bản ngữ soát.

- Cách gỡ bỏ:
  - Xóa `crates/app/src/fork/copy_names.rs` và `crates/app/src/fork.rs` (thư mục `fork/`); bỏ
    `mod fork;` (và dòng đánh dấu) trong `lib.rs`.
  - Xóa hai biến thể `CopyNames`, `CopyBasenames` và các nhánh đánh dấu `// FORK(copy-names)`
    trong `menu.rs`, `build.rs` (khối chèn trong `make_context_menu`), `commands.rs`.
  - Xóa field `fork_copy_names` trong `settings.rs` (struct + `Default`) và khỏi danh sách
    `plain` trong `settings/read.rs`.
  - Xóa hàm `fork_copy_names` trong `settings_panel/context_menu.rs` và dòng `Row`
    `fork-copy-names` trong `registry.rs`.
  - Xóa các khóa đã thêm ở cuối `locales/menus.yml`, `locales/settings.yml`,
    `locales/operations.yml`.
  - Xóa test `fork_copy_names_rows_copy_names_and_basenames` ở cuối `tests/context_menu.rs`.
  - Xóa `docs/fork/copy-names.md` và mục `copy-names` trong `MY_CHANGES.md` (bảng tính năng +
    các dòng bảng chỗ nối).
  - Giá trị `fork_copy_names` còn trong `settings.json` của người dùng sẽ nằm lại trong `other`
    và bị bỏ qua, không gây lỗi.

- Lưu ý:
  - Hai dòng không nằm trong `menu_layout::ENTRIES` nên trang "Customize menu order" (trình sửa
    menu) không liệt kê; khi người dùng đã tùy chỉnh bố cục, hai dòng luôn đi liền sau
    `copy_path`. Muốn tùy chỉnh được phải thêm khóa vào `ENTRIES` / `DEFAULT` / `MENU_PREFS` —
    đụng nhiều code gốc hơn nên chưa làm.
  - Nhãn cố định "Copy name(s)" / "Copy basename(s)" ở mọi số lượng mục (không tự đổi số ít/số
    nhiều), theo yêu cầu.
  - Phím tắt (access key): N / B ở phần lớn ngôn ngữ; tiếng Nga và Ukraina dùng chữ Kirin
    (И / Б); tiếng Việt dùng N / U. Vài dòng khác trong cùng menu trùng phím (ví dụ N của New
    folder, B của Open in new tab): bấm chữ đó sẽ xoay vòng giữa các dòng trùng, cơ chế sẵn có
    của menu. Hai dòng mới không được thêm vào bảng `MENUS` của `access_tests` (bảng cố định
    của upstream) để tránh sửa nhiều test gốc.
  - Chuỗi dịch thêm ở cuối file locale (không chèn giữa) để giảm xung đột khi merge upstream.
  - Không thêm dependency, không sửa `CHANGELOG.md`.
