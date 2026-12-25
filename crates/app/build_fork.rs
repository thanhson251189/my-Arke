// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! FORK(updater): embeds English release notes for fork builds (`X.Y.Z-my.N`) into
//! `OUT_DIR/fork_notes.md` so What's new can show them after updating between fork releases.

use std::path::{Path, PathBuf};

/// Reads `ARKE_FORK_NOTES_FILE` when set, otherwise `docs/fork/release-notes.md`, and writes the
/// content to `OUT_DIR/fork_notes.md`.
pub(crate) fn fork_notes(root: &Path) {
    println!("cargo:rerun-if-env-changed=ARKE_FORK_NOTES_FILE");
    let source_path = match std::env::var("ARKE_FORK_NOTES_FILE")
        .ok()
        .map(|p| p.trim().to_owned())
        .filter(|p| !p.is_empty())
    {
        Some(custom) => PathBuf::from(custom),
        None => root.join("docs/fork/release-notes.md"),
    };
    println!("cargo:rerun-if-changed={}", source_path.display());
    let text = std::fs::read_to_string(&source_path).unwrap_or_else(|err| {
        panic!(
            "cannot read fork release notes {}: {err}",
            source_path.display()
        )
    });
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default()).join("fork_notes.md");
    if let Err(err) = std::fs::write(&out, text) {
        panic!("writing {}: {err}", out.display());
    }
}
