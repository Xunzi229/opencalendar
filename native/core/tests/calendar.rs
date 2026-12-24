use opencalendar_core::{
    month, oc_free, oc_month, oc_service, updater::newer_release, Day, Month, Request,
};
use serde_json::{json, Value};
use std::{
    ffi::{CStr, CString},
    fs,
};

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

fn service(request: Value) -> Value {
    let input = CString::new(request.to_string()).unwrap();
    unsafe {
        let ptr = oc_service(input.as_ptr());
        assert!(!ptr.is_null());
        let response = serde_json::from_slice(CStr::from_ptr(ptr).to_bytes());
        oc_free(ptr);
        response.unwrap()
    }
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
    assert!(m.holidays.is_empty() && !m.missing_schedule);
}

#[test]
fn browsing_another_year_preserves_selection_until_a_holiday_is_chosen() {
    let mut req = calendar("2026-02-14");
    req.view_month = "2027-02".into();
    let view = month(&req).unwrap();
    assert_eq!(view.title, "2027年2月");
    assert_eq!(view.selected.date, "2026-02-14");
    assert!(!view.selected.in_month);
    assert_eq!(view.selected.occasion, "调休补班");
    let spring = view.holidays.iter().find(|h| h.label == "春节").unwrap();
    assert_eq!(spring.status, "春节 · 2月5日至13日");
    req.selected = spring.start_date.clone();
    let jumped = month(&req).unwrap();
    assert_eq!(jumped.selected.date, "2027-02-05");
    assert_eq!(jumped.selected.occasion, "春节 · 放假");
    assert_eq!(jumped.countdown, "距离 2027年元旦 还有 10 天");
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
    req.view_month = "2027-01".into();
    let january = month(&req).unwrap();
    assert_eq!(january.month_events.len(), 1);
    assert_eq!(january.month_events[0].jump_date, "2027-01-01");
    assert_eq!(january.month_events[0].range, "2026-12-31 至 2027-01-01");
}

#[test]
fn cached_and_local_calendars_share_a_dot_but_keep_their_own_details() {
    let dir = std::env::temp_dir().join(format!("opencalendar-sources-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let url = "https://example.org/calendar.ics";
    let cache = json!([{
        "info": {
            "url": url, "name": "地区", "color": "#1675dc",
            "enabled": true, "updatedAt": 1, "error": ""
        },
        "events": [{"title": "假日", "startDate": "2026-12-25", "endDate": "2026-12-25"}],
        "checked_on": "2026-12-22"
    }]);
    let mut bad_url = cache[0].clone();
    bad_url["info"]["url"] = "https://[".into();
    let mut bad_events = cache[0].clone();
    bad_events["events"] = json!([null]);
    let cache = json!([null, cache[0], bad_url, bad_events]);
    fs::write(dir.join("subscriptions.json"), cache.to_string()).unwrap();
    let mut req = calendar("2026-12-25");
    req.data_dir = dir.to_string_lossy().into_owned();
    req.ics_name = "本地".into();
    req.ics = "BEGIN:VCALENDAR\n\
               BEGIN:VEVENT\nDTSTART:20261224\nDTEND:20261226\nSUMMARY:假期\nEND:VEVENT\n\
               BEGIN:VEVENT\nDTSTART:20261225\nSUMMARY:纪念日\nEND:VEVENT\nEND:VCALENDAR"
        .into();
    let selected = month(&req).unwrap().selected;
    assert_eq!(selected.dots, ["#1675dc"]);
    assert_eq!(selected.events, ["假日", "假期", "纪念日"]);
    assert_eq!(
        selected.event_description,
        "假期（本地）、假日（地区）、纪念日（本地）"
    );
    assert_eq!(selected.groups.len(), 2);
    assert_eq!(selected.groups[0].name, "地区");
    assert_eq!(selected.groups[0].events, "假日");
    assert_eq!(selected.groups[1].name, "本地");
    assert_eq!(selected.groups[1].events, "假期 · 12月24日至25日、纪念日");

    let mut edit = json!({
        "action": "edit", "dataDir": dir, "url": url,
        "name": "地区", "color": "#e14955", "enabled": true
    });
    assert_eq!(service(edit.clone()), json!({"data": true}));
    let view = month(&req).unwrap();
    let cell = day(&view, "2026-12-25");
    assert_eq!(cell.dots, ["#1675dc", "#e14955"]);
    assert_eq!(cell.event_description, selected.event_description);
    edit["enabled"] = false.into();
    assert_eq!(service(edit), json!({"data": true}));
    req.ics = "无效日历".into();
    let hidden = month(&req).unwrap();
    assert!(hidden.has_subscriptions && !hidden.has_enabled_subscriptions);
    assert!(!hidden.ics_error.is_empty() && hidden.selected.groups.is_empty());
    assert!(hidden.month_events.is_empty() && hidden.selected.dots.is_empty());
    assert!(hidden.selected.event_description.is_empty());
    service(json!({"action": "remove", "dataDir": dir, "url": url}));
    let state = service(json!({"action": "state", "dataDir": dir}));
    fs::remove_dir_all(dir).unwrap();
    assert_eq!(state["data"]["subscriptions"], json!([]));
    assert_eq!(state["data"]["presets"].as_array().unwrap().len(), 4);
    assert_eq!(state["data"]["subscriptionError"], "");
}

#[test]
fn service_rejects_invalid_sources_and_returns_null_without_an_almanac_key() {
    let dir = std::env::temp_dir().join(format!("opencalendar-service-{}", std::process::id()));
    for url in [
        "http://example.org/?token=secret",
        "https://user:secret@example.org/",
    ] {
        let response = service(json!({
            "action": "add", "dataDir": dir, "today": "2026-12-22",
            "name": "", "color": "#1675dc", "url": url
        }));
        let error = response["error"].as_str().unwrap();
        assert!(error.contains("订阅地址") && !error.contains("secret"));
    }
    let response = service(json!({
        "action": "almanac", "dataDir": dir, "today": "2026-12-22",
        "date": "2026-12-25", "apiKey": ""
    }));
    assert_eq!(response, json!({"data": null}));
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
