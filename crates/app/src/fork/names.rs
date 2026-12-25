// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! FORK(copy-names, copy-by-list, rename-by-list): shared name parsing, stem extraction, and
//! case-insensitive index lookup helpers used across the fork's name and list tools.

use std::collections::HashMap;
use std::path::Path;

use arke_core::entry::Entry;

/// Removes one pair of matching outer double quotes and surrounding whitespace.
pub(crate) fn strip_outer_quotes(raw: &str) -> &str {
    let trimmed = raw.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        trimmed[1..trimmed.len() - 1].trim()
    } else {
        trimmed
    }
}

/// Returns the final name segment of a pasted line or path (`\` or `/`); a trailing separator
/// leaves an empty string.
pub(crate) fn entry_name(line: &str) -> &str {
    let at = line
        .char_indices()
        .filter(|&(_, c)| c == '/' || c == '\\')
        .map(|(ix, _)| ix + 1)
        .max();
    at.map_or(line, |at| &line[at..])
}

/// Returns the name without its last extension for files (`archive.tar.gz` -> `archive.tar`),
/// while keeping folder names (including dots like `v1.2`) and dotfiles (`.gitignore`) intact.
pub(crate) fn file_stem(name: &str, is_dir: bool) -> String {
    if is_dir {
        return name.to_owned();
    }
    match Path::new(name).file_stem() {
        Some(stem) => stem.to_string_lossy().into_owned(),
        None => name.to_owned(),
    }
}

/// Convenience wrapper around [`file_stem`] for a directory [`Entry`].
pub(crate) fn entry_stem(entry: &Entry) -> String {
    let leaf = arke_core::tree::leaf(&entry.name);
    file_stem(leaf, entry.is_dir_like())
}

/// Case-insensitive lookup index mapping leaf names (and optionally file stems) to entry indices.
pub(crate) struct NameIndex {
    exact: HashMap<String, Vec<usize>>,
    stem: HashMap<String, Vec<usize>>,
}

impl NameIndex {
    /// Builds an index over `entries`; populates stem matches only when `match_without_ext` is
    /// enabled.
    pub(crate) fn build(entries: &[Entry], match_without_ext: bool) -> Self {
        let mut exact: HashMap<String, Vec<usize>> = HashMap::new();
        let mut stem: HashMap<String, Vec<usize>> = HashMap::new();
        for (ix, entry) in entries.iter().enumerate() {
            let leaf = arke_core::tree::leaf(&entry.name);
            exact.entry(leaf.to_lowercase()).or_default().push(ix);
            if match_without_ext {
                stem.entry(entry_stem(entry).to_lowercase())
                    .or_default()
                    .push(ix);
            }
        }
        Self { exact, stem }
    }

    /// Looks up `query` case-insensitively: exact leaf matches always win over stem fallbacks.
    pub(crate) fn lookup(&self, query: &str, match_without_ext: bool) -> Option<&[usize]> {
        let key = query.to_lowercase();
        self.exact
            .get(&key)
            .filter(|list| !list.is_empty())
            .or_else(|| {
                match_without_ext
                    .then(|| self.stem.get(&key))
                    .flatten()
                    .filter(|list| !list.is_empty())
            })
            .map(Vec::as_slice)
    }
}
