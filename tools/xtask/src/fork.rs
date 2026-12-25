// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! FORK(branding, updater): fork release helpers for `cargo xtask`.

use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context as _, Result, anyhow, ensure};

/// Source file holding the fork's minisign public key.
pub(crate) const FORK_UPDATE_KEYS_FILE: &str = "crates/app/src/fork/updater.rs";
/// Default upstream display name for non-fork builds.
const UPSTREAM_APP_NAME: &str = "Arke";
/// Default upstream GitHub repository for non-fork builds.
const UPSTREAM_REPO: &str = "Koimsurai/Arke";
/// Default fork display name when `ARKE_APP_NAME` is unset.
const DEFAULT_FORK_APP_NAME: &str = "My Arke";
/// Default fork GitHub repository when `ARKE_RELEASES_REPO` is unset.
const DEFAULT_FORK_REPO: &str = "thanhson251189/my-Arke";

/// Display name for fork builds (`ARKE_APP_NAME`, defaulting to `"My Arke"`).
pub(crate) fn fork_app_name() -> String {
    std::env::var("ARKE_APP_NAME")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_FORK_APP_NAME.into())
}

/// Whether this command is running as a fork release (`ARKE_FORK_RELEASE=1`).
pub(crate) fn is_fork_release() -> bool {
    std::env::var("ARKE_FORK_RELEASE").as_deref() == Ok("1")
}

/// Returns `(app_name, setup_repo)` to pass explicitly to both `build.rs` and `installer/arke.iss`,
/// ensuring non-fork builds stay `"Arke"` instead of falling through to fork defaults.
pub(crate) fn build_brand_for(channel: &str, fork_release: bool, repo: &str) -> (String, String) {
    if channel == "fork" || fork_release {
        let setup_repo = if repo.trim().is_empty() {
            DEFAULT_FORK_REPO
        } else {
            repo.trim()
        };
        (fork_app_name(), setup_repo.to_owned())
    } else {
        let setup_repo = if repo.trim().is_empty() {
            UPSTREAM_REPO
        } else {
            repo.trim()
        };
        (UPSTREAM_APP_NAME.to_owned(), setup_repo.to_owned())
    }
}

/// Validates `<base>-my.<positive integer>` without leading zeros for fork releases.
pub(crate) fn validate_fork_version(version: &str, base: &str) -> Result<()> {
    let prefix = format!("{base}-my.");
    let number = version
        .strip_prefix(&prefix)
        .with_context(|| format!("fork version {version} must start with {prefix}"))?;
    ensure!(
        !number.is_empty()
            && !number.starts_with('0')
            && number.chars().all(|c| c.is_ascii_digit())
            && number.parse::<u32>().is_ok_and(|n| n > 0),
        "fork release number in {version} must be a positive integer without leading zeros"
    );
    Ok(())
}

/// Reads markdown release notes for a fork build (`ARKE_FORK_NOTES_FILE` if set, otherwise the
/// shared `docs/fork/release-notes.md` source used by `crates/app/build_fork.rs`).
pub(crate) fn release_notes(root: &Path, version: &str, base: &str, repo: &str) -> Result<String> {
    if let Some(custom) = std::env::var("ARKE_FORK_NOTES_FILE")
        .ok()
        .map(|p| p.trim().to_owned())
        .filter(|p| !p.is_empty())
    {
        return std::fs::read_to_string(&custom)
            .with_context(|| format!("reading ARKE_FORK_NOTES_FILE {custom}"));
    }
    let notes_path = root.join("docs/fork/release-notes.md");
    let shared = std::fs::read_to_string(&notes_path)
        .with_context(|| format!("reading {}", notes_path.display()))?;
    let mut out = format!("### My Arke {version}\n\n{}", shared.trim());
    if !repo.is_empty() {
        let _ = write!(out, "\n\n- Updates: signed GitHub Releases from `{repo}`");
    }
    let _ = write!(out, "\n- Upstream base: Arke `{base}`\n");
    Ok(out)
}

/// Generates an unencrypted minisign keypair, writes the secret key box to `out_path`, and prints
/// only the base64 public key to stdout.
pub(crate) fn cmd_fork_keygen(args: &[String]) -> Result<()> {
    let out_path = args
        .first()
        .context("usage: cargo xtask fork-keygen <secret-key-output-path>")?;
    let pair = minisign::KeyPair::generate_unencrypted_keypair()
        .map_err(|e| anyhow!("generating minisign keypair: {e}"))?;
    let secret_box = pair
        .sk
        .to_box(None)
        .map_err(|e| anyhow!("encoding secret key: {e}"))?
        .to_string();
    std::fs::write(out_path, secret_box)
        .with_context(|| format!("writing secret key to {out_path}"))?;
    println!("{}", pair.pk.to_base64());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_fork_versions() {
        assert!(validate_fork_version("0.14.1-my.3", "0.14.1").is_ok());
        assert!(validate_fork_version("0.14.1-my.10", "0.14.1").is_ok());
        assert!(validate_fork_version("0.14.1-my.0", "0.14.1").is_err());
        assert!(validate_fork_version("0.14.1-my.01", "0.14.1").is_err());
        assert!(validate_fork_version("0.14.1-my.abc", "0.14.1").is_err());
        assert!(validate_fork_version("0.14.0-my.3", "0.14.1").is_err());
        assert!(validate_fork_version("0.14.1-rc.1", "0.14.1").is_err());
    }

    #[test]
    fn build_brand_keeps_non_fork_channels_as_arke() {
        let (stable_name, stable_repo) = build_brand_for("stable", false, "");
        assert_eq!(stable_name, "Arke");
        assert_eq!(stable_repo, "Koimsurai/Arke");

        let (fork_name, fork_repo) = build_brand_for("fork", true, "thanhson251189/my-Arke");
        assert_eq!(fork_name, "My Arke");
        assert_eq!(fork_repo, "thanhson251189/my-Arke");
    }

    #[test]
    fn release_notes_reads_shared_english_source() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let notes = release_notes(&root, "0.14.2-my.1", "0.14.2", "thanhson251189/my-Arke")?;
        assert!(notes.contains("### My Arke 0.14.2-my.1"), "{notes}");
        assert!(notes.contains("Name & list"), "{notes}");
        assert!(notes.contains("Arke `0.14.2`"), "{notes}");
        Ok(())
    }
}
