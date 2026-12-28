# FORK(rename-by-list): Rename by list…

Dialog opened from the **Name & list ›** submenu of the file list's item or background context
menu (**Rename by list…**), right under **Copy path** (and after **Copy relative path** when
present).

## Purpose

When renaming many files in the current folder from a spreadsheet mapping (`old_name` and
`new_name`), users paste the two-column list into the dialog, review validation results, copy any
problem lines back out, and execute all valid renames as one undoable `FileOp::RenameMany` batch.

## How it works

1. Right-click inside a folder (or on any item) → **Rename by list…**.
2. Click **Paste list** (or press `Ctrl+V`) to parse clipboard lines:
   - Tab-separated 2 columns (Excel / Google Sheets copy) or `old | new` in plain text.
   - Blank lines are skipped; outer whitespace and matching double quotes are stripped; a pasted
     path in the old column keeps only its file name (`C:\dir\a.pdf` → `a.pdf`). A new list
     scrolls back to its first row.
3. Options:
   - **Keep original extension when missing** (default on): preserves the file's extension if the
     new name omits one (`a.pdf` + `b` → `b.pdf`); folders are left unchanged.
   - **Match old names without extension** (default off): falls back to matching unique file stems;
     multiple matches are flagged as **Multiple matches**.
4. Validation & safe ordering (`plan_renames`):
   - Checks format, missing source, ambiguous match, duplicate source, Windows filename validity
     (`arke_core::path::validate_file_name`), duplicate targets, existing target collisions
     (fixed-point loop so failed outgoing renames also block incoming ones), and case-only renames.
   - Topologically sorts safe chains (`a.txt → b.txt`, `b.txt → c.txt` executes `b.txt → c.txt`
     first).
   - Blocks true swap cycles (`a.txt → b.txt`, `b.txt → a.txt`) with **Swap cycle blocked**.
   - The plan is computed against **all** entries of the current folder (`model.entries` plus any
     expanded nested tree entries, matching `commit_batch_rename`), not just the quick-filtered
     view, so files hidden by a quick filter still trigger `TargetExists` and resolve cleanly.
   - Any paste, option toggle, or confirm first checks that the pane is still on the folder where
     the dialog opened; if the pane moved, the dialog closes immediately without previewing or
     applying. Dismissing via Esc, Cancel, or clicking outside fades out via `motion::Leaving`.
5. **Copy issues** copies every invalid/blocked row as `old\tnew\treason` (tabs inside a cell, as in
   a bad line with extra columns, become spaces so every line keeps three columns).
6. **`ⓘ`** toggles a concise explanation inside the dialog and shows a hover tooltip.
7. **Rename** runs valid rows via `Explorer::run_rename_many` (`FileOp::RenameMany`), so it runs in
   the background and supports single-step Undo.

## New files

- `crates/app/src/fork/rename_by_list.rs` — toggle lookup, `parse_pairs`, `plan_renames` (using
  `EntryKey` and `fork::names::*`), `format_issues`.
- `crates/app/src/fork/rename_by_list/tests.rs` — unit tests.
- `crates/app/src/fork/rename_by_list/dialog.rs` — dialog state, key bindings, `Explorer`
  handlers, and GPUI dialog UI built strictly with `arke_ui::components`, `theme::*`, and
  `fork::list_dialog`.
- `crates/app/src/fork/names.rs` & `crates/app/src/fork/list_dialog.rs` — shared helpers across
  fork name/list tools.

## Hooks (marked `// FORK(rename-by-list)` or `// FORK(copy-by-list, rename-by-list)`)

- `crates/app/src/fork.rs` — `pub(crate) mod rename_by_list;` and `Explorer::fork_dialog_open`
  (shared with copy-by-list, marked `FORK(copy-by-list, rename-by-list)`).
- `crates/app/src/explorer.rs` — `bind_keys`, `fork_rename_list` (`DialogSlot<RenameByListState>`)
  initialized with `DialogSlot::default()`.
- `crates/app/src/explorer/ops/rename.rs` — `Explorer::run_rename_many`.
- `crates/app/src/explorer/navigation.rs` — `refused_in_archive` widened to `pub(crate)`.
- `crates/app/src/explorer/view.rs` — includes `self.render_rename_by_list(window, cx)` in
  `render_floating`; `unless_asking` and the `FocusOtherPane` branch check `fork_dialog_open()` so
  pane shortcuts stay off while the dialog is open.
- `crates/app/src/explorer/selection.rs` — `space_preview_action` and `on_list_key_down` also check
  `self.fork_dialog_open()`.
- `crates/app/src/explorer/typing.rs` — `takes_typing` disables list IME/type-ahead while the
  dialog is open (moved from `list_ime.rs` in upstream 0.15.2).
- `crates/app/src/explorer/menu.rs` — `MenuCommand::RenameByList`.
- `crates/app/src/menu_entries.rs` — `C::RenameByList => plain().glyph(Icon::Rename)` in
  `menu_entries!` (`command_def`).
- `crates/app/src/explorer/menu/build.rs` — `insert_fork_menu` adds `RenameByList` to the **Name &
  list ›** submenu and runs `decorate(&mut children)` for the item glyphs; `renames` hides
  `RenameByList` on read-only archives (via `not_in_fixed_archive`) and read-only phones.
- `crates/app/src/explorer/menu/commands.rs` — handles `C::RenameByList`.
- `crates/app/src/settings.rs`, `crates/app/src/settings/read.rs` — `fork_rename_by_list`
  (default `true`).
- `crates/app/src/workspace/settings_panel/context_menu.rs`, `registry.rs` — Settings switch card
  and row (`fork-rename-by-list`).
- `crates/app/locales/{menus,settings,operations}.yml` — strings in all 15 languages.
- `crates/app/src/tests/keyboard_reach.rs` — `rename by list` surface test.
- `crates/app/src/tests/context_menu.rs` — `fork_rename_by_list_validates_and_renames_matched_files`,
  `fork_rename_by_list_checks_collisions_across_filtered_out_entries`,
  `fork_dialogs_own_the_keyboard`, and `fork_dialogs_close_on_paste_after_pane_moved`.
- `crates/platform/src/windows/fileops/undo.rs` — iterates `Undo::PutBack` in reverse order
  (`items.iter().rev()`) so chained batch renames undo without `ERROR_FILE_EXISTS` (`0x80070050`).
- `crates/platform/src/linux/file_ops.rs` — same reverse `items.iter().rev()` order for
  `Undo::PutBack`.
- `crates/platform/src/windows/fileops/tests.rs` —
  `fork_undo_put_back_replays_chained_renames_in_reverse_order`.

## Switch

Settings › Context menu › **Rename by list** (`Settings::fork_rename_by_list`, default `true`).
Off: the menu row is hidden and the app behaves exactly as upstream does.

Note: the `items.iter().rev()` fix in `Undo::PutBack` (`windows/fileops/undo.rs` and
`linux/file_ops.rs`) is intentionally unconditional because replaying put-back moves/renames in
reverse execution order prevents collision bugs for any chained batch rename or move operation,
not only `rename-by-list`.

## Verification

- `cargo fmt --all` — passed.
- `cargo lint` — passed (whole workspace, 0 warnings).
- `cargo nextest run -p arke-platform fork_undo_put_back_replays_chained_renames_in_reverse_order`
  — 1/1 passed (0.252s), covering both `undo_tracked` (with `Recorder` and `Guard`) and `undo`.
- `cargo nextest run -p arke-app -E "test(fork) | test(rename_by_list) | test(source_checks)" --no-fail-fast`
  — 36/36 passed (13.171s).
- Earlier full checks before the `Undo::PutBack` fix:
  - `cargo nextest run -p xtask -E "test(i18n)"` — 27/27 passed.
  - `cargo nextest run --workspace --no-fail-fast` — 4,720 tests: 4,711 passed, 5 failed, 4 timed
    out, 88 skipped; 0 failures in `arke-app`. The failures/timeouts are unrelated environment tests
    (4 `arke-core` `tar.exe` archive tests, `arke-indexd` `power`, 4 `arke-platform` Recycle Bin
    `fileops` tests).

## How to remove

Delete `crates/app/src/fork/rename_by_list.rs`, `crates/app/src/fork/rename_by_list/`, and
`docs/fork/rename-by-list.md`; remove every block marked `// FORK(rename-by-list)` listed above
(including the `items.iter().rev()` lines in `undo.rs` / `linux/file_ops.rs` and the
`fork_undo_put_back_replays_chained_renames_in_reverse_order` test), its locale keys, and its rows
in `MY_CHANGES.md`.
