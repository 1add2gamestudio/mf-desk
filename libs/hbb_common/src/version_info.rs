//! MFDesk own update check: parses the public version JSON.
//!
//! The format is documented in `docs/更新检查说明.md`. The client only does a plain
//! GET on `VERSION_JSON_URL`: no body, no device fingerprint, no cookies.

use crate::{bail, ResultType};
use serde::Deserialize;
use std::collections::HashMap;

/// The single place that names the update endpoint.
pub const VERSION_JSON_URL: &str = "https://desk.1add2.com/version.json";

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct VersionInfo {
    /// Latest released version, `x.y.z`.
    pub version: String,
    /// Release notes, shown as plain text.
    #[serde(default)]
    pub notes: String,
    /// Fallback download page for platforms without a direct link.
    #[serde(default)]
    pub page: String,
    /// Direct download links keyed by `"{os}-{arch}"`, e.g. `windows-x86_64`.
    #[serde(default)]
    pub downloads: HashMap<String, String>,
}

/// `x.y.z` with ASCII digits only. Pre-release suffixes and a leading `+` are rejected.
pub fn parse_semver(v: &str) -> Option<(u64, u64, u64)> {
    let v = v.strip_prefix('v').unwrap_or(v);
    let mut parts = v.split('.');
    let major = parse_part(parts.next()?)?;
    let minor = parse_part(parts.next()?)?;
    let patch = parse_part(parts.next()?)?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

fn parse_part(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// Key used to look up this build's download link, e.g. `windows-x86_64`.
pub fn platform_key() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

/// Only HTTPS links on the product domain are accepted. A rejected link rejects the whole
/// document, so a half-valid file can never offer a foreign URL.
fn is_allowed_url(raw: &str) -> bool {
    let Ok(url) = url::Url::parse(raw) else {
        return false;
    };
    let Some(host) = url.host_str() else {
        return false;
    };
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && (host == "desk.1add2.com" || host.ends_with(".desk.1add2.com"))
}

pub fn parse_version_info(body: &[u8]) -> ResultType<VersionInfo> {
    let info: VersionInfo = serde_json::from_slice(body)?;
    if parse_semver(&info.version).is_none() {
        bail!("invalid version in version info: {}", info.version);
    }
    if !info.page.is_empty() && !is_allowed_url(&info.page) {
        bail!("disallowed page url in version info");
    }
    for url in info.downloads.values() {
        if !is_allowed_url(url) {
            bail!("disallowed download url in version info");
        }
    }
    Ok(info)
}

/// The link to offer when `info` is newer than `current` (both `x.y.z`).
/// Prefers this platform's direct link, then the page. `None` when the client is up to date,
/// the versions cannot be compared, or no link exists for this platform.
pub fn update_target(info: &VersionInfo, current: &str, platform: &str) -> Option<String> {
    let latest = parse_semver(&info.version)?;
    let now = parse_semver(current)?;
    if latest <= now {
        return None;
    }
    info.downloads
        .get(platform)
        .cloned()
        .or_else(|| (!info.page.is_empty()).then(|| info.page.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(extra: &str) -> String {
        format!(
            r#"{{"version":"1.6.0","notes":"n","page":"https://desk.1add2.com/download",
                "downloads":{{"windows-x86_64":"https://desk.1add2.com/dl/w.exe",
                "macos-aarch64":"https://desk.1add2.com/dl/m.dmg"}}{extra}}}"#
        )
    }

    #[test]
    fn semver_accepts_plain_and_v_prefixed() {
        assert_eq!(parse_semver("1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_semver("v10.0.12"), Some((10, 0, 12)));
    }

    #[test]
    fn semver_rejects_malformed() {
        for bad in ["", "1.2", "1.2.3.4", "+1.2.3", "1.2.x", "1.2.3-beta", "1..3", "-1.2.3"] {
            assert_eq!(parse_semver(bad), None, "{bad}");
        }
    }

    #[test]
    fn parses_valid_document() {
        let info = parse_version_info(doc("").as_bytes()).unwrap();
        assert_eq!(info.version, "1.6.0");
        assert_eq!(info.downloads.len(), 2);
    }

    #[test]
    fn ignores_unknown_fields() {
        assert!(parse_version_info(doc(r#","future":{"x":1}"#).as_bytes()).is_ok());
    }

    #[test]
    fn rejects_bad_version() {
        let body = r#"{"version":"latest"}"#;
        assert!(parse_version_info(body.as_bytes()).is_err());
    }

    #[test]
    fn rejects_non_https_or_foreign_host() {
        let http = r#"{"version":"1.6.0","downloads":{"x":"http://desk.1add2.com/a.exe"}}"#;
        assert!(parse_version_info(http.as_bytes()).is_err());
        let foreign = r#"{"version":"1.6.0","downloads":{"x":"https://api.rustdesk.com/a.exe"}}"#;
        assert!(parse_version_info(foreign.as_bytes()).is_err());
        let suffix = r#"{"version":"1.6.0","page":"https://desk.1add2.com.evil.test/"}"#;
        assert!(parse_version_info(suffix.as_bytes()).is_err());
        let creds = r#"{"version":"1.6.0","page":"https://u@desk.1add2.com/"}"#;
        assert!(parse_version_info(creds.as_bytes()).is_err());
    }

    #[test]
    fn rejects_malformed_or_empty_body() {
        assert!(parse_version_info(b"").is_err());
        assert!(parse_version_info(b"<html>502</html>").is_err());
        assert!(parse_version_info(b"{}").is_err());
    }

    #[test]
    fn update_target_compares_numerically() {
        let info = parse_version_info(doc("").as_bytes()).unwrap();
        // 1.10.0 is newer than 1.9.9 even though it is smaller as a string.
        let v110 = VersionInfo { version: "1.10.0".into(), ..info.clone() };
        assert!(update_target(&v110, "1.9.9", "windows-x86_64").is_some());
        assert_eq!(update_target(&info, "1.6.0", "windows-x86_64"), None);
        assert_eq!(update_target(&info, "1.6.1", "windows-x86_64"), None);
        assert_eq!(update_target(&info, "garbage", "windows-x86_64"), None);
    }

    #[test]
    fn update_target_prefers_platform_link_then_page() {
        let info = parse_version_info(doc("").as_bytes()).unwrap();
        assert_eq!(
            update_target(&info, "1.5.3", "windows-x86_64").as_deref(),
            Some("https://desk.1add2.com/dl/w.exe")
        );
        assert_eq!(
            update_target(&info, "1.5.3", "linux-x86_64").as_deref(),
            Some("https://desk.1add2.com/download")
        );
        let no_page = VersionInfo { page: String::new(), ..info };
        assert_eq!(update_target(&no_page, "1.5.3", "linux-x86_64"), None);
    }

    #[test]
    fn platform_key_has_os_and_arch() {
        let key = platform_key();
        assert!(key.contains('-'), "{key}");
    }
}
