//! FORK(updater): signed auto-updates from the fork repository (`thanhson251189/my-Arke`).
//!
//! When built with `ARKE_RELEASES_REPO=thanhson251189/my-Arke`, update signatures are checked
//! against [`FORK_PUBLIC_KEY`] instead of upstream's built-in key, and releases tagged
//! `<base>-my.<N>` are treated as `Channel::Stable` so users on the default Stable channel receive
//! fork updates automatically.

use crate::settings::SettingsStore;

/// GitHub repository hosting signed My Arke releases.
pub(crate) const FORK_REPO: &str = "thanhson251189/my-Arke";
/// Minisign public key matching the `MINISIGN_SECRET_KEY` secret in `thanhson251189/my-Arke`.
pub(crate) const FORK_PUBLIC_KEY: &str = "RWTz9bJOMACj7lkl8nFu8nPphoFWAxhXRDvrfiesBPm9bF9l9nQnCnlj";
/// Pre-release label identifying fork releases (`0.14.1-my.3`) on the Stable channel.
pub(crate) const FORK_PRE_TAG: &str = "my";

const FORK_KEYS: [&str; 1] = [FORK_PUBLIC_KEY];

/// Whether this binary targets the fork release repository.
pub(crate) fn is_fork_build() -> bool {
    crate::build_info::RELEASES_REPO == FORK_REPO
}

/// Whether the fork update check switch in Settings › About is on.
pub(crate) fn enabled(cx: &gpui::App) -> bool {
    SettingsStore::try_global(cx).is_some_and(|s| s.read(cx).settings.fork_updater)
}

/// Whether update checks are allowed under the fork toggle (always true for non-fork builds).
pub(crate) fn source_allowed(cx: &gpui::App) -> bool {
    !is_fork_build() || enabled(cx)
}

/// Whether this build has an active release source after honoring the fork toggle.
pub(crate) fn has_source(cx: &gpui::App) -> bool {
    !crate::build_info::RELEASES_REPO.is_empty() && source_allowed(cx)
}

/// Returns the fork's signing keys when this binary targets [`FORK_REPO`].
pub(crate) fn verify_keys() -> Option<&'static [&'static str]> {
    is_fork_build().then_some(&FORK_KEYS)
}

/// Whether a SemVer pre-release first identifier marks a fork Stable release.
pub(crate) fn is_fork_prerelease(tag: &str) -> bool {
    tag == FORK_PRE_TAG
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build_info::Channel;
    use crate::update::{Version, ahead_of_stable, pick};
    use crate::update_sig::{SigError, tests::TestKey, verify_with};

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
