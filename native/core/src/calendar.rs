use super::{holidays, lunar, subscriptions, Request};
use chrono::{Datelike, Duration, NaiveDate};
use serde::Serialize;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Day {
    pub date: String,
    pub day: u32,
    pub label: String,
    pub lunar: String,
    pub occasion: String,
    pub badge: String,
    pub in_month: bool,
    pub events: Vec<String>,
}

#[derive(Clone, Serialize)]
pub struct Month {
    pub title: String,
    pub weekdays: Vec<String>,
    pub days: Vec<Day>,
    pub countdown: String,
}

pub fn month(request: &Request) -> Option<Month> {
    let today = request.today.parse::<NaiveDate>().ok()?;
    let selected = request.selected.parse::<NaiveDate>().ok()?;
    if !(1901..=2099).contains(&selected.year()) {
        return None;
    }
    let first = selected.with_day(1)?;
    let mut weekdays: Vec<_> = "日一二三四五六".chars().map(|d| format!("周{d}")).collect();
    let offset = if request.monday_first {
        weekdays.rotate_left(1);
        first.weekday().num_days_from_monday()
    } else {
        first.weekday().num_days_from_sunday()
    };
    let start = first - Duration::days(offset.into());
    let subscriptions = subscriptions::events(&request.ics);
    let days = (0..42)
        .map(|i| {
            let date = start + Duration::days(i);
            let (lunar, short) = lunar::labels(date);
            let (label, occasion, badge) = holidays::labels(date, request.show_holidays);
            Day {
                date: date.to_string(),
                day: date.day(),
                in_month: date.month() == first.month(),
                label: if label.is_empty() { short } else { label }.into(),
                lunar,
                occasion,
                badge: badge.into(),
                events: subscriptions
                    .iter()
                    .filter(|event| event.dates.contains(&date))
                    .map(|event| event.title.clone())
                    .collect(),
            }
        })
        .collect();
    Some(Month {
        title: format!("{}年{}月", first.year(), first.month()),
        weekdays,
        days,
        countdown: if request.show_holidays {
            holidays::countdown(today)
        } else {
            String::new()
        },
    })
}
