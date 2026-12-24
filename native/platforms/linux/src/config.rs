use gtk::{gdk, glib};
use opencalendar_core::clock::{clock, Clock};
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum Surface {
    #[default]
    Glass,
    White,
    Blue,
    Mint,
    Pink,
    Dark,
    Custom(String),
}

pub const COLORS: [(Surface, &str); 6] = [
    (Surface::White, "纯白"),
    (Surface::Blue, "雾蓝"),
    (Surface::Mint, "薄荷绿"),
    (Surface::Pink, "浅粉"),
    (Surface::Dark, "深灰蓝"),
    (Surface::Glass, "渐变玻璃（默认，跟随系统深浅色）"),
];

impl Surface {
    pub fn color(&self) -> Option<gdk::RGBA> {
        let value = match self {
            Self::Glass => return None,
            Self::White => "#ffffff",
            Self::Blue => "#e0efff",
            Self::Mint => "#dcf5eb",
            Self::Pink => "#fce6ed",
            Self::Dark => "#202534",
            Self::Custom(color) => color,
        };
        gdk::RGBA::parse(value).ok()
    }

    pub fn dark(&self) -> bool {
        if let Some(color) = self.color() {
            let linear = |n: f32| {
                if n <= 0.04045 {
                    n / 12.92
                } else {
                    ((n + 0.055) / 1.055).powf(2.4)
                }
            };
            let luminance = 0.2126 * linear(color.red())
                + 0.7152 * linear(color.green())
                + 0.0722 * linear(color.blue());
            return luminance < 0.196;
        }
        let settings = gtk::Settings::default().unwrap();
        settings.is_gtk_application_prefer_dark_theme()
            || settings
                .gtk_theme_name()
                .is_some_and(|name| name.to_ascii_lowercase().contains("dark"))
    }
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Settings {
    pub surface: Surface,
    pub monday_first: bool,
    pub hide_lunar: bool,
    pub hide_badges: bool,
    pub hide_holidays: bool,
    pub time_zone: String,
    pub api_key: String,
    pub removed_apple_calendar_urls: Vec<String>,
    pub skip_updates: bool,
    pub tray: TraySettings,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct TraySettings {
    pub style: String,
    pub format: String,
    pub clock: bool,
    pub clock_format: String,
}

impl Default for TraySettings {
    fn default() -> Self {
        Self {
            style: "original".into(),
            format: String::new(),
            clock: false,
            clock_format: String::new(),
        }
    }
}

impl Settings {
    pub fn load(dir: &Path) -> Self {
        fs::read(dir.join("settings.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) -> Result<(), String> {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        glib::file_set_contents_full(
            dir.join("settings.json"),
            &serde_json::to_vec(self).unwrap(),
            glib::FileSetContentsFlags::CONSISTENT,
            0o600,
        )
        .map_err(|e| e.to_string())
    }

    pub fn clock(&self) -> Clock {
        clock(
            &self.time_zone,
            &self.tray.format,
            &self.tray.clock_format,
            &self.tray.style,
        )
    }
}

pub struct Startup {
    entry: PathBuf,
    command: String,
}

impl Startup {
    pub fn current() -> Result<Self, String> {
        let executable = match env::var_os("APPIMAGE") {
            Some(path) => PathBuf::from(path),
            None => env::current_exe().map_err(|e| e.to_string())?,
        };
        Self::new(&glib::user_config_dir(), &executable)
    }

    fn new(config: &Path, executable: &Path) -> Result<Self, String> {
        let path = executable.to_str().ok_or("程序路径编码无效")?;
        if path.chars().any(char::is_control) {
            return Err("程序路径包含控制字符".into());
        }
        // KeyFile 会再按 desktop entry 规则转义一次反斜线。
        let mut command = String::from("\"");
        for ch in path.chars() {
            match ch {
                '\\' | '"' | '`' | '$' => command.push('\\'),
                '%' => command.push('%'),
                _ => (),
            }
            command.push(ch);
        }
        command.push_str("\" --autostart");
        Ok(Self {
            entry: config.join("autostart/com.local.OpenCalendar.Native.desktop"),
            command,
        })
    }

    pub fn enabled(&self) -> Result<bool, String> {
        if !self.entry.try_exists().map_err(|e| e.to_string())? {
            return Ok(false);
        }
        let file = glib::KeyFile::new();
        file.load_from_file(&self.entry, glib::KeyFileFlags::NONE)
            .map_err(|e| e.to_string())?;
        let group = "Desktop Entry";
        let exec = file.string(group, "Exec").map_err(|e| e.to_string())?;
        Ok(exec.as_str() == self.command
            && !file.boolean(group, "Hidden").unwrap_or(false)
            && file
                .boolean(group, "X-GNOME-Autostart-enabled")
                .unwrap_or(true))
    }

    pub fn set(&self, enabled: bool) -> Result<(), String> {
        if enabled {
            let file = glib::KeyFile::new();
            let group = "Desktop Entry";
            file.set_string(group, "Type", "Application");
            file.set_string(group, "Name", "OpenCalendar");
            file.set_string(group, "Exec", &self.command);
            file.set_boolean(group, "Terminal", false);
            file.set_boolean(group, "StartupNotify", false);
            file.set_boolean(group, "X-GNOME-Autostart-enabled", true);
            fs::create_dir_all(self.entry.parent().unwrap()).map_err(|e| e.to_string())?;
            file.save_to_file(&self.entry).map_err(|e| e.to_string())?;
        } else if self.entry.try_exists().map_err(|e| e.to_string())? {
            fs::remove_file(&self.entry).map_err(|e| e.to_string())?;
        }
        if self.enabled()? != enabled {
            return Err("系统启动项未更新，请重试".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_entry_round_trip_and_desktop_disabled_state() {
        let dir = glib::mkdtemp(std::env::temp_dir().join("opencalendar-XXXXXX")).unwrap();
        let startup = Startup::new(&dir, Path::new(r#"/tmp/A $x %1 日历/Cal"endar"#)).unwrap();
        assert!(!startup.enabled().unwrap());
        startup.set(true).unwrap();
        let entry = fs::read_to_string(&startup.entry).unwrap();
        assert!(entry.contains(r#"Exec="/tmp/A \\$x %%1 日历/Cal\\"endar" --autostart"#));
        fs::write(&startup.entry, format!("{entry}\nHidden=true\n")).unwrap();
        assert!(!startup.enabled().unwrap());
        startup.set(false).unwrap();
        assert!(!startup.entry.exists());
        assert!(Startup::new(&dir, Path::new("/tmp/Cal\nendar")).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn preview_preferences_keep_their_values_and_new_settings_round_trip() {
        let dir = glib::mkdtemp(std::env::temp_dir().join("opencalendar-XXXXXX")).unwrap();
        fs::write(dir.join("settings.json"), r#"{"surface":"Mint","monday_first":true,"hide_lunar":true,"hide_badges":false,"hide_holidays":false}"#).unwrap();
        let mut config = Settings::load(&dir);
        assert_eq!(config.surface, Surface::Mint);
        assert!(config.monday_first && config.hide_lunar);
        assert!(!config.skip_updates);
        config.time_zone = "Asia/Kathmandu".into();
        config.tray.clock_format = "HH:mm:ss ddd".into();
        config.surface = Surface::Custom("#176093".into());
        config.save(&dir).unwrap();
        let saved = Settings::load(&dir);
        assert_eq!(saved.surface, config.surface);
        assert_eq!(saved.tray.clock_format, config.tray.clock_format);
        assert_eq!(saved.clock().offset, "UTC+05:45");
        fs::remove_dir_all(dir).unwrap();
    }
}
