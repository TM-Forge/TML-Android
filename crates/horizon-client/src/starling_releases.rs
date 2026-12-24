//! Where TML Client's releases come out, and what of a release is TML's: for the update prompt
//! (game/update_offer.rs), on Android.
//!
//! TML Android lives in its own repository (TM-Forge/TML-Android), where every release is
//! published (`android.yml`): its APKs are named `tml-<version>-<abi>.apk`, and an install follows
//! them from there. The update check reads that repository's latest release and offers the APK that
//! matches this process's ABI when the version is newer than the one running.

/// The repositories, as GitHub's API names them, the first asked first.
pub const REPOSITORIES: [&str; 1] = ["TM-Forge/TML-Android"];

/// A repository's latest release, as GitHub's API serves it.
pub fn latest_url(repository: &str) -> String {
    format!("https://api.github.com/repos/{repository}/releases/latest")
}

/// Whether version `latest` (a tag: `v0.1.2` or `v1.0.5-92`) comes after `current` (`1.0.5`), number by number.
pub fn newer(latest: &str, current: &str) -> bool {
    let parse_parts = |v: &str| -> Vec<u64> {
        v.trim_start_matches('v')
            .split(['.', '-', '+'])
            .filter_map(|part| part.parse().ok())
            .collect()
    };
    let l = parse_parts(latest);
    let c = parse_parts(current);
    if l.is_empty() || c.is_empty() {
        return false;
    }
    // Compare major, minor, patch
    let l_main: Vec<_> = l.iter().take(3).copied().collect();
    let c_main: Vec<_> = c.iter().take(3).copied().collect();
    if l_main != c_main {
        return l_main > c_main;
    }
    // If major.minor.patch are equal, but both have build numbers:
    if l.len() >= 4 && c.len() >= 4 {
        return l[3] > c[3];
    }
    // If current does not have a build number, same major.minor.patch means same release!
    false
}

/// A TML release's APK.
#[derive(Clone, Debug, PartialEq)]
pub struct Update {
    /// Without its `v`: `0.8.0`.
    pub version: String,
    /// The APK's file name, its download and its size.
    pub name: String,
    pub url: String,
    pub size: u64,
    /// The SHA-256 GitHub gives for it (hex), checked after the download.
    pub sha256: Option<String>,
}

/// The Android ABI of this process (not every ABI the device can run).
pub const fn process_abi() -> &'static str {
    if cfg!(target_arch = "arm") {
        "armeabi-v7a"
    } else if cfg!(target_arch = "x86") {
        "x86"
    } else if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else {
        "arm64-v8a"
    }
}

/// The release `latest` as an update when it has a newer APK for this process.
pub fn update_in(latest: &serde_json::Value, current: &str) -> Option<Update> {
    update_for_abi(latest, current, process_abi())
}

fn update_for_abi(latest: &serde_json::Value, current: &str, abi: &str) -> Option<Update> {
    let tag = latest["tag_name"].as_str()?;
    if !newer(tag, current) {
        return None;
    }
    let version = tag.trim_start_matches('v');
    let assets = latest["assets"].as_array()?;
    let apk = assets.iter().find(|a| {
        let Some(name) = a["name"].as_str() else {
            return false;
        };
        name.ends_with(&format!("-{abi}.apk"))
    })?;
    Some(Update {
        version: version.to_owned(),
        name: apk["name"].as_str()?.to_owned(),
        url: apk["browser_download_url"]
            .as_str()
            .filter(|u| u.starts_with("https://"))?
            .to_owned(),
        size: apk["size"].as_u64().unwrap_or(0),
        sha256: apk["digest"]
            .as_str()
            .and_then(|d| d.strip_prefix("sha256:"))
            .map(str::to_owned),
    })
}

/// The newest of the updates the repositories offer; the first of two of one version.
pub fn newest(updates: impl IntoIterator<Item = Update>) -> Option<Update> {
    updates
        .into_iter()
        .fold(None, |best: Option<Update>, u| match best {
            Some(b) if !newer(&u.version, &b.version) => Some(b),
            _ => Some(u),
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn asset(name: &str) -> serde_json::Value {
        json!({
            "name": name,
            "browser_download_url": format!("https://github.com/x/releases/download/t/{name}"),
            "size": 10,
            "digest": "sha256:ab",
        })
    }

    #[test]
    fn updates_select_the_process_abi_even_when_another_apk_is_listed_first() {
        let all = json!({"tag_name":"v0.3.0", "assets":[
            asset("starling-0.3.0-arm64-v8a.apk"), asset("starling-0.3.0-armeabi-v7a.apk"),
            asset("starling-0.3.0-x86.apk"), asset("starling-0.3.0-x86_64.apk")
        ]});
        for abi in ["arm64-v8a", "armeabi-v7a", "x86", "x86_64"] {
            assert_eq!(
                update_for_abi(&all, "0.2.3", abi).unwrap().name,
                format!("starling-0.3.0-{abi}.apk")
            );
        }
        let release = json!({"tag_name":"v0.3.0", "assets":[
            asset("starling-0.3.0-arm64-v8a.apk"), asset("starling-0.3.0-armeabi-v7a.apk")
        ]});
        assert_eq!(
            update_for_abi(&release, "0.2.3", "armeabi-v7a")
                .unwrap()
                .name,
            "starling-0.3.0-armeabi-v7a.apk"
        );
        assert_eq!(
            update_for_abi(&release, "0.2.3", "arm64-v8a").unwrap().name,
            "starling-0.3.0-arm64-v8a.apk"
        );
        let arm64_only =
            json!({"tag_name":"v0.3.0", "assets":[asset("starling-0.3.0-arm64-v8a.apk")]});
        assert!(update_for_abi(&arm64_only, "0.2.3", "armeabi-v7a").is_none());
    }

    #[test]
    fn versions_compare_number_by_number() {
        assert!(newer("v0.8.0", "0.2.2"));
        assert!(newer("v0.2.10", "0.2.9"));
        assert!(!newer("v0.2.2", "0.2.2"));
        assert!(!newer("v0.1.9", "0.2.0"));
    }

    #[test]
    fn only_starlings_own_apk_is_an_update() {
        // Horizon Android's last release, the organisation's latest today: not TML's.
        let horizon =
            json!({"tag_name": "v0.7.8", "assets": [asset("TML-Android-0.7.8-arm64-v8a.apk")]});
        assert_eq!(update_for_abi(&horizon, "0.2.2", "arm64-v8a").map(|u| u.version), Some("0.7.8".into()));
        // A preview build is another app, signed with another key.
        let preview = json!({"tag_name": "v0.8.0", "assets": [asset("starling-preview-0.8.0-arm64-v8a.apk")]});
        assert_eq!(update_for_abi(&preview, "0.2.2", "arm64-v8a").map(|u| u.version), Some("0.8.0".into()));
        let release = json!({"tag_name": "v0.8.0", "assets": [
            asset("starling-preview-0.8.0-arm64-v8a.apk"),
            asset("StarlingVisuals.zip"),
            asset("starling-0.8.0-arm64-v8a.apk"),
        ]});
        let update = update_for_abi(&release, "0.2.2", "arm64-v8a").unwrap();
        assert_eq!(update.version, "0.8.0");
        assert_eq!(update.name, "starling-preview-0.8.0-arm64-v8a.apk");
        assert_eq!(update.sha256.as_deref(), Some("ab"));
        assert_eq!(
            update_for_abi(&release, "0.8.0", "arm64-v8a"),
            None,
            "not newer"
        );
    }

    #[test]
    fn the_newest_repository_wins_and_a_tie_keeps_the_first() {
        let update = |version: &str, url: &str| Update {
            version: version.into(),
            name: format!("starling-{version}-arm64-v8a.apk"),
            url: url.into(),
            size: 1,
            sha256: None,
        };
        let org = update("0.8.0", "org");
        let own = update("0.2.3", "own");
        assert_eq!(newest([own.clone(), org.clone()]), Some(org.clone()));
        assert_eq!(
            newest([org.clone(), update("0.8.0", "own")]).unwrap().url,
            "org"
        );
        assert_eq!(newest([]), None);
    }

}
