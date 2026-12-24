use crate::{almanac, clock, holidays, sources, updater};
use chrono::NaiveDate;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
    time::Duration,
};

#[derive(Deserialize)]
struct Request {
    #[serde(default, rename = "dataDir")]
    dir: PathBuf,
    #[serde(flatten)]
    action: Action,
}

#[derive(Deserialize)]
#[serde(
    tag = "action",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum Action {
    Clock {
        time_zone: String,
        format: String,
        clock_format: String,
        style: String,
    },
    Zones {
        query: String,
    },
    State,
    Sync {
        today: NaiveDate,
        show_holidays: bool,
    },
    Add {
        today: NaiveDate,
        url: String,
        name: String,
        color: String,
    },
    Edit {
        url: String,
        name: String,
        color: String,
        enabled: bool,
    },
    Remove {
        url: String,
    },
    Refresh {
        today: NaiveDate,
        url: String,
    },
    Almanac {
        today: NaiveDate,
        date: NaiveDate,
        api_key: String,
        #[serde(default)]
        cached_only: bool,
    },
    CheckUpdate {
        today: NaiveDate,
        manual: bool,
    },
}

pub fn service(json: &str) -> String {
    let result = serde_json::from_str(json)
        .map_err(|_| "日历请求格式无效".to_string())
        .and_then(run);
    match result {
        Ok(data) => json!({ "data": data }),
        Err(error) => json!({ "error": error }),
    }
    .to_string()
}

fn run(Request { dir, action }: Request) -> Result<Value, String> {
    match action {
        Action::Clock {
            time_zone,
            format,
            clock_format,
            style,
        } => {
            return Ok(json!(clock::clock(
                &time_zone,
                &format,
                &clock_format,
                &style
            )));
        }
        Action::Zones { query } => return Ok(json!(clock::zones(&query))),
        _ if dir.as_os_str().is_empty() => return Err("未指定日历数据目录".into()),
        Action::State => {
            let subscriptions = sources::read(&dir);
            let error = subscriptions.as_ref().err().cloned().unwrap_or_default();
            let subscriptions = subscriptions.unwrap_or_default();
            return Ok(json!({
                "version": updater::version(),
                "subscriptions": subscriptions.iter().map(|s| &s.info).collect::<Vec<_>>(),
                "subscriptionError": error,
                "presets": sources::presets(),
                "colors": sources::colors(),
                "update": updater::read(&dir),
            }));
        }
        Action::Sync {
            today,
            show_holidays,
        } => {
            static SYNC: Mutex<()> = Mutex::new(());
            if let Ok(_guard) = SYNC.try_lock() {
                std::thread::scope(|scope| {
                    let schedules = scope.spawn(|| {
                        if show_holidays {
                            holidays::sync(&dir, today)
                        } else {
                            Ok(())
                        }
                    });
                    sources::sync(&dir, today)?;
                    schedules.join().unwrap()
                })?;
            }
        }
        Action::Add {
            today,
            url,
            name,
            color,
        } => sources::add(&dir, today, &url, &name, color)?,
        Action::Edit {
            url,
            name,
            color,
            enabled,
        } => sources::edit(&dir, &url, &name, color, enabled)?,
        Action::Remove { url } => sources::remove(&dir, &url)?,
        Action::Refresh { today, url } => sources::refresh(&dir, today, &url)?,
        Action::Almanac {
            today,
            date,
            api_key,
            cached_only,
        } => {
            return Ok(json!(almanac::get(
                &dir,
                today,
                date,
                &api_key,
                cached_only
            )));
        }
        Action::CheckUpdate { today, manual } => {
            return Ok(json!(updater::check(&dir, today, manual)));
        }
    }
    Ok(Value::Bool(true))
}

pub fn client() -> Result<&'static Client, String> {
    static CLIENT: LazyLock<Result<Client, String>> = LazyLock::new(|| {
        Client::builder()
            .https_only(true)
            .referer(false)
            .timeout(Duration::from_secs(15))
            .user_agent(format!("OpenCalendar/{}", updater::version()))
            .build()
            .map_err(|_| "无法初始化网络连接".into())
    });
    CLIENT.as_ref().map_err(Clone::clone)
}

pub fn save(path: &Path, data: &impl Serialize) -> Result<(), String> {
    let bytes = serde_json::to_vec(data).map_err(|_| "无法编码日历数据")?;
    let temporary = path.with_extension("tmp");
    fs::create_dir_all(path.parent().unwrap())
        .and_then(|_| fs::write(&temporary, bytes))
        .and_then(|_| fs::rename(&temporary, path))
        .map_err(|_| "无法保存日历数据，请检查本地存储空间".into())
}
