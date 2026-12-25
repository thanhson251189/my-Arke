// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! FORK(branding): "My Arke" display name in window titles, About header, Windows metadata, and
//! installer.
//!
//! File names (`arke.exe`), data folders (`%APPDATA%\Arke`, `%LOCALAPPDATA%\Arke`), the Inno Setup
//! AppId GUID, and the taskbar AppUserModelID stay unchanged so existing user data and in-place
//! updates continue to work seamlessly.

use crate::settings::SettingsStore;

/// Fork display name shown when the Settings toggle is on.
pub(crate) const FORK_APP_NAME: &str = "My Arke";
/// Upstream display name shown when the Settings toggle is off.
pub(crate) const UPSTREAM_APP_NAME: &str = "Arke";

/// Whether the "My Arke" branding switch in Settings › About is on.
pub(crate) fn enabled(cx: &gpui::App) -> bool {
    SettingsStore::try_global(cx).is_some_and(|s| s.read(cx).settings.fork_branding)
}

/// Active application display name for the current settings.
pub(crate) fn app_name(cx: &gpui::App) -> &'static str {
    name_for(enabled(cx))
}

pub(crate) fn name_for(fork_on: bool) -> &'static str {
    if fork_on {
        FORK_APP_NAME
    } else {
        UPSTREAM_APP_NAME
    }
}

/// Formats a window title (`"<prefix> - My Arke"` or `"My Arke"`), switching back to `"Arke"`
/// when the branding toggle is turned off.
pub(crate) fn window_title_for(prefix: Option<&str>, cx: &gpui::App) -> String {
    format_title(prefix, enabled(cx))
}

fn format_title(prefix: Option<&str>, fork_on: bool) -> String {
    let app = name_for(fork_on);
    match prefix {
        Some(prefix) => format!("{prefix} - {app}"),
        None => app.to_owned(),
    }
}

/// Keeps platform tray and taskbar display names aligned with `Settings::fork_branding`.
pub(crate) fn follow(store: &gpui::Entity<SettingsStore>, cx: &mut gpui::App) {
    let applied = std::cell::Cell::new(None);
    let apply = move |store: &SettingsStore| {
        let on = store.settings.fork_branding;
        if applied.replace(Some(on)) == Some(on) {
            return;
        }
        let name = name_for(on);
        crate::platform::tray::set_display_name(name);
        crate::platform::sys::set_taskbar_display_name(name);
    };
    apply(store.read(cx));
    cx.observe(store, move |store, cx| apply(store.read(cx)))
        .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_switches_with_toggle() {
        assert_eq!(name_for(true), "My Arke");
        assert_eq!(name_for(false), "Arke");
    }

    #[test]
    fn window_title_formats_with_and_without_prefix() {
        assert_eq!(format_title(Some("alpha"), true), "alpha - My Arke");
        assert_eq!(format_title(None, true), "My Arke");
        assert_eq!(format_title(Some("alpha"), false), "alpha - Arke");
        assert_eq!(format_title(None, false), "Arke");
    }
}
