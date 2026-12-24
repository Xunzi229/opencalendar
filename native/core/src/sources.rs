use crate::{
    service::{client, save},
    subscriptions::{parse, Event, ParsedCalendar},
};
use chrono::{Datelike, NaiveDate, Utc};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    io::{ErrorKind, Read},
    path::Path,
    sync::Mutex,
};

const COLORS: [(&str, &str); 5] = [
    ("珊瑚红", "#e14955"),
    ("湖蓝", "#1675dc"),
    ("松绿", "#008873"),
    ("紫罗兰", "#8656cd"),
    ("琥珀橙", "#c46b0a"),
];
const MAX_BYTES: u64 = 2 * 1024 * 1024;
const MISSING: &str = "未找到该订阅";
const DUPLICATE: &str = "已订阅这个日历";
const LOAD_ERROR: &str = "无法读取订阅，请检查地址或网络连接";

pub fn colors() -> Vec<Value> {
    COLORS
        .iter()
        .map(|(name, value)| json!({ "name":name, "value":value }))
        .collect()
}

pub fn presets() -> Vec<Value> {
    [
        ("hk_zh", "中国香港"),
        ("tw_zh", "中国台湾"),
        ("jp_ja", "日本"),
        ("us_en", "美国"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (id, region))| {
        json!({
            "url":format!("https://calendars.icloud.com/holidays/{id}.ics"),
            "name":format!("{region}节假日"), "color": COLORS[i + 1].1,
        })
    })
    .collect()
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    pub url: String,
    pub name: String,
    pub color: String,
    pub enabled: bool,
    pub updated_at: i64,
    pub error: String,
}

#[derive(Serialize, Deserialize)]
pub struct Subscription {
    pub info: Info,
    pub events: Vec<Event>,
    checked_on: NaiveDate,
}

impl Subscription {
    pub fn local(calendar: ParsedCalendar, file_name: &str, today: NaiveDate) -> Self {
        let name = if !file_name.is_empty() {
            file_name.to_owned()
        } else if !calendar.name.is_empty() {
            calendar.name
        } else {
            "本地日历".into()
        };
        Self::new("", name, COLORS[1].1.into(), calendar.events, today)
    }

    fn new(url: &str, name: String, color: String, events: Vec<Event>, today: NaiveDate) -> Self {
        Self {
            info: Info {
                url: url.to_owned(),
                name,
                color,
                enabled: true,
                updated_at: Utc::now().timestamp_millis(),
                error: String::new(),
            },
            events,
            checked_on: today,
        }
    }
}

pub fn read(dir: &Path) -> Result<Vec<Subscription>, String> {
    if dir.as_os_str().is_empty() {
        return Ok(Vec::new());
    }
    match fs::read(dir.join("subscriptions.json")) {
        Ok(bytes) => {
            let entries: Vec<Value> =
                serde_json::from_slice(&bytes).map_err(|_| "订阅缓存格式无效")?;
            Ok(entries
                .into_iter()
                .filter_map(|item| serde_json::from_value::<Subscription>(item).ok())
                .filter(|item| {
                    let info = &item.info;
                    validate_color(&info.color).is_ok()
                        && normalize(&info.url).is_ok_and(|url| url.as_str() == info.url)
                })
                .collect())
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(_) => Err("无法读取本地订阅".into()),
    }
}

// 刷新在后台并行下载，只在合并结果和写入本地文件时串行。
fn change(
    dir: &Path,
    apply: impl FnOnce(&mut Vec<Subscription>) -> Result<(), String>,
) -> Result<(), String> {
    static WRITE: Mutex<()> = Mutex::new(());
    let _guard = WRITE.lock().unwrap();
    let mut items = read(dir)?;
    apply(&mut items)?;
    save(&dir.join("subscriptions.json"), &items)
}

pub fn add(
    dir: &Path,
    today: NaiveDate,
    input: &str,
    name: &str,
    color: String,
) -> Result<(), String> {
    let url = normalize(input)?;
    validate_color(&color)?;
    if read(dir)?.iter().any(|s| s.info.url == url.as_str()) {
        return Err(DUPLICATE.into());
    }
    let calendar = download(&url, today.year())?;
    let name = [name.trim(), &calendar.name, url.host_str().unwrap()]
        .into_iter()
        .find(|s| !s.is_empty())
        .unwrap()
        .to_owned();
    change(dir, |items| {
        items.push(Subscription::new(
            url.as_str(),
            name,
            color,
            calendar.events,
            today,
        ));
        Ok(())
    })
}

pub fn edit(dir: &Path, url: &str, name: &str, color: String, enabled: bool) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("请输入日历名称".into());
    }
    validate_color(&color)?;
    change(dir, |items| {
        let item = items
            .iter_mut()
            .find(|s| s.info.url == url)
            .ok_or(MISSING)?;
        item.info.name = name.into();
        item.info.color = color;
        item.info.enabled = enabled;
        Ok(())
    })
}

pub fn remove(dir: &Path, url: &str) -> Result<(), String> {
    change(dir, |items| {
        items.retain(|s| s.info.url != url);
        Ok(())
    })
}

pub fn sync(dir: &Path, today: NaiveDate) -> Result<(), String> {
    let items = read(dir)?;
    std::thread::scope(|scope| {
        for item in items
            .iter()
            .filter(|item| item.info.enabled && item.checked_on != today)
        {
            scope.spawn(|| {
                let _ = refresh(dir, today, &item.info.url);
            });
        }
    });
    Ok(())
}

pub fn refresh(dir: &Path, today: NaiveDate, url: &str) -> Result<(), String> {
    let result = download(&normalize(url)?, today.year());
    let error = result.as_ref().err().cloned();
    change(dir, |items| {
        let item = items
            .iter_mut()
            .find(|s| s.info.url == url)
            .ok_or(MISSING)?;
        item.checked_on = today;
        item.info.error = error.clone().unwrap_or_default();
        if let Ok(calendar) = result {
            item.events = calendar.events;
            item.info.updated_at = Utc::now().timestamp_millis();
        }
        Ok(())
    })?;
    error.map_or(Ok(()), Err)
}

fn validate_color(color: &str) -> Result<(), String> {
    if COLORS.iter().any(|item| item.1 == color) {
        Ok(())
    } else {
        Err("无效的日历标记颜色".into())
    }
}

fn normalize(input: &str) -> Result<Url, String> {
    const BAD_URL: &str = "请输入 https:// 或 webcal:// 开头的订阅地址";
    let (scheme, address) = input.trim().split_once("://").ok_or(BAD_URL)?;
    if !scheme.eq_ignore_ascii_case("webcal") && !scheme.eq_ignore_ascii_case("https") {
        return Err(BAD_URL.into());
    }
    let mut url = Url::parse(&format!("https://{address}")).map_err(|_| BAD_URL)?;
    if !url.username().is_empty() || url.password().is_some() {
        return Err("订阅地址不能包含账号或密码".into());
    }
    url.set_fragment(None);
    Ok(url)
}

fn download(url: &Url, year: i32) -> Result<ParsedCalendar, String> {
    let response = client()?.get(url.clone()).send().map_err(|err| {
        if err.is_timeout() {
            "读取订阅超时，请稍后重试"
        } else {
            LOAD_ERROR
        }
    })?;
    if !response.status().is_success() {
        return Err(format!("订阅源返回 HTTP {}", response.status().as_u16()));
    }
    let mut bytes = Vec::new();
    response
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| LOAD_ERROR)?;
    if bytes.len() > MAX_BYTES as usize {
        return Err("订阅文件超过 2 MiB".into());
    }
    parse(
        std::str::from_utf8(&bytes).map_err(|_| "订阅文件需要使用 UTF-8 编码")?,
        year,
    )
}
