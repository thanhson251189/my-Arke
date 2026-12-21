//! FORK(rename-by-list): Parse, validate, and safely order batch renames from a pasted
//! two-column list (`old<Tab>new` from spreadsheets, or `old | new` from plain text).

pub(crate) mod dialog;

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use arke_core::entry::Entry;
use arke_core::path::{NameError, validate_file_name};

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

fn clean_cell(raw: &str) -> String {
    let mut trimmed = raw.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        trimmed = trimmed[1..trimmed.len() - 1].trim();
    }
    trimmed.to_owned()
}

/// The name part of a pasted line. Both separators are cut, so paths from "Copy as path" (quoted,
/// `\` or `/`) compare against the folder's names; a trailing separator leaves nothing.
fn entry_name(line: &str) -> &str {
    let at = line
        .char_indices()
        .filter(|&(_, c)| c == '/' || c == '\\')
        .map(|(ix, _)| ix + 1)
        .max();
    at.map_or(line, |at| &line[at..])
}

/// Parses clipboard text into two-column `(old, new)` pairs.
///
/// Prefers tab separation (spreadsheet copy) and falls back to `|` (illegal in Windows file
/// names). Blank lines are skipped; outer whitespace and matching double quotes are stripped, and
/// a pasted path in the old column keeps only its file name (`C:\dir\a.pdf` -> `a.pdf`).
pub(crate) fn parse_pairs(raw: &str) -> Vec<ParsedLine> {
    let mut out = Vec::new();
    for line in raw.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if line.contains('\t') {
            let mut cols = line.split('\t');
            let old = cols
                .next()
                .map_or_default(|c| entry_name(&clean_cell(c)).to_owned());
            let new = cols.next().map_or_default(clean_cell);
            let extra_non_empty = cols.any(|c| !clean_cell(c).is_empty());
            if old.is_empty() || new.is_empty() || extra_non_empty {
                out.push(ParsedLine::InvalidFormat(line.trim().to_owned()));
            } else {
                out.push(ParsedLine::Pair { old, new });
            }
        } else if let Some((left, right)) = line.split_once('|') {
            if right.contains('|') {
                out.push(ParsedLine::InvalidFormat(line.trim().to_owned()));
                continue;
            }
            let old = entry_name(&clean_cell(left)).to_owned();
            let new = clean_cell(right);
            if old.is_empty() || new.is_empty() {
                out.push(ParsedLine::InvalidFormat(line.trim().to_owned()));
            } else {
                out.push(ParsedLine::Pair { old, new });
            }
        } else {
            out.push(ParsedLine::InvalidFormat(line.trim().to_owned()));
        }
    }
    out
}

fn stem_of(entry: &Entry) -> String {
    let leaf = arke_core::tree::leaf(&entry.name);
    if entry.is_dir_like() {
        return leaf.to_owned();
    }
    match Path::new(leaf).file_stem() {
        Some(stem) => stem.to_string_lossy().into_owned(),
        None => leaf.to_owned(),
    }
}

fn parent_key(name: &str) -> String {
    arke_core::tree::parent(name).unwrap_or("").to_lowercase()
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

struct Candidate {
    row_ix: usize,
    parent: String,
    old_name: Arc<str>,
    old_lower: String,
    new_name: String,
    new_lower: String,
}

fn build_lookup_maps(
    entries: &[Entry],
    match_without_ext: bool,
) -> (HashMap<String, Vec<usize>>, HashMap<String, Vec<usize>>) {
    let mut exact_map: HashMap<String, Vec<usize>> = HashMap::new();
    let mut stem_map: HashMap<String, Vec<usize>> = HashMap::new();
    for (ix, entry) in entries.iter().enumerate() {
        let leaf = arke_core::tree::leaf(&entry.name);
        exact_map.entry(leaf.to_lowercase()).or_default().push(ix);
        if match_without_ext {
            stem_map
                .entry(stem_of(entry).to_lowercase())
                .or_default()
                .push(ix);
        }
    }
    (exact_map, stem_map)
}

fn build_candidates(
    lines: &[ParsedLine],
    entries: &[Entry],
    keep_ext: bool,
    match_without_ext: bool,
) -> (Vec<RenameRow>, Vec<Candidate>) {
    let (exact_map, stem_map) = build_lookup_maps(entries, match_without_ext);

    let mut rows = Vec::with_capacity(lines.len());
    let mut candidates = Vec::new();
    let mut seen_sources = HashSet::new();

    for line in lines {
        let (old, new) = match line {
            ParsedLine::Pair { old, new } => (old, new),
            ParsedLine::InvalidFormat(raw) => {
                rows.push(RenameRow {
                    raw_old: raw.clone(),
                    raw_new: String::new(),
                    matched_old: None,
                    resolved_new: None,
                    status: RenameStatus::InvalidFormat,
                });
                continue;
            }
        };

        let key = old.to_lowercase();
        let found = exact_map
            .get(&key)
            .filter(|list| !list.is_empty())
            .or_else(|| {
                match_without_ext
                    .then(|| stem_map.get(&key))
                    .flatten()
                    .filter(|list| !list.is_empty())
            });

        let Some(matches) = found else {
            rows.push(RenameRow {
                raw_old: old.clone(),
                raw_new: new.clone(),
                matched_old: None,
                resolved_new: None,
                status: RenameStatus::Missing,
            });
            continue;
        };

        if matches.len() > 1 {
            rows.push(RenameRow {
                raw_old: old.clone(),
                raw_new: new.clone(),
                matched_old: None,
                resolved_new: None,
                status: RenameStatus::Ambiguous,
            });
            continue;
        }

        let ix = matches[0];
        let entry = &entries[ix];
        let old_leaf = arke_core::tree::leaf(&entry.name);
        if !seen_sources.insert(ix) {
            rows.push(RenameRow {
                raw_old: old.clone(),
                raw_new: new.clone(),
                matched_old: Some(Arc::clone(&entry.name)),
                resolved_new: None,
                status: RenameStatus::DuplicateSource,
            });
            continue;
        }

        let resolved_new = resolve_target_name(entry, new, keep_ext);
        if let Err(err) = validate_file_name(&resolved_new) {
            rows.push(RenameRow {
                raw_old: old.clone(),
                raw_new: new.clone(),
                matched_old: Some(Arc::clone(&entry.name)),
                resolved_new: Some(resolved_new),
                status: RenameStatus::InvalidName(err),
            });
            continue;
        }

        if resolved_new == old_leaf {
            rows.push(RenameRow {
                raw_old: old.clone(),
                raw_new: new.clone(),
                matched_old: Some(Arc::clone(&entry.name)),
                resolved_new: Some(resolved_new),
                status: RenameStatus::Unchanged,
            });
            continue;
        }

        let row_ix = rows.len();
        rows.push(RenameRow {
            raw_old: old.clone(),
            raw_new: new.clone(),
            matched_old: Some(Arc::clone(&entry.name)),
            resolved_new: Some(resolved_new.clone()),
            status: RenameStatus::Ready,
        });
        candidates.push(Candidate {
            row_ix,
            parent: parent_key(&entry.name),
            old_name: Arc::clone(&entry.name),
            old_lower: old_leaf.to_lowercase(),
            new_lower: resolved_new.to_lowercase(),
            new_name: resolved_new,
        });
    }

    (rows, candidates)
}

fn filter_collisions(rows: &mut [RenameRow], candidates: &mut Vec<Candidate>, entries: &[Entry]) {
    let mut target_counts: HashMap<(String, String), usize> = HashMap::new();
    for c in candidates.iter() {
        *target_counts
            .entry((c.parent.clone(), c.new_lower.clone()))
            .or_default() += 1;
    }
    candidates.retain(|c| {
        if target_counts
            .get(&(c.parent.clone(), c.new_lower.clone()))
            .copied()
            .unwrap_or(0)
            > 1
        {
            rows[c.row_ix].status = RenameStatus::DuplicateTarget;
            false
        } else {
            true
        }
    });

    let existing: HashSet<(String, String)> = entries
        .iter()
        .map(|e| {
            (
                parent_key(&e.name),
                arke_core::tree::leaf(&e.name).to_lowercase(),
            )
        })
        .collect();

    loop {
        let leaving: HashSet<(String, String)> = candidates
            .iter()
            .filter(|c| c.old_lower != c.new_lower)
            .map(|c| (c.parent.clone(), c.old_lower.clone()))
            .collect();
        let before = candidates.len();
        candidates.retain(|c| {
            if c.old_lower == c.new_lower {
                return true;
            }
            let target = (c.parent.clone(), c.new_lower.clone());
            if existing.contains(&target) && !leaving.contains(&target) {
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
    let mut case_only = Vec::new();
    let mut remaining = Vec::new();
    for c in candidates {
        if c.old_lower == c.new_lower {
            case_only.push(c);
        } else {
            remaining.push(c);
        }
    }

    let mut ordered_ops = Vec::with_capacity(remaining.len() + case_only.len());
    while !remaining.is_empty() {
        let sources: HashSet<(String, String)> = remaining
            .iter()
            .map(|c| (c.parent.clone(), c.old_lower.clone()))
            .collect();
        let mut next_remaining = Vec::new();
        let mut progressed = false;
        for c in remaining {
            let target = (c.parent.clone(), c.new_lower.clone());
            if sources.contains(&target) {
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

    let mut ready_count = 0;
    let mut unchanged_count = 0;
    let mut issue_count = 0;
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
/// spreadsheet. Tabs inside a cell (a bad line with extra columns) become spaces so every line
/// keeps exactly three columns.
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
    fn parse_pairs_supports_tsv_pipe_quotes_and_flags_bad_lines() {
        let raw = "  \"a.pdf\"\t\"new_a.pdf\"  \r\n\r\nb.pdf | new_b.pdf\nsingle\nleft\t\n";
        assert_eq!(
            parse_pairs(raw),
            vec![
                ParsedLine::Pair {
                    old: "a.pdf".to_owned(),
                    new: "new_a.pdf".to_owned(),
                },
                ParsedLine::Pair {
                    old: "b.pdf".to_owned(),
                    new: "new_b.pdf".to_owned(),
                },
                ParsedLine::InvalidFormat("single".to_owned()),
                ParsedLine::InvalidFormat("left".to_owned()),
            ]
        );
    }

    #[test]
    fn parse_pairs_keeps_only_the_name_of_pasted_old_paths() {
        let raw =
            "\"C:\\dir\\a.pdf\"\tnew_a.pdf\r\nC:/other/b.pdf | new_b.pdf\n\"C:\\dir\\\"\tx.pdf\n";
        assert_eq!(
            parse_pairs(raw),
            vec![
                ParsedLine::Pair {
                    old: "a.pdf".to_owned(),
                    new: "new_a.pdf".to_owned(),
                },
                ParsedLine::Pair {
                    old: "b.pdf".to_owned(),
                    new: "new_b.pdf".to_owned(),
                },
                ParsedLine::InvalidFormat("\"C:\\dir\\\"\tx.pdf".to_owned()),
            ]
        );
    }

    #[test]
    fn plan_renames_keeps_extension_and_handles_extension_free_matching() {
        let entries = vec![
            dir_entry("v1.2"),
            file_entry("abc.pdf"),
            file_entry("dup.pdf"),
            file_entry("dup.jpg"),
        ];
        let lines = parse_pairs("abc\trenamed\nv1.2\tv2.0\ndup\tx\n");
        let plan = plan_renames(&lines, &entries, true, true);
        assert_eq!(plan.rows[0].status, RenameStatus::Ready);
        assert_eq!(plan.rows[0].resolved_new.as_deref(), Some("renamed.pdf"));
        assert_eq!(plan.rows[1].status, RenameStatus::Ready);
        assert_eq!(plan.rows[1].resolved_new.as_deref(), Some("v2.0"));
        assert_eq!(plan.rows[2].status, RenameStatus::Ambiguous);
        assert_eq!(plan.ready_count, 2);
        assert_eq!(plan.issue_count, 1);
    }

    #[test]
    fn plan_renames_validates_conflicts_duplicates_invalid_names_and_case_only() {
        let entries = vec![
            file_entry("a.txt"),
            file_entry("b.txt"),
            file_entry("taken.txt"),
        ];
        let lines = parse_pairs(
            "a.txt\tA.txt\r\n\
             a.txt\tdup.txt\r\n\
             b.txt\ttaken.txt\r\n\
             missing.txt\tx.txt\r\n",
        );
        let plan = plan_renames(&lines, &entries, true, false);
        assert_eq!(plan.rows[0].status, RenameStatus::Ready);
        assert_eq!(plan.rows[1].status, RenameStatus::DuplicateSource);
        assert_eq!(plan.rows[2].status, RenameStatus::TargetExists);
        assert_eq!(plan.rows[3].status, RenameStatus::Missing);

        let bad = parse_pairs("a.txt\tbad:name.txt\nb.txt\tbad:name.txt\n");
        let bad_plan = plan_renames(&bad, &entries, true, false);
        assert!(matches!(
            bad_plan.rows[0].status,
            RenameStatus::InvalidName(_)
        ));

        let dup_target = parse_pairs("a.txt\tsame.txt\nb.txt\tsame.txt\n");
        let dup_plan = plan_renames(&dup_target, &entries, true, false);
        assert_eq!(dup_plan.rows[0].status, RenameStatus::DuplicateTarget);
        assert_eq!(dup_plan.rows[1].status, RenameStatus::DuplicateTarget);
        assert!(dup_plan.ops.is_empty());
    }

    #[test]
    fn format_issues_keeps_three_columns_when_a_bad_line_had_tabs() {
        let lines = parse_pairs("a\tb\tc\nmissing\tx\n");
        let plan = plan_renames(&lines, &[], false, false);
        let text = format_issues(&plan.rows, |_| "Reason".to_owned());
        assert_eq!(text, "a b c\t\tReason\r\nmissing\tx\tReason");
    }

    #[test]
    fn plan_renames_orders_chains_safely_and_blocks_cycles() {
        let entries = vec![
            file_entry("a.txt"),
            file_entry("b.txt"),
            file_entry("x.txt"),
            file_entry("y.txt"),
        ];
        let chain = parse_pairs("a.txt\tb.txt\nb.txt\tc.txt\n");
        let chain_plan = plan_renames(&chain, &entries, true, false);
        assert_eq!(chain_plan.ready_count, 2);
        assert_eq!(chain_plan.issue_count, 0);
        assert_eq!(
            chain_plan
                .ops
                .iter()
                .map(|(old, new)| (old.as_ref(), new.as_str()))
                .collect::<Vec<_>>(),
            vec![("b.txt", "c.txt"), ("a.txt", "b.txt")]
        );

        let cycle = parse_pairs("x.txt\ty.txt\ny.txt\tx.txt\n");
        let cycle_plan = plan_renames(&cycle, &entries, true, false);
        assert_eq!(cycle_plan.rows[0].status, RenameStatus::Cycle);
        assert_eq!(cycle_plan.rows[1].status, RenameStatus::Cycle);
        assert!(cycle_plan.ops.is_empty());
    }
}
