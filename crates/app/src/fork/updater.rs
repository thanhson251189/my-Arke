//! FORK(updater): signed auto-updates from the fork repository (`thanhson251189/my-Arke`).
//!
//! When built with `ARKE_RELEASES_REPO=thanhson251189/my-Arke`, update signatures are checked
//! against [`FORK_PUBLIC_KEY`] instead of upstream's built-in key, and releases tagged
//! `<base>-my.<N>` are treated as `Channel::Stable` so users on the default Stable channel receive
//! fork updates automatically.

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

/// Whether this binary targets the fork release repository.
pub(crate) fn is_fork_build() -> bool {
    crate::build_info::RELEASES_REPO == FORK_REPO
}

/// Whether the fork update check switch in Settings › About is on.
pub(crate) fn enabled(cx: &gpui::App) -> bool {
    SettingsStore::try_global(cx).is_none_or(|s| s.read(cx).settings.fork_updater)
}

/// Whether update checks are allowed under the fork toggle (always true for non-fork builds
/// outside tests; in tests, toggling `fork_updater` exercises the same guard).
pub(crate) fn source_allowed(cx: &gpui::App) -> bool {
    if cfg!(test) {
        return enabled(cx);
    }
    !is_fork_build() || enabled(cx)
}

/// Whether this build has an active release source after honoring the fork toggle.
pub(crate) fn has_source(cx: &gpui::App) -> bool {
    !crate::build_info::RELEASES_REPO.is_empty() && source_allowed(cx)
}

/// Called when the user flips "My Arke update checks" in Settings › About › Advanced.
/// Turning it off cancels any in-flight or ready background update and clears visible update
/// state; turning it back on triggers an immediate check when automatic updates are enabled.
pub(crate) fn on_toggle(cx: &mut gpui::App) {
    if source_allowed(cx) {
        crate::update::auto_changed(cx);
    } else {
        crate::update_quiet::forget(cx);
        crate::update::UpdateState::set(cx, crate::update::UpdateState::Idle);
    }
}

/// Returns the fork's signing keys when this binary targets [`FORK_REPO`].
pub(crate) fn verify_keys() -> Option<&'static [&'static str]> {
    is_fork_build().then_some(&FORK_KEYS)
}

/// Whether a SemVer pre-release first identifier marks a fork Stable release.
pub(crate) fn is_fork_prerelease(tag: &str) -> bool {
    tag == FORK_PRE_TAG
}

/// Whether `version` uses the fork release format (`X.Y.Z-my.<digits>`).
pub(crate) fn is_fork_version(version: &str) -> bool {
    version.split_once('-').is_some_and(|(_, pre)| {
        pre.strip_prefix("my.")
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    })
}

/// Key for `whats_new::since`: treats `X.Y.Z-my.N` as already including upstream `X.Y.Z` so
/// updating `0.14.1-my.3 -> 0.14.1-my.4` does not repeat upstream `0.14.1` notes.
pub(crate) fn whats_new_key(version: &str) -> Option<((u64, u64, u64), bool)> {
    let (core, stable) = notes::triple(version)?;
    Some((core, stable || is_fork_version(version)))
}

/// Compares `current < seen` when either version is a fork release (`X.Y.Z-my.N`).
pub(crate) fn is_fork_downgrade(seen: &str, current: &str) -> Option<bool> {
    if !is_fork_version(seen) && !is_fork_version(current) {
        return None;
    }
    let prev = crate::update::Version::parse(seen)?;
    let now = crate::update::Version::parse(current)?;
    Some(now < prev)
}

/// Embedded release notes for fork builds (`X.Y.Z-my.N`), shown in What's new.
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
    use crate::update::{Version, ahead_of_stable, pick};
    use crate::update_sig::{SigError, tests::TestKey, verify_with};
    use crate::whats_new::{self, Startup};

    #[test]
    fn fork_public_key_is_valid() {
        assert!(minisign_verify::PublicKey::from_base64(FORK_PUBLIC_KEY).is_ok());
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
        let built = this_build_notes("0.14.1-my.4").expect("fork build should have notes");
        assert_eq!(built.version, "0.14.1-my.4");
        assert!(!built.blocks.is_empty());
        assert!(this_build_notes("0.14.1").is_none());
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
