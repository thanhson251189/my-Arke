// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! FORK(rename-by-list): Parse, validate, and safely order batch renames from a pasted
//! two-column list (`old<Tab>new` from spreadsheets, or `old | new` from plain text).

pub(crate) mod dialog;

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use arke_core::entry::Entry;
use arke_core::path::{NameError, validate_file_name};

use crate::fork::names::{NameIndex, entry_name, strip_outer_quotes};
use crate::settings::SettingsStore;

/// Whether the switch in Settings › Context menu is on.
pub(crate) fn enabled(cx: &gpui::App) -> bool {
    SettingsStore::try_global(cx).is_some_and(|s| s.read(cx).settings.fork_rename_by_list)
}

/// One non-empty line parsed from the clipboard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ParsedLine {
    Pair { old: String, new: String },
    InvalidFormat(String),
}

/// Validation outcome for a single row in the rename preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RenameStatus {
    Ready,
    Unchanged,
    InvalidFormat,
    Missing,
    Ambiguous,
    DuplicateSource,
    InvalidName(NameError),
    DuplicateTarget,
    TargetExists,
    Cycle,
}

/// One row shown in the rename preview list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RenameRow {
    pub(crate) raw_old: String,
    pub(crate) raw_new: String,
    pub(crate) matched_old: Option<Arc<str>>,
    pub(crate) resolved_new: Option<String>,
    pub(crate) status: RenameStatus,
}

/// Validated plan of renames to preview and execute via `FileOp::RenameMany`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RenamePlan {
    pub(crate) rows: Vec<RenameRow>,
    /// Safe execution order `(entry.name, new_leaf_name)`.
    pub(crate) ops: Vec<(Arc<str>, String)>,
    pub(crate) ready_count: usize,
    pub(crate) unchanged_count: usize,
    pub(crate) issue_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct EntryKey {
    parent: String,
    leaf_lower: String,
}

impl EntryKey {
    fn of_name(name: &str) -> Self {
        Self {
            parent: arke_core::tree::parent(name).unwrap_or("").to_lowercase(),
            leaf_lower: arke_core::tree::leaf(name).to_lowercase(),
        }
    }

    fn with_leaf(parent: &str, leaf_lower: &str) -> Self {
        Self {
            parent: parent.to_owned(),
            leaf_lower: leaf_lower.to_owned(),
        }
    }
}

struct Candidate {
    row_ix: usize,
    source_key: EntryKey,
    target_key: EntryKey,
    old_name: Arc<str>,
    new_name: String,
}

impl Candidate {
    fn is_case_only(&self) -> bool {
        self.source_key == self.target_key
    }
}

/// Parses clipboard text into two-column `(old, new)` pairs.
///
/// Prefers tab separation (spreadsheet copy) and falls back to `|` (illegal in Windows file
/// names). Blank lines are skipped; outer whitespace and matching double quotes are stripped, and
/// a pasted path in the old column keeps only its file name (`C:\dir\a.pdf` -> `a.pdf`).
pub(crate) fn parse_pairs(raw: &str) -> Vec<ParsedLine> {
    raw.lines()
        .filter(|line| !line.trim().is_empty())
        .map(parse_line)
        .collect()
}

fn parse_line(line: &str) -> ParsedLine {
    if line.contains('\t') {
        let mut cols = line.split('\t');
        let old = cols
            .next()
            .map_or_default(|c| entry_name(strip_outer_quotes(c)).to_owned());
        let new = cols
            .next()
            .map_or_default(|c| strip_outer_quotes(c).to_owned());
        let extra = cols.any(|c| !strip_outer_quotes(c).is_empty());
        return if old.is_empty() || new.is_empty() || extra {
            ParsedLine::InvalidFormat(line.trim().to_owned())
        } else {
            ParsedLine::Pair { old, new }
        };
    }
    if let Some((left, right)) = line.split_once('|')
        && !right.contains('|')
    {
        let old = entry_name(strip_outer_quotes(left)).to_owned();
        let new = strip_outer_quotes(right).to_owned();
        return if old.is_empty() || new.is_empty() {
            ParsedLine::InvalidFormat(line.trim().to_owned())
        } else {
            ParsedLine::Pair { old, new }
        };
    }
    ParsedLine::InvalidFormat(line.trim().to_owned())
}

fn resolve_target_name(entry: &Entry, new_raw: &str, keep_ext: bool) -> String {
    if !keep_ext || entry.is_dir_like() {
        return new_raw.to_owned();
    }
    let old_leaf = arke_core::tree::leaf(&entry.name);
    if Path::new(new_raw).extension().is_some() {
        return new_raw.to_owned();
    }
    match Path::new(old_leaf).extension() {
        Some(ext) => format!("{new_raw}.{}", ext.to_string_lossy()),
        None => new_raw.to_owned(),
    }
}

fn invalid_row(raw_old: String, raw_new: String, status: RenameStatus) -> RenameRow {
    RenameRow {
        raw_old,
        raw_new,
        matched_old: None,
        resolved_new: None,
        status,
    }
}

fn resolve_line(
    row_ix: usize,
    line: &ParsedLine,
    entries: &[Entry],
    index: &NameIndex,
    seen_sources: &mut HashSet<usize>,
    keep_ext: bool,
    match_without_ext: bool,
) -> (RenameRow, Option<Candidate>) {
    let (old, new) = match line {
        ParsedLine::Pair { old, new } => (old, new),
        ParsedLine::InvalidFormat(raw) => {
            return (
                invalid_row(raw.clone(), String::new(), RenameStatus::InvalidFormat),
                None,
            );
        }
    };
    let Some(matches) = index.lookup(old, match_without_ext) else {
        return (
            invalid_row(old.clone(), new.clone(), RenameStatus::Missing),
            None,
        );
    };
    if matches.len() > 1 {
        return (
            invalid_row(old.clone(), new.clone(), RenameStatus::Ambiguous),
            None,
        );
    }
    let ix = matches[0];
    let entry = &entries[ix];
    let old_leaf = arke_core::tree::leaf(&entry.name);
    let matched_old = Some(Arc::clone(&entry.name));
    if !seen_sources.insert(ix) {
        return (
            RenameRow {
                raw_old: old.clone(),
                raw_new: new.clone(),
                matched_old,
                resolved_new: None,
                status: RenameStatus::DuplicateSource,
            },
            None,
        );
    }
    let resolved_new = resolve_target_name(entry, new, keep_ext);
    if let Err(err) = validate_file_name(&resolved_new) {
        return (
            RenameRow {
                raw_old: old.clone(),
                raw_new: new.clone(),
                matched_old,
                resolved_new: Some(resolved_new),
                status: RenameStatus::InvalidName(err),
            },
            None,
        );
    }
    if resolved_new == old_leaf {
        return (
            RenameRow {
                raw_old: old.clone(),
                raw_new: new.clone(),
                matched_old,
                resolved_new: Some(resolved_new),
                status: RenameStatus::Unchanged,
            },
            None,
        );
    }
    let source_key = EntryKey::of_name(&entry.name);
    let target_key = EntryKey::with_leaf(&source_key.parent, &resolved_new.to_lowercase());
    let candidate = Candidate {
        row_ix,
        source_key,
        target_key,
        old_name: Arc::clone(&entry.name),
        new_name: resolved_new.clone(),
    };
    let row = RenameRow {
        raw_old: old.clone(),
        raw_new: new.clone(),
        matched_old,
        resolved_new: Some(resolved_new),
        status: RenameStatus::Ready,
    };
    (row, Some(candidate))
}

fn build_candidates(
    lines: &[ParsedLine],
    entries: &[Entry],
    keep_ext: bool,
    match_without_ext: bool,
) -> (Vec<RenameRow>, Vec<Candidate>) {
    let index = NameIndex::build(entries, match_without_ext);
    let mut rows = Vec::with_capacity(lines.len());
    let mut candidates = Vec::new();
    let mut seen_sources = HashSet::new();
    for line in lines {
        let (row, candidate) = resolve_line(
            rows.len(),
            line,
            entries,
            &index,
            &mut seen_sources,
            keep_ext,
            match_without_ext,
        );
        rows.push(row);
        if let Some(candidate) = candidate {
            candidates.push(candidate);
        }
    }
    (rows, candidates)
}

fn filter_collisions(rows: &mut [RenameRow], candidates: &mut Vec<Candidate>, entries: &[Entry]) {
    let mut target_counts: HashMap<EntryKey, usize> = HashMap::new();
    for c in candidates.iter() {
        *target_counts.entry(c.target_key.clone()).or_default() += 1;
    }
    candidates.retain(|c| {
        if target_counts.get(&c.target_key).copied().unwrap_or(0) > 1 {
            rows[c.row_ix].status = RenameStatus::DuplicateTarget;
            false
        } else {
            true
        }
    });
    let existing: HashSet<EntryKey> = entries.iter().map(|e| EntryKey::of_name(&e.name)).collect();
    loop {
        let leaving: HashSet<EntryKey> = candidates
            .iter()
            .filter(|c| !c.is_case_only())
            .map(|c| c.source_key.clone())
            .collect();
        let before = candidates.len();
        candidates.retain(|c| {
            if c.is_case_only() {
                return true;
            }
            if existing.contains(&c.target_key) && !leaving.contains(&c.target_key) {
                rows[c.row_ix].status = RenameStatus::TargetExists;
                false
            } else {
                true
            }
        });
        if candidates.len() == before {
            break;
        }
    }
}

fn order_candidates(rows: &mut [RenameRow], candidates: Vec<Candidate>) -> Vec<(Arc<str>, String)> {
    let (case_only, mut remaining): (Vec<_>, Vec<_>) =
        candidates.into_iter().partition(Candidate::is_case_only);
    let mut ordered_ops = Vec::with_capacity(remaining.len() + case_only.len());
    while !remaining.is_empty() {
        let sources: HashSet<EntryKey> = remaining.iter().map(|c| c.source_key.clone()).collect();
        let mut next_remaining = Vec::new();
        let mut progressed = false;
        for c in remaining {
            if sources.contains(&c.target_key) {
                next_remaining.push(c);
            } else {
                ordered_ops.push((c.old_name, c.new_name));
                progressed = true;
            }
        }
        remaining = next_remaining;
        if !progressed {
            for c in remaining {
                rows[c.row_ix].status = RenameStatus::Cycle;
            }
            break;
        }
    }
    for c in case_only {
        ordered_ops.push((c.old_name, c.new_name));
    }
    ordered_ops
}

/// Validates every parsed rename pair against `entries` and returns a topologically ordered plan.
///
/// Chains (`a -> b`, `b -> c`) are ordered so `b -> c` runs before `a -> b`. True swap cycles
/// (`a -> b`, `b -> a`) are marked [`RenameStatus::Cycle`] and excluded from `ops`.
pub(crate) fn plan_renames(
    lines: &[ParsedLine],
    entries: &[Entry],
    keep_ext: bool,
    match_without_ext: bool,
) -> RenamePlan {
    let (mut rows, mut candidates) = build_candidates(lines, entries, keep_ext, match_without_ext);
    filter_collisions(&mut rows, &mut candidates, entries);
    let ops = order_candidates(&mut rows, candidates);

    let (mut ready_count, mut unchanged_count, mut issue_count) = (0, 0, 0);
    for row in &rows {
        match row.status {
            RenameStatus::Ready => ready_count += 1,
            RenameStatus::Unchanged => unchanged_count += 1,
            _ => issue_count += 1,
        }
    }
    RenamePlan {
        rows,
        ops,
        ready_count,
        unchanged_count,
        issue_count,
    }
}

/// Formats rows with problems as tab-separated lines (`old\tnew\treason`) for pasting back into a
/// spreadsheet. Tabs inside a cell become spaces so every line keeps exactly three columns.
pub(crate) fn format_issues(
    rows: &[RenameRow],
    reason_of: impl Fn(RenameStatus) -> String,
) -> String {
    let cell = |text: &str| text.replace(['\t', '\r', '\n'], " ");
    rows.iter()
        .filter(|r| !matches!(r.status, RenameStatus::Ready | RenameStatus::Unchanged))
        .map(|r| {
            let reason = reason_of(r.status);
            format!("{}\t{}\t{reason}", cell(&r.raw_old), cell(&r.raw_new))
        })
        .collect::<Vec<_>>()
        .join("\r\n")
}
