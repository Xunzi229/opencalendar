use crate::service::{client, save};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::{env, fs, path::Path, sync::LazyLock, time::Duration};

pub const RELEASES: &str = "https://github.com/Xunzi229/opencalendar/releases";
const LATEST_API: &str = "https://api.github.com/repos/Xunzi229/opencalendar/releases/latest";

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    pub date: String,
    pub latest: String,
    pub available: bool,
    pub failed: bool,
    pub release_url: String,
    pub download_url: String,
}

#[derive(Serialize, Deserialize)]
struct Check {
    date: NaiveDate,
    latest: String,
    failed: bool,
}

pub fn version() -> &'static str {
    static PACKAGE: LazyLock<serde_json::Value> =
        LazyLock::new(|| serde_json::from_str(include_str!("../../../package.json")).unwrap());
    PACKAGE["version"].as_str().unwrap()
}

pub fn read(dir: &Path) -> Update {
    let Some(saved) = fs::read(dir.join("update.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Check>(&bytes).ok())
    else {
        return Update::default();
    };
    // 更新应用或更换架构后，重新计算可用状态与安装包地址。
    Update {
        date: saved.date.to_string(),
        failed: saved.failed,
        ..release(&saved.latest).unwrap_or_default()
    }
}

pub fn check(dir: &Path, today: NaiveDate, manual: bool) -> Update {
    check_with(dir, today, manual, latest_tag)
}

fn check_with(
    dir: &Path,
    today: NaiveDate,
    manual: bool,
    fetch: impl FnOnce() -> Option<String>,
) -> Update {
    let saved = read(dir);
    let date = today.to_string();
    if !manual && saved.date == date {
        return saved;
    }

    let mut result = fetch()
        .and_then(|tag| release(tag.strip_prefix('v')?))
        .unwrap_or(Update {
            failed: true,
            ..saved
        });
    result.date = date;
    let _ = save(
        &dir.join("update.json"),
        &Check {
            date: today,
            latest: result.latest.clone(),
            failed: result.failed,
        },
    );
    result
}

fn latest_tag() -> Option<String> {
    let http = client().ok()?;
    if let Ok(response) = http
        .head(format!("{RELEASES}/latest"))
        .timeout(Duration::from_secs(8))
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
    {
        if let Some(tag) = response
            .url()
            .as_str()
            .strip_prefix(&format!("{RELEASES}/tag/"))
        {
            return Some(tag.to_owned());
        }
    }

    #[derive(Deserialize)]
    struct Release {
        tag_name: String,
        draft: bool,
        prerelease: bool,
    }
    let release: Release = http
        .get(LATEST_API)
        .timeout(Duration::from_secs(10))
        .send()
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .ok()?;
    (!release.draft && !release.prerelease).then_some(release.tag_name)
}

fn release(latest: &str) -> Option<Update> {
    let available = is_newer(version(), numbers(latest)?)?;
    let release_url = format!("{RELEASES}/tag/v{latest}");
    let download_url = installer(package_type(), env::consts::ARCH)
        .map(|suffix| format!("{RELEASES}/download/v{latest}/Calendar_{latest}_{suffix}"))
        .unwrap_or_else(|| release_url.clone());
    Some(Update {
        latest: latest.to_owned(),
        available,
        release_url,
        download_url,
        ..Update::default()
    })
}

fn package_type() -> &'static str {
    match env::consts::OS {
        "linux" if env::var_os("APPIMAGE").is_some() => "appimage",
        "linux" if Path::new("/usr/bin/dpkg").exists() => "deb",
        "linux" if Path::new("/usr/bin/rpm").exists() => "rpm",
        "linux" => "appimage",
        os => os,
    }
}

fn installer(package: &str, arch: &str) -> Option<&'static str> {
    Some(match (package, arch) {
        ("windows", "x86_64") => "Windows_x64.exe",
        ("windows", "aarch64") => "Windows_arm64.exe",
        ("macos", "x86_64") => "macOS_x64.dmg",
        ("macos", "aarch64") => "macOS_aarch64.dmg",
        ("deb", "x86_64") => "Linux_amd64.deb",
        ("deb", "aarch64") => "Linux_arm64.deb",
        ("rpm", "x86_64") => "Linux_x86_64.rpm",
        ("rpm", "aarch64") => "Linux_aarch64.rpm",
        ("appimage", "x86_64") => "Linux_amd64.AppImage",
        ("appimage", "aarch64") => "Linux_aarch64.AppImage",
        _ => return None,
    })
}

pub fn newer_release(current: &str, tag: &str) -> Option<String> {
    is_newer(current, numbers(tag.strip_prefix('v')?)?)?.then(|| format!("{RELEASES}/tag/{tag}"))
}

fn is_newer(current: &str, latest: [u32; 3]) -> Option<bool> {
    let (base, preview) = current
        .split_once('-')
        .map_or((current, false), |(base, _)| (base, true));
    let installed = numbers(base)?;
    Some(latest > installed || (latest == installed && preview))
}

fn numbers(text: &str) -> Option<[u32; 3]> {
    let mut parts = text.split('.');
    let mut values = [0; 3];
    for n in &mut values {
        let part = parts.next()?;
        if !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *n = part.parse().ok()?;
    }
    parts.next().is_none().then_some(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_last_release_offline_and_skips_automatic_rechecks() {
        let dir = env::temp_dir().join(format!("opencalendar-update-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let today: NaiveDate = "2026-12-31".parse().unwrap();
        let first = check_with(&dir, today, true, || Some("v99.2.10".into()));
        assert_eq!(first.release_url, format!("{RELEASES}/tag/v99.2.10"));
        assert!(first.available && !first.failed);
        assert_eq!(
            check_with(&dir, today, false, || panic!()).latest,
            "99.2.10"
        );
        let tomorrow = today.succ_opt().unwrap();
        let offline = check_with(&dir, tomorrow, false, || None);
        assert!(offline.failed && offline.available);
        assert_eq!(offline.download_url, first.download_url);
        for tag in ["0.2.11", "v0.2.11-beta", "v0.2.11/test", "v0..2"] {
            let invalid = check_with(&dir, tomorrow, true, || Some(tag.into()));
            assert!(invalid.failed);
            assert_eq!(read(&dir).latest, "99.2.10");
        }
        let retried = check_with(&dir, tomorrow, true, || Some("v99.2.11".into()));
        assert!(!retried.failed);
        assert_eq!(read(&dir).latest, "99.2.11");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn matches_published_desktop_packages() {
        for (os, arch, file) in [
            ("windows", "aarch64", "Windows_arm64.exe"),
            ("macos", "x86_64", "macOS_x64.dmg"),
            ("deb", "aarch64", "Linux_arm64.deb"),
            ("rpm", "x86_64", "Linux_x86_64.rpm"),
            ("appimage", "aarch64", "Linux_aarch64.AppImage"),
        ] {
            assert_eq!(installer(os, arch), Some(file));
        }
        assert_eq!(installer("linux", "arm"), None);
    }
}
