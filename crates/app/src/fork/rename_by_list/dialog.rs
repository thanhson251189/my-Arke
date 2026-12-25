// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! FORK(rename-by-list): Dialog UI and Explorer integration for batch renaming from a pasted
//! two-column list.

use std::ops::Range;
use std::path::{Path, PathBuf};

use arke_core::entry::Entry;
use gpui::{
    AnyElement, App, ClickEvent, Context, ElementId, FocusHandle, KeyBinding,
    UniformListScrollHandle, Window, actions, div, prelude::*, svg,
};
use rust_i18n::t;

use super::{ParsedLine, RenamePlan, RenameStatus, format_issues, parse_pairs, plan_renames};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{Button, Checkbox, Dialog, DialogButtons};
use crate::explorer::Explorer;
use crate::fork::list_dialog::{
    PasteState, copy_text_background, folder_entries, help_box, info_toggle_button, mount_overlay,
    preview_table, status_view,
};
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

/// Registers key bindings for the "Rename by list" dialog.
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", ForkRenameListCancel, Some(CONTEXT)),
        KeyBinding::new("ctrl-v", ForkRenameListPaste, Some(CONTEXT)),
        KeyBinding::new("enter", ForkRenameListConfirm, Some(CONTEXT)),
    ]);
}

/// Live state while the "Rename by list" dialog is open on an [`Explorer`] pane.
pub(crate) struct RenameByListState {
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

    fn recompute(&mut self, entries: &[Entry], announce: bool) {
        if self.lines.is_empty() {
            self.plan = RenamePlan::default();
            return;
        }
        self.plan = plan_renames(&self.lines, entries, self.keep_ext, self.match_without_ext);
        if announce {
            self.say(summary_text(&self.plan));
        }
    }

    fn apply_paste(&mut self, parsed: Vec<ParsedLine>) {
        if parsed.is_empty() {
            self.paste_state = PasteState::ClipboardEmpty;
            self.lines.clear();
            self.plan = RenamePlan::default();
            self.say(t!("fork.rename_list_clipboard_empty").into_owned());
            return;
        }
        self.paste_state = PasteState::Ready;
        self.lines = parsed;
        self.scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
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

fn render_row(ix: usize, row: &super::RenameRow) -> AnyElement {
    let (icon, icon_color, tag_color) = match row.status {
        RenameStatus::Ready => (Icon::Check, theme::signal(), theme::text_muted()),
        RenameStatus::Unchanged => (Icon::Info, theme::text_muted(), theme::text_muted()),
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
        .when_some(status_label(row.status), |d, text| {
            d.child(
                div()
                    .flex_none()
                    .max_w(theme::scaled_px(220.))
                    .truncate()
                    .text_color(tag_color)
                    .child(text),
            )
        })
        .into_any_element()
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
        self.fork_rename_list.set_open(state);
        cx.notify();
    }

    fn close_rename_by_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(state) = self.fork_rename_list.open.take() {
            crate::motion::Leaving::start(
                self,
                state,
                |this| &mut this.fork_rename_list.closing,
                cx,
            );
            window.focus(&self.list_focus, cx);
            cx.notify();
        }
    }

    fn drop_rename_by_list_if_moved(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(open) = self.fork_rename_list.open.as_ref() else {
            return true;
        };
        if self.current_path() == Some(open.dir.as_path()) {
            return false;
        }
        self.fork_rename_list.clear();
        window.focus(&self.list_focus, cx);
        cx.notify();
        true
    }

    fn recompute_rename_by_list(
        &mut self,
        announce: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.drop_rename_by_list_if_moved(window, cx) {
            return false;
        }
        // Check against all folder entries (not just filtered `self.view()`), matching
        // `commit_batch_rename`, so hidden files still trigger `TargetExists`.
        let entries = folder_entries(self);
        let Some(open) = self.fork_rename_list.open.as_mut() else {
            return false;
        };
        open.recompute(&entries, announce);
        true
    }

    fn paste_rename_by_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.drop_rename_by_list_if_moved(window, cx) {
            return;
        }
        let raw = cx.read_from_clipboard().and_then(|item| item.text());
        let parsed = raw.as_deref().map_or_default(parse_pairs);
        let ready = if let Some(open) = self.fork_rename_list.open.as_mut() {
            open.apply_paste(parsed);
            open.paste_state == PasteState::Ready
        } else {
            return;
        };
        if ready {
            self.recompute_rename_by_list(true, window, cx);
        }
        cx.notify();
    }

    fn toggle_rename_list_option(
        &mut self,
        keep_ext: Option<bool>,
        no_ext: Option<bool>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.drop_rename_by_list_if_moved(window, cx) {
            return;
        }
        let has_lines = if let Some(open) = self.fork_rename_list.open.as_mut() {
            if let Some(val) = keep_ext {
                open.keep_ext = val;
            }
            if let Some(val) = no_ext {
                open.match_without_ext = val;
            }
            !open.lines.is_empty()
        } else {
            return;
        };
        if has_lines {
            self.recompute_rename_by_list(true, window, cx);
        }
        cx.notify();
    }

    fn toggle_rename_list_help(&mut self, cx: &mut Context<Self>) {
        if let Some(open) = self.fork_rename_list.open.as_mut() {
            open.show_help = !open.show_help;
            cx.notify();
        }
    }

    fn copy_rename_list_issues(&mut self) {
        let Some(open) = self.fork_rename_list.open.as_ref() else {
            return;
        };
        if open.plan.issue_count == 0 {
            return;
        }
        let count = open.plan.issue_count;
        let text = format_issues(&open.plan.rows, |status| {
            status_label(status).unwrap_or_default()
        });
        copy_text_background(
            "copy-rename-issues",
            &self.services.shell,
            &self.events_tx,
            text,
            tn!("fork.rename_list_issues_copied", count).into_owned(),
        );
    }

    fn apply_rename_by_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.drop_rename_by_list_if_moved(window, cx) {
            return;
        }
        let Some(dir) = self
            .fork_rename_list
            .open
            .as_ref()
            .filter(|open| !open.lines.is_empty())
            .map(|open| open.dir.clone())
        else {
            return;
        };
        let entries = folder_entries(self);
        let Some(open) = self.fork_rename_list.open.as_mut() else {
            return;
        };
        open.recompute(&entries, false);
        let ops = open.plan.ops.clone();
        if ops.is_empty() {
            open.say(summary_text(&open.plan));
            cx.notify();
            return;
        }
        let items: Vec<(PathBuf, String)> = ops
            .into_iter()
            .map(|(old_name, new_name)| (dir.join(&*old_name), new_name))
            .collect();
        self.fork_rename_list.clear();
        window.focus(&self.list_focus, cx);
        self.run_rename_many(&dir, items, cx);
        cx.notify();
    }

    fn render_rename_list_rows(&mut self, range: Range<usize>) -> Vec<AnyElement> {
        let Some(open) = self
            .fork_rename_list
            .open
            .as_ref()
            .or_else(|| self.fork_rename_list.closing.as_ref().map(|g| &g.value))
        else {
            return Vec::new();
        };
        range
            .filter_map(|ix| open.plan.rows.get(ix).map(|row| render_row(ix, row)))
            .collect()
    }

    fn render_rename_list_header(open: &RenameByListState, cx: &mut Context<Self>) -> AnyElement {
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
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.paste_rename_by_list(window, cx);
                })),
            )
            .child(
                Button::new(
                    "fork-rename-list-copy-issues",
                    t!("fork.rename_list_copy_issues").into_owned(),
                )
                .icon(Icon::Copy)
                .disabled(open.plan.issue_count == 0)
                .key_stop()
                .on_click(cx.listener(|this, _: &ClickEvent, _, _| {
                    this.copy_rename_list_issues();
                })),
            )
            .child(div().flex_1())
            .child(info_toggle_button(
                "fork-rename-list-info",
                t!("fork.rename_list_help_btn").into_owned(),
                open.show_help,
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.toggle_rename_list_help(cx);
                }),
            ))
            .into_any_element()
    }

    fn render_rename_list_options(open: &RenameByListState, cx: &mut Context<Self>) -> AnyElement {
        let this_keep = cx.entity().downgrade();
        let this_ext = cx.entity().downgrade();
        div()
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
                .on_toggle(move |checked, window, cx| {
                    let _ = this_keep.update(cx, |this, cx| {
                        this.toggle_rename_list_option(Some(checked), None, window, cx);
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
                .on_toggle(move |checked, window, cx| {
                    let _ = this_ext.update(cx, |this, cx| {
                        this.toggle_rename_list_option(None, Some(checked), window, cx);
                    });
                }),
            )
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

    fn rename_by_list_overlay(
        open: &RenameByListState,
        leaving: Option<ElementId>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let viewport = window.viewport_size();
        let margin = theme::s_24();
        let row_count = open.plan.rows.len();
        let dialog = Dialog::new(
            "fork-rename-by-list",
            t!("fork.rename_list_title").into_owned(),
        )
        .leaving(leaving)
        .viewport(viewport)
        .w(theme::scaled_px(640.))
        .max_w(viewport.width - margin * 2.)
        .max_h(viewport.height - margin * 2.)
        .key_context(CONTEXT)
        .focus_scope(&open.focus)
        .on_action(cx.listener(|this, _: &ForkRenameListCancel, window, cx| {
            this.close_rename_by_list(window, cx);
        }))
        .on_action(cx.listener(|this, _: &ForkRenameListPaste, window, cx| {
            this.paste_rename_by_list(window, cx);
        }))
        .on_action(cx.listener(|this, _: &ForkRenameListConfirm, window, cx| {
            this.apply_rename_by_list(window, cx);
        }))
        .on_dismiss(cx.listener(|this, _: &gpui::MouseDownEvent, window, cx| {
            this.close_rename_by_list(window, cx);
        }))
        .child(Self::render_rename_list_header(open, cx))
        .when(open.show_help, |d| {
            d.child(help_box(t!("fork.rename_list_help_body").into_owned()))
        })
        .child(Self::render_rename_list_options(open, cx))
        .child(
            div()
                .id("fork-rename-list-summary")
                .role(gpui::Role::Group)
                .a11y_announce_each(open.said.0, || open.said.1.clone())
                .flex_none()
                .child(status_view(
                    open.paste_state,
                    t!("fork.rename_list_empty_hint").into_owned(),
                    t!("fork.rename_list_clipboard_empty").into_owned(),
                    summary_text(&open.plan),
                )),
        )
        .when(row_count > 0, |d| {
            d.child(preview_table(
                "fork-rename-list-rows",
                row_count,
                &open.scroll,
                &open.scrollbar,
                Self::render_rename_list_rows,
                cx,
            ))
        })
        .buttons(Self::render_rename_list_footer(open.plan.ready_count, cx));
        mount_overlay(dialog)
    }

    /// Renders the "Rename by list" dialog when open or fading out over this pane.
    pub(crate) fn render_rename_by_list(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if let Some(open) = self.fork_rename_list.open.as_ref() {
            return Some(Self::rename_by_list_overlay(open, None, window, cx));
        }
        let ghost = self.fork_rename_list.closing.as_ref()?;
        Some(Self::rename_by_list_overlay(
            &ghost.value,
            Some(ghost.id("fork-rename-list-leave")),
            window,
            cx,
        ))
    }
}
