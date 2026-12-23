use chrono::NaiveDate;
use std::ops::Range;

pub struct Event {
    pub dates: Range<NaiveDate>,
    pub title: String,
}

pub fn events(ics: &str) -> Vec<Event> {
    let text = ics
        .replace("\r\n", "\n")
        .replace("\n ", "")
        .replace("\n\t", "");
    text.split("BEGIN:VEVENT\n")
        .skip(1)
        .filter_map(|block| parse(block.split_once("\nEND:VEVENT")?.0))
        .collect()
}

fn parse(block: &str) -> Option<Event> {
    let (mut start, mut end, mut title) = (None, None, None);
    for line in block.lines() {
        let Some((field, value)) = line.split_once(':') else {
            continue;
        };
        match field.split(';').next()? {
            "DTSTART" => start = Some(NaiveDate::parse_from_str(value, "%Y%m%d").ok()?),
            "DTEND" => end = Some(NaiveDate::parse_from_str(value, "%Y%m%d").ok()?),
            "SUMMARY" => {
                title = Some(
                    value
                        .trim()
                        .replace("\\,", ",")
                        .replace("\\;", ";")
                        .replace("\\n", " "),
                )
            }
            "RRULE" | "RECURRENCE-ID" | "RDATE" => return None,
            "STATUS" if value == "CANCELLED" => return None,
            _ => {}
        }
    }
    let start = start?;
    // iCalendar 全天事件的 DTEND 指向结束后的第一天。
    let end = end.or_else(|| start.succ_opt())?;
    let title = title.filter(|title| !title.is_empty())?;
    (start < end).then_some(Event {
        dates: start..end,
        title,
    })
}
