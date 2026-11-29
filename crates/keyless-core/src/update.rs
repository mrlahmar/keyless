//! "Check for updates": reads GitHub's list of releases, picks the newest final release
//! newer than this one, and checks a downloaded installer against the release's
//! `SHA256SUMS.txt`. Nothing here goes online: the app fetches, this decides.
//!
//! Keyless only goes online when the user clicks "Check for updates" (and then "Update").

use std::cmp::Ordering;

use serde::Deserialize;
use sha2::{Digest, Sha256};

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

/// The checksum file published with every release.
pub const CHECKSUMS_FILE: &str = "SHA256SUMS.txt";

/// GitHub API address of the release list, newest first.
pub fn releases_api_url() -> String {
    format!(
        "{}/releases?per_page=30",
        REPOSITORY.replacen("https://github.com/", "https://api.github.com/repos/", 1)
    )
}

/// The releases page, for installs that update by hand.
pub fn releases_page_url() -> String {
    format!("{REPOSITORY}/releases/latest")
}

/// File name of the Windows installer of `version`.
pub fn installer_name(version: &str) -> String {
    format!("Keyless-Setup-{version}-x64.exe")
}

/// Downloads come only from this project's GitHub releases.
pub fn is_trusted_download(url: &str) -> bool {
    url.starts_with(&format!("{REPOSITORY}/releases/download/"))
}

/// A newer release than the running one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    /// The newest version, such as "0.3.0".
    pub version: String,
    /// What changed, as plain text: every version newer than the running one, newest first.
    pub notes: String,
    /// Its page on GitHub.
    pub page: String,
    /// Download address of its Windows installer, if it has one.
    pub installer: Option<String>,
    /// Download address of its `SHA256SUMS.txt`, if it has one.
    pub checksums: Option<String>,
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    assets: Vec<ApiAsset>,
}

#[derive(Deserialize)]
struct ApiAsset {
    name: String,
    browser_download_url: String,
}

/// Reads GitHub's release list (`releases_api_url`) and returns the update from `current`,
/// if there is one. Drafts and pre-releases are never offered.
pub fn find_update(json: &str, current: &str) -> Result<Option<Update>, String> {
    let releases: Vec<ApiRelease> = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let current = Version::parse(current).ok_or("unreadable current version")?;
    let mut newer: Vec<(Version, ApiRelease)> = releases
        .into_iter()
        .filter(|r| !r.draft && !r.prerelease)
        .filter_map(|r| Version::parse(&r.tag_name).map(|v| (v, r)))
        .filter(|(v, _)| v.pre.is_empty() && *v > current)
        .collect();
    newer.sort_by(|a, b| b.0.cmp(&a.0));
    let Some((latest, release)) = newer.first() else { return Ok(None) };

    let version = latest.text.clone();
    let asset = |name: &str| {
        release
            .assets
            .iter()
            .find(|a| a.name == name && is_trusted_download(&a.browser_download_url))
            .map(|a| a.browser_download_url.clone())
    };
    let notes = newer
        .iter()
        .map(|(v, r)| format!("{}\n{}", v.text, notes_text(r.body.as_deref().unwrap_or_default())))
        .collect::<Vec<_>>()
        .join("\n\n");
    Ok(Some(Update {
        installer: asset(&installer_name(&version)),
        checksums: asset(CHECKSUMS_FILE),
        page: if release.html_url.is_empty() { releases_page_url() } else { release.html_url.clone() },
        notes,
        version,
    }))
}

/// The SHA-256 that `SHA256SUMS.txt` lists for `file`, in lowercase hex.
pub fn expected_sha256(checksums: &str, file: &str) -> Option<String> {
    checksums.lines().find_map(|line| {
        let (hash, name) = line.trim().split_once(char::is_whitespace)?;
        let name = name.trim_start().trim_start_matches('*');
        (name == file && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
            .then(|| hash.to_ascii_lowercase())
    })
}

/// True when `data` has the SHA-256 that `checksums` lists for `file`.
pub fn matches_checksum(data: &[u8], checksums: &str, file: &str) -> bool {
    expected_sha256(checksums, file).is_some_and(|expected| sha256_hex(data) == expected)
}

pub fn sha256_hex(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

/// Release notes (the CHANGELOG.md section) as plain text: headings and bullets kept,
/// Markdown marks and the signing policy footer removed.
fn notes_text(body: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut after_heading = false;
    for raw in body.lines() {
        let line = raw.trim_end();
        if line.trim() == "---" {
            break;
        }
        if line.is_empty() && after_heading {
            // Keeps a heading next to its first item.
            continue;
        }
        let heading = line.strip_prefix("### ").or_else(|| line.strip_prefix("## "));
        after_heading = heading.is_some();
        if let Some(heading) = heading {
            lines.push(plain(heading));
        } else if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            lines.push(format!("• {}", plain(item)));
        } else if line.starts_with("  ") && lines.last().is_some_and(|l| !l.is_empty()) {
            // The wrapped rest of a bullet.
            let last = lines.last_mut().expect("checked");
            last.push(' ');
            last.push_str(&plain(line.trim()));
        } else if line.is_empty() {
            if lines.last().is_some_and(|l| !l.is_empty()) {
                lines.push(String::new());
            }
        } else {
            lines.push(plain(line));
        }
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines.join("\n")
}

/// Removes Markdown code marks, bold and link targets.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if rest.starts_with("**") {
            rest = &rest[2..];
        } else if c == '`' {
            rest = &rest[1..];
        } else if c == '['
            && let Some(close) = rest.find("](")
            && let Some(end) = rest[close..].find(')')
        {
            out.push_str(&rest[1..close]);
            rest = &rest[close + end + 1..];
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// A version such as "0.2.1" or "v1.0.0-rc.2".
#[derive(Clone, Debug, PartialEq, Eq)]
struct Version {
    numbers: [u64; 3],
    /// Pre-release parts ("rc", "2"); empty for a final release.
    pre: Vec<String>,
    /// As written, without a leading "v".
    text: String,
}

impl Version {
    fn parse(text: &str) -> Option<Self> {
        let text = text.trim().trim_start_matches('v');
        let (core, pre) = match text.split_once('-') {
            Some((core, pre)) => (core, pre.split('.').map(str::to_owned).collect()),
            None => (text, Vec::new()),
        };
        let mut parts = core.split('.').map(|p| p.parse::<u64>().ok());
        let numbers = [parts.next()??, parts.next()??, parts.next()??];
        if parts.next().is_some() {
            return None;
        }
        Some(Self { numbers, pre, text: text.to_owned() })
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.numbers.cmp(&other.numbers).then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => {
                for (a, b) in self.pre.iter().zip(&other.pre) {
                    let order = match (a.parse::<u64>(), b.parse::<u64>()) {
                        (Ok(a), Ok(b)) => a.cmp(&b),
                        (Ok(_), Err(_)) => Ordering::Less,
                        (Err(_), Ok(_)) => Ordering::Greater,
                        (Err(_), Err(_)) => a.cmp(b),
                    };
                    if order != Ordering::Equal {
                        return order;
                    }
                }
                self.pre.len().cmp(&other.pre.len())
            }
        })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    #[test]
    fn versions_compare() {
        assert!(v("0.2.1") > v("0.2.0"));
        assert!(v("0.10.0") > v("0.9.9"));
        assert!(v("1.0.0") > v("1.0.0-rc.2"));
        assert!(v("1.0.0-rc.10") > v("1.0.0-rc.2"));
        assert!(v("1.0.0-rc.1") > v("1.0.0-beta.3"));
        assert_eq!(v("v0.2.1").cmp(&v("0.2.1")), Ordering::Equal);
        assert!(Version::parse("0.2").is_none());
        assert!(Version::parse("0.2.1.4").is_none());
        assert!(Version::parse("latest").is_none());
    }

    fn release(tag: &str, prerelease: bool, body: &str) -> String {
        let version = tag.trim_start_matches('v');
        format!(
            r#"{{"tag_name":"{tag}","draft":false,"prerelease":{prerelease},"body":{body:?},
            "html_url":"{REPOSITORY}/releases/tag/{tag}","assets":[
            {{"name":"Keyless-Setup-{version}-x64.exe","browser_download_url":"{REPOSITORY}/releases/download/{tag}/Keyless-Setup-{version}-x64.exe"}},
            {{"name":"SHA256SUMS.txt","browser_download_url":"{REPOSITORY}/releases/download/{tag}/SHA256SUMS.txt"}}]}}"#
        )
    }

    fn list(releases: &[String]) -> String {
        format!("[{}]", releases.join(","))
    }

    #[test]
    fn finds_the_newest_final_release() {
        let json = list(&[
            release("v0.4.0-rc.1", true, "### Added\n\n- Test only."),
            release("v0.3.0", false, "### Added\n\n- Updates.\n\n---\nCode signing policy: x"),
            release("v0.2.2", false, "### Fixed\n\n- A crash."),
            release("v0.2.1", false, "### Changed\n\n- Old."),
        ]);
        let update = find_update(&json, "0.2.1").unwrap().unwrap();
        assert_eq!(update.version, "0.3.0");
        assert_eq!(update.notes, "0.3.0\nAdded\n• Updates.\n\n0.2.2\nFixed\n• A crash.");
        assert_eq!(
            update.installer.unwrap(),
            format!("{REPOSITORY}/releases/download/v0.3.0/Keyless-Setup-0.3.0-x64.exe")
        );
        assert!(update.checksums.unwrap().ends_with("/v0.3.0/SHA256SUMS.txt"));
        assert!(update.page.ends_with("/releases/tag/v0.3.0"));
    }

    #[test]
    fn no_update_when_current_is_newest() {
        let json = list(&[release("v0.3.0-rc.1", true, ""), release("v0.2.1", false, "")]);
        assert_eq!(find_update(&json, "0.2.1").unwrap(), None);
        assert_eq!(find_update(&json, "0.3.0").unwrap(), None);
        // A pre-release build is offered the final release it leads to.
        let json = list(&[release("v0.3.0", false, "")]);
        assert!(find_update(&json, "0.3.0-rc.1").unwrap().is_some());
        assert!(find_update("not json", "0.2.1").is_err());
    }

    #[test]
    fn ignores_downloads_from_elsewhere() {
        let json = r#"[{"tag_name":"v9.0.0","assets":[
            {"name":"Keyless-Setup-9.0.0-x64.exe","browser_download_url":"https://example.com/Keyless-Setup-9.0.0-x64.exe"}]}]"#;
        let update = find_update(json, "0.2.1").unwrap().unwrap();
        assert_eq!(update.installer, None);
        assert_eq!(update.checksums, None);
        assert_eq!(update.page, releases_page_url());
    }

    #[test]
    fn notes_become_plain_text() {
        let body = "### Added\r\n\r\n- Linux support: a `.deb` and an **AppImage**. See\r\n  [docs/LINUX.md](docs/LINUX.md).\r\n- Two.\r\n\r\n---\r\nCode signing policy: link";
        assert_eq!(
            notes_text(body),
            "Added\n• Linux support: a .deb and an AppImage. See docs/LINUX.md.\n• Two."
        );
        assert_eq!(notes_text(""), "");
    }

    #[test]
    fn checksums() {
        let data = b"installer bytes";
        let hash = sha256_hex(data);
        let sums = format!(
            "{}  Keyless-0.3.0-x64-portable.zip\n{hash}  Keyless-Setup-0.3.0-x64.exe\n",
            "0".repeat(64)
        );
        assert_eq!(expected_sha256(&sums, "Keyless-Setup-0.3.0-x64.exe"), Some(hash.clone()));
        assert!(matches_checksum(data, &sums, "Keyless-Setup-0.3.0-x64.exe"));
        assert!(!matches_checksum(b"other bytes", &sums, "Keyless-Setup-0.3.0-x64.exe"));
        assert!(!matches_checksum(data, &sums, "missing.exe"));
        // `sha256sum` writes "*name" for binary mode.
        assert!(matches_checksum(data, &format!("{}  *x.exe", hash.to_uppercase()), "x.exe"));
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }
}
