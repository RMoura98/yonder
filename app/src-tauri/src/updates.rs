//! Checks GitHub Releases for a newer version. Nothing but the request itself is
//! sent (GitHub sees an IP address and a "Yonder/<version>" user agent).

use serde::Serialize;
use std::time::Duration;

const LATEST_URL: &str = "https://api.github.com/repos/RMoura98/yonder/releases/latest";

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct UpdateInfo {
    /// e.g. "1.1.0"
    pub version: String,
    /// Release page with the installers and notes.
    pub url: String,
    /// Yonder can download and install it itself (see [`install_kind`]).
    pub in_app: bool,
    /// The package manager's update command when one owns this install.
    pub command: Option<String>,
}

/// How this copy was installed, as far as updating goes: `(in_app, command)`.
/// In-app updates only replace what Yonder's own installer, .dmg or AppImage put
/// there; a package manager's install is left to it (Homebrew, Scoop, Flatpak get
/// their command; apt, AUR, .deb/.rpm, the MSI and the portable zip get the release page).
pub fn install_kind() -> (bool, Option<String>) {
    let exe = std::env::current_exe().unwrap_or_default();
    let uninstaller = exe.parent().map_or(false, |d| d.join("uninstall.exe").exists());
    let caskroom = ["/opt/homebrew/Caskroom/yonder", "/usr/local/Caskroom/yonder"]
        .iter()
        .any(|p| std::path::Path::new(p).exists());
    classify(
        std::env::consts::OS,
        &exe.to_string_lossy(),
        uninstaller,
        caskroom,
        std::env::var_os("APPIMAGE").is_some(),
        std::env::var_os("FLATPAK_ID").is_some(),
    )
}

fn classify(os: &str, exe: &str, uninstaller: bool, caskroom: bool, appimage: bool, flatpak: bool) -> (bool, Option<String>) {
    let cmd = |c: &str| (false, Some(c.to_string()));
    match os {
        "windows" if exe.to_lowercase().contains("\\scoop\\") => cmd("scoop update yonder"),
        // NSIS leaves uninstall.exe beside yonder.exe; the MSI and the portable zip don't
        "windows" => (uninstaller, None),
        "macos" if caskroom => cmd("brew upgrade --cask yonder"),
        "macos" => (exe.contains(".app/Contents/MacOS/"), None),
        "linux" if flatpak => cmd("flatpak update io.github.rmoura98.yonder"),
        "linux" => (appimage, None),
        _ => (false, None),
    }
}

/// Parses "v1.2.3", "1.2.3" or "1.2" into comparable numbers; ignores pre-release suffixes.
fn parse(v: &str) -> Option<(u64, u64, u64)> {
    let core = v.trim().trim_start_matches(['v', 'V']).split(['-', '+']).next()?;
    let mut it = core.split('.').map(|p| p.parse::<u64>());
    let major = it.next()?.ok()?;
    let minor = it.next().unwrap_or(Ok(0)).ok()?;
    let patch = it.next().unwrap_or(Ok(0)).ok()?;
    Some((major, minor, patch))
}

pub fn is_newer(candidate: &str, current: &str) -> bool {
    match (parse(candidate), parse(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

/// Returns the latest release if it's newer than `current`.
pub fn fetch_latest(current: &str) -> Result<Option<UpdateInfo>, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(15))
        .user_agent(&format!("Yonder/{current}"))
        .build();
    let body = agent
        .get(LATEST_URL)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(404, _) => "No releases published yet.".to_string(),
            ureq::Error::Status(code, _) => format!("GitHub answered with HTTP {code}."),
            ureq::Error::Transport(_) => "Couldn't reach GitHub. Check your internet connection.".to_string(),
        })?
        .into_string()
        .map_err(|e| e.to_string())?;
    let json: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    if json["draft"].as_bool() == Some(true) || json["prerelease"].as_bool() == Some(true) {
        return Ok(None);
    }
    let tag = json["tag_name"].as_str().unwrap_or_default();
    let url = json["html_url"].as_str().unwrap_or_default();
    if tag.is_empty() || !is_newer(tag, current) {
        return Ok(None);
    }
    let (in_app, command) = install_kind();
    Ok(Some(UpdateInfo {
        version: tag.trim_start_matches(['v', 'V']).to_string(),
        url: url.to_string(),
        in_app,
        command,
    }))
}

#[cfg(test)]
mod tests {
    use super::{classify, is_newer};

    #[test]
    fn only_our_own_installs_update_in_app() {
        let win = "C:\\Users\\a\\AppData\\Local\\Yonder\\yonder.exe";
        assert_eq!(classify("windows", win, true, false, false, false), (true, None));
        // MSI or portable zip: no uninstall.exe beside it
        assert_eq!(classify("windows", win, false, false, false, false), (false, None));
        let scoop = "C:\\Users\\a\\scoop\\apps\\yonder\\current\\yonder.exe";
        assert_eq!(classify("windows", scoop, true, false, false, false).1.as_deref(), Some("scoop update yonder"));
        let mac = "/Applications/Yonder.app/Contents/MacOS/yonder";
        assert_eq!(classify("macos", mac, false, false, false, false), (true, None));
        assert_eq!(classify("macos", mac, false, true, false, false).1.as_deref(), Some("brew upgrade --cask yonder"));
        assert_eq!(classify("linux", "/tmp/.mount_x/usr/bin/yonder", false, false, true, false), (true, None));
        assert!(classify("linux", "/app/bin/yonder", false, false, false, true).1.unwrap().starts_with("flatpak update"));
        // .deb / .rpm / AUR
        assert_eq!(classify("linux", "/usr/bin/yonder", false, false, false, false), (false, None));
    }

    #[test]
    fn compares_versions_numerically() {
        assert!(is_newer("v1.1.0", "1.0.0"));
        assert!(is_newer("1.10.0", "1.9.3"));
        assert!(is_newer("2.0", "1.99.99"));
        assert!(!is_newer("v1.0.0", "1.0.0"));
        assert!(!is_newer("0.9.0", "1.0.0"));
        assert!(!is_newer("v1.1.0-beta.1", "1.1.0"));
        assert!(!is_newer("garbage", "1.0.0"));
    }
}
