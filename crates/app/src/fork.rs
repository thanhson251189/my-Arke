// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Fork-only features. Each lives in its own module, has its own switch in Settings, and with
//! that switch off the app behaves exactly as upstream does.

pub(crate) mod copy_names;
// FORK(copy-by-list)
pub(crate) mod copy_by_list;
// FORK(rename-by-list)
pub(crate) mod rename_by_list;
// FORK(copy-by-list, rename-by-list)
pub(crate) mod list_dialog;
// FORK(copy-names, copy-by-list, rename-by-list)
pub(crate) mod menu;
// FORK(copy-names, copy-by-list, rename-by-list)
pub(crate) mod names;
// FORK(branding)
pub(crate) mod branding;
// FORK(updater)
pub(crate) mod updater;

// FORK(copy-by-list, rename-by-list)
impl crate::explorer::Explorer {
    /// Whether one of the fork's dialogs is open over the pane. The pane's own commands stay off
    /// while it is, as they do for the upstream confirmation dialog (`unless_asking`).
    pub(crate) fn fork_dialog_open(&self) -> bool {
        self.fork_copy_list.is_open() || self.fork_rename_list.is_open()
    }
}
