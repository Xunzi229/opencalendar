use std::{env, path::Path, process::Command, time::Duration};
use tauri::utils::{config::BundleType, platform::bundle_type};

const RELEASES: &str = "https://github.com/Xunzi229/opencalendar/releases";

#[tauri::command]
pub async fn latest_release_tag() -> Result<String, String> {
  // GitHub 将 latest 重定向到正式版标签。只取响应头，避免下载整个页面。
  let response = reqwest::Client::new()
    .head(format!("{RELEASES}/latest"))
    .timeout(Duration::from_secs(8))
    .send().await
    .and_then(reqwest::Response::error_for_status)
    .map_err(|err| err.to_string())?;
  response.url().as_str().strip_prefix(&format!("{RELEASES}/tag/"))
    .map(str::to_owned)
    .ok_or_else(|| "无法确定正式版标签".to_string())
}

#[tauri::command(async)]
pub fn open_update(version: String, download: bool) -> Result<(), String> {
  let url = release_url(&version, download, package_type(), env::consts::ARCH)?;
  #[cfg(target_os = "windows")]
  let mut command = {
    use std::os::windows::process::CommandExt;
    let mut command = Command::new("rundll32.exe");
    command.arg("url.dll,FileProtocolHandler").creation_flags(0x08000000);
    command
  };
  #[cfg(target_os = "macos")]
  let mut command = Command::new("open");
  #[cfg(target_os = "linux")]
  let mut command = Command::new("xdg-open");

  match command.arg(url).status() {
    Ok(status) if status.success() => Ok(()),
    _ => Err("无法打开默认浏览器".into()),
  }
}

fn package_type() -> &'static str {
  match env::consts::OS {
    "windows" => windows_package_type(bundle_type()),
    "linux" if env::var_os("APPIMAGE").is_some() => "appimage",
    "linux" if Path::new("/usr/bin/dpkg").exists() => "deb",
    "linux" if Path::new("/usr/bin/rpm").exists() => "rpm",
    "linux" => "appimage",
    os => os,
  }
}

fn windows_package_type(bundle: Option<BundleType>) -> &'static str {
  // Tauri 只给安装包内的程序写入打包类型，单独发布的 EXE 没有标记。
  match bundle {
    Some(BundleType::Nsis) => "nsis",
    Some(BundleType::Msi) => "msi",
    _ => "portable",
  }
}

fn release_url(version: &str, download: bool, package: &str, arch: &str) -> Result<String, String> {
  let mut parts = version.split('.');
  if parts.clone().count() != 3 || parts.any(|n| n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit())) {
    return Err("正式版版本号无效".into());
  }
  if !download {
    return Ok(format!("{RELEASES}/tag/v{version}"));
  }
  let suffix = match (package, arch) {
    ("portable", "x86_64") => "Windows_x64.exe",
    ("portable", "aarch64") => "Windows_arm64.exe",
    ("nsis", "x86_64") => "Windows_x64-setup.exe",
    ("nsis", "aarch64") => "Windows_arm64-setup.exe",
    ("msi", "x86_64") => "Windows_x64.msi",
    ("macos", "x86_64") => "macOS_x64.dmg",
    ("macos", "aarch64") => "macOS_aarch64.dmg",
    ("deb", "x86_64") => "Linux_amd64.deb",
    ("deb", "aarch64") => "Linux_arm64.deb",
    ("rpm", "x86_64") => "Linux_x86_64.rpm",
    ("rpm", "aarch64") => "Linux_aarch64.rpm",
    ("appimage", "x86_64") => "Linux_amd64.AppImage",
    ("appimage", "aarch64") => "Linux_aarch64.AppImage",
    _ => return Err("当前平台没有对应的安装包".into()),
  };
  Ok(format!("{RELEASES}/download/v{version}/Calendar_{version}_{suffix}"))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn windows_updates_keep_the_running_package_format() {
    for (bundle, arch, file) in [
      (None, "x86_64", "Windows_x64.exe"),
      (None, "aarch64", "Windows_arm64.exe"),
      (Some(BundleType::Nsis), "x86_64", "Windows_x64-setup.exe"),
      (Some(BundleType::Nsis), "aarch64", "Windows_arm64-setup.exe"),
      (Some(BundleType::Msi), "x86_64", "Windows_x64.msi"),
    ] {
      assert_eq!(
        release_url("0.2.9", true, windows_package_type(bundle), arch).unwrap(),
        format!("{RELEASES}/download/v0.2.9/Calendar_0.2.9_{file}")
      );
    }
    assert!(release_url("0.2.9", true, "msi", "aarch64").is_err());
  }

  #[test]
  fn links_to_stable_releases_and_matching_installers() {
    assert_eq!(
      release_url("0.2.6", false, "portable", "x86_64").unwrap(),
      "https://github.com/Xunzi229/opencalendar/releases/tag/v0.2.6"
    );
    for (package, arch, file) in [
      ("macos", "x86_64", "macOS_x64.dmg"),
      ("deb", "aarch64", "Linux_arm64.deb"),
      ("rpm", "x86_64", "Linux_x86_64.rpm"),
      ("appimage", "aarch64", "Linux_aarch64.AppImage"),
    ] {
      assert_eq!(
        release_url("0.2.6", true, package, arch).unwrap(),
        format!("{RELEASES}/download/v0.2.6/Calendar_0.2.6_{file}")
      );
    }
    assert!(release_url("0.2.6", true, "nsis", "x86").is_err());
  }

  #[test]
  fn rejects_non_release_versions_before_opening_a_browser() {
    for version in ["1.0", "0..6", "0.2.6.1", "0.2.6-preview.1", "https://example.org", "0.2.6/../"] {
      assert!(open_update(version.into(), true).is_err());
    }
  }
}
