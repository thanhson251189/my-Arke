// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Unit tests for `fork::rename_by_list`.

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
    let raw = "\"C:\\dir\\a.pdf\"\tnew_a.pdf\r\nC:/other/b.pdf | new_b.pdf\n\"C:\\dir\\\"\tx.pdf\n";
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
