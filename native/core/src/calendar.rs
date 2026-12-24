use crate::{
    holidays::{format_range, HolidayOption, Holidays},
    lunar,
    sources::{self, Subscription},
    subscriptions, Request,
};
use chrono::{Datelike, Duration, Months, NaiveDate};
use serde::Serialize;
use std::path::Path;

#[derive(Clone, Serialize)]
pub struct EventGroup {
    pub name: String,
    pub color: String,
    pub events: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthEvent {
    pub name: String,
    pub color: String,
    pub title: String,
    pub range: String,
    pub jump_date: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Day {
    pub date: String,
    pub day: u32,
    pub weekday: String,
    pub label: String,
    pub lunar: String,
    pub occasion: String,
    pub badge: String,
    pub in_month: bool,
    pub events: Vec<String>,
    pub event_description: String,
    pub dots: Vec<String>,
    pub groups: Vec<EventGroup>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Month {
    pub title: String,
    pub weekdays: Vec<String>,
    pub days: Vec<Day>,
    pub selected: Day,
    pub countdown: String,
    pub missing_schedule: bool,
    pub holidays: Vec<HolidayOption>,
    pub month_events: Vec<MonthEvent>,
    pub has_subscriptions: bool,
    pub has_enabled_subscriptions: bool,
    pub subscription_error: bool,
    pub ics_error: String,
}

const WEEKDAYS: [&str; 7] = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];

pub fn month(request: &Request) -> Option<Month> {
    let today = request.today.parse::<NaiveDate>().ok()?;
    let selected = request.selected.parse::<NaiveDate>().ok()?;
    let first = if request.view_month.is_empty() {
        selected.with_day(1)?
    } else {
        format!("{}-01", request.view_month)
            .parse::<NaiveDate>()
            .ok()?
    };
    if !(1901..=2099).contains(&first.year()) || !(1901..=2099).contains(&selected.year()) {
        return None;
    }
    let mut weekdays = WEEKDAYS.map(str::to_string).to_vec();
    let offset = if request.monday_first {
        weekdays.rotate_left(1);
        first.weekday().num_days_from_monday()
    } else {
        first.weekday().num_days_from_sunday()
    };
    let start = first - Duration::days(offset.into());
    let dir = Path::new(&request.data_dir);
    let holidays = Holidays::load(dir, request.show_holidays);
    let mut sources = sources::read(dir).unwrap_or_default();
    let mut ics_error = String::new();
    if !request.ics.is_empty() {
        match subscriptions::parse(&request.ics, today.year()) {
            Ok(calendar) => sources.push(Subscription::local(calendar, &request.ics_name, today)),
            Err(message) => ics_error = message,
        }
    }
    let has_subscriptions = !sources.is_empty();
    sources.retain(|s| s.info.enabled);
    let day = |date| build_day(date, first, &holidays, &sources);
    Some(Month {
        title: format!("{}年{}月", first.year(), first.month()),
        weekdays,
        days: (0..42).map(|i| day(start + Duration::days(i))).collect(),
        selected: day(selected),
        countdown: holidays.countdown(today),
        missing_schedule: holidays.missing(selected),
        holidays: holidays.options(first.year()),
        month_events: month_events(first, &sources),
        has_subscriptions,
        has_enabled_subscriptions: !sources.is_empty(),
        subscription_error: sources.iter().any(|s| !s.info.error.is_empty()),
        ics_error,
    })
}

fn build_day(
    date: NaiveDate,
    first: NaiveDate,
    holidays: &Holidays,
    sources: &[Subscription],
) -> Day {
    let (lunar, short) = lunar::labels(date);
    let (label, occasion, badge) = holidays.labels(date);
    let mut day = Day {
        date: date.to_string(),
        day: date.day(),
        weekday: WEEKDAYS[date.weekday().num_days_from_sunday() as usize].into(),
        in_month: date.with_day(1) == Some(first),
        label: if label.is_empty() { short } else { label }.into(),
        lunar,
        occasion,
        badge: badge.into(),
        events: Vec::new(),
        event_description: String::new(),
        dots: Vec::new(),
        groups: Vec::new(),
    };
    let mut visible = Vec::new();
    for source in sources {
        let mut titles = Vec::new();
        for event in source
            .events
            .iter()
            .filter(|e| e.start_date <= date && e.end_date >= date)
        {
            visible.push((&source.info, event));
            day.events.push(event.title.clone());
            titles.push(if event.start_date == event.end_date {
                event.title.clone()
            } else {
                format!(
                    "{} · {}",
                    event.title,
                    format_range(event.start_date, event.end_date)
                )
            });
        }
        if !titles.is_empty() {
            let info = &source.info;
            day.groups.push(EventGroup {
                name: info.name.clone(),
                color: info.color.clone(),
                events: titles.join("、"),
            });
        }
    }
    // 详情保留来源顺序，日期格的圆点与悬停提示则按事件起始日排列。
    visible.sort_by_key(|(_, event)| event.start_date);
    let mut descriptions = Vec::with_capacity(visible.len());
    for (info, event) in visible {
        if !day.dots.contains(&info.color) {
            day.dots.push(info.color.clone());
        }
        descriptions.push(format!("{}（{}）", event.title, info.name));
    }
    day.event_description = descriptions.join("、");
    day
}

fn month_events(first: NaiveDate, sources: &[Subscription]) -> Vec<MonthEvent> {
    let next = first + Months::new(1);
    let mut visible: Vec<_> = sources
        .iter()
        .flat_map(|s| {
            s.events
                .iter()
                .filter(|e| e.start_date < next && e.end_date >= first)
                .map(|event| (&s.info, event))
        })
        .collect();
    visible.sort_by_key(|(_, event)| event.start_date);
    visible
        .into_iter()
        .map(|(info, event)| MonthEvent {
            name: info.name.clone(),
            color: info.color.clone(),
            title: event.title.clone(),
            range: format_range(event.start_date, event.end_date),
            jump_date: first.max(event.start_date).to_string(),
        })
        .collect()
}
