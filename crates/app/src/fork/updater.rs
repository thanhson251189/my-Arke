// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! FORK(updater): signed auto-updates from the fork repository (`thanhson251189/my-Arke`).
//!
//! When built with `ARKE_RELEASES_REPO=thanhson251189/my-Arke`, update signatures are checked
//! against [`FORK_PUBLIC_KEY`] instead of upstream's built-in key, and releases tagged
//! `<base>-my.<N>` are treated as `Channel::Stable` so users on the default Stable channel receive
//! fork updates automatically.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use arke_notes as notes;

use crate::settings::SettingsStore;

/// GitHub repository hosting signed My Arke releases.
pub(crate) const FORK_REPO: &str = "thanhson251189/my-Arke";
/// Minisign public key matching the `MINISIGN_SECRET_KEY` secret in `thanhson251189/my-Arke`.
pub(crate) const FORK_PUBLIC_KEY: &str = "RWTz9bJOMACj7lkl8nFu8nPphoFWAxhXRDvrfiesBPm9bF9l9nQnCnlj";
/// Pre-release label identifying fork releases (`0.14.1-my.3`) on the Stable channel.
pub(crate) const FORK_PRE_TAG: &str = "my";

const FORK_KEYS: [&str; 1] = [FORK_PUBLIC_KEY];
const EMBEDDED_FORK_NOTES: &str = include_str!(concat!(env!("OUT_DIR"), "/fork_notes.md"));

/// Tracks the active manual download cancellation flag and generation counter without coupling
/// manual downloads into `update_quiet::Quiet`.
pub(crate) struct ManualDownload {
    stop: Option<Arc<AtomicBool>>,
    generation: Arc<AtomicU64>,
    allowed: Arc<AtomicBool>,
}

impl Default for ManualDownload {
    fn default() -> Self {
        Self {
            stop: None,
            generation: Arc::new(AtomicU64::new(0)),
            allowed: Arc::new(AtomicBool::new(true)),
        }
    }
}

impl gpui::Global for ManualDownload {}

/// Messages sent from the manual download background thread to the UI thread.
pub(crate) enum ManualDownloadMsg {
    Progress(u64, u64),
    Done(Result<PathBuf, crate::update::UpdateError>),
    Canceled(Option<PathBuf>),
}

/// Whether this binary targets the fork release repository.
///
/// Checking `RELEASES_REPO == FORK_REPO` binds [`FORK_PUBLIC_KEY`] strictly to builds targeting
/// `thanhson251189/my-Arke`, so upstream or other forks never trust this key unexpectedly.
pub(crate) fn is_fork_build() -> bool {
    crate::build_info::RELEASES_REPO == FORK_REPO
}

/// Whether the fork update check switch in Settings › About is on.
///
/// Defaults to `true` when `SettingsStore` is absent so update unit tests that do not construct a
/// store keep upstream behavior.
pub(crate) fn enabled(cx: &gpui::App) -> bool {
    SettingsStore::try_global(cx).is_none_or(|s| s.read(cx).settings.fork_updater)
}

/// Pure policy check for [`source_allowed`].
pub(crate) const fn source_allowed_for(fork_build: bool, toggle_on: bool) -> bool {
    !fork_build || toggle_on
}

/// Whether update checks are allowed under the fork toggle (always true for non-fork builds
/// outside tests; in tests, toggling `fork_updater` exercises the same guard).
pub(crate) fn source_allowed(cx: &gpui::App) -> bool {
    source_allowed_for(is_fork_build() || cfg!(test), enabled(cx))
}

/// Whether this build has an active release source after honoring the fork toggle.
pub(crate) fn has_source(cx: &gpui::App) -> bool {
    !crate::build_info::RELEASES_REPO.is_empty() && source_allowed(cx)
}

/// Registers a new manual download, canceling any previous one and returning its cancel flag,
/// generation handle, and current generation token.
pub(crate) fn begin_manual_download(cx: &mut gpui::App) -> (Arc<AtomicBool>, Arc<AtomicU64>, u64) {
    let allowed_now = source_allowed(cx);
    let stop = Arc::new(AtomicBool::new(false));
    let state = cx.default_global::<ManualDownload>();
    if let Some(old) = state.stop.replace(Arc::clone(&stop)) {
        old.store(true, Ordering::Relaxed);
    }
    state.allowed.store(allowed_now, Ordering::SeqCst);
    let token = state.generation.fetch_add(1, Ordering::SeqCst) + 1;
    (stop, Arc::clone(&state.generation), token)
}

/// Stops any active manual download without bumping the generation counter, so its cancellation
/// handler can still clean up its files while updates remain disabled. Only
/// [`begin_manual_download`] and re-enabling in [`on_toggle`] advance the generation counter.
pub(crate) fn cancel_manual_download(cx: &mut gpui::App) {
    let state = cx.default_global::<ManualDownload>();
    if let Some(stop) = state.stop.take() {
        stop.store(true, Ordering::Relaxed);
    }
}

/// Syncs and returns the shared atomic flag reflecting whether updates are currently allowed, for
/// background threads (such as `run_setup`) to re-check right before spawning an installer.
pub(crate) fn allowed_flag(cx: &mut gpui::App) -> Arc<AtomicBool> {
    let allowed_now = source_allowed(cx);
    let state = cx.default_global::<ManualDownload>();
    state.allowed.store(allowed_now, Ordering::SeqCst);
    Arc::clone(&state.allowed)
}

/// Cleans up a canceled manual download off the UI thread, only while the generation token still
/// matches (so a newer download started after re-enabling is never touched).
fn cleanup_canceled_manual_download_guarded(
    dir: &Path,
    exe_name: &str,
    finished_setup: Option<&Path>,
    installed_exe: Option<&Path>,
    generation: &AtomicU64,
    token: u64,
) {
    if generation.load(Ordering::SeqCst) != token {
        return;
    }
    if let Some(exe) = installed_exe
        && let Err(err) = crate::update::roll_back(exe)
    {
        log::warn!(
            "update: could not roll back canceled update {}: {err}",
            exe.display()
        );
    }
    if let Some(path) = finished_setup
        && path.parent() == Some(dir)
    {
        crate::update::remove_download(path);
    }
    let part = crate::update::part_path(&dir.join(exe_name));
    if let Err(err) = std::fs::remove_file(&part)
        && err.kind() != std::io::ErrorKind::NotFound
    {
        log::debug!(
            "update: could not remove partial download {}: {err}",
            part.display()
        );
    }
}

/// Handles a canceled manual download on the UI thread without blocking on filesystem calls:
/// clears visible update state and dispatches cleanup/rollback to a background thread if updates
/// are still disallowed.
pub(crate) fn discard_canceled_manual_download(
    exe_name: String,
    finished_setup: Option<PathBuf>,
    installed_exe: Option<PathBuf>,
    token: u64,
    cx: &mut gpui::App,
) {
    if source_allowed(cx) {
        return;
    }
    crate::update::UpdateState::set(cx, crate::update::UpdateState::Idle);
    let Some(dir) = crate::update::updates_dir() else {
        return;
    };
    let generation = Arc::clone(&cx.default_global::<ManualDownload>().generation);
    if generation.load(Ordering::SeqCst) != token {
        return;
    }
    crate::explorer::spawn_thread("update-discard", move || {
        cleanup_canceled_manual_download_guarded(
            &dir,
            &exe_name,
            finished_setup.as_deref(),
            installed_exe.as_deref(),
            &generation,
            token,
        );
    });
}

/// Called when `Settings::fork_updater` changes (from the Settings switch or external reload).
/// Turning it off cancels any in-flight or ready background/manual update and clears visible
/// state and tray notice; turning it back on checks immediately when automatic updates are on.
pub(crate) fn on_toggle(cx: &mut gpui::App) {
    let allowed_now = source_allowed(cx);
    let state = cx.default_global::<ManualDownload>();
    state.allowed.store(allowed_now, Ordering::SeqCst);
    if allowed_now {
        state.generation.fetch_add(1, Ordering::SeqCst);
        crate::update::auto_changed(cx);
    } else {
        if let Some(stop) = state.stop.take() {
            stop.store(true, Ordering::Relaxed);
        }
        crate::update_quiet::forget(cx);
        crate::update::UpdateState::set(cx, crate::update::UpdateState::Idle);
        crate::platform::tray::set_update(None);
    }
}

/// Observes `Settings::fork_updater` so external `settings.json` reloads trigger [`on_toggle`]
/// just like the Settings switch.
pub(crate) fn follow(store: &gpui::Entity<SettingsStore>, cx: &mut gpui::App) {
    let last = std::cell::Cell::new(store.read(cx).settings.fork_updater);
    cx.observe(store, move |store, cx| {
        let on = store.read(cx).settings.fork_updater;
        if last.replace(on) != on {
            on_toggle(cx);
        }
    })
    .detach();
}

/// Returns the fork's signing keys when this binary targets [`FORK_REPO`].
pub(crate) fn verify_keys() -> Option<&'static [&'static str]> {
    is_fork_build().then_some(&FORK_KEYS)
}

/// Whether a SemVer pre-release first identifier marks a fork Stable release.
pub(crate) fn is_fork_prerelease(tag: &str) -> bool {
    tag == FORK_PRE_TAG
}

/// Whether `version` uses the fork release format (`X.Y.Z-my.<positive integer>` without leading
/// zeros), matching `tools/xtask` and `.github/workflows/fork-release.yml`.
pub(crate) fn is_fork_version(version: &str) -> bool {
    version.split_once('-').is_some_and(|(_, pre)| {
        pre.strip_prefix("my.").is_some_and(|n| {
            !n.is_empty()
                && !n.starts_with('0')
                && n.chars().all(|c| c.is_ascii_digit())
                && n.parse::<u64>().is_ok_and(|v| v > 0)
        })
    })
}

/// Key for `whats_new::since`: treats `X.Y.Z-my.N` as already including upstream `X.Y.Z` so
/// updating `0.14.1-my.3 -> 0.14.1-my.4` does not repeat upstream `0.14.1` notes.
pub(crate) fn whats_new_key(version: &str) -> Option<((u64, u64, u64), bool)> {
    let (core, stable) = notes::triple(version)?;
    Some((core, stable || is_fork_version(version)))
}

/// Compares `seen` vs `current` when either version is a fork release (`X.Y.Z-my.N`).
///
/// Moving from upstream `X.Y.Z` (or its prerelease) to fork `X.Y.Z-my.1` is an upgrade onto the
/// fork, not a downgrade, so What's new is shown.
pub(crate) fn is_fork_downgrade(seen: &str, current: &str) -> Option<bool> {
    let seen_fork = is_fork_version(seen);
    let current_fork = is_fork_version(current);
    if !seen_fork && !current_fork {
        return None;
    }
    let (prev_core, prev_stable) = notes::triple(seen)?;
    let (now_core, now_stable) = notes::triple(current)?;
    let prev = crate::update::Version::parse(seen)?;
    let now = crate::update::Version::parse(current)?;
    if now_core != prev_core {
        return Some(now_core < prev_core);
    }
    let downgrade = match (seen_fork, current_fork) {
        (true, true) => now < prev,
        (false, true) => false,
        (true, false) => !prev_stable && !now_stable,
        (false, false) => unreachable!(),
    };
    Some(downgrade)
}

/// Embedded English release notes for fork builds (`X.Y.Z-my.N`), shown in What's new.
pub(crate) fn this_build_notes(version: &str) -> Option<notes::Release> {
    if !is_fork_version(version) {
        return None;
    }
    let blocks = notes::parse_blocks(EMBEDDED_FORK_NOTES);
    (!blocks.is_empty()).then(|| notes::Release {
        version: version.to_owned(),
        date: None,
        blocks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build_info::Channel;
    use crate::update::{Version, ahead_of_stable, pick, signature_path};
    use crate::update_sig::{SigError, tests::TestKey, verify_with};
    use crate::whats_new::{self, Startup};

    #[test]
    fn fork_public_key_is_valid() {
        assert!(minisign_verify::PublicKey::from_base64(FORK_PUBLIC_KEY).is_ok());
    }

    #[test]
    fn source_allowed_policy_respects_build_kind_and_toggle() {
        assert!(source_allowed_for(true, true));
        assert!(!source_allowed_for(true, false));
        assert!(source_allowed_for(false, true));
        assert!(source_allowed_for(false, false));
    }

    #[test]
    fn fork_version_format_requires_positive_integer_without_leading_zero() {
        assert!(is_fork_version("0.14.2-my.1"));
        assert!(is_fork_version("0.14.2-my.12"));
        assert!(!is_fork_version("0.14.2-my.0"));
        assert!(!is_fork_version("0.14.2-my.01"));
        assert!(!is_fork_version("0.14.2-my.abc"));
        assert!(!is_fork_version("0.14.2-rc.1"));
        assert!(!is_fork_version("0.14.2"));
    }

    #[test]
    fn fork_versions_ship_on_stable_and_order_numerically() {
        let v3 = Version::parse("0.14.1-my.3").unwrap();
        let v4 = Version::parse("0.14.1-my.4").unwrap();
        let v10 = Version::parse("0.14.1-my.10").unwrap();
        let next = Version::parse("0.14.2-my.1").unwrap();
        assert_eq!(v3.channel(), Channel::Stable);
        assert_eq!(v4.channel(), Channel::Stable);
        assert!(v3 < v4 && v4 < v10 && v10 < next);
        assert_eq!(ahead_of_stable(Channel::Stable, "0.14.1-my.3"), None);
    }

    #[test]
    fn fork_whats_new_skips_repeated_upstream_notes_and_detects_downgrades() {
        let rel = |v: &str| notes::Release {
            version: v.into(),
            date: None,
            blocks: Vec::new(),
        };
        let all = [rel("0.14.2"), rel("0.14.1"), rel("0.14.0")];
        assert!(whats_new::since(&all, Some("0.14.1-my.3"), "0.14.1-my.4").is_empty());
        assert_eq!(
            whats_new::since(&all, Some("0.14.1-my.4"), "0.14.2-my.1")
                .iter()
                .map(|r| r.version.as_str())
                .collect::<Vec<_>>(),
            ["0.14.2"]
        );
        assert_eq!(
            whats_new::since(&all, None, "0.14.1-my.3")
                .iter()
                .map(|r| r.version.as_str())
                .collect::<Vec<_>>(),
            ["0.14.1"]
        );
        assert_eq!(
            whats_new::on_startup(
                Some("0.14.2"),
                false,
                "0.14.2-my.1",
                Some(Channel::Stable),
                true,
            ),
            Startup::Show,
            "moving from upstream 0.14.2 to fork 0.14.2-my.1 is not a downgrade"
        );
        assert_eq!(
            whats_new::on_startup(
                Some("0.14.2-rc.1"),
                false,
                "0.14.2-my.1",
                Some(Channel::Stable),
                true,
            ),
            Startup::Show
        );
        assert_eq!(
            whats_new::on_startup(
                Some("0.14.2-my.1"),
                false,
                "0.14.2-rc.1",
                Some(Channel::Rc),
                true,
            ),
            Startup::Record
        );
        assert_eq!(
            whats_new::on_startup(
                Some("0.14.1-my.4"),
                false,
                "0.14.1-my.3",
                Some(Channel::Stable),
                true,
            ),
            Startup::Record
        );
        assert_eq!(
            whats_new::on_startup(
                Some("0.14.1-my.3"),
                false,
                "0.14.1-my.4",
                Some(Channel::Stable),
                true,
            ),
            Startup::Show
        );
        assert_eq!(
            whats_new::on_startup(
                Some("0.14.2-my.1"),
                false,
                "0.14.1-my.9",
                Some(Channel::Stable),
                true,
            ),
            Startup::Record
        );
        let built = this_build_notes("0.14.1-my.4").expect("fork build should have notes");
        assert_eq!(built.version, "0.14.1-my.4");
        assert!(!built.blocks.is_empty());
        assert!(this_build_notes("0.14.1").is_none());
    }

    #[test]
    fn cleanup_guarded_checks_token_removes_setup_and_rolls_back_portable_exe() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let name = "arke-0.14.2-my.2-setup.exe";
        let setup = dir.join(name);
        let sig = signature_path(&setup);
        let part = crate::update::part_path(&setup);
        std::fs::write(&setup, b"setup").unwrap();
        std::fs::write(&sig, b"sig").unwrap();
        std::fs::write(&part, b"part").unwrap();

        let generation = AtomicU64::new(2);
        // Stale token: nothing is deleted.
        cleanup_canceled_manual_download_guarded(dir, name, Some(&setup), None, &generation, 1);
        assert!(setup.exists());
        assert!(sig.exists());
        assert!(part.exists());

        // Matching token: setup, signature, and partial download are removed.
        cleanup_canceled_manual_download_guarded(dir, name, Some(&setup), None, &generation, 2);
        assert!(!setup.exists());
        assert!(!sig.exists());
        assert!(!part.exists());

        // Portable exe already swapped before cancel completed: rolled back to `.old`.
        let fake_exe = dir.join("arke.exe");
        let old_exe = dir.join("arke.exe.old");
        std::fs::write(&fake_exe, b"new-bin").unwrap();
        std::fs::write(&old_exe, b"old-bin").unwrap();
        cleanup_canceled_manual_download_guarded(
            dir,
            "arke-0.14.2-my.2.exe",
            None,
            Some(&fake_exe),
            &generation,
            2,
        );
        assert_eq!(std::fs::read(&fake_exe).unwrap(), b"old-bin");
    }

    #[test]
    fn pick_selects_newer_fork_release_and_skips_legacy_tag() {
        let json = serde_json::json!([
            {
                "tag_name": "my-v0.14.1-2",
                "draft": false,
                "assets": [
                    {
                        "name": "arke.exe",
                        "browser_download_url": "https://example.test/arke.exe",
                        "size": 100
                    }
                ],
                "body": "legacy",
                "html_url": "https://example.test/legacy"
            },
            {
                "tag_name": "v0.14.1-my.4",
                "draft": false,
                "assets": [
                    {
                        "name": "arke-0.14.1-my.4.exe",
                        "browser_download_url": "https://example.test/arke-0.14.1-my.4.exe",
                        "size": 200
                    },
                    {
                        "name": "arke-0.14.1-my.4.exe.sha256",
                        "browser_download_url": "https://example.test/arke-0.14.1-my.4.exe.sha256",
                        "size": 80
                    },
                    {
                        "name": "arke-0.14.1-my.4.exe.minisig",
                        "browser_download_url": "https://example.test/arke-0.14.1-my.4.exe.minisig",
                        "size": 300
                    }
                ],
                "body": "new fork release",
                "html_url": "https://example.test/v0.14.1-my.4"
            }
        ])
        .to_string();
        let current = Version::parse("0.14.1-my.3").unwrap();
        let picked = pick(&json, Channel::Stable, &current).expect("should pick v0.14.1-my.4");
        assert_eq!(picked.version, "0.14.1-my.4");
        assert_eq!(picked.exe_name, "arke-0.14.1-my.4.exe");
        assert_eq!(
            picked.sig_url,
            "https://example.test/arke-0.14.1-my.4.exe.minisig"
        );
        assert!(picked.sha_url.is_some());
    }

    #[test]
    fn verify_with_accepts_matching_fork_release_and_rejects_mismatch() {
        let key = TestKey::new();
        let other = TestKey::new();
        let pubkey = key.public();
        let sig = key.sign(b"my-arke-bin", "arke-0.14.1-my.4.exe", "0.14.1-my.4");
        assert_eq!(
            verify_with(
                &[&pubkey],
                b"my-arke-bin",
                &sig,
                "arke-0.14.1-my.4.exe",
                "0.14.1-my.4"
            ),
            Ok(())
        );
        assert_eq!(
            verify_with(
                &[&pubkey],
                b"my-arke-bin",
                &sig,
                "arke-0.14.1-my.4.exe",
                "0.14.1-my.3"
            ),
            Err(SigError::Mismatch)
        );
        let forged = other.sign(b"my-arke-bin", "arke-0.14.1-my.4.exe", "0.14.1-my.4");
        assert_eq!(
            verify_with(
                &[&pubkey],
                b"my-arke-bin",
                &forged,
                "arke-0.14.1-my.4.exe",
                "0.14.1-my.4"
            ),
            Err(SigError::Invalid)
        );
    }
}
