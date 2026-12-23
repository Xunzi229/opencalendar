use opencalendar_core::{month, oc_free, oc_month, updater::newer_release, Day, Month, Request};
use std::ffi::{CStr, CString};

fn calendar(selected: &str) -> Request {
    Request {
        today: "2026-12-22".into(),
        selected: selected.into(),
        ..Request::default()
    }
}

fn day<'a>(view: &'a Month, key: &str) -> &'a Day {
    view.days.iter().find(|d| d.date == key).unwrap()
}

#[test]
fn december_grid_matches_the_desktop_calendar() {
    let mut req = calendar("2026-12-25");
    let m = month(&req).unwrap();
    assert_eq!(m.days.len(), 42);
    assert_eq!(m.days[0].date, "2026-11-29");
    assert_eq!(m.countdown, "距离 2027年元旦 还有 10 天");
    let xmas = day(&m, "2026-12-25");
    assert_eq!(xmas.label, "圣诞节");
    assert_eq!(xmas.lunar, "十一月十七");
    assert_eq!(day(&m, "2027-01-01").badge, "休");
    req.monday_first = true;
    let monday = month(&req).unwrap();
    assert_eq!(monday.weekdays[0], "周一");
    assert_eq!(monday.days[0].date, "2026-11-30");
    assert_eq!(monday.days[41].date, "2027-01-10");
}

#[test]
fn holidays_can_be_disabled_without_hiding_lunar_or_festivals() {
    let mut req = calendar("2026-02-14");
    let m = month(&req).unwrap();
    assert_eq!(day(&m, "2026-02-14").badge, "班");
    assert_eq!(day(&m, "2026-02-17").lunar, "正月初一");
    req.show_holidays = false;
    let m = month(&req).unwrap();
    assert_eq!(day(&m, "2026-02-14").occasion, "情人节");
    assert_eq!(day(&m, "2026-02-17").label, "正月");
    assert!(m.countdown.is_empty() && m.days.iter().all(|day| day.badge.is_empty()));
}

#[test]
fn supported_months_include_the_adjacent_dates() {
    for date in ["1901-01-01", "2000-02-29", "2099-12-31"] {
        let view = month(&calendar(date)).unwrap();
        assert_eq!(view.days.len(), 42);
        assert!(day(&view, date).in_month);
        assert!(view.days.iter().all(|d| !d.lunar.is_empty()));
    }
    for date in ["2100-01-01", "2026-02-29", "bad"] {
        assert!(month(&calendar(date)).is_none());
    }
}

#[test]
fn subscription_end_is_exclusive_and_lines_unfold() {
    let mut req = calendar("2026-12-31");
    req.ics="BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nDTSTART;VALUE=DATE:20261231\r\nDTEND;VALUE=DATE:20270102\r\nSUMMARY:跨年\r\n 假期\r\nEND:VEVENT\r\nEND:VCALENDAR".into();
    let m = month(&req).unwrap();
    assert_eq!(day(&m, "2026-12-31").events, ["跨年假期"]);
    assert_eq!(day(&m, "2027-01-01").events, ["跨年假期"]);
    assert!(day(&m, "2027-01-02").events.is_empty());
}

#[test]
fn native_json_round_trip() {
    let input =
        CString::new(r#"{"today":"2026-12-25","selected":"2026-12-25","mondayFirst":true}"#)
            .unwrap();
    unsafe {
        let ptr = oc_month(input.as_ptr());
        assert!(!ptr.is_null());
        let response: serde_json::Value =
            serde_json::from_slice(CStr::from_ptr(ptr).to_bytes()).unwrap();
        oc_free(ptr);
        assert_eq!(response["days"][25]["date"], "2026-12-25");
        assert_eq!(response["days"][25]["inMonth"], true);
        assert_eq!(response["weekdays"][0], "周一");
        let invalid = CString::new("{}").unwrap();
        assert!(oc_month(invalid.as_ptr()).is_null());
    }
}

#[test]
fn only_offer_newer_stable_releases() {
    assert!(newer_release("0.2.9", "v0.2.10").is_some());
    assert!(newer_release("0.2.10-preview", "v0.2.10").is_some());
    for tag in ["v0.2.9", "v0.2.11-beta", "v0.2.10", "v0.2.10/test"] {
        assert!(newer_release("0.2.10", tag).is_none());
    }
}
