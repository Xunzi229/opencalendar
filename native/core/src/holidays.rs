use crate::service::{client, save};
use chrono::{Datelike, NaiveDate, Utc};
use reqwest::Url;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
    time::Duration,
};

const SOURCE: &str = "https://raw.githubusercontent.com/Xunzi229/opencalendar/main/holidays.json";
const NAMES: [(&str, &str); 7] = [
    ("元旦", "元旦"),
    ("春节", "春节"),
    ("清明节", "清明"),
    ("劳动节", "劳动"),
    ("端午节", "端午"),
    ("中秋节", "中秋"),
    ("国庆节", "国庆"),
];

type Years = BTreeMap<i32, Vec<Holiday>>;

#[derive(Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
struct Holiday {
    name: String,
    start_date: NaiveDate,
    end_date: NaiveDate,
    comp_days: Vec<NaiveDate>,
    #[serde(rename = "URL")]
    url: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Cache {
    #[serde(rename = "Years", deserialize_with = "read_years")]
    years: Years,
    checked_on: Option<NaiveDate>,
    retry_at: Option<i64>,
}

// 存储不可写时也保留本次下载和检查时间，避免每次打开月历都重新联网。
static UNSAVED: Mutex<BTreeMap<PathBuf, Cache>> = Mutex::new(BTreeMap::new());

static BUILTIN: LazyLock<Years> = LazyLock::new(|| {
    serde_json::from_str::<Cache>(include_str!("../../../holidays.json"))
        .unwrap()
        .years
});

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HolidayOption {
    pub label: String,
    pub start_date: String,
    pub status: String,
}

pub struct Holidays {
    years: Years,
    enabled: bool,
}

impl Holidays {
    pub fn load(dir: &Path, enabled: bool) -> Self {
        let mut years = Years::new();
        if enabled {
            years = BUILTIN.clone();
            if !dir.as_os_str().is_empty() {
                years.extend(Cache::read(dir).years);
            }
        }
        Self { years, enabled }
    }

    pub fn labels(&self, date: NaiveDate) -> (&str, String, &str) {
        let year = date.year();
        for holiday in self
            .years
            .range(year - 1..=year + 1)
            .rev()
            .flat_map(|(_, list)| list)
        {
            if (holiday.start_date..=holiday.end_date).contains(&date) {
                return (&holiday.name, format!("{} · 放假", holiday.name), "休");
            }
            if holiday.comp_days.contains(&date) {
                return ("补班", "调休补班".into(), "班");
            }
        }
        let festival = match (date.month(), date.day()) {
            (1, 1) => "元旦",
            (2, 14) => "情人节",
            (3, 8) => "妇女节",
            (3, 12) => "植树节",
            (4, 1) => "愚人节",
            (4, 22) => "地球日",
            (5, 1) => "劳动节",
            (5, 4) => "青年节",
            (6, 1) => "儿童节",
            (9, 10) => "教师节",
            (10, 1) => "国庆节",
            (12, 25) => "圣诞节",
            _ => "",
        };
        (festival, festival.into(), "")
    }

    pub fn missing(&self, date: NaiveDate) -> bool {
        self.enabled && !self.years.contains_key(&date.year()) && self.labels(date).2.is_empty()
    }

    pub fn countdown(&self, today: NaiveDate) -> String {
        if !self.enabled {
            return String::new();
        }
        let Some(next) = self
            .years
            .range(today.year()..=today.year() + 1)
            .flat_map(|(_, list)| list)
            .filter(|h| h.end_date >= today)
            .min_by_key(|h| h.start_date)
        else {
            return "暂无后续假期安排".into();
        };
        // 跨年元旦可能从上一年开始，通知所属年份以结束日为准。
        let name = format!("{}年{}", next.end_date.year(), next.name);
        let days = (next.start_date - today).num_days();
        if days <= 0 {
            format!("{name} · 今天是假期")
        } else {
            format!("距离 {name} 还有 {days} 天")
        }
    }

    pub fn options(&self, year: i32) -> Vec<HolidayOption> {
        if !self.enabled {
            return Vec::new();
        }
        let ranges = self.years.get(&year).map(Vec::as_slice).unwrap_or_default();
        NAMES
            .into_iter()
            .map(|(label, keyword)| {
                let (start_date, status) = match ranges.iter().find(|h| h.name.contains(keyword)) {
                    Some(h) => (
                        h.start_date.to_string(),
                        format!("{} · {}", h.name, format_range(h.start_date, h.end_date)),
                    ),
                    None => (String::new(), "当前年份暂无该节假日数据".into()),
                };
                HolidayOption {
                    label: label.into(),
                    start_date,
                    status,
                }
            })
            .collect()
    }
}

pub fn format_range(start: NaiveDate, end: NaiveDate) -> String {
    if start.year() != end.year() {
        return format!("{start} 至 {end}");
    }
    let first = format!("{}月{}日", start.month(), start.day());
    if start == end {
        first
    } else if start.month() == end.month() {
        format!("{first}至{}日", end.day())
    } else {
        format!("{first}至{}月{}日", end.month(), end.day())
    }
}

impl Cache {
    fn read(dir: &Path) -> Self {
        if let Some(cache) = UNSAVED.lock().unwrap().get(dir) {
            return cache.clone();
        }
        fs::read(dir.join("holidays.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    fn persist(&self, dir: &Path) -> Result<(), String> {
        let result = save(&dir.join("holidays.json"), self);
        let mut unsaved = UNSAVED.lock().unwrap();
        if result.is_err() {
            unsaved.insert(dir.to_owned(), self.clone());
        } else {
            unsaved.remove(dir);
        }
        result
    }

    fn due(&self, today: NaiveDate, now: i64) -> bool {
        match self.retry_at {
            Some(retry) => now >= retry,
            None => self.checked_on != Some(today) || self.years.is_empty(),
        }
    }
}

pub fn sync(dir: &Path, today: NaiveDate) -> Result<(), String> {
    sync_with(dir, today, Utc::now().timestamp(), download)
}

fn sync_with(
    dir: &Path,
    today: NaiveDate,
    now: i64,
    fetch: impl FnOnce() -> Option<Cache>,
) -> Result<(), String> {
    let mut cache = Cache::read(dir);
    if !cache.due(today, now) {
        return Ok(());
    }

    // 先记录重试时间，离线时重启也遵守五分钟间隔。
    cache.checked_on = Some(today);
    cache.retry_at = Some(now + 300);
    let saved = cache.persist(dir);
    if let Some(feed) = fetch().filter(|feed| !feed.years.is_empty()) {
        cache.years.extend(feed.years);
        cache.retry_at = None;
        return cache.persist(dir);
    }
    saved
}

fn download() -> Option<Cache> {
    client()
        .ok()?
        .get(SOURCE)
        .timeout(Duration::from_secs(10))
        .send()
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .ok()
}

fn read_years<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Years, D::Error> {
    let raw = BTreeMap::<String, Value>::deserialize(deserializer)?;
    Ok(raw
        .into_iter()
        .filter_map(|(key, value)| {
            let year = key.parse::<i32>().ok()?;
            if key.len() != 4 || !(2000..=2200).contains(&year) {
                return None;
            }
            Some((year, parse_year(year, value.as_array()?)?))
        })
        .collect())
}

// 整年校验，防止只覆盖部分假期导致调休缺失。
fn parse_year(year: i32, groups: &[Value]) -> Option<Vec<Holiday>> {
    if !(1..=20).contains(&groups.len()) {
        return None;
    }
    let mut occupied = HashSet::new();
    let mut ranges = Vec::new();
    for group in groups {
        let name = group["Name"].as_str()?;
        let url = Url::parse(group["URL"].as_str()?).ok()?;
        let host = url.host_str()?;
        let start_date = date(&group["StartDate"])?;
        let end_date = date(&group["EndDate"])?;
        let comp_days = match group.get("CompDays") {
            None => Vec::new(),
            Some(days) => days
                .as_array()?
                .iter()
                .map(date)
                .collect::<Option<Vec<_>>>()?,
        };
        if !NAMES.iter().any(|(_, keyword)| name.contains(keyword))
            || url.scheme() != "https"
            || !(host == "gov.cn" || host.ends_with(".gov.cn"))
            || end_date.year() != year
            || !(0..=15).contains(&(end_date - start_date).num_days())
            || comp_days.len() > 15
            || comp_days.iter().any(|d| (d.year() - year).abs() > 1)
        {
            return None;
        }
        let rest = start_date.iter_days().take_while(|d| *d <= end_date);
        if rest
            .chain(comp_days.iter().copied())
            .any(|d| !occupied.insert(d))
        {
            return None;
        }
        ranges.push(Holiday {
            name: name.into(),
            start_date,
            end_date,
            comp_days,
            url: url.into(),
        });
    }
    Some(ranges)
}

fn date(input: &Value) -> Option<NaiveDate> {
    let text = input.as_str()?;
    let date = text.parse::<NaiveDate>().ok()?;
    (date.to_string() == text).then_some(date)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn day(value: &str) -> NaiveDate {
        value.parse().unwrap()
    }

    #[test]
    fn range_omits_repeated_months_and_includes_both_years() {
        let start = day("2026-09-25");
        assert_eq!(format_range(start, start), "9月25日");
        assert_eq!(format_range(start, day("2026-09-27")), "9月25日至27日");
        assert_eq!(format_range(start, day("2026-10-01")), "9月25日至10月1日");
        assert_eq!(
            format_range(start, day("2027-01-01")),
            "2026-09-25 至 2027-01-01"
        );
    }

    #[test]
    fn invalid_or_conflicting_ranges_reject_the_whole_year() {
        let sample = serde_json::to_value(&*BUILTIN).unwrap();
        for (key, value) in [
            ("Name", json!("预测假期")),
            ("StartDate", json!("2026-02-30")),
            ("StartDate", json!("2026-2-15")),
            ("EndDate", json!("2026-03-15")),
            ("CompDays", json!(["2026-02-17"])),
            ("CompDays", json!(["2026-01-01"])),
            ("CompDays", json!(["2026-01-04"])),
            ("CompDays", json!(["2028-01-01"])),
            ("URL", json!("http://gov.cn/")),
            ("URL", json!("https://gov.cn.example.com/")),
        ] {
            let mut feed = json!({"Years": sample});
            feed["Years"]["2026"][1][key] = value;
            let cache: Cache = serde_json::from_value(feed).unwrap();
            assert!(!cache.years.contains_key(&2026));
            assert_eq!(cache.years[&2027].len(), 7);
        }
    }

    #[test]
    fn refresh_keeps_good_years_across_restarts_and_respects_offline_retry() {
        let dir =
            std::env::temp_dir().join(format!("opencalendar-holidays-{}", std::process::id()));
        let today = day("2025-12-28");
        let tomorrow = day("2025-12-29");
        let feed = json!({"Years": {"2026": [{
            "Name": "元旦", "StartDate": "2025-12-31", "EndDate": "2026-01-01",
            "CompDays": ["2025-12-28"], "URL": "https://www.gov.cn/"
        }]}});
        sync_with(&dir, today, 0, || serde_json::from_value(feed).ok()).unwrap();
        sync_with(&dir, today, 10, || panic!()).unwrap();
        sync_with(&dir, tomorrow, 86400, || None).unwrap();
        sync_with(&dir, tomorrow, 86699, || panic!()).unwrap();
        let mixed = json!({"Years": {"2026": [], "2028": [{
            "Name": "国庆、中秋", "StartDate": "2028-10-01", "EndDate": "2028-10-08",
            "URL": "https://gov.cn/"
        }]}});
        sync_with(&dir, tomorrow, 86700, || serde_json::from_value(mixed).ok()).unwrap();
        let calendar = Holidays::load(&dir, true);
        fs::remove_dir_all(dir).unwrap();
        assert_eq!(calendar.labels(today).2, "班");
        assert!(!calendar.missing(today));
        assert!(calendar.missing(tomorrow));
        assert_eq!(calendar.countdown(today), "距离 2026年元旦 还有 3 天");
        assert_eq!(
            calendar.countdown(day("2025-12-31")),
            "2026年元旦 · 今天是假期"
        );
        assert_eq!(calendar.labels(day("2026-01-04")).2, "");
        assert_eq!(calendar.labels(day("2027-01-31")).2, "班");
        let options = calendar.options(2028);
        assert!(options[0].start_date.is_empty());
        assert_eq!(options[5].start_date, "2028-10-01");
        assert_eq!(options[6].status, "国庆、中秋 · 10月1日至8日");
    }

    #[test]
    fn unwritable_cache_keeps_this_sessions_schedule_and_rate_limit() {
        let dir =
            std::env::temp_dir().join(format!("opencalendar-no-storage-{}", std::process::id()));
        fs::write(&dir, "").unwrap();
        let today = day("2028-01-01");
        let feed = json!({"Years": {"2028": [{
            "Name": "元旦", "StartDate": "2028-01-01", "EndDate": "2028-01-03",
            "URL": "https://gov.cn/"
        }]}});
        assert!(sync_with(&dir, today, 0, || serde_json::from_value(feed).ok()).is_err());
        sync_with(&dir, today, 300, || panic!()).unwrap();
        assert_eq!(Holidays::load(&dir, true).labels(today).2, "休");
        fs::remove_file(&dir).unwrap();
        sync_with(&dir, day("2028-01-02"), 86400, || None).unwrap();
        assert_eq!(Holidays::load(&dir, true).labels(today).2, "休");
        fs::remove_dir_all(dir).unwrap();
    }
}
