use chrono::{Datelike, NaiveDate};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Holiday {
    name: String,
    start_date: NaiveDate,
    end_date: NaiveDate,
    comp_days: Vec<NaiveDate>,
}

#[derive(Deserialize)]
struct Calendar {
    #[serde(rename = "Years")]
    years: BTreeMap<u32, Vec<Holiday>>,
}

static HOLIDAYS: LazyLock<Vec<Holiday>> = LazyLock::new(|| {
    let file: Calendar = serde_json::from_str(include_str!("../../../holidays.json")).unwrap();
    file.years.into_values().flatten().collect()
});

pub fn labels(date: NaiveDate, enabled: bool) -> (&'static str, String, &'static str) {
    if enabled {
        for h in HOLIDAYS.iter() {
            if (h.start_date..=h.end_date).contains(&date) {
                return (&h.name, format!("{} · 放假", h.name), "休");
            }
            if h.comp_days.contains(&date) {
                return ("补班", "调休补班".into(), "班");
            }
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

pub fn countdown(today: NaiveDate) -> String {
    let Some(next) = HOLIDAYS
        .iter()
        .filter(|h| h.end_date >= today)
        .min_by_key(|h| h.start_date)
    else {
        return "暂无后续假期安排".into();
    };
    let name = format!("{}年{}", next.start_date.year(), next.name);
    let days = (next.start_date - today).num_days();
    if days <= 0 {
        format!("{name} · 今天是假期")
    } else {
        format!("距离 {name} 还有 {days} 天")
    }
}
