use chrono::{DateTime, Datelike, Duration, NaiveDate};
use ical::{property::Property, IcalParser};
use rrule::{Frequency, RRule, RRuleSet, Tz, Unvalidated};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

const INVALID: &str = "无法解析节假日日历，请检查订阅地址和 iCalendar 格式";
const EMPTY: &str = "日历中没有可订阅的全天节日";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedCalendar {
    pub name: String,
    pub events: Vec<Event>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub title: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}

pub fn parse(ics: &str, year: i32) -> Result<ParsedCalendar, String> {
    let input = unfold(ics);
    let mut reader = IcalParser::new(input.as_bytes());
    let calendar = reader.next().ok_or(INVALID)?.map_err(|_| INVALID)?;
    if reader.next().is_some() {
        return Err(INVALID.into());
    }
    let property = |name| {
        calendar
            .properties
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(name))
    };
    let name = property("X-WR-CALNAME")
        .or_else(|| property("NAME"))
        .and_then(|p| p.value.as_deref())
        .unwrap_or_default();
    let horizon = NaiveDate::from_ymd_opt(year + 10, 12, 31).ok_or(INVALID)?;
    let entries = calendar
        .events
        .iter()
        .map(|e| read_entry(&e.properties))
        .collect::<Result<Vec<_>, _>>()?;
    let events = expand(&entries, horizon)?;
    Ok(ParsedCalendar {
        name: unescape_text(name),
        events,
    })
}

// ical 会裁掉每行末尾的空格，折行前的英文单词分隔符要先保留下来。
fn unfold(ics: &str) -> String {
    let mut out = String::with_capacity(ics.len());
    let mut skipped = 0;
    for line in ics.trim().trim_start_matches('\u{feff}').lines() {
        let (field, value) = line.split_once(':').unwrap_or_default();
        if field.eq_ignore_ascii_case("BEGIN") {
            let component = value.to_ascii_uppercase();
            // ical 不认识这些扩展，会拒绝整份日历。嵌套的内容也不属于节日本身。
            if skipped > 0
                || matches!(
                    component.as_str(),
                    "VLOCATION" | "VRESOURCE" | "PARTICIPANT" | "VAVAILABILITY"
                )
                || component.starts_with("X-")
            {
                skipped += 1;
                continue;
            }
            out.push_str("\nBEGIN:");
            out.push_str(&component);
        } else if skipped > 0 {
            if field.eq_ignore_ascii_case("END") {
                skipped -= 1;
            }
        } else if let Some(tail) = line.strip_prefix([' ', '\t']) {
            out.push_str(tail);
        } else {
            out.push('\n');
            out.push_str(line);
        }
    }
    out
}

#[derive(Default)]
struct Entry<'a> {
    title: String,
    uid: Option<&'a str>,
    cancelled: bool,
    recurrence: Option<NaiveDate>,
    start: Option<NaiveDate>,
    end: Option<NaiveDate>,
    duration: Option<&'a str>,
    added: Vec<NaiveDate>,
    excluded: HashSet<NaiveDate>,
    rules: Vec<&'a str>,
}

fn read_entry(fields: &[Property]) -> Result<Entry<'_>, &'static str> {
    let mut entry = Entry::default();
    let mut timed_end = None;
    for field in fields {
        let name = field.name.to_ascii_uppercase();
        let raw = field.value.as_deref().unwrap_or_default();
        if is_all_day_field(field, &name, raw)? {
            if !matches!(name.as_str(), "RDATE" | "EXDATE") && raw.contains(',') {
                return Err(INVALID);
            }
            for d in raw.split(',') {
                let value = NaiveDate::parse_from_str(d, "%Y%m%d").map_err(|_| INVALID)?;
                match name.as_str() {
                    "DTSTART" => entry.start = Some(value),
                    "DTEND" => entry.end = Some(value),
                    "RECURRENCE-ID" => entry.recurrence = Some(value),
                    "RDATE" => entry.added.push(value),
                    "EXDATE" => {
                        entry.excluded.insert(value);
                    }
                    _ => {}
                }
            }
            continue;
        }
        match name.as_str() {
            "UID" => entry.uid = Some(raw),
            "SUMMARY" => entry.title = unescape_text(raw),
            "STATUS" => entry.cancelled = raw.eq_ignore_ascii_case("CANCELLED"),
            "DURATION" => entry.duration = Some(raw),
            "DTEND" => timed_end = Some(raw),
            "RRULE" => entry.rules.push(raw),
            _ => {}
        }
    }
    if let (Some(_), Some(raw)) = (entry.start, timed_end) {
        let day = raw
            .trim_end_matches('Z')
            .strip_suffix("T000000")
            .ok_or(INVALID)?;
        entry.end = Some(NaiveDate::parse_from_str(day, "%Y%m%d").map_err(|_| INVALID)?);
    }
    Ok(entry)
}

fn is_all_day_field(field: &Property, name: &str, raw: &str) -> Result<bool, &'static str> {
    let declared = field.params.as_ref().is_some_and(|params| {
        params
            .iter()
            .any(|(k, v)| k == "VALUE" && v.iter().any(|s| s.eq_ignore_ascii_case("DATE")))
    });
    // 部分订阅省略 VALUE=DATE，仅将纯八位日期识别为全天。
    let implicit = field.params.is_none()
        && matches!(
            name,
            "DTSTART" | "DTEND" | "RECURRENCE-ID" | "RDATE" | "EXDATE"
        );
    if !declared && !implicit {
        return Ok(false);
    }
    let dates = raw
        .split(',')
        .all(|d| d.len() == 8 && d.bytes().all(|b| b.is_ascii_digit()));
    if declared && !dates {
        return Err(INVALID);
    }
    Ok(dates)
}

fn expand(entries: &[Entry], horizon: NaiveDate) -> Result<Vec<Event>, &'static str> {
    // 改期或取消的实例会覆盖原日程，且可能排在原日程之后。
    let exceptions: HashSet<_> = entries
        .iter()
        .filter_map(|e| Some((e.uid, e.recurrence?)))
        .collect();
    let mut seen = HashSet::new();
    let mut events = Vec::new();
    let mut remaining = 10_000usize;
    for entry in entries {
        let Some(start) = entry.start else { continue };
        if entry.cancelled || entry.title.is_empty() {
            continue;
        }
        let span = holiday_span(entry, start)?;
        for start_date in occurrences(entry, start, horizon)? {
            remaining = remaining.checked_sub(1).ok_or(INVALID)?;
            let end_date = start_date + span;
            if entry.excluded.contains(&start_date)
                || (entry.recurrence.is_none() && exceptions.contains(&(entry.uid, start_date)))
            {
                continue;
            }
            if seen.insert((&entry.title, start_date, end_date)) {
                events.push(Event {
                    title: entry.title.clone(),
                    start_date,
                    end_date,
                });
            }
        }
    }
    if events.is_empty() {
        return Err(EMPTY);
    }
    events.sort_by_key(|e| e.start_date);
    Ok(events)
}

fn unescape_text(raw: &str) -> String {
    let mut output = String::new();
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => match chars.next() {
                Some('n' | 'N') => output.push('\n'),
                Some(c @ (',' | ';' | '\\')) => output.push(c),
                Some(c) => {
                    output.push('\\');
                    output.push(c);
                }
                None => output.push('\\'),
            },
            _ => output.push(ch),
        }
    }
    output.trim().to_owned()
}

fn holiday_span(entry: &Entry, start: NaiveDate) -> Result<Duration, &'static str> {
    let days = if let Some(raw) = entry.duration {
        duration_days(raw).ok_or(INVALID)?
    } else if let Some(end) = entry.end {
        (end - start).num_days()
    } else {
        1
    };
    if !(1..=366).contains(&days) {
        return Err(INVALID);
    }
    // ICS 的 DTEND 不含当天，桌面月历的结束日期包含当天。
    Ok(Duration::days(days - 1))
}

fn duration_days(raw: &str) -> Option<i64> {
    let mut rest = raw.trim_start_matches('+').strip_prefix('P')?;
    if let Some(weeks) = rest.strip_suffix('W') {
        return Some(i64::from(weeks.parse::<u32>().ok()?) * 7);
    }
    let mut seconds = 0;
    if let Some((days, tail)) = rest.split_once('D') {
        seconds = i64::from(days.parse::<u32>().ok()?) * 86_400;
        rest = tail;
    }
    if let Some(mut time) = rest.strip_prefix('T') {
        for (unit, scale) in [('H', 3600), ('M', 60), ('S', 1)] {
            if let Some((num, tail)) = time.split_once(unit) {
                seconds += i64::from(num.parse::<u32>().ok()?) * scale;
                time = tail;
            }
        }
        rest = time;
    }
    (rest.is_empty() && seconds % 86_400 == 0).then_some(seconds / 86_400)
}

fn midnight(date: NaiveDate) -> DateTime<Tz> {
    date.and_time(chrono::NaiveTime::MIN)
        .and_utc()
        .with_timezone(&Tz::UTC)
}

fn occurrences<'a>(
    entry: &'a Entry,
    start: NaiveDate,
    horizon: NaiveDate,
) -> Result<impl Iterator<Item = NaiveDate> + 'a, &'static str> {
    let first = midnight(start);
    let mut rules = Vec::new();
    for rule in &entry.rules {
        let raw = rule.to_ascii_uppercase();
        // 超长间隔可能超出 rrule 的 u16 表示范围，此时只保留起始日。
        if let Some(interval) = raw.split(';').find_map(|s| s.strip_prefix("INTERVAL=")) {
            if interval.parse::<i64>().map_err(|_| INVALID)? > (horizon - start).num_days() {
                continue;
            }
        }
        let mut rule: RRule<Unvalidated> = raw.parse().map_err(|_| INVALID)?;
        // 原版把零次和零间隔视为省略该参数。
        if rule.get_count() == Some(0) {
            rule = rule.count(u32::MAX);
        }
        if rule.get_interval() == 0 {
            rule = rule.interval(1);
        }
        match rule.get_freq() {
            Frequency::Yearly => {
                // 仅指定 BYMONTHDAY 时，原版 ical.js 沿用起始月份。
                if !rule.get_by_month_day().is_empty()
                    && rule.get_by_month().is_empty()
                    && rule.get_by_weekday().is_empty()
                {
                    rule = rule.by_month(&[chrono::Month::try_from(start.month() as u8).unwrap()]);
                }
            }
            Frequency::Monthly | Frequency::Weekly | Frequency::Daily if !raw.contains("BY") => {}
            _ => return Err(INVALID),
        }
        let until = rule
            .get_until()
            .map_or(horizon, |limit| limit.date_naive().min(horizon));
        if until < start {
            continue;
        }
        let rule = rule.until(midnight(until));
        let count = rule.get_count().unwrap_or(u32::MAX);
        let set = recurrence_set(rule, first)?;
        rules.push((&set).into_iter().take(count as usize));
    }
    Ok(std::iter::once(start)
        .chain(entry.added.iter().copied())
        .chain(rules.into_iter().flatten().map(|dt| dt.date_naive())))
}

fn recurrence_set(rule: RRule<Unvalidated>, first: DateTime<Tz>) -> Result<RRuleSet, &'static str> {
    let mut set = RRuleSet::new(first).limit();
    // ical.js 对每个月份分别使用 BYSETPOS，COUNT 仍按合并后的日期计算。
    if rule.get_by_month().len() > 1
        && !rule.get_by_set_pos().is_empty()
        && !rule.get_by_weekday().is_empty()
    {
        for &month in rule.get_by_month() {
            let monthly = rule
                .clone()
                .by_month(&[chrono::Month::try_from(month).map_err(|_| INVALID)?])
                .validate(first)
                .map_err(|_| INVALID)?;
            set = set.rrule(monthly);
        }
    } else {
        set = set.rrule(rule.validate(first).map_err(|_| INVALID)?);
    }
    Ok(set)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(entries: &[&str]) -> Result<ParsedCalendar, String> {
        let mut ics = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nX-WR-CALNAME:假日\r\n".to_owned();
        for entry in entries {
            ics.push_str(&format!("BEGIN:VEVENT\r\n{entry}\r\nEND:VEVENT\r\n"));
        }
        parse(&(ics + "END:VCALENDAR"), 2026)
    }

    fn starts(rule: &str, first: &str) -> Vec<String> {
        feed(&[&format!("SUMMARY:节日\nDTSTART:{first}\nRRULE:{rule}")])
            .unwrap()
            .events
            .iter()
            .map(|event| event.start_date.to_string())
            .collect()
    }

    #[test]
    fn apple_dates_are_unfolded_deduplicated_and_stably_sorted() {
        let holiday = "UID:holiday\r\nSUMMARY;LANGUAGE=zh_HK:元旦\r\n （休）\r\nDTSTART;VALUE=DATE:20261231\r\nDTEND;VALUE=DATE:20270104";
        let result = feed(&[
            "SUMMARY:元旦（班）\nDTSTART;VALUE=DATE:20270109",
            holiday,
            holiday,
            "SUMMARY:节日\\,纪念日\nDTSTART:20261231",
            "SUMMARY:会议\nDTSTART:20261231T170000Z",
            "SUMMARY:无起始日\nDTEND:20270101",
        ])
        .unwrap();
        assert_eq!(
            serde_json::to_value(result).unwrap(),
            serde_json::json!({
                "name": "假日", "events": [
                    {"title": "元旦（休）", "startDate": "2026-12-31", "endDate": "2027-01-03"},
                    {"title": "节日,纪念日", "startDate": "2026-12-31", "endDate": "2026-12-31"},
                    {"title": "元旦（班）", "startDate": "2027-01-09", "endDate": "2027-01-09"}
                ]
            })
        );
    }

    #[test]
    fn lower_case_calendar_keeps_spaces_at_line_folds() {
        let input = concat!(
            "begin:vcalendar\nname:School\nbegin:vevent\nsummary:Spring \n break\n",
            "dtstart:20260301\ndtend:20260303T000000Z\nend:vevent\nend:vcalendar"
        );
        let result = parse(input, 2026).unwrap();
        assert_eq!(result.name, "School");
        assert_eq!(result.events[0].title, "Spring break");
        assert_eq!(result.events[0].end_date.to_string(), "2026-03-02");
    }

    #[test]
    fn unrelated_components_do_not_hide_or_replace_holidays() {
        let input = concat!(
            "BEGIN:VCALENDAR\nNAME:假日\n",
            "BEGIN:VAVAILABILITY\nBEGIN:AVAILABLE\nDTSTART:20260201T090000Z\n",
            "END:AVAILABLE\nEND:VAVAILABILITY\n",
            "BEGIN:VEVENT\nSUMMARY:元旦\nDTSTART;VALUE=DATE:20260101\n",
            "BEGIN:VLOCATION\nUID:12345\nNAME:Home\nEND:VLOCATION\n",
            "BEGIN:VRESOURCE\nNAME:会议\n 室\nEND:VRESOURCE\n",
            "BEGIN:PARTICIPANT\nSUMMARY:参与者\nEND:PARTICIPANT\n",
            "begin:x-metadata\nSUMMARY:附加信息\nend:x-metadata\n",
            "DTEND:20260103\nEND:VEVENT\nEND:VCALENDAR"
        );
        let calendar = parse(input, 2026).unwrap();
        assert_eq!(calendar.events.len(), 1);
        let event = &calendar.events[0];
        assert_eq!(event.title, "元旦");
        assert_eq!(event.start_date.to_string(), "2026-01-01");
        assert_eq!(event.end_date.to_string(), "2026-01-02");
    }

    #[test]
    fn overrides_and_cancellations_only_affect_the_matching_uid() {
        let result = feed(&[
            "UID:a\nSUMMARY:A\nDTSTART:20260101\nRRULE:FREQ=YEARLY;COUNT=3",
            "UID:a\nRECURRENCE-ID;VALUE=DATE:20270101\nSTATUS:CANCELLED",
            "UID:a\nRECURRENCE-ID:20280101\nSUMMARY:顺延\nDTSTART:20280103",
            "UID:b\nSUMMARY:B\nDTSTART:20270101\nRDATE:20280101",
            "UID:c\nSUMMARY:已取消\nDTSTART:20260102\nSTATUS:CANCELLED",
        ])
        .unwrap();
        let titles: Vec<_> = result.events.iter().map(|e| e.title.as_str()).collect();
        assert_eq!(titles, ["A", "B", "B", "顺延"]);
    }

    #[test]
    fn additional_and_excluded_dates_preserve_duration() {
        let result = feed(&[
            concat!(
                "SUMMARY:五月的最后一个星期一\nDTSTART:20250526\nDURATION:P2D\n",
                "RRULE:FREQ=YEARLY;COUNT=4;BYDAY=-1MO;BYMONTH=5\n",
                "EXDATE;VALUE=DATE:20260525,20270531\nRDATE;VALUE=DATE:20260601"
            ),
            "SUMMARY:跨年\nDTSTART:20261231\nDTEND:20270103\nRRULE:FREQ=YEARLY;COUNT=4\nEXDATE:20271231,20281231",
        ]).unwrap();
        let ends: Vec<_> = result
            .events
            .iter()
            .map(|e| e.end_date.to_string())
            .collect();
        assert_eq!(
            ends,
            [
                "2025-05-27",
                "2026-06-02",
                "2027-01-02",
                "2028-05-30",
                "2030-01-02"
            ]
        );
    }

    #[test]
    fn yearly_rules_respect_until_month_and_weekday() {
        for byday in ["BYDAY=4TH", "BYDAY=TH;BYSETPOS=4"] {
            assert_eq!(
                starts(
                    &format!("FREQ=YEARLY;BYMONTH=11;{byday};UNTIL=20281123"),
                    "20261126"
                ),
                ["2026-11-26", "2027-11-25", "2028-11-23"]
            );
        }
        assert_eq!(
            starts("FREQ=YEARLY;BYMONTHDAY=10,12;COUNT=3", "20260110"),
            ["2026-01-10", "2026-01-12", "2027-01-10"]
        );
        assert_eq!(
            starts(
                "FREQ=YEARLY;INTERVAL=2;BYMONTH=1,7;BYDAY=TH;BYSETPOS=1;COUNT=3",
                "20260101"
            ),
            ["2026-01-01", "2026-07-02", "2028-01-06"]
        );
        for suffix in ["", ";BYMONTH=2", ";BYMONTH=2;BYMONTHDAY=29"] {
            assert_eq!(
                starts(&format!("FREQ=YEARLY;COUNT=3{suffix}"), "20240229"),
                ["2024-02-29", "2028-02-29", "2032-02-29"]
            );
        }
    }

    #[test]
    fn expands_simple_repeats_up_to_ten_years() {
        for (frequency, next) in [
            ("MONTHLY", "2026-03-01"),
            ("WEEKLY", "2026-01-15"),
            ("DAILY", "2026-01-03"),
        ] {
            assert_eq!(
                starts(&format!("FREQ={frequency};COUNT=2;INTERVAL=2"), "20260101"),
                ["2026-01-01", next]
            );
        }
        assert_eq!(
            starts("FREQ=YEARLY", "20260101").last().unwrap(),
            "2036-01-01"
        );
        for rule in [
            "FREQ=DAILY;INTERVAL=99999999",
            "FREQ=WEEKLY;INTERVAL=99999999",
            "FREQ=YEARLY;BYMONTH=2;BYDAY=MO,TU,WE,TH,FR,SA,SU;BYMONTHDAY=30",
        ] {
            assert_eq!(starts(rule, "20260101"), ["2026-01-01"]);
        }
    }

    #[test]
    fn rejects_invalid_ranges_invalid_rules_and_too_many_occurrences() {
        assert_eq!(
            parse("<html>not a calendar</html>", 2026).unwrap_err(),
            INVALID
        );
        for fields in [
            "DTSTART;VALUE=DATE:20260230",
            "DTSTART;VALUE=DATE:20260101,20260102",
            "DTSTART:20260101\nEXDATE:20260230",
            "DTSTART;VALUE=DATE:20260101T150000Z",
            "DTSTART:20260102\nDTEND:20260101",
            "DTSTART:20260102\nDURATION:P367D",
            "DTSTART:20260102\nDURATION:PT20H",
            "DTSTART:20260102\nRRULE:FREQ=SECONDLY",
            "DTSTART:20260102\nRRULE:FREQ=WEEKLY;BYDAY=MO",
            "DTSTART:20000101\nRRULE:FREQ=DAILY",
        ] {
            assert_eq!(
                feed(&[&format!("SUMMARY:假日\n{fields}")]).unwrap_err(),
                INVALID,
                "{fields}"
            );
        }
        assert_eq!(feed(&[]).unwrap_err(), EMPTY);
        assert_eq!(
            feed(&["SUMMARY:会议\nDTSTART:20260101T120000Z"]).unwrap_err(),
            EMPTY
        );
    }
}
