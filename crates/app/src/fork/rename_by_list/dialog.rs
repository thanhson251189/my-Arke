//! FORK(rename-by-list): Dialog UI and Explorer integration for batch renaming from a pasted
//! two-column list.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use arke_core::entry::Entry;
use gpui::{
    AnyElement, App, ClickEvent, Context, FocusHandle, KeyBinding, UniformListScrollHandle, Window,
    actions, anchored, deferred, div, point, prelude::*, px, svg, uniform_list,
};
use rust_i18n::t;

use super::{ParsedLine, RenamePlan, RenameStatus, format_issues, parse_pairs, plan_renames};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{Button, Checkbox, Dialog, DialogButtons, IconButton, IconButtonSize};
use crate::explorer::{AppEvent, Explorer, spawn_thread};
use crate::scrollbar::ScrollbarDrag;
use crate::theme;

actions!(
    fork_rename_by_list,
    [
        /// Closes the "Rename by list" dialog.
        ForkRenameListCancel,
        /// Reads two-column rename pairs from the clipboard.
        ForkRenameListPaste,
        /// Applies all valid renames.
        ForkRenameListConfirm
    ]
);

const CONTEXT: &str = "ForkRenameByList";
const MAX_VISIBLE_ROWS: usize = 8;

/// Registers key bindings for the "Rename by list" dialog.
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", ForkRenameListCancel, Some(CONTEXT)),
        KeyBinding::new("ctrl-v", ForkRenameListPaste, Some(CONTEXT)),
        KeyBinding::new("enter", ForkRenameListConfirm, Some(CONTEXT)),
    ]);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PasteState {
    Idle,
    ClipboardEmpty,
    Ready,
}

/// Live state while the "Rename by list" dialog is open on an [`Explorer`] pane.
pub(crate) struct RenameByListState {
    /// Folder the dialog was opened for; the pasted list only ever applies to this folder.
    dir: PathBuf,
    focus: FocusHandle,
    paste_focus: FocusHandle,
    lines: Vec<ParsedLine>,
    paste_state: PasteState,
    keep_ext: bool,
    match_without_ext: bool,
    show_help: bool,
    plan: RenamePlan,
    scroll: UniformListScrollHandle,
    scrollbar: ScrollbarDrag,
    /// `(turn, text)` for polite screen-reader announcements so repeated actions are re-read.
    said: (usize, Option<String>),
}

impl RenameByListState {
    fn new(cx: &mut App, dir: PathBuf) -> Self {
        Self {
            dir,
            focus: cx.focus_handle(),
            paste_focus: cx.focus_handle().tab_stop(true),
            lines: Vec::new(),
            paste_state: PasteState::Idle,
            keep_ext: true,
            match_without_ext: false,
            show_help: false,
            plan: RenamePlan::default(),
            scroll: UniformListScrollHandle::new(),
            scrollbar: ScrollbarDrag::default(),
            said: (0, None),
        }
    }

    fn say(&mut self, text: String) {
        self.said = (self.said.0 + 1, Some(text));
    }
}

fn summary_text(plan: &RenamePlan) -> String {
    t!(
        "fork.rename_list_summary",
        ready = plan.ready_count,
        unchanged = plan.unchanged_count,
        issues = plan.issue_count
    )
    .into_owned()
}

fn status_label(status: RenameStatus) -> Option<String> {
    Some(match status {
        RenameStatus::Ready => return None,
        RenameStatus::Unchanged => t!("fork.rename_list_status_unchanged").into_owned(),
        RenameStatus::InvalidFormat => t!("fork.rename_list_status_bad_format").into_owned(),
        RenameStatus::Missing => t!("fork.rename_list_status_missing").into_owned(),
        RenameStatus::Ambiguous => t!("fork.rename_list_status_ambiguous").into_owned(),
        RenameStatus::DuplicateSource => t!("fork.rename_list_status_dup_source").into_owned(),
        RenameStatus::InvalidName(err) => err.to_string(),
        RenameStatus::DuplicateTarget => t!("fork.rename_list_status_dup_target").into_owned(),
        RenameStatus::TargetExists => t!("fork.rename_list_status_exists").into_owned(),
        RenameStatus::Cycle => t!("fork.rename_list_status_cycle").into_owned(),
    })
}

impl Explorer {
    /// Opens the "Rename by list" dialog for the currently displayed folder.
    pub(crate) fn open_rename_by_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model.is_none() || self.search.mode {
            return;
        }
        let Some(dir) = self.current_path().map(Path::to_path_buf) else {
            return;
        };
        if self.refused_in_archive(&dir, cx) {
            return;
        }
        let state = RenameByListState::new(cx, dir);
        window.focus(&state.paste_focus, cx);
        self.fork_rename_list = Some(state);
        cx.notify();
    }

    fn close_rename_by_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.fork_rename_list.take().is_some() {
            window.focus(&self.list_focus, cx);
            cx.notify();
        }
    }

    fn recompute_rename_by_list(&mut self, announce: bool) {
        let view = self.view();
        let Some(open) = self.fork_rename_list.as_mut() else {
            return;
        };
        if open.lines.is_empty() {
            open.plan = RenamePlan::default();
            return;
        }
        let empty: &[Entry] = &[];
        let entries = view.as_deref().map_or(empty, Vec::as_slice);
        open.plan = plan_renames(&open.lines, entries, open.keep_ext, open.match_without_ext);
        if announce {
            open.say(summary_text(&open.plan));
        }
    }

    fn paste_rename_by_list(&mut self, cx: &mut Context<Self>) {
        let raw = cx.read_from_clipboard().and_then(|item| item.text());
        let parsed = raw.as_deref().map_or_default(parse_pairs);
        let Some(open) = self.fork_rename_list.as_mut() else {
            return;
        };
        if parsed.is_empty() {
            open.paste_state = PasteState::ClipboardEmpty;
            open.lines.clear();
            open.plan = RenamePlan::default();
            open.say(t!("fork.rename_list_clipboard_empty").into_owned());
            cx.notify();
            return;
        }
        open.paste_state = PasteState::Ready;
        open.lines = parsed;
        // A new list starts at its first row, wherever the previous one was scrolled to.
        open.scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
        self.recompute_rename_by_list(true);
        cx.notify();
    }

    fn toggle_rename_list_keep_ext(&mut self, checked: bool, cx: &mut Context<Self>) {
        let has_lines = if let Some(open) = self.fork_rename_list.as_mut() {
            open.keep_ext = checked;
            !open.lines.is_empty()
        } else {
            return;
        };
        if has_lines {
            self.recompute_rename_by_list(true);
        }
        cx.notify();
    }

    fn toggle_rename_list_no_ext(&mut self, checked: bool, cx: &mut Context<Self>) {
        let has_lines = if let Some(open) = self.fork_rename_list.as_mut() {
            open.match_without_ext = checked;
            !open.lines.is_empty()
        } else {
            return;
        };
        if has_lines {
            self.recompute_rename_by_list(true);
        }
        cx.notify();
    }

    fn toggle_rename_list_help(&mut self, cx: &mut Context<Self>) {
        if let Some(open) = self.fork_rename_list.as_mut() {
            open.show_help = !open.show_help;
            cx.notify();
        }
    }

    fn copy_rename_list_issues(&mut self) {
        let (text, count) = {
            let Some(open) = self.fork_rename_list.as_ref() else {
                return;
            };
            if open.plan.issue_count == 0 {
                return;
            }
            let count = open.plan.issue_count;
            let text = format_issues(&open.plan.rows, |status| {
                status_label(status).unwrap_or_default()
            });
            (text, count)
        };
        // The notice the clipboard write sends back is the one announcement of the result.
        let shell = Arc::clone(&self.services.shell);
        let tx = self.events_tx.clone();
        spawn_thread("copy-rename-issues", move || {
            let result = shell
                .set_clipboard_text(&text)
                .map(|()| tn!("fork.rename_list_issues_copied", count).into_owned())
                .map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::Notice(result));
        });
    }

    fn apply_rename_by_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.fork_rename_list.as_ref() else {
            return;
        };
        if open.lines.is_empty() {
            return;
        }
        let dir = open.dir.clone();
        // The pane moved to another folder while the dialog was open: the plan belongs to the old
        // folder, so it is dropped rather than applied to the new one.
        if self.current_path() != Some(dir.as_path()) {
            self.fork_rename_list = None;
            window.focus(&self.list_focus, cx);
            cx.notify();
            return;
        }
        // Plan again against the folder as it is now: files may have come or gone since the paste,
        // so a source can be missing or a target taken by now.
        let view = self.view();
        let empty: &[Entry] = &[];
        let entries = view.as_deref().map_or(empty, Vec::as_slice);
        let Some(open) = self.fork_rename_list.as_mut() else {
            return;
        };
        open.plan = plan_renames(&open.lines, entries, open.keep_ext, open.match_without_ext);
        let ops = open.plan.ops.clone();
        if ops.is_empty() {
            // Nothing can be applied any more: the preview shows the current state and the dialog
            // stays.
            let text = summary_text(&open.plan);
            open.say(text);
            cx.notify();
            return;
        }
        let items: Vec<(PathBuf, String)> = ops
            .into_iter()
            .map(|(old_name, new_name)| (dir.join(&*old_name), new_name))
            .collect();
        self.fork_rename_list = None;
        window.focus(&self.list_focus, cx);
        self.run_rename_many(&dir, items, cx);
        cx.notify();
    }

    fn render_rename_list_rows(&mut self, range: Range<usize>) -> Vec<AnyElement> {
        let Some(open) = self.fork_rename_list.as_ref() else {
            return Vec::new();
        };
        range
            .filter_map(|ix| {
                let row = open.plan.rows.get(ix)?;
                let (icon, icon_color, tag_color) = match row.status {
                    RenameStatus::Ready => (Icon::Check, theme::signal(), theme::text_muted()),
                    RenameStatus::Unchanged => {
                        (Icon::Info, theme::text_muted(), theme::text_muted())
                    }
                    _ => (Icon::Close, theme::danger(), theme::danger()),
                };
                let left = match row.status {
                    RenameStatus::InvalidFormat => row.raw_old.clone(),
                    RenameStatus::Unchanged => row.matched_old.as_deref().map_or_else(
                        || row.raw_old.clone(),
                        |n| arke_core::tree::leaf(n).to_owned(),
                    ),
                    _ => {
                        let old = row
                            .matched_old
                            .as_deref()
                            .map_or(row.raw_old.as_str(), arke_core::tree::leaf);
                        let new = row.resolved_new.as_deref().unwrap_or(row.raw_new.as_str());
                        format!("{old} → {new}")
                    }
                };
                let tag = status_label(row.status);
                Some(
                    div()
                        .id(("fork-rename-list-row", ix))
                        .w_full()
                        .h(theme::h_row())
                        .px(theme::s_8())
                        .flex()
                        .items_center()
                        .gap(theme::s_8())
                        .border_b_1()
                        .border_color(theme::line())
                        .text_size(theme::fs_12())
                        .child(
                            svg()
                                .path(icon.path())
                                .flex_none()
                                .size(theme::icon_sm())
                                .text_color(icon_color),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_color(if row.status == RenameStatus::Ready {
                                    theme::text()
                                } else {
                                    theme::text_muted()
                                })
                                .child(left),
                        )
                        .when_some(tag, |d, text| {
                            d.child(
                                div()
                                    .flex_none()
                                    .max_w(theme::scaled_px(220.))
                                    .truncate()
                                    .text_color(tag_color)
                                    .child(text),
                            )
                        })
                        .into_any_element(),
                )
            })
            .collect()
    }

    fn render_rename_list_header(open: &RenameByListState, cx: &mut Context<Self>) -> AnyElement {
        let no_issues = open.plan.issue_count == 0;
        div()
            .key_context(crate::components::dialog::BUTTONS_CONTEXT)
            .flex_none()
            .flex()
            .items_center()
            .gap(theme::s_8())
            .child(
                Button::new(
                    "fork-rename-list-paste",
                    t!("fork.rename_list_paste").into_owned(),
                )
                .icon(Icon::Paste)
                .key_stop()
                .track_focus(&open.paste_focus)
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.paste_rename_by_list(cx);
                })),
            )
            .child(
                Button::new(
                    "fork-rename-list-copy-issues",
                    t!("fork.rename_list_copy_issues").into_owned(),
                )
                .icon(Icon::Copy)
                .disabled(no_issues)
                .key_stop()
                .on_click(cx.listener(|this, _: &ClickEvent, _, _| {
                    this.copy_rename_list_issues();
                })),
            )
            .child(div().flex_1())
            .child(
                IconButton::new(
                    "fork-rename-list-info",
                    Icon::Info,
                    t!("fork.rename_list_help_btn").into_owned(),
                )
                .size(IconButtonSize::Medium)
                .quiet()
                .expanded(open.show_help)
                .key_stop()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.toggle_rename_list_help(cx);
                })),
            )
            .into_any_element()
    }

    fn render_rename_list_options(open: &RenameByListState, cx: &mut Context<Self>) -> AnyElement {
        let this_keep = cx.entity().downgrade();
        let this_ext = cx.entity().downgrade();
        div()
            // Enter on a focused checkbox toggles it instead of triggering confirm.
            .key_context(crate::components::dialog::BUTTONS_CONTEXT)
            .flex_none()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(theme::s_16())
            .child(
                Checkbox::new(
                    "fork-rename-list-keep-ext",
                    t!("fork.rename_list_keep_ext").into_owned(),
                    open.keep_ext,
                )
                .key_stop()
                .on_toggle(move |checked, _, cx| {
                    let _ = this_keep.update(cx, |this, cx| {
                        this.toggle_rename_list_keep_ext(checked, cx);
                    });
                }),
            )
            .child(
                Checkbox::new(
                    "fork-rename-list-no-ext",
                    t!("fork.rename_list_match_no_ext").into_owned(),
                    open.match_without_ext,
                )
                .key_stop()
                .on_toggle(move |checked, _, cx| {
                    let _ = this_ext.update(cx, |this, cx| {
                        this.toggle_rename_list_no_ext(checked, cx);
                    });
                }),
            )
            .into_any_element()
    }

    fn render_rename_list_table(open: &RenameByListState, cx: &mut Context<Self>) -> AnyElement {
        let row_count = open.plan.rows.len();
        let list_h = theme::h_row() * row_count.min(MAX_VISIBLE_ROWS) as f32;
        let list = uniform_list(
            "fork-rename-list-rows",
            row_count,
            cx.processor(move |this, range: Range<usize>, _, _| {
                this.render_rename_list_rows(range)
            }),
        )
        .track_scroll(&open.scroll)
        .size_full();
        let bar = crate::scrollbar::scrollbar(
            open.scroll.0.borrow().base_handle.clone(),
            std::rc::Rc::clone(&open.scrollbar),
        );
        div()
            .relative()
            .h(list_h)
            .flex_shrink(1.)
            .rounded(theme::r_8())
            .border_1()
            .border_color(theme::line())
            .overflow_hidden()
            .child(list)
            .child(bar)
            .into_any_element()
    }

    fn render_rename_list_footer(ready_count: usize, cx: &mut Context<Self>) -> AnyElement {
        DialogButtons::new(
            Button::new("fork-rename-list-cancel", t!("confirm.cancel").into_owned()).on_click(
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.close_rename_by_list(window, cx);
                }),
            ),
            Button::new(
                "fork-rename-list-ok",
                t!("fork.rename_list_apply").into_owned(),
            )
            .disabled(ready_count == 0)
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.apply_rename_by_list(window, cx);
            })),
        )
        .flex_none()
        .into_any_element()
    }

    /// Renders the "Rename by list" dialog when open over this pane.
    pub(crate) fn render_rename_by_list(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let open = self.fork_rename_list.as_ref()?;
        let viewport = window.viewport_size();
        let margin = theme::s_24();
        let row_count = open.plan.rows.len();
        let ready_count = open.plan.ready_count;

        let status_line: AnyElement = match open.paste_state {
            PasteState::Idle => div()
                .text_size(theme::fs_12())
                .text_color(theme::text_muted())
                .child(t!("fork.rename_list_empty_hint").into_owned())
                .into_any_element(),
            PasteState::ClipboardEmpty => {
                crate::components::error_line(t!("fork.rename_list_clipboard_empty").into_owned())
                    .into_any_element()
            }
            PasteState::Ready => div()
                .text_size(theme::fs_12())
                .text_color(theme::text_muted())
                .child(summary_text(&open.plan))
                .into_any_element(),
        };

        let dialog = Dialog::new(
            "fork-rename-by-list",
            t!("fork.rename_list_title").into_owned(),
        )
        .viewport(viewport)
        .w(theme::scaled_px(640.))
        .max_w(viewport.width - margin * 2.)
        .max_h(viewport.height - margin * 2.)
        .key_context(CONTEXT)
        .focus_scope(&open.focus)
        .on_action(cx.listener(|this, _: &ForkRenameListCancel, window, cx| {
            this.close_rename_by_list(window, cx);
        }))
        .on_action(cx.listener(|this, _: &ForkRenameListPaste, _, cx| {
            this.paste_rename_by_list(cx);
        }))
        .on_action(cx.listener(|this, _: &ForkRenameListConfirm, window, cx| {
            this.apply_rename_by_list(window, cx);
        }))
        .on_dismiss(cx.listener(|this, _: &gpui::MouseDownEvent, window, cx| {
            this.close_rename_by_list(window, cx);
        }))
        .child(Self::render_rename_list_header(open, cx))
        .when(open.show_help, |d| {
            d.child(
                div()
                    .flex_none()
                    .p(theme::s_12())
                    .rounded(theme::r_8())
                    .bg(theme::card())
                    .border_1()
                    .border_color(theme::line())
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .child(t!("fork.rename_list_help_body").into_owned()),
            )
        })
        .child(Self::render_rename_list_options(open, cx))
        .child(
            div()
                .id("fork-rename-list-summary")
                // A role is required so GPUI emits the synthetic Status child from `a11y_announce_each`.
                .role(gpui::Role::Group)
                .a11y_announce_each(open.said.0, || open.said.1.clone())
                .flex_none()
                .child(status_line),
        )
        .when(row_count > 0, |d| {
            d.child(Self::render_rename_list_table(open, cx))
        })
        .buttons(Self::render_rename_list_footer(ready_count, cx));

        Some(
            deferred(anchored().position(point(px(0.), px(0.))).child(dialog))
                .with_priority(2)
                .into_any_element(),
        )
    }
}
