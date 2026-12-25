// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! FORK(copy-by-list): Dialog UI and Explorer integration for selecting/copying files from a
//! pasted clipboard list.

use std::ops::Range;
use std::path::{Path, PathBuf};

use arke_core::entry::Entry;
use gpui::{
    AnyElement, App, ClickEvent, Context, ElementId, FocusHandle, KeyBinding,
    UniformListScrollHandle, Window, actions, div, prelude::*, svg,
};
use rust_i18n::t;

use super::{MatchResult, MatchStatus, match_entries, parse_names};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{Button, Checkbox, Dialog, DialogButtons};
use crate::explorer::{AppEvent, Explorer};
use crate::fork::list_dialog::{
    PasteState, copy_text_background, help_box, info_toggle_button, mount_overlay, preview_table,
    status_view,
};
use crate::scrollbar::ScrollbarDrag;
use crate::theme;

actions!(
    fork_copy_by_list,
    [
        /// Closes the "Copy by list" dialog.
        ForkCopyListCancel,
        /// Reads the clipboard text into the "Copy by list" dialog.
        ForkCopyListPaste,
        /// Selects and copies all matched items.
        ForkCopyListConfirm
    ]
);

const CONTEXT: &str = "ForkCopyByList";

/// Registers key bindings for the "Copy by list" dialog.
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", ForkCopyListCancel, Some(CONTEXT)),
        KeyBinding::new("ctrl-v", ForkCopyListPaste, Some(CONTEXT)),
        KeyBinding::new("enter", ForkCopyListConfirm, Some(CONTEXT)),
    ]);
}

/// Live state while the "Copy by list" dialog is open on an [`Explorer`] pane.
pub(crate) struct CopyByListState {
    dir: PathBuf,
    focus: FocusHandle,
    paste_focus: FocusHandle,
    queries: Vec<String>,
    paste_state: PasteState,
    match_without_ext: bool,
    show_help: bool,
    result: MatchResult,
    scroll: UniformListScrollHandle,
    scrollbar: ScrollbarDrag,
    said: (usize, Option<String>),
}

impl CopyByListState {
    fn new(cx: &mut App, dir: PathBuf) -> Self {
        Self {
            dir,
            focus: cx.focus_handle(),
            paste_focus: cx.focus_handle().tab_stop(true),
            queries: Vec::new(),
            paste_state: PasteState::Idle,
            match_without_ext: false,
            show_help: false,
            result: MatchResult::default(),
            scroll: UniformListScrollHandle::new(),
            scrollbar: ScrollbarDrag::default(),
            said: (0, None),
        }
    }

    fn say(&mut self, text: String) {
        self.said = (self.said.0 + 1, Some(text));
    }

    fn recompute(&mut self, entries: &[Entry], announce: bool) {
        if self.queries.is_empty() {
            self.result = MatchResult::default();
            return;
        }
        self.result = match_entries(&self.queries, entries, self.match_without_ext);
        if announce {
            self.say(summary_text(&self.result));
        }
    }

    fn apply_paste(&mut self, parsed: Vec<String>) {
        if parsed.is_empty() {
            self.paste_state = PasteState::ClipboardEmpty;
            self.queries.clear();
            self.result = MatchResult::default();
            self.say(t!("fork.copy_list_clipboard_empty").into_owned());
            return;
        }
        self.paste_state = PasteState::Ready;
        self.queries = parsed;
        self.scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
    }
}

fn summary_text(result: &MatchResult) -> String {
    t!(
        "fork.copy_list_summary",
        matched = result.matched_entries.len(),
        total = result.rows.len(),
        missing = result.missing.len()
    )
    .into_owned()
}

fn render_row(ix: usize, row: &super::MatchRow) -> AnyElement {
    let matched = row.status == MatchStatus::Matched;
    let (icon, icon_color) = if matched {
        (Icon::Check, theme::signal())
    } else {
        (Icon::Close, theme::danger())
    };
    let detail = if matched {
        let joined = row
            .matched_names
            .iter()
            .map(|n| arke_core::tree::leaf(n))
            .collect::<Vec<_>>()
            .join(", ");
        (joined != row.query).then_some((joined, theme::text_muted()))
    } else {
        Some((
            t!("fork.copy_list_missing_tag").into_owned(),
            theme::danger(),
        ))
    };
    div()
        .id(("fork-copy-list-row", ix))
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
                .text_color(if matched {
                    theme::text()
                } else {
                    theme::text_muted()
                })
                .child(row.query.clone()),
        )
        .when_some(detail, |d, (text, color)| {
            d.child(
                div()
                    .flex_none()
                    .max_w(theme::scaled_px(220.))
                    .truncate()
                    .text_color(color)
                    .child(text),
            )
        })
        .into_any_element()
}

impl Explorer {
    /// Opens the "Copy by list" dialog for the currently displayed folder.
    pub(crate) fn open_copy_by_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model.is_none() || self.search.mode {
            return;
        }
        let Some(dir) = self.current_path().map(Path::to_path_buf) else {
            return;
        };
        let state = CopyByListState::new(cx, dir);
        window.focus(&state.paste_focus, cx);
        self.fork_copy_list.set_open(state);
        cx.notify();
    }

    fn close_copy_by_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(state) = self.fork_copy_list.open.take() {
            crate::motion::Leaving::start(self, state, |this| &mut this.fork_copy_list.closing, cx);
            window.focus(&self.list_focus, cx);
            cx.notify();
        }
    }

    fn drop_copy_by_list_if_moved(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(open) = self.fork_copy_list.open.as_ref() else {
            return true;
        };
        if self.current_path() == Some(open.dir.as_path()) {
            return false;
        }
        self.fork_copy_list.clear();
        window.focus(&self.list_focus, cx);
        cx.notify();
        true
    }

    fn recompute_copy_by_list(
        &mut self,
        announce: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.drop_copy_by_list_if_moved(window, cx) {
            return false;
        }
        let view = self.view();
        let Some(open) = self.fork_copy_list.open.as_mut() else {
            return false;
        };
        let empty: &[Entry] = &[];
        let entries = view.as_deref().map_or(empty, Vec::as_slice);
        open.recompute(entries, announce);
        true
    }

    fn paste_copy_by_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.drop_copy_by_list_if_moved(window, cx) {
            return;
        }
        let raw = cx.read_from_clipboard().and_then(|item| item.text());
        let parsed = raw.as_deref().map_or_default(parse_names);
        let ready = if let Some(open) = self.fork_copy_list.open.as_mut() {
            open.apply_paste(parsed);
            open.paste_state == PasteState::Ready
        } else {
            return;
        };
        if ready {
            self.recompute_copy_by_list(true, window, cx);
        }
        cx.notify();
    }

    fn toggle_copy_by_list_no_ext(
        &mut self,
        checked: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.drop_copy_by_list_if_moved(window, cx) {
            return;
        }
        let has_queries = if let Some(open) = self.fork_copy_list.open.as_mut() {
            open.match_without_ext = checked;
            !open.queries.is_empty()
        } else {
            return;
        };
        if has_queries {
            self.recompute_copy_by_list(true, window, cx);
        }
        cx.notify();
    }

    fn toggle_copy_by_list_help(&mut self, cx: &mut Context<Self>) {
        if let Some(open) = self.fork_copy_list.open.as_mut() {
            open.show_help = !open.show_help;
            cx.notify();
        }
    }

    fn copy_missing_from_list(&mut self) {
        let Some(open) = self.fork_copy_list.open.as_ref() else {
            return;
        };
        if open.result.missing.is_empty() {
            return;
        }
        let count = open.result.missing.len();
        let text = open.result.missing.join("\r\n");
        copy_text_background(
            "copy-missing-names",
            &self.services.shell,
            &self.events_tx,
            text,
            tn!("fork.copy_list_missing_copied", count).into_owned(),
        );
    }

    fn apply_copy_by_list(&mut self, copy: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.drop_copy_by_list_if_moved(window, cx) {
            return;
        }
        let view = self.view();
        let empty: &[Entry] = &[];
        let entries = view.as_deref().map_or(empty, Vec::as_slice);
        let Some(open) = self.fork_copy_list.open.as_mut() else {
            return;
        };
        open.recompute(entries, false);
        let matched = open.result.matched_entries.clone();
        if matched.is_empty() {
            if !open.queries.is_empty() {
                open.say(summary_text(&open.result));
            }
            cx.notify();
            return;
        }
        let first = matched.first().cloned();
        let count = matched.len();
        self.selection
            .select_names(matched.into_iter().map(|(_, name)| name));
        if let Some((_, name)) = first {
            self.selection.set_cursor_name(Some(name));
            self.cursor = view
                .as_deref()
                .and_then(|v| self.selection.cursor_index(v, None));
            if let Some(ix) = self.cursor {
                self.scroll_to_index(ix, gpui::ScrollStrategy::Nearest);
            }
        }
        self.fork_copy_list.clear();
        window.focus(&self.list_focus, cx);
        if copy {
            self.put_on_clipboard(false, cx);
        } else {
            let _ =
                self.events_tx.send(AppEvent::Notice(Ok(
                    tn!("fork.copy_list_selected", count).into_owned()
                )));
        }
        cx.notify();
    }

    fn render_copy_list_rows(&mut self, range: Range<usize>) -> Vec<AnyElement> {
        let Some(open) = self
            .fork_copy_list
            .open
            .as_ref()
            .or_else(|| self.fork_copy_list.closing.as_ref().map(|g| &g.value))
        else {
            return Vec::new();
        };
        range
            .filter_map(|ix| open.result.rows.get(ix).map(|row| render_row(ix, row)))
            .collect()
    }

    fn render_copy_list_header(open: &CopyByListState, cx: &mut Context<Self>) -> AnyElement {
        div()
            .key_context(crate::components::dialog::BUTTONS_CONTEXT)
            .flex_none()
            .flex()
            .items_center()
            .gap(theme::s_8())
            .child(
                Button::new(
                    "fork-copy-list-paste",
                    t!("fork.copy_list_paste").into_owned(),
                )
                .icon(Icon::Paste)
                .key_stop()
                .track_focus(&open.paste_focus)
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.paste_copy_by_list(window, cx);
                })),
            )
            .child(
                Button::new(
                    "fork-copy-list-copy-missing",
                    t!("fork.copy_list_copy_missing").into_owned(),
                )
                .icon(Icon::Copy)
                .disabled(open.result.missing.is_empty())
                .key_stop()
                .on_click(cx.listener(|this, _: &ClickEvent, _, _| {
                    this.copy_missing_from_list();
                })),
            )
            .child(div().flex_1())
            .child(info_toggle_button(
                "fork-copy-list-info",
                t!("fork.copy_list_help_btn").into_owned(),
                open.show_help,
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.toggle_copy_by_list_help(cx);
                }),
            ))
            .into_any_element()
    }

    fn render_copy_list_footer(matched_count: usize, cx: &mut Context<Self>) -> AnyElement {
        DialogButtons::new(
            Button::new("fork-copy-list-cancel", t!("confirm.cancel").into_owned()).on_click(
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.close_copy_by_list(window, cx);
                }),
            ),
            Button::new(
                "fork-copy-list-ok",
                t!("fork.copy_list_select_and_copy").into_owned(),
            )
            .disabled(matched_count == 0)
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.apply_copy_by_list(true, window, cx);
            })),
        )
        .between(
            Button::new(
                "fork-copy-list-select",
                t!("fork.copy_list_select_only").into_owned(),
            )
            .disabled(matched_count == 0)
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.apply_copy_by_list(false, window, cx);
            })),
        )
        .flex_none()
        .into_any_element()
    }

    fn copy_by_list_overlay(
        open: &CopyByListState,
        leaving: Option<ElementId>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let viewport = window.viewport_size();
        let margin = theme::s_24();
        let row_count = open.result.rows.len();
        let this = cx.entity().downgrade();
        let dialog = Dialog::new("fork-copy-by-list", t!("fork.copy_list_title").into_owned())
            .leaving(leaving)
            .viewport(viewport)
            .w(theme::scaled_px(560.))
            .max_w(viewport.width - margin * 2.)
            .max_h(viewport.height - margin * 2.)
            .key_context(CONTEXT)
            .focus_scope(&open.focus)
            .on_action(cx.listener(|this, _: &ForkCopyListCancel, window, cx| {
                this.close_copy_by_list(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ForkCopyListPaste, window, cx| {
                this.paste_copy_by_list(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ForkCopyListConfirm, window, cx| {
                this.apply_copy_by_list(true, window, cx);
            }))
            .on_dismiss(cx.listener(|this, _: &gpui::MouseDownEvent, window, cx| {
                this.close_copy_by_list(window, cx);
            }))
            .child(Self::render_copy_list_header(open, cx))
            .when(open.show_help, |d| {
                d.child(help_box(t!("fork.copy_list_help_body").into_owned()))
            })
            .child(
                div()
                    .key_context(crate::components::dialog::BUTTONS_CONTEXT)
                    .flex_none()
                    .child(
                        Checkbox::new(
                            "fork-copy-list-no-ext",
                            t!("fork.copy_list_match_no_ext").into_owned(),
                            open.match_without_ext,
                        )
                        .key_stop()
                        .on_toggle(move |checked, window, cx| {
                            let _ = this.update(cx, |this, cx| {
                                this.toggle_copy_by_list_no_ext(checked, window, cx);
                            });
                        }),
                    ),
            )
            .child(
                div()
                    .id("fork-copy-list-summary")
                    .role(gpui::Role::Group)
                    .a11y_announce_each(open.said.0, || open.said.1.clone())
                    .flex_none()
                    .child(status_view(
                        open.paste_state,
                        t!("fork.copy_list_empty_hint").into_owned(),
                        t!("fork.copy_list_clipboard_empty").into_owned(),
                        summary_text(&open.result),
                    )),
            )
            .when(row_count > 0, |d| {
                d.child(preview_table(
                    "fork-copy-list-rows",
                    row_count,
                    &open.scroll,
                    &open.scrollbar,
                    Self::render_copy_list_rows,
                    cx,
                ))
            })
            .buttons(Self::render_copy_list_footer(
                open.result.matched_entries.len(),
                cx,
            ));
        mount_overlay(dialog)
    }

    /// Renders the "Copy by list" dialog when open or fading out over this pane.
    pub(crate) fn render_copy_by_list(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if let Some(open) = self.fork_copy_list.open.as_ref() {
            return Some(Self::copy_by_list_overlay(open, None, window, cx));
        }
        let ghost = self.fork_copy_list.closing.as_ref()?;
        Some(Self::copy_by_list_overlay(
            &ghost.value,
            Some(ghost.id("fork-copy-list-leave")),
            window,
            cx,
        ))
    }
}
