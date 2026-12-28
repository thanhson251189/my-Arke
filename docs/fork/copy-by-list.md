# FORK(copy-by-list): Copy by list…

Dialog opened from the **Name & list ›** submenu of the file list's item or background context
menu (**Copy by list…**), right under **Copy path** (and after **Copy relative path** when
present).

## Purpose

When a folder holds hundreds or thousands of files and only a subset listed in a spreadsheet or text
file needs to be copied, users paste that list into the dialog, verify matched vs missing items,
and either **Select only** or **Select & copy** the matched files onto the system clipboard.

## How it works

1. Right-click inside a folder (or on any item) → **Copy by list…**.
2. Click **Paste list** (or press `Ctrl+V`) to read clipboard text (one name per line).
   - Outer whitespace and matching double quotes (`"abc.pdf"`) are trimmed; a pasted full path
     (`"C:\dir\abc.pdf"` from "Copy as path", either separator) keeps only its last part; blank
     lines and case-insensitive duplicates are ignored. A new list scrolls back to its first row.
3. Optional checkbox **Match without file extension** lets extension-less queries (`abc`) match
   file stems (`abc.pdf`, `abc.jpg`) while keeping folder names intact (`v1.2` matches only `v1.2`).
4. Preview list shows matched items (`✓`) and missing items (`×`, labeled **Not found**).
   - **Copy missing** copies missing names back to the text clipboard (`\r\n`-separated).
   - `ⓘ` button toggles a concise usage explanation and shows a hover tooltip.
5. **Select only** selects matched items in folder order; **Select & copy** selects them and calls
   the existing `put_on_clipboard(false, cx)` flow (matching runs against `self.view()`, the same
   list `selected_targets()` reads when copying). Any paste, option toggle, or confirm first checks
   that the pane is still on the folder where the dialog opened; if it moved, the dialog closes
   immediately without previewing or applying. Dismissing via Esc, Cancel, or clicking outside
   fades out via `motion::Leaving`.

## New files

- `crates/app/src/fork/copy_by_list.rs` — toggle lookup, clipboard name parsing (`parse_names`),
  case-insensitive exact & stem matching (`match_entries`), unit tests.
- `crates/app/src/fork/copy_by_list/dialog.rs` — dialog state, keyboard bindings, `Explorer`
  handlers, and GPUI dialog UI built strictly with `arke_ui::components`, `theme::*`, and
  `fork::list_dialog`.
- `crates/app/src/fork/names.rs` & `crates/app/src/fork/list_dialog.rs` — shared helpers across
  fork name/list tools.

## Hooks (marked `// FORK(copy-by-list)` or `// FORK(copy-by-list, rename-by-list)`)

- `crates/app/src/fork.rs` — `pub(crate) mod copy_by_list;` and `Explorer::fork_dialog_open`
  (shared with rename-by-list, marked `FORK(copy-by-list, rename-by-list)`).
- `crates/app/src/explorer.rs` — `bind_keys`, `fork_copy_list` (`DialogSlot<CopyByListState>`)
  initialized with `DialogSlot::default()`, `events_tx` and `list_focus` widened to `pub(crate)`.
- `crates/app/src/explorer/selection.rs` — `scroll_to_index` widened to `pub(crate)`;
  `space_preview_action` and `on_list_key_down` also check `self.fork_dialog_open()`.
- `crates/app/src/explorer/ops/clipboard.rs` — `put_on_clipboard` widened to `pub(crate)`.
- `crates/app/src/explorer/view.rs` — includes `self.render_copy_by_list(window, cx)` in
  `render_floating`; `unless_asking` and the `FocusOtherPane` branch check
  `fork_dialog_open()` so pane shortcuts stay off while the dialog is open.
- `crates/app/src/explorer/typing.rs` — `takes_typing` disables list IME/type-ahead while the
  dialog is open (moved from `list_ime.rs` in upstream 0.15.2).
- `crates/app/src/explorer/menu.rs` — `MenuCommand::CopyByList`.
- `crates/app/src/menu_entries.rs` — `C::CopyByList => plain().glyph(Icon::Copy)` in
  `menu_entries!` (`command_def`).
- `crates/app/src/explorer/menu/build.rs` — `insert_fork_menu` adds `CopyByList` to the **Name &
  list ›** submenu (after `CopyPath`/`CopyRelativePath`) when the model is shown and not searching.
- `crates/app/src/explorer/menu/commands.rs` — handles `C::CopyByList` via
  `self.open_copy_by_list(window, cx)`.
- `crates/app/src/settings.rs`, `crates/app/src/settings/read.rs` — `fork_copy_by_list` (default
  `true`).
- `crates/app/src/workspace/settings_panel/context_menu.rs`, `registry.rs` — Settings switch card
  and row (`fork-copy-by-list`).
- `crates/app/locales/{menus,settings,operations}.yml` — strings in all 15 languages.
- `crates/app/src/tests/keyboard_reach.rs` — `copy by list` dialog surface test.
- `crates/app/src/tests/context_menu.rs` — `fork_copy_by_list_selects_and_copies_matched_files`,
  `fork_dialogs_own_the_keyboard`, and `fork_dialogs_close_on_paste_after_pane_moved` (shared with
  rename-by-list).

## Switch

Settings › Context menu › **Copy by list** (`Settings::fork_copy_by_list`, default `true`). Off:
the menu row is hidden and the app behaves exactly as upstream does.

## Verification

- `cargo fmt --all` — passed.
- `cargo lint` — passed (whole workspace, 0 warnings).
- `cargo nextest run -p arke-app` filtered to the fork tests, `keyboard_reach`, `source_checks`
  and `the_panes_commands_do_nothing_behind_its_dialogs` — 38/38 passed (includes
  `fork_dialogs_own_the_keyboard`, `parse_names_keeps_only_the_name_of_pasted_paths` and both
  keyboard-reach tests under default and `changed_settings`).
- `cargo nextest run -p xtask -E "test(i18n)"` — 27/27 passed.
- `cargo nextest run --workspace --no-fail-fast` — 4,720 tests: 4,711 passed, 5 failed, 4 timed
  out, 88 skipped; 0 failures in `arke-app`. The failures/timeouts are the same environment
  tests as before (4 `arke-core` `tar.exe` archive tests, `arke-indexd` `power`, 4 `arke-platform`
  Recycle Bin `fileops` tests).

## How to remove

Delete `crates/app/src/fork/copy_by_list.rs`, `crates/app/src/fork/copy_by_list/`, and
`docs/fork/copy-by-list.md`; remove every block marked `// FORK(copy-by-list)` listed above,
its locale keys, and its row in `MY_CHANGES.md`.

## Notes

- Not offered in search results (`!self.search.mode`) because search hits span multiple folders.
- Uses `Slot::Follow` under custom `menu_layout`, keeping the row right below `Copy path`.
