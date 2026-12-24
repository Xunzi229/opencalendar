use chrono::{DateTime, Datelike, FixedOffset, Local, Timelike, Utc};
use jiff::{tz, Timestamp};
use serde::Serialize;
use std::{fmt::Write, sync::LazyLock};

const COMMON: &[(&str, &str)] = &[
    ("", "跟随系统"),
    ("UTC", "协调世界时（UTC）"),
    ("Asia/Shanghai", "北京时间"),
    ("Asia/Hong_Kong", "香港"),
    ("Asia/Macau", "澳门"),
    ("Asia/Taipei", "台北"),
    ("Asia/Tokyo", "东京"),
    ("Asia/Seoul", "首尔"),
    ("Asia/Singapore", "新加坡"),
    ("Asia/Bangkok", "曼谷"),
    ("Asia/Kolkata", "新德里"),
    ("Asia/Dubai", "迪拜"),
    ("Europe/London", "伦敦"),
    ("Europe/Paris", "巴黎"),
    ("Europe/Berlin", "柏林"),
    ("America/New_York", "纽约"),
    ("America/Chicago", "芝加哥"),
    ("America/Denver", "丹佛"),
    ("America/Los_Angeles", "洛杉矶"),
    ("America/Toronto", "多伦多"),
    ("America/Vancouver", "温哥华"),
    ("Australia/Sydney", "悉尼"),
    ("Pacific/Auckland", "奥克兰"),
];

static OTHER_ZONES: LazyLock<Vec<String>> = LazyLock::new(|| {
    let mut names: Vec<_> = tz::db()
        .available()
        .filter(|name| !COMMON.iter().any(|(zone, _)| *zone == name.as_str()))
        .map(|name| name.to_string())
        .collect();
    names.sort_unstable();
    names
});

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Zone {
    pub zone: &'static str,
    pub label: &'static str,
    pub offset: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Clock {
    pub date: String,
    pub weekday: String,
    pub offset: String,
    pub tooltip: String,
    pub text: String,
    pub preset: String,
}

pub fn zones(query: &str) -> Vec<Zone> {
    let now = Utc::now();
    let term = normalize(query);
    let prefix = offset_prefix(&term);
    let others = OTHER_ZONES
        .iter()
        .map(|name| (name.as_str(), name.as_str()));
    COMMON
        .iter()
        .copied()
        .chain(others)
        .filter(|(zone, label)| {
            prefix.is_some()
                || term.is_empty()
                || normalize(zone).contains(&term)
                || (zone != label && normalize(label).contains(&term))
                || (*zone == "Asia/Shanghai" && "上海".contains(&term))
        })
        .map(|(zone, label)| Zone {
            zone,
            label,
            offset: format!("UTC{}", local_time(now, zone).offset()),
        })
        .filter(|item| item.offset.starts_with(prefix.as_deref().unwrap_or("")))
        .collect()
}

fn normalize(value: &str) -> String {
    value
        .replace(|c: char| c == '_' || c.is_whitespace(), "")
        .to_ascii_lowercase()
}

fn offset_prefix(term: &str) -> Option<String> {
    let offset = term
        .strip_prefix("utc")
        .or_else(|| term.strip_prefix("gmt"))
        .unwrap_or(term);
    let sign = offset.chars().next()?;
    if !matches!(sign, '+' | '-') {
        return None;
    }
    let digits = &offset[1..];
    let (hours, minutes) = match digits.split_once(':') {
        Some(parts) => parts,
        None if digits.len() > 2 => digits.split_at_checked(digits.len() - 2)?,
        None => (digits, ""),
    };
    if !(1..=2).contains(&hours.len())
        || minutes.len() > 2
        || !hours
            .bytes()
            .chain(minutes.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    Some(format!("UTC{sign}{hours:0>2}:{minutes}"))
}

pub fn local_time(now: DateTime<Utc>, zone: &str) -> DateTime<FixedOffset> {
    let offset = match (
        tz::TimeZone::get(zone),
        Timestamp::from_second(now.timestamp()),
    ) {
        (Ok(zone), Ok(instant)) => FixedOffset::east_opt(zone.to_offset(instant).seconds()),
        _ => None,
    };
    match offset {
        Some(offset) => now.with_timezone(&offset),
        None => now.with_timezone(&Local).fixed_offset(),
    }
}

pub fn clock(time_zone: &str, format: &str, clock_format: &str, style: &str) -> Clock {
    clock_at(
        local_time(Utc::now(), time_zone),
        format,
        clock_format,
        style,
    )
}

fn clock_at(now: DateTime<FixedOffset>, format: &str, clock_format: &str, style: &str) -> Clock {
    let day =
        ["日", "一", "二", "三", "四", "五", "六"][now.weekday().num_days_from_sunday() as usize];
    let weekday = format!("周{day}");
    let preset = match style {
        "day" => now.day().to_string(),
        "monthDay" => format!("{}/{}", now.month(), now.day()),
        "weekday" => weekday.clone(),
        _ => String::new(),
    };
    Clock {
        date: now.date_naive().to_string(),
        offset: format!("UTC{}", now.offset()),
        tooltip: render(now, day, format, "日历 · YYYY-MM-DD"),
        text: render(now, day, clock_format, "YYYY-MM-DD HH:mm:ss"),
        weekday,
        preset,
    }
}

fn render(now: DateTime<FixedOffset>, day: &str, pattern: &str, default: &str) -> String {
    let mut pattern = match pattern.trim() {
        "" => default,
        value => value,
    };
    let fields = [
        ("YYYY", now.year() as u32),
        ("YY", now.year() as u32 % 100),
        ("MM", now.month()),
        ("M", now.month()),
        ("DD", now.day()),
        ("D", now.day()),
        ("HH", now.hour()),
        ("H", now.hour()),
        ("mm", now.minute()),
        ("m", now.minute()),
        ("ss", now.second()),
        ("s", now.second()),
    ];
    let mut result = String::with_capacity(pattern.len());
    while let Some(ch) = pattern.chars().next() {
        if let Some(rest) = pattern.strip_prefix("dddd") {
            result.push_str("星期");
            result.push_str(day);
            pattern = rest;
        } else if let Some(rest) = pattern.strip_prefix("ddd") {
            result.push('周');
            result.push_str(day);
            pattern = rest;
        } else if let Some((key, value)) = fields.iter().find(|(key, _)| pattern.starts_with(key)) {
            write!(result, "{value:0width$}", width = key.len()).unwrap();
            pattern = &pattern[key.len()..];
        } else {
            result.push(ch);
            pattern = &pattern[ch.len_utf8()..];
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_zones_apply_dst_and_change_the_calendar_date() {
        let instant = "2026-12-31T19:00:42Z".parse().unwrap();
        let new_year = clock_at(local_time(instant, "Asia/Shanghai"), "  ", "", "weekday");
        assert_eq!(new_year.date, "2027-01-01");
        assert_eq!(new_year.text, "2027-01-01 03:00:42");
        assert_eq!(new_year.tooltip, "日历 · 2027-01-01");
        assert_eq!(new_year.preset, "周五");
        assert_eq!(new_year.offset, "UTC+08:00");
        let ny = |instant| clock_at(local_time(instant, "America/New_York"), "", "", "day");
        assert_eq!(ny(instant).offset, "UTC-05:00");
        assert_eq!(ny(instant).preset, "31");
        assert_eq!(
            local_time(instant, "America/Vancouver")
                .offset()
                .local_minus_utc(),
            -7 * 3600
        );
        assert_eq!(
            ny("2026-07-01T12:00:00Z".parse().unwrap()).offset,
            "UTC-04:00"
        );
        for zone in ["", "Invalid/Zone"] {
            assert_eq!(
                local_time(instant, zone).offset(),
                instant.with_timezone(&Local).offset()
            );
        }
    }

    #[test]
    fn tray_formats_distinguish_months_minutes_and_literals() {
        let now = "2026-01-04T00:05:09+00:00".parse().unwrap();
        let clock = clock_at(
            now,
            " YY/MM/DD · ddd 100% ",
            "YYYY年M月D日 dddd H:m:s",
            "monthDay",
        );
        assert_eq!(clock.tooltip, "26/01/04 · 周日 100%");
        assert_eq!(clock.text, "2026年1月4日 星期日 0:5:9");
        assert_eq!(clock.preset, "1/4");
        let original = clock_at(now, "", "MM/DD ddd HH:mm:ss", "original");
        assert_eq!(original.text, "01/04 周日 00:05:09");
        assert!(original.preset.is_empty());
    }

    #[test]
    fn searches_localized_labels_iana_names_and_utc_offsets() {
        let all = zones("");
        assert_eq!(all[0].zone, "");
        assert_eq!(all.iter().filter(|z| z.zone == "Asia/Shanghai").count(), 1);
        for query in ["上海", "北京", "GMT+8", "+0800", "UTC +08:0"] {
            assert!(zones(query).iter().any(|z| z.zone == "Asia/Shanghai"));
        }
        assert_eq!(zones("new YORK")[0].label, "纽约");
        assert!(zones("+545")
            .iter()
            .any(|z| z.zone == "Asia/Kathmandu" && z.offset == "UTC+05:45"));
        assert!(zones("UTC -9:3")
            .iter()
            .any(|z| z.zone == "Pacific/Marquesas"));
        assert!(zones("UTC+25").is_empty());
    }
}
