//! FORK(copy-names): "Copy name(s)" and "Copy basename(s)" in the file list's context menu.
//!
//! "Copy name(s)" puts each selected item's name on the clipboard, extension included
//! (`abc.pdf`); "Copy basename(s)" puts the name without its extension (`abc`). One name per
//! line, separated by `\r\n` as "Copy path" writes paths, so pasting into a spreadsheet puts one
//! name in each row. Folders keep their whole name, dots included.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use arke_core::path::shown_name;

use crate::explorer::{AppEvent, spawn_thread};
use crate::settings::SettingsStore;
use crate::shell::Shell;

/// Whether the switch in Settings › Context menu is on.
pub(crate) fn enabled(cx: &gpui::App) -> bool {
    SettingsStore::try_global(cx).is_some_and(|s| s.read(cx).settings.fork_copy_names)
}

/// The names of `targets`, one per line, with `basenames` leaving out each file's extension.
pub(crate) fn text(targets: &[(PathBuf, bool)], basenames: bool) -> String {
    targets
        .iter()
        .map(|(path, is_dir)| name_of(path, *is_dir, basenames))
        .collect::<Vec<_>>()
        .join("\r\n")
}

/// The name "Copy name(s)" (`basename` false) or "Copy basename(s)" copies for one target.
fn name_of(path: &Path, is_dir: bool, basename: bool) -> String {
    let name = shown_name(path);
    if !basename || is_dir {
        return name;
    }
    // `file_stem` drops the last extension only (`archive.tar.gz` -> `archive.tar`) and keeps
    // names that have none, hidden files like `.gitignore` included.
    match Path::new(&name).file_stem() {
        Some(stem) => stem.to_string_lossy().into_owned(),
        None => name,
    }
}

/// Copies the names of `targets` to the clipboard off the UI thread (the clipboard can block),
/// then notices how many were copied.
pub(crate) fn copy(
    shell: &Arc<dyn Shell>,
    tx: &flume::Sender<AppEvent>,
    targets: &[(PathBuf, bool)],
    basenames: bool,
) {
    let text = text(targets, basenames);
    if text.is_empty() {
        return;
    }
    let count = targets.len();
    let shell = Arc::clone(shell);
    let tx = tx.clone();
    spawn_thread("copy-names", move || {
        let result = shell
            .set_clipboard_text(&text)
            .map(|()| tn!("fork.names_copied", count).into_owned())
            .map_err(|e| e.to_string());
        let _ = tx.send(AppEvent::Notice(result));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(names: &[&str]) -> Vec<(PathBuf, bool)> {
        names
            .iter()
            .map(|n| (PathBuf::from(r"C:\d").join(n), false))
            .collect()
    }

    #[test]
    fn names_keep_their_extension_and_basenames_drop_it() {
        let two = files(&["abc.pdf", "def.pdf"]);
        assert_eq!(text(&two, false), "abc.pdf\r\ndef.pdf");
        assert_eq!(text(&two, true), "abc\r\ndef");
    }

    #[test]
    fn a_basename_drops_only_the_last_extension() {
        let mixed = files(&["archive.tar.gz", "noext", ".gitignore", ".env.local"]);
        assert_eq!(
            text(&mixed, true),
            "archive.tar\r\nnoext\r\n.gitignore\r\n.env"
        );
    }

    #[test]
    fn folders_keep_their_whole_name_dots_included() {
        let folders = vec![
            (PathBuf::from(r"C:\d\v1.2"), true),
            (PathBuf::from(r"C:\d\plain"), true),
        ];
        assert_eq!(text(&folders, false), "v1.2\r\nplain");
        assert_eq!(text(&folders, true), "v1.2\r\nplain");
    }
}
