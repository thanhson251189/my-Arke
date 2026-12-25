// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! FORK(copy-by-list, rename-by-list): shared dialog slot, state, background clipboard helper, and
//! theme-compliant UI pieces for the fork's list dialogs.

use std::ops::Range;
use std::sync::Arc;

use arke_core::entry::Entry;
use gpui::{
    AnyElement, App, ClickEvent, Context, UniformListScrollHandle, Window, anchored, deferred, div,
    point, prelude::*, px, uniform_list,
};

use crate::assets::Icon;
use crate::components::{Dialog, IconButton, IconButtonSize};
use crate::explorer::{AppEvent, Explorer, spawn_thread};
use crate::motion::Leaving;
use crate::scrollbar::ScrollbarDrag;
use crate::shell::Shell;
use crate::theme;

pub(crate) const MAX_VISIBLE_ROWS: usize = 8;

/// Tracks whether a clipboard list has been pasted yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PasteState {
    Idle,
    ClipboardEmpty,
    Ready,
}

/// Holds an open dialog state and its optional `motion::Leaving` fade-out ghost.
pub(crate) struct DialogSlot<T> {
    pub(crate) open: Option<T>,
    pub(crate) closing: Option<Leaving<T>>,
}

impl<T> Default for DialogSlot<T> {
    fn default() -> Self {
        Self {
            open: None,
            closing: None,
        }
    }
}

impl<T> DialogSlot<T> {
    pub(crate) fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub(crate) fn set_open(&mut self, state: T) {
        self.closing = None;
        self.open = Some(state);
    }

    pub(crate) fn clear(&mut self) {
        self.open = None;
        self.closing = None;
    }
}

/// Returns all entries in the current folder (including entries hidden by the quick filter) plus
/// any expanded nested tree entries currently shown in the view, matching `commit_batch_rename`.
pub(crate) fn folder_entries(explorer: &Explorer) -> Vec<Entry> {
    let Some(model) = explorer.model.as_ref() else {
        return Vec::new();
    };
    let view = explorer.view();
    let nested = view
        .iter()
        .flat_map(|v| v.iter())
        .filter(|e| arke_core::tree::parent(&e.name).is_some())
        .cloned();
    model.entries.iter().cloned().chain(nested).collect()
}

/// Writes `text` to the clipboard on a named background thread and sends `notice` back as an
/// `AppEvent::Notice`.
pub(crate) fn copy_text_background(
    thread_name: &'static str,
    shell: &Arc<dyn Shell>,
    tx: &flume::Sender<AppEvent>,
    text: String,
    notice: String,
) {
    let shell = Arc::clone(shell);
    let tx = tx.clone();
    spawn_thread(thread_name, move || {
        let result = shell
            .set_clipboard_text(&text)
            .map(|()| notice)
            .map_err(|e| e.to_string());
        let _ = tx.send(AppEvent::Notice(result));
    });
}

/// Information icon button with both screen-reader label and hover tooltip.
pub(crate) fn info_toggle_button(
    id: &'static str,
    label: String,
    expanded: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    IconButton::new(id, Icon::Info, label.clone())
        .size(IconButtonSize::Medium)
        .quiet()
        .expanded(expanded)
        .key_stop()
        .on_click(on_click)
        .into_div()
        .tooltip(crate::workspace::tooltip(label))
        .into_any_element()
}

/// Collapsible usage hint box drawn inside the list dialogs.
pub(crate) fn help_box(body: String) -> AnyElement {
    theme::type_detail(div())
        .flex_none()
        .p(theme::s_12())
        .rounded(theme::r_8())
        .bg(theme::card())
        .border_1()
        .border_color(theme::line())
        .text_color(theme::text_muted())
        .child(body)
        .into_any_element()
}

/// Status line below the dialog options.
pub(crate) fn status_view(
    state: PasteState,
    empty_hint: String,
    clipboard_empty: String,
    summary: String,
) -> AnyElement {
    match state {
        PasteState::Idle => theme::type_detail(div())
            .text_color(theme::text_muted())
            .child(empty_hint)
            .into_any_element(),
        PasteState::ClipboardEmpty => {
            crate::components::error_line(clipboard_empty).into_any_element()
        }
        PasteState::Ready => theme::type_detail(div())
            .text_color(theme::text_muted())
            .child(summary)
            .into_any_element(),
    }
}

/// Scrollable preview list container with themed border and scrollbar.
pub(crate) fn preview_table(
    id: &'static str,
    row_count: usize,
    scroll: &UniformListScrollHandle,
    scrollbar: &ScrollbarDrag,
    render_rows: impl Fn(&mut Explorer, Range<usize>) -> Vec<AnyElement> + 'static,
    cx: &mut Context<Explorer>,
) -> AnyElement {
    let list_h = theme::h_row() * row_count.min(MAX_VISIBLE_ROWS) as f32;
    let list = uniform_list(
        id,
        row_count,
        cx.processor(move |this, range: Range<usize>, _, _| render_rows(this, range)),
    )
    .track_scroll(scroll)
    .size_full();
    let bar = crate::scrollbar::scrollbar(
        scroll.0.borrow().base_handle.clone(),
        std::rc::Rc::clone(scrollbar),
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

/// Anchors a dialog overlay at the window origin with priority 2.
pub(crate) fn mount_overlay(dialog: Dialog) -> AnyElement {
    deferred(anchored().position(point(px(0.), px(0.))).child(dialog))
        .with_priority(2)
        .into_any_element()
}
