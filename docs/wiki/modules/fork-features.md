# Tính năng của fork (My Arke)

Năm tính năng fork thêm lên upstream, mỗi cái có công tắc Settings riêng và nằm trong module riêng dưới `crates/app/src/fork/`; tắt công tắc thì app chạy y hệt upstream ([fork.rs:5-6](../../../crates/app/src/fork.rs#L5-L6)). Đây là module quan trọng nhất khi merge upstream: mọi chỗ nối vào code gốc đều đánh dấu `// FORK(<tên>)`, bảng chỗ nối đầy đủ ở [MY_CHANGES.md:35-55](../../../MY_CHANGES.md#L35-L55).

## Năm tính năng

| Tính năng | Công tắc `Settings` | Nguồn chính |
| --- | --- | --- |
| copy-names | `fork_copy_names` (mặc định bật) | [fork.rs:8](../../../crates/app/src/fork.rs#L8), [copy_names.rs:5-10](../../../crates/app/src/fork/copy_names.rs#L5-L10) |
| copy-by-list | `fork_copy_by_list` (mặc định bật) | [fork.rs:9-10](../../../crates/app/src/fork.rs#L9-L10) |
| rename-by-list | `fork_rename_by_list` (mặc định bật) | [fork.rs:11-12](../../../crates/app/src/fork.rs#L11-L12) |
| branding | `fork_branding` (mặc định bật) | [fork.rs:19-20](../../../crates/app/src/fork.rs#L19-L20), [branding.rs:5-10](../../../crates/app/src/fork/branding.rs#L5-L10) |
| updater | `fork_updater` (mặc định bật) | [fork.rs:21-22](../../../crates/app/src/fork.rs#L21-L22), [updater.rs:5-10](../../../crates/app/src/fork/updater.rs#L5-L10) |

Trạng thái và đường dẫn Settings của từng tính năng: [MY_CHANGES.md:25-33](../../../MY_CHANGES.md#L25-L33). Chi tiết từng tính năng: sáu file trong `docs/fork/` (`copy-names.md`, `copy-by-list.md`, `rename-by-list.md`, `branding.md`, `updater.md`, `release-notes.md`).

## Cách nối vào code gốc

- Module dùng chung: `list_dialog` (dialog danh sách cho cả copy-by-list lẫn rename-by-list), `menu` (chèn submenu "Name & list ›" **sau** `as_set` ngay dưới "Copy path" ở cấp cao nhất, có vị trí dự phòng khi `copy_path` nằm trong group hoặc bị ẩn), `names` (cắt tên/đuôi tên dùng chung) ([fork.rs:13-18](../../../crates/app/src/fork.rs#L13-L18), [fork/menu.rs:5-6](../../../crates/app/src/fork/menu.rs#L5-L6)).
- Copy-names: "Copy name(s)" chép tên nguyên đuôi, "Copy basename(s)" chép tên bỏ đuôi, mỗi tên một dòng tách `\r\n` như "Copy path" nên dán vào bảng tính thành mỗi hàng một tên; thư mục giữ nguyên cả tên kể cả dấu chấm ([copy_names.rs:5-10](../../../crates/app/src/fork/copy_names.rs#L5-L10)).
- Dialog fork đang mở thì `fork_dialog_open()` chặn lệnh riêng của pane và phím tắt pane, để phím không lọt ra sau dialog ([fork.rs:24-31](../../../crates/app/src/fork.rs#L24-L31)).
- Branding chỉ đổi *tên hiển thị* ("My Arke") ở tiêu đề cửa sổ, About, metadata exe và installer; tên file `arke.exe`, thư mục dữ liệu `%APPDATA%\Arke` và AppId giữ nguyên để dữ liệu cũ và cập nhật tại chỗ không hỏng ([branding.rs:5-10](../../../crates/app/src/fork/branding.rs#L5-L10)).
- Updater kiểm chữ ký bằng khoá công khai của fork thay vì khoá upstream khi build fork, và bản phát hành `<base>-my.<N>` coi là kênh Stable để người dùng mặc định nhận được ([updater.rs:5-10](../../../crates/app/src/fork/updater.rs#L5-L10)).
- Ghi chú phát hành fork được nhúng lúc biên dịch qua `build_fork.rs` → `OUT_DIR/fork_notes.md` ([updater.rs:27-28](../../../crates/app/src/fork/updater.rs#L27-L28)); từ bản 0.15.0, nhánh `update_as_admin` cũng kiểm tra `source_allowed`, `fork_branding` đồng bộ qua `DisplayPrefs::follow`, và mọi file `.rs` của fork đều có header AGPL-3.0/NOTICE theo kiểm tra `cargo xtask headers`.
- Khi đồng bộ upstream 0.15.2: hook chặn type-ahead/IME chuyển sang `explorer/typing.rs::takes_typing` ([typing.rs:447-454](../../../crates/app/src/explorer/typing.rs#L447-L454)), `put_on_clipboard` chuyển sang [clipboard.rs:86-88](../../../crates/app/src/explorer/ops/clipboard.rs#L86-L88), `run_rename_many` nằm ở [rename.rs:755-761](../../../crates/app/src/explorer/ops/rename.rs#L755-L761), icon 4 lệnh fork khai báo trong macro `menu_entries!` ([menu_entries.rs:417-423](../../../crates/app/src/menu_entries.rs#L417-L423)), và các file fork dùng macro `t!` toàn cục của [texts.rs:104-111](../../../crates/app/src/texts.rs#L104-L111) (bỏ `use rust_i18n::t;`).

- [copy_by_list.rs:5-9](../../../crates/app/src/fork/copy_by_list.rs#L5-L9) — copy-by-list: dán danh sách tên (mỗi dòng một tên, ví dụ chép từ cột bảng tính), xem dòng nào khớp/dòng nào thiếu, tuỳ chọn khớp bỏ đuôi file, chép tên thiếu ngược lại clipboard, rồi chọn các dòng khớp hoặc chọn và chép chúng vào clipboard tệp.
- [rename_by_list.rs:5-6](../../../crates/app/src/fork/rename_by_list.rs#L5-L6) — rename-by-list: parse, kiểm chứng và sắp xếp an toàn việc đổi tên hàng loạt từ danh sách hai cột dán vào (`cũ<Tab>mới` từ bảng tính, hoặc `cũ | mới` từ text thường).
- [list_dialog.rs:5-6](../../../crates/app/src/fork/list_dialog.rs#L5-L6) — `list_dialog` là phần dùng chung của hai dialog trên: ô chứa dialog, trạng thái, helper clipboard chạy nền và mảnh UI đúng token theme.

## Phát hành và đồng bộ upstream

- `fork-release`: build, ký và đăng bản My Arke lên GitHub Releases của fork; chạy tay trên `my-app`, bằng tag `v*-my.*`, hoặc được workflow khác gọi ([fork-release.yml:1-8](../../../.github/workflows/fork-release.yml#L1-L8)).
- `fork-upstream-sync`: mỗi 6 giờ kiểm tra bản stable mới nhất của `Koimsurai/Arke`, chạy kiểm chứng lint + test trên Windows, fast-forward `main`, merge vào `my-app` rồi kích hoạt phát hành; lỗi/conflict thì mở hoặc cập nhật Issue ([fork-upstream-sync.yml:1-8](../../../.github/workflows/fork-upstream-sync.yml#L1-L8)). Chạy tay được với `tag` tuỳ chọn và `dry_run` chỉ kiểm tra không đẩy ([fork-upstream-sync.yml:9-18](../../../.github/workflows/fork-upstream-sync.yml#L9-L18)).
- xtask của fork nằm ở `tools/xtask/src/fork.rs` (kênh `fork`, bảng tải, giữ tên cố định `latest`), nối tại `tools/xtask/src/main.rs` — xem bảng nối ở [MY_CHANGES.md:140](../../../MY_CHANGES.md#L140).

## Quy ước bắt buộc khi sửa

- Tính năng mới: module riêng trong `crates/app/src/fork/`, công tắc Settings mặc định bật, hook vào code gốc càng nhỏ càng tốt và đánh dấu `// FORK(<tên>)`; tắt công tắc phải về đúng hành vi upstream.
- Không refactor/reformat code gốc quanh chỗ nối; cần sửa nhiều code gốc thì dừng và hỏi trước.
- `main` chỉ để fast-forward theo upstream, phát triển trên `my-app`; cập nhật upstream là đồng bộ `main` rồi merge vào `my-app` — chính workflow sync ở trên làm việc này.
- Cập nhật kèm: `MY_CHANGES.md`, file chi tiết trong `docs/fork/`, và module wiki này trong cùng commit.
