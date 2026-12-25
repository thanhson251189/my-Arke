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

fn copy_path_insert_pos(entries: &[MenuEntry]) -> Option<usize> {
    let pos = entries
        .iter()
        .position(|e| matches!(e, MenuEntry::Item(i) if i.command == MenuCommand::CopyPath))?;
    let mut at = pos + 1;
    if matches!(
        entries.get(at),
        Some(MenuEntry::Item(i)) if i.command == MenuCommand::CopyRelativePath
    ) {
        at += 1;
    }
    Some(at)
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
        let Some(at) = copy_path_insert_pos(entries) else {
            return;
        };
        let mut children = build_children(self, targets, cx);
        if children.is_empty() {
            return;
        }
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
