// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! FORK(copy-names, copy-by-list, rename-by-list): inserts the "Name & list" submenu right under
//! "Copy path" (and "Copy relative path" when present) in the explorer context menu.

use std::path::PathBuf;

use gpui::App;
use rust_i18n::t;

use crate::assets::Icon;
use crate::explorer::Explorer;
use crate::explorer::menu::access::own_access;
use crate::explorer::menu::{MenuCommand, MenuEntry, decorate, item, lab};

fn is_command(entry: &MenuEntry, command: MenuCommand) -> bool {
    matches!(entry, MenuEntry::Item(i) if i.command == command)
}

fn copy_path_insert_pos(entries: &[MenuEntry]) -> usize {
    if let Some(pos) = entries
        .iter()
        .position(|e| is_command(e, MenuCommand::CopyPath))
    {
        let mut at = pos + 1;
        if entries
            .get(at)
            .is_some_and(|e| is_command(e, MenuCommand::CopyRelativePath))
        {
            at += 1;
        }
        return at;
    }
    if let Some(pos) = entries.iter().position(|e| {
        matches!(
            e,
            MenuEntry::Submenu { key: Some(key), children, .. }
                if crate::menu_layout::is_submenu_key(key)
                    && children.iter().any(|c| is_command(c, MenuCommand::CopyPath))
        )
    }) {
        return pos + 1;
    }
    if let Some(pos) = entries
        .iter()
        .position(|e| is_command(e, MenuCommand::CopyRelativePath))
    {
        return pos + 1;
    }
    if let Some(pos) = entries.iter().position(|e| {
        is_command(e, MenuCommand::RevealInExplorer) || is_command(e, MenuCommand::Properties)
    }) {
        return pos;
    }
    if let Some(pos) = entries
        .iter()
        .position(|e| matches!(e, MenuEntry::Submenu { shell: true, .. }))
    {
        return if pos > 0 && matches!(entries[pos - 1], MenuEntry::Separator) {
            pos - 1
        } else {
            pos
        };
    }
    match entries {
        [.., MenuEntry::Separator, MenuEntry::Actions(_)] => entries.len() - 2,
        [.., MenuEntry::Actions(_)] => entries.len() - 1,
        _ => entries.len(),
    }
}

fn build_children(explorer: &Explorer, targets: &[(PathBuf, bool)], cx: &App) -> Vec<MenuEntry> {
    let mut children = Vec::new();
    if !targets.is_empty() && crate::fork::copy_names::enabled(cx) {
        children.push(item(
            lab("copy_names", t!("menu.fork_copy_names")),
            None,
            MenuCommand::CopyNames,
        ));
        children.push(item(
            lab("copy_basenames", t!("menu.fork_copy_basenames")),
            None,
            MenuCommand::CopyBasenames,
        ));
    }
    if explorer.model.is_some() && !explorer.search.mode {
        let copy_on = crate::fork::copy_by_list::enabled(cx);
        let rename_on = crate::fork::rename_by_list::enabled(cx);
        if (copy_on || rename_on) && !children.is_empty() {
            children.push(MenuEntry::Separator);
        }
        if copy_on {
            children.push(item(
                lab("copy_by_list", t!("menu.fork_copy_by_list")),
                None,
                MenuCommand::CopyByList,
            ));
        }
        if rename_on {
            children.push(item(
                lab("rename_by_list", t!("menu.fork_rename_by_list")),
                None,
                MenuCommand::RenameByList,
            ));
        }
    }
    children
}

impl Explorer {
    /// Groups enabled fork commands into one "Name & list" submenu right under "Copy path".
    pub(crate) fn insert_fork_menu(
        &self,
        entries: &mut Vec<MenuEntry>,
        targets: &[(PathBuf, bool)],
        cx: &App,
    ) {
        let mut children = build_children(self, targets, cx);
        if children.is_empty() {
            return;
        }
        let at = copy_path_insert_pos(entries);
        decorate(&mut children);
        let label = t!("menu.fork_tools");
        let access = own_access("fork_tools", &label, None);
        entries.insert(
            at,
            MenuEntry::Submenu {
                label: label.into(),
                access,
                enabled: true,
                icon: None,
                glyph: Some(Icon::Bolt),
                children,
                shell: false,
                lazy: None,
                key: None,
                pin: None,
            },
        );
    }
}
