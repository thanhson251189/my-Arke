//! FORK(copy-by-list): Dialog UI and Explorer integration for selecting/copying files from a
//! pasted clipboard list.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use arke_core::entry::Entry;
use gpui::{
    AnyElement, App, ClickEvent, Context, FocusHandle, KeyBinding, UniformListScrollHandle, Window,
    actions, anchored, deferred, div, point, prelude::*, px, svg, uniform_list,
};
use rust_i18n::t;

use super::{MatchResult, MatchStatus, match_entries, parse_names};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{Button, Checkbox, Dialog, DialogButtons, IconButton, IconButtonSize};
use crate::explorer::{AppEvent, Explorer, spawn_thread};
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
const MAX_VISIBLE_ROWS: usize = 8;

/// Registers key bindings for the "Copy by list" dialog.
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", ForkCopyListCancel, Some(CONTEXT)),
        KeyBinding::new("ctrl-v", ForkCopyListPaste, Some(CONTEXT)),
        KeyBinding::new("enter", ForkCopyListConfirm, Some(CONTEXT)),
    ]);
}

/// Tracks whether a clipboard list has been pasted yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PasteState {
    Idle,
    ClipboardEmpty,
    Ready,
}

/// Live state while the "Copy by list" dialog is open on an [`Explorer`] pane.
pub(crate) struct CopyByListState {
    /// Folder the dialog was opened for; the pasted list only ever applies to this folder.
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
    /// `(turn, text)` for polite screen-reader announcements so repeated actions are re-read.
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
        self.fork_copy_list = Some(state);
        cx.notify();
    }

    fn close_copy_by_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.fork_copy_list.take().is_some() {
            window.focus(&self.list_focus, cx);
            cx.notify();
        }
    }

    fn recompute_copy_by_list(&mut self, announce: bool) {
        let view = self.view();
        let Some(open) = self.fork_copy_list.as_mut() else {
            return;
        };
        if open.queries.is_empty() {
            open.result = MatchResult::default();
            return;
        }
        let empty: &[Entry] = &[];
        let entries = view.as_deref().map_or(empty, Vec::as_slice);
        open.result = match_entries(&open.queries, entries, open.match_without_ext);
        if announce {
            let text = summary_text(&open.result);
            open.say(text);
        }
    }

    fn paste_copy_by_list(&mut self, cx: &mut Context<Self>) {
        let raw = cx.read_from_clipboard().and_then(|item| item.text());
        let parsed = raw.as_deref().map_or_default(parse_names);
        let Some(open) = self.fork_copy_list.as_mut() else {
            return;
        };
        if parsed.is_empty() {
            open.paste_state = PasteState::ClipboardEmpty;
            open.queries.clear();
            open.result = MatchResult::default();
            open.say(t!("fork.copy_list_clipboard_empty").into_owned());
            cx.notify();
            return;
        }
        open.paste_state = PasteState::Ready;
        open.queries = parsed;
        // A new list starts at its first row, wherever the previous one was scrolled to.
        open.scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
        self.recompute_copy_by_list(true);
        cx.notify();
    }

    fn toggle_copy_by_list_no_ext(&mut self, checked: bool, cx: &mut Context<Self>) {
        let has_queries = if let Some(open) = self.fork_copy_list.as_mut() {
            open.match_without_ext = checked;
            !open.queries.is_empty()
        } else {
            return;
        };
        if has_queries {
            self.recompute_copy_by_list(true);
        }
        cx.notify();
    }

    fn toggle_copy_by_list_help(&mut self, cx: &mut Context<Self>) {
        if let Some(open) = self.fork_copy_list.as_mut() {
            open.show_help = !open.show_help;
            cx.notify();
        }
    }

    fn copy_missing_from_list(&mut self) {
        let (text, count) = {
            let Some(open) = self.fork_copy_list.as_ref() else {
                return;
            };
            if open.result.missing.is_empty() {
                return;
            }
            let count = open.result.missing.len();
            let text = open.result.missing.join("\r\n");
            (text, count)
        };
        // The notice the clipboard write sends back is the one announcement of the result.
        let shell = Arc::clone(&self.services.shell);
        let tx = self.events_tx.clone();
        spawn_thread("copy-missing-names", move || {
            let result = shell
                .set_clipboard_text(&text)
                .map(|()| tn!("fork.copy_list_missing_copied", count).into_owned())
                .map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::Notice(result));
        });
    }

    fn apply_copy_by_list(&mut self, copy: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.fork_copy_list.as_ref() else {
            return;
        };
        // The pane moved to another folder while the dialog was open: the list belongs to the old
        // folder, so it is dropped rather than applied to the new one.
        if self.current_path() != Some(open.dir.as_path()) {
            self.fork_copy_list = None;
            window.focus(&self.list_focus, cx);
            cx.notify();
            return;
        }
        // Match again against the folder as it is now: files may have come or gone since the paste.
        let view = self.view();
        let empty: &[Entry] = &[];
        let entries = view.as_deref().map_or(empty, Vec::as_slice);
        let Some(open) = self.fork_copy_list.as_mut() else {
            return;
        };
        open.result = match_entries(&open.queries, entries, open.match_without_ext);
        let matched = open.result.matched_entries.clone();
        if matched.is_empty() {
            // Nothing matches any more: the preview shows the current state and the dialog stays.
            if !open.queries.is_empty() {
                let text = summary_text(&open.result);
                open.say(text);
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
            // Resolve the cursor by name: the folder's order may have changed since the paste.
            let view = self.view();
            self.cursor = view
                .as_deref()
                .and_then(|v| self.selection.cursor_index(v, None));
            if let Some(ix) = self.cursor {
                self.scroll_to_index(ix, gpui::ScrollStrategy::Nearest);
            }
        }
        self.fork_copy_list = None;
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
        let Some(open) = self.fork_copy_list.as_ref() else {
            return Vec::new();
        };
        range
            .filter_map(|ix| {
                let row = open.result.rows.get(ix)?;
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
                Some(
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
                        .into_any_element(),
                )
            })
            .collect()
    }

    fn render_copy_list_header(open: &CopyByListState, cx: &mut Context<Self>) -> AnyElement {
        let missing_empty = open.result.missing.is_empty();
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
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.paste_copy_by_list(cx);
                })),
            )
            .child(
                Button::new(
                    "fork-copy-list-copy-missing",
                    t!("fork.copy_list_copy_missing").into_owned(),
                )
                .icon(Icon::Copy)
                .disabled(missing_empty)
                .key_stop()
                .on_click(cx.listener(|this, _: &ClickEvent, _, _| {
                    this.copy_missing_from_list();
                })),
            )
            .child(div().flex_1())
            .child(
                IconButton::new(
                    "fork-copy-list-info",
                    Icon::Info,
                    t!("fork.copy_list_help_btn").into_owned(),
                )
                .size(IconButtonSize::Medium)
                .quiet()
                .expanded(open.show_help)
                .key_stop()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.toggle_copy_by_list_help(cx);
                })),
            )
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

    fn render_copy_list_table(open: &CopyByListState, cx: &mut Context<Self>) -> AnyElement {
        let row_count = open.result.rows.len();
        let list_h = theme::h_row() * row_count.min(MAX_VISIBLE_ROWS) as f32;
        let list = uniform_list(
            "fork-copy-list-rows",
            row_count,
            cx.processor(move |this, range: Range<usize>, _, _| this.render_copy_list_rows(range)),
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

    /// Renders the "Copy by list" dialog when open over this pane.
    pub(crate) fn render_copy_by_list(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let open = self.fork_copy_list.as_ref()?;
        let viewport = window.viewport_size();
        let margin = theme::s_24();
        let row_count = open.result.rows.len();
        let matched_count = open.result.matched_entries.len();

        let status_line: AnyElement = match open.paste_state {
            PasteState::Idle => div()
                .text_size(theme::fs_12())
                .text_color(theme::text_muted())
                .child(t!("fork.copy_list_empty_hint").into_owned())
                .into_any_element(),
            PasteState::ClipboardEmpty => {
                crate::components::error_line(t!("fork.copy_list_clipboard_empty").into_owned())
                    .into_any_element()
            }
            PasteState::Ready => div()
                .text_size(theme::fs_12())
                .text_color(theme::text_muted())
                .child(summary_text(&open.result))
                .into_any_element(),
        };

        let this = cx.entity().downgrade();
        let dialog = Dialog::new("fork-copy-by-list", t!("fork.copy_list_title").into_owned())
            .viewport(viewport)
            .w(theme::scaled_px(560.))
            .max_w(viewport.width - margin * 2.)
            .max_h(viewport.height - margin * 2.)
            .key_context(CONTEXT)
            .focus_scope(&open.focus)
            .on_action(cx.listener(|this, _: &ForkCopyListCancel, window, cx| {
                this.close_copy_by_list(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ForkCopyListPaste, _, cx| {
                this.paste_copy_by_list(cx);
            }))
            .on_action(cx.listener(|this, _: &ForkCopyListConfirm, window, cx| {
                this.apply_copy_by_list(true, window, cx);
            }))
            .on_dismiss(cx.listener(|this, _: &gpui::MouseDownEvent, window, cx| {
                this.close_copy_by_list(window, cx);
            }))
            .child(Self::render_copy_list_header(open, cx))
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
                        .child(t!("fork.copy_list_help_body").into_owned()),
                )
            })
            .child(
                div()
                    // Enter on the focused checkbox toggles it instead of triggering confirm.
                    .key_context(crate::components::dialog::BUTTONS_CONTEXT)
                    .flex_none()
                    .child(
                        Checkbox::new(
                            "fork-copy-list-no-ext",
                            t!("fork.copy_list_match_no_ext").into_owned(),
                            open.match_without_ext,
                        )
                        .key_stop()
                        .on_toggle(move |checked, _, cx| {
                            let _ = this.update(cx, |this, cx| {
                                this.toggle_copy_by_list_no_ext(checked, cx);
                            });
                        }),
                    ),
            )
            .child(
                div()
                    .id("fork-copy-list-summary")
                    // A role is required so GPUI emits the synthetic Status child from `a11y_announce_each`.
                    .role(gpui::Role::Group)
                    .a11y_announce_each(open.said.0, || open.said.1.clone())
                    .flex_none()
                    .child(status_line),
            )
            .when(row_count > 0, |d| {
                d.child(Self::render_copy_list_table(open, cx))
            })
            .buttons(Self::render_copy_list_footer(matched_count, cx));

        Some(
            deferred(anchored().position(point(px(0.), px(0.))).child(dialog))
                .with_priority(2)
                .into_any_element(),
        )
    }
}
