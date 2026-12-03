//! Check GitHub for a newer release of the launcher itself.

use crate::CoreError;
use koko_download::Downloader;

const LATEST: &str = "https://api.github.com/repos/74mdi/koko-launcher/releases/latest";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag: String,
    pub url: String,
    /// True when the release tag is a higher version than `current`.
    pub newer: bool,
}

/// Parse `v0.1.2` or `0.1.2` into comparable parts. Extra parts are ignored.
pub fn version_parts(s: &str) -> Option<(u64, u64, u64)> {
    let s = s.trim().trim_start_matches('v');
    let mut it = s.split('.');
    let a = it.next()?.parse().ok()?;
    let b = it.next().unwrap_or("0").parse().ok()?;
    let c = it.next().unwrap_or("0").parse().ok()?;
    Some((a, b, c))
}

pub async fn check(dl: &Downloader, current: &str) -> Result<ReleaseInfo, CoreError> {
    let body = dl
        .get_text(LATEST)
        .await
        .map_err(|e| CoreError::Invalid(format!("update check failed: {e}")))?;
    let v: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| CoreError::Invalid(e.to_string()))?;
    let tag = v["tag_name"]
        .as_str()
        .ok_or_else(|| CoreError::Invalid("release has no tag_name".into()))?
        .to_string();
    let url = v["html_url"].as_str().unwrap_or_default().to_string();
    let newer = match (version_parts(&tag), version_parts(current)) {
        (Some(new), Some(cur)) => new > cur,
        _ => false,
    };
    Ok(ReleaseInfo { tag, url, newer })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_compare() {
        assert_eq!(version_parts("v0.1.2"), Some((0, 1, 2)));
        assert_eq!(version_parts("0.1"), Some((0, 1, 0)));
        assert!(version_parts("v0.2.0") > version_parts("0.1.9"));
        assert_eq!(version_parts("nope"), None);
    }
}
