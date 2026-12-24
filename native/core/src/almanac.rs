use crate::service::{client, save};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlmanacRecord {
    pub date: NaiveDate,
    pub lunar_month_label: String,
    pub lunar_day_label: String,
    pub ganzhi_year: String,
    pub zodiac: String,
    pub good: String,
    pub bad: String,
}

#[derive(Serialize, Deserialize)]
struct Cache {
    checked_on: NaiveDate,
    record: AlmanacRecord,
}

pub fn get(
    dir: &Path,
    today: NaiveDate,
    date: NaiveDate,
    api_key: &str,
    cached_only: bool,
) -> Option<AlmanacRecord> {
    let key = api_key.trim();
    if key.is_empty() {
        return None;
    }
    cached_or_fetch(dir, today, date, || {
        if cached_only {
            return None;
        }
        let data: TianResponse = client()
            .ok()?
            .get("https://apis.tianapi.com/lunar/index")
            .query(&[("key", key), ("date", &date.to_string())])
            .send()
            .ok()?
            .error_for_status()
            .ok()?
            .json()
            .ok()?;
        data.record(date)
    })
}

fn cached_or_fetch(
    dir: &Path,
    today: NaiveDate,
    date: NaiveDate,
    fetch: impl FnOnce() -> Option<AlmanacRecord>,
) -> Option<AlmanacRecord> {
    let path = dir.join("almanac").join(format!("{date}.json"));
    let cached = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Cache>(&bytes).ok())
        .filter(|cache| cache.record.date == date);
    // 提前查看过的日期成为今天时重新获取一次，离线仍可看原缓存。
    if cached
        .as_ref()
        .is_some_and(|cache| date != today || cache.checked_on == today)
    {
        return cached.map(|cache| cache.record);
    }
    let Some(record) = fetch() else {
        return cached.map(|cache| cache.record);
    };
    let fresh = Cache {
        checked_on: today,
        record,
    };
    let _ = save(&path, &fresh);
    Some(fresh.record)
}

#[derive(Deserialize)]
struct TianResponse {
    code: u32,
    result: Option<TianResult>,
}

#[derive(Deserialize)]
struct TianResult {
    gregoriandate: Option<NaiveDate>,
    lubarmonth: Option<String>,
    lunarday: Option<String>,
    tiangandizhiyear: Option<String>,
    shengxiao: Option<String>,
    fitness: Option<String>,
    taboo: Option<String>,
}

impl TianResponse {
    fn record(self, date: NaiveDate) -> Option<AlmanacRecord> {
        let item = self.result?;
        if self.code != 200 || item.gregoriandate.unwrap_or(date) != date {
            return None;
        }
        let good = normalize(item.fitness?);
        let bad = normalize(item.taboo?);
        if good.is_empty() || bad.is_empty() {
            return None;
        }
        Some(AlmanacRecord {
            date,
            lunar_month_label: item.lubarmonth.unwrap_or_default(),
            lunar_day_label: item.lunarday.unwrap_or_default(),
            ganzhi_year: item.tiangandizhiyear.unwrap_or_default(),
            zodiac: item.shengxiao.unwrap_or_default(),
            good,
            bad,
        })
    }
}

fn normalize(text: String) -> String {
    text.replace(['.', '。', '/'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response() -> TianResponse {
        serde_json::from_str(
            r#"{"code":200,"result":{
            "gregoriandate":"2026-12-25","lubarmonth":"十一月","lunarday":"十七",
            "tiangandizhiyear":"丙午","shengxiao":"马",
            "fitness":"出行.  会友。/开市","taboo":"  动土 / 破土。"
        }}"#,
        )
        .unwrap()
    }

    #[test]
    fn requires_matching_date_and_both_lists() {
        let date: NaiveDate = "2026-12-25".parse().unwrap();
        let record = response().record(date).unwrap();
        assert_eq!(record.good, "出行 会友 开市");
        assert_eq!(record.bad, "动土 破土");
        assert_eq!(
            serde_json::to_value(record).unwrap()["lunarMonthLabel"],
            "十一月"
        );
        assert!(response().record(date.succ_opt().unwrap()).is_none());
        let mut missing = response();
        missing.result.as_mut().unwrap().taboo = Some("。 /".into());
        assert!(missing.record(date).is_none());
        let mut denied = response();
        denied.code = 401;
        assert!(denied.record(date).is_none());
    }

    #[test]
    fn refreshes_once_when_day_arrives_and_hides_after_clearing_key() {
        let dir = std::env::temp_dir().join(format!("opencalendar-almanac-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let date: NaiveDate = "2026-12-25".parse().unwrap();
        let yesterday = date.pred_opt().unwrap();
        let first = cached_or_fetch(&dir, yesterday, date, || response().record(date)).unwrap();
        assert_eq!(
            cached_or_fetch(&dir, yesterday, date, || panic!())
                .unwrap()
                .good,
            first.good
        );
        let offline = get(&dir, date, date, "offline", true).unwrap();
        assert_eq!(offline.good, first.good);
        let fresh = cached_or_fetch(&dir, date, date, || {
            let mut record = response().record(date)?;
            record.good = "出行".into();
            Some(record)
        })
        .unwrap();
        assert_eq!(fresh.good, "出行");
        assert_eq!(
            cached_or_fetch(&dir, date, date, || panic!()).unwrap().good,
            "出行"
        );
        assert!(get(&dir, date, date, "  ", false).is_none());
        assert!(get(&dir, date, date, "  ", true).is_none());
        fs::remove_dir_all(dir).unwrap();
    }
}
