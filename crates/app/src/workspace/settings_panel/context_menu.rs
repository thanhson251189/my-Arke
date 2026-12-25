// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Settings › Context menu: the menus' "More options" and "Copy path", the way to the page that
//! arranges the menus (`menu_editor.rs`), and the extra "Open with" programs (`menuprefs.rs`
//! draws them). The page's own state is the box a program's path is typed into.

use std::borrow::Cow;

use gpui::{AnyElement, Context, Entity, Window, div, prelude::*};

use rust_i18n::t;

use super::rows::{card, choice, switch};
use super::{Page, SettingsPanel};
use crate::assets::Icon;
use crate::settings::{CopyPathStyle, SettingsStore};
use crate::text_input::{InputEvent, TextInput};
use crate::theme;

/// "Show More options in the menu itself": the switch that puts the Windows and other programs'
/// items in the main menu.
pub(super) fn expand_more(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Menu,
        t!("settings.expand_more_options"),
        Some(t!("settings.expand_more_options_desc")),
        switch("expand-more-options", p.s.expand_more_options, |st| {
            st.expand_more_options = !st.expand_more_options;
        }),
    )
}

/// How "Copy path" writes a path (#408 #391).
pub(super) fn copy_path_options() -> [(CopyPathStyle, Cow<'static, str>); 3] {
    [
        (CopyPathStyle::Quoted, t!("settings.copy_path_quoted")),
        (CopyPathStyle::Plain, t!("settings.copy_path_plain")),
        (CopyPathStyle::Slash, t!("settings.copy_path_slash")),
    ]
}

/// "Copy path" as text: in quotes, as it is, or with forward slashes.
pub(super) fn copy_path_style(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::CopyPath,
        t!("settings.copy_path_style"),
        Some(t!("settings.copy_path_style_desc")),
        choice(
            "copy-path-style",
            &copy_path_options(),
            p.s.copy_path_style,
            |st, v| st.copy_path_style = v,
            p.ui,
        ),
    )
}

// FORK(copy-names): switch for the "Copy name(s)" and "Copy basename(s)" menu rows.
/// "Copy name(s)" and "Copy basename(s)" rows in the file list's context menu.
pub(super) fn fork_copy_names(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::CopyPath,
        t!("fork.setting_copy_names"),
        Some(t!("fork.setting_copy_names_desc")),
        switch("fork-copy-names", p.s.fork_copy_names, |st| {
            st.fork_copy_names = !st.fork_copy_names;
        }),
    )
}

// FORK(copy-by-list): switch for the "Copy by list…" menu row.
/// "Copy by list…" row in the context menu.
pub(super) fn fork_copy_by_list(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Copy,
        t!("fork.setting_copy_by_list"),
        Some(t!("fork.setting_copy_by_list_desc")),
        switch("fork-copy-by-list", p.s.fork_copy_by_list, |st| {
            st.fork_copy_by_list = !st.fork_copy_by_list;
        }),
    )
}

// FORK(rename-by-list): switch for the "Rename by list…" menu row.
/// "Rename by list…" row in the context menu.
pub(super) fn fork_rename_by_list(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Rename,
        t!("fork.setting_rename_by_list"),
        Some(t!("fork.setting_rename_by_list_desc")),
        switch("fork-rename-by-list", p.s.fork_rename_by_list, |st| {
            st.fork_rename_by_list = !st.fork_rename_by_list;
        }),
    )
}

/// "Customize menu order": its page, where the menus are arranged by dragging (#1431).
pub(super) fn customize(_: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::ViewList,
        t!("menuorder.title"),
        None,
        super::rows::text_button(
            "menu-order-edit",
            t!("menuorder.edit"),
            cx.listener(|this, _: &gpui::ClickEvent, window, cx| {
                this.open_menu_editor(window, cx);
            }),
        ),
    )
}

/// The "Open with" programs, one under the other as a page's groups are.
pub(super) fn draw(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let sections = super::super::menuprefs::menu_section(
        p.s,
        &p.panel.app_input,
        (&p.panel.menu_rows, &p.panel.focus),
        p.window,
        cx,
    );
    div()
        .flex()
        .flex_col()
        .gap(theme::s_8())
        .children(sections)
        .into_any_element()
}

impl SettingsPanel {
    /// New app path field. Enter adds it (quotes from Explorer's "Copy as path" are stripped), Esc cancels.
    pub(super) fn on_app_input(
        &mut self,
        input: &Entity<TextInput>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if *event == InputEvent::Changed {
            return;
        }
        if *event == InputEvent::Confirm {
            let text = input.read(cx).committed_text();
            let text = text.trim().trim_matches('"').trim().to_string();
            if !text.is_empty() {
                let exe = std::path::PathBuf::from(text);
                input.update(cx, |input, cx| input.set_text("", cx));
                SettingsStore::global(cx).update(cx, |store, cx| {
                    store.update(
                        |st| {
                            if !st.open_with_extra.contains(&exe) {
                                st.open_with_extra.push(exe);
                            }
                        },
                        cx,
                    );
                });
            }
        }
        window.focus(&self.focus, cx);
    }
}
