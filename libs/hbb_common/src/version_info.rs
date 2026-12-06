//! MFDesk own update check: parses the public version JSON.
//!
//! The format is documented in `docs/更新检查说明.md`. The client only does a plain
//! GET on `VERSION_JSON_URL`: no body, no device fingerprint, no cookies.

use crate::{bail, ResultType};
// `serde_derive::Deserialize`, as in the rest of this crate: `serde::Deserialize` only re-exports
// the derive macro under `serde/derive`, which nothing enables here, so that spelling compiles in
// `cargo test -p hbb_common` (another test dependency turns the feature on) but not in the app.
use serde_derive::Deserialize;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// The single place that names the update endpoint.
pub const VERSION_JSON_URL: &str = "https://desk.1add2.com/version.json";

/// The `version` of the update currently offered by the client, `x.y.z`, or empty when there is
/// none. It is a peer of the client's pending download URL: both are written together by
/// `set_new_version` and the URL alone decides whether an update is offered.
static NEW_VERSION: OnceLock<Mutex<String>> = OnceLock::new();

fn new_version_cell() -> &'static Mutex<String> {
    NEW_VERSION.get_or_init(|| Mutex::new(String::new()))
}

/// Records `version` as the offered update together with its download `url`. An empty `url` means
/// no update is offered, and then the version is cleared as well, so the UI can never show a
/// version that has no download.
pub fn set_new_version(version: &str, url: &str) {
    let version = if url.is_empty() { "" } else { version };
    let mut cell = new_version_cell().lock().unwrap_or_else(|e| e.into_inner());
    *cell = version.to_owned();
}

/// The offered update's `version`, or `""` when there is none.
pub fn new_version() -> String {
    new_version_cell()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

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

    // `NEW_VERSION` is process-wide and tests run in parallel threads, so every test that touches
    // it holds one shared lock for its whole body; without that, one test's reset could land
    // between another's write and its read.
    static NEW_VERSION_TEST_LOCK: Mutex<()> = Mutex::new(());

    fn lock_new_version() -> std::sync::MutexGuard<'static, ()> {
        NEW_VERSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Parses `body`, resolves the link for `current` the way the client does, records it as the
    /// offered update and returns what the UI would read.
    fn offered_version(body: &str, current: &str) -> String {
        let info = parse_version_info(body.as_bytes()).unwrap();
        let url = update_target(&info, current, "windows-x86_64").unwrap_or_default();
        set_new_version(&info.version, &url);
        new_version()
    }

    #[test]
    fn new_version_is_the_version_field_not_the_file_name() {
        let _guard = lock_new_version();
        // A direct link ends in the file name; the UI must show the `version` field instead.
        assert_eq!(offered_version(&doc(""), "1.5.3"), "1.6.0");
    }

    #[test]
    fn new_version_keeps_v_prefix() {
        let _guard = lock_new_version();
        let v = doc("").replace("\"1.6.0\"", "\"v1.10.0\"");
        assert_eq!(offered_version(&v, "1.9.9"), "v1.10.0");
    }

    #[test]
    fn new_version_cleared_when_no_update() {
        let _guard = lock_new_version();
        set_new_version("1.6.0", "https://desk.1add2.com/dl/w.exe");
        // Up to date, or a newer local build: the version is cleared with the URL.
        assert_eq!(offered_version(&doc(""), "1.6.0"), "");
        assert_eq!(offered_version(&doc(""), "1.7.0"), "");
    }

    #[test]
    fn new_version_cleared_without_platform_link_or_page() {
        let _guard = lock_new_version();
        set_new_version("1.6.0", "https://desk.1add2.com/dl/w.exe");
        // This platform has neither a direct link nor a page: nothing is offered.
        let body = r#"{"version":"1.6.0","page":"","downloads":{}}"#;
        assert_eq!(offered_version(body, "1.5.3"), "");
    }

    #[test]
    fn new_version_cleared_without_a_url() {
        let _guard = lock_new_version();
        // A version is never shown without a download: an empty URL clears it regardless of the
        // version passed in.
        set_new_version("1.6.0", "https://desk.1add2.com/dl/w.exe");
        set_new_version("1.6.0", "");
        assert_eq!(new_version(), "");
    }

    #[test]
    fn rejects_missing_version_field() {
        // `version` is the only required field: a document without it is rejected whole, so no
        // update (and no displayed version) can come from it.
        let body = r#"{"notes":"n","page":"https://desk.1add2.com/download"}"#;
        assert!(parse_version_info(body.as_bytes()).is_err());
    }
}
