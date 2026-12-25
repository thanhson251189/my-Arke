// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! FORK(copy-by-list): Select and copy files in the current folder from a pasted list of names.
//!
//! Users paste one name per line (for example copied from a spreadsheet column), inspect which
//! items match or are missing, optionally match without file extensions, copy missing names back
//! to the clipboard, and either select the matches or select and copy them to the file clipboard.

pub(crate) mod dialog;

use std::collections::BTreeSet;
use std::sync::Arc;

use arke_core::entry::Entry;

use crate::fork::names::{NameIndex, entry_name, strip_outer_quotes};
use crate::settings::SettingsStore;

/// Whether the switch in Settings › Context menu is on.
pub(crate) fn enabled(cx: &gpui::App) -> bool {
    SettingsStore::try_global(cx).is_some_and(|s| s.read(cx).settings.fork_copy_by_list)
}

/// Match status for one pasted line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum MatchStatus {
    Matched,
    Missing,
}

/// One row shown in the preview list of the dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MatchRow {
    pub(crate) query: String,
    pub(crate) matched_names: Vec<Arc<str>>,
    pub(crate) status: MatchStatus,
}

/// Aggregated result of matching pasted names against the current folder view.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct MatchResult {
    pub(crate) rows: Vec<MatchRow>,
    /// Matched entries deduplicated and sorted in folder view order `(view_index, entry_name)`.
    pub(crate) matched_entries: Vec<(usize, Arc<str>)>,
    pub(crate) missing: Vec<String>,
}

/// Parses clipboard text into unique, non-empty names in first-seen order.
///
/// Outer matching double quotes (spreadsheet exports, "Copy as path") are stripped, and a pasted
/// path keeps only its last part (`C:\dir\abc.pdf` -> `abc.pdf`) before deduplicating
/// case-insensitively.
pub(crate) fn parse_names(raw: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut names = Vec::new();
    for line in raw.lines() {
        let trimmed = entry_name(strip_outer_quotes(line));
        if trimmed.is_empty() {
            continue;
        }
        let key = trimmed.to_lowercase();
        if seen.insert(key) {
            names.push(trimmed.to_owned());
        }
    }
    names
}

/// Matches parsed `queries` against `entries`.
///
/// Exact leaf-name matches (case-insensitive) always win. When `match_without_ext` is true and a
/// query has no exact match, it falls back to matching file stems (keeping folder names intact).
pub(crate) fn match_entries(
    queries: &[String],
    entries: &[Entry],
    match_without_ext: bool,
) -> MatchResult {
    let index = NameIndex::build(entries, match_without_ext);
    let mut rows = Vec::with_capacity(queries.len());
    let mut missing = Vec::new();
    let mut picked_indices = BTreeSet::new();

    for query in queries {
        if let Some(indices) = index.lookup(query, match_without_ext) {
            let mut unique = indices.to_vec();
            unique.sort_unstable();
            unique.dedup();
            let matched_names = unique
                .iter()
                .map(|&ix| Arc::clone(&entries[ix].name))
                .collect();
            for ix in unique {
                picked_indices.insert(ix);
            }
            rows.push(MatchRow {
                query: query.clone(),
                matched_names,
                status: MatchStatus::Matched,
            });
        } else {
            missing.push(query.clone());
            rows.push(MatchRow {
                query: query.clone(),
                matched_names: Vec::new(),
                status: MatchStatus::Missing,
            });
        }
    }

    let matched_entries = picked_indices
        .into_iter()
        .map(|ix| (ix, Arc::clone(&entries[ix].name)))
        .collect();

    MatchResult {
        rows,
        matched_entries,
        missing,
    }
}

#[cfg(test)]
mod tests {
    use arke_core::entry::EntryKind;

    use super::*;

    fn file_entry(name: &str) -> Entry {
        Entry::new(name, EntryKind::File, 1, None, 0)
    }

    fn dir_entry(name: &str) -> Entry {
        Entry::new(name, EntryKind::Dir, 0, None, 0)
    }

    #[test]
    fn parse_names_trims_strips_quotes_skips_blanks_and_dedups() {
        let raw = "  abc.pdf  \r\n\r\n\"def.pdf\"\nABC.PDF\n  \"  ghi.txt \" \n   \n";
        assert_eq!(parse_names(raw), vec!["abc.pdf", "def.pdf", "ghi.txt"]);
    }

    #[test]
    fn parse_names_keeps_only_the_name_of_pasted_paths() {
        let raw = "\"C:\\dir\\abc.pdf\"\r\nC:/other/def.pdf\n/plain/ghi.txt\n\"C:\\dir\\\"\n";
        assert_eq!(parse_names(raw), vec!["abc.pdf", "def.pdf", "ghi.txt"]);
    }

    #[test]
    fn match_entries_exact_is_case_insensitive_and_tracks_missing() {
        let entries = vec![
            file_entry("abc.pdf"),
            file_entry("Báo cáo.xlsx"),
            file_entry("def.pdf"),
        ];
        let queries = parse_names("DEF.PDF\r\nmissing.pdf\r\nbáo cáo.xlsx\r\n");
        let res = match_entries(&queries, &entries, false);
        assert_eq!(res.missing, vec!["missing.pdf"]);
        assert_eq!(
            res.matched_entries
                .iter()
                .map(|(_, n)| n.as_ref())
                .collect::<Vec<_>>(),
            vec!["Báo cáo.xlsx", "def.pdf"]
        );
        assert_eq!(res.rows[0].status, MatchStatus::Matched);
        assert_eq!(res.rows[1].status, MatchStatus::Missing);
        assert_eq!(res.rows[2].status, MatchStatus::Matched);
    }

    #[test]
    fn match_entries_without_ext_matches_stems_and_keeps_folders_and_dotfiles() {
        let entries = vec![
            dir_entry("v1.2"),
            file_entry("abc.pdf"),
            file_entry("abc.jpg"),
            file_entry("archive.tar.gz"),
            file_entry(".gitignore"),
        ];
        let queries = parse_names("abc\r\nv1.2\r\narchive.tar\r\n.gitignore\r\nv1\r\n");
        let res = match_entries(&queries, &entries, true);

        // `abc` matches both `abc.pdf` and `abc.jpg`; `v1` must not match folder `v1.2`.
        assert_eq!(res.rows[0].matched_names.len(), 2);
        assert_eq!(res.rows[1].status, MatchStatus::Matched);
        assert_eq!(res.rows[2].status, MatchStatus::Matched);
        assert_eq!(res.rows[3].status, MatchStatus::Matched);
        assert_eq!(res.missing, vec!["v1"]);
        assert_eq!(
            res.matched_entries
                .iter()
                .map(|(_, n)| n.as_ref())
                .collect::<Vec<_>>(),
            vec!["v1.2", "abc.pdf", "abc.jpg", "archive.tar.gz", ".gitignore"]
        );
    }
}
