use crate::Calendar;
use gtk::{gio, glib};
use opencalendar_core::{
    service,
    updater::{self, Update},
    AlmanacRecord, SubscriptionInfo,
};
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::{json, Value};
use std::{path::Path, rc::Rc};

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub version: String,
    pub subscriptions: Vec<SubscriptionInfo>,
    pub subscription_error: String,
    pub presets: Vec<Preset>,
    pub colors: Vec<Marker>,
    pub update: Update,
}

#[derive(Clone, Deserialize)]
pub struct Preset {
    pub name: String,
    pub url: String,
    pub color: String,
}

#[derive(Deserialize)]
pub struct Marker {
    pub name: String,
    pub value: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Reply<T> {
    Data { data: T },
    Error { error: String },
}

fn call<T: DeserializeOwned>(request: Value) -> Result<T, String> {
    match serde_json::from_str(&service(&request.to_string())).map_err(|e| e.to_string())? {
        Reply::Data { data } => Ok(data),
        Reply::Error { error } => Err(error),
    }
}

impl State {
    pub fn load(dir: &Path) -> Self {
        call(json!({"action":"state", "dataDir":dir})).unwrap_or_else(|message| State {
            version: updater::version().into(),
            subscription_error: message,
            ..Default::default()
        })
    }
}

impl Calendar {
    pub fn request<T: DeserializeOwned + Send + 'static>(
        self: &Rc<Self>,
        mut request: Value,
        done: impl FnOnce(&Rc<Self>, Result<T, String>) + 'static,
    ) {
        request["today"] = json!(self.today.get());
        request["dataDir"] = json!(self.dir);
        let view = self.clone();
        glib::spawn_future_local(async move {
            let result = gio::spawn_blocking(move || call(request)).await.unwrap();
            done(&view, result);
        });
    }

    pub fn sync(self: &Rc<Self>) {
        let show = !self.settings.borrow().hide_holidays;
        self.request::<bool>(json!({"action":"sync","showHolidays":show}), |view, _| {
            view.reload_sources();
        });
    }

    pub fn reload_sources(self: &Rc<Self>) {
        self.state.replace(State::load(&self.dir));
        self.render();
        if self.prefs.subscription_list_open() {
            self.render_page();
        }
    }

    pub fn almanac(self: &Rc<Self>) {
        let key = self.settings.borrow().api_key.clone();
        self.almanac.take();
        if key.is_empty() {
            return;
        }
        let date = self.selected.get();
        let request = json!({"action":"almanac", "date":date, "apiKey":key});
        if date == self.today.get() {
            let mut cached = request.clone();
            cached["dataDir"] = json!(self.dir);
            cached["today"] = json!(date);
            cached["cachedOnly"] = json!(true);
            self.almanac.replace(call(cached).unwrap_or_default());
        }
        self.request::<Option<AlmanacRecord>>(request, move |view, result| {
            if let Ok(Some(record)) = result {
                if record.date == view.selected.get() && view.settings.borrow().api_key == key {
                    view.almanac.replace(Some(record));
                    view.render();
                }
            }
        });
    }

    pub fn check_update(self: &Rc<Self>, manual: bool) {
        if (!manual && self.settings.borrow().skip_updates) || self.checking.replace(true) {
            return;
        }
        self.refresh_about();
        self.request::<Update>(
            json!({"action":"checkUpdate","manual":manual}),
            |view, result| {
                view.checking.set(false);
                match result {
                    Ok(update) => view.state.borrow_mut().update = update,
                    Err(_) => view.state.borrow_mut().update.failed = true,
                }
                view.refresh_about();
                view.update_badge();
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_core_state_and_reports_action_errors() {
        let dir = glib::mkdtemp(std::env::temp_dir().join("calendar-XXXXXX")).unwrap();
        let state = State::load(&dir);
        assert_eq!(state.version, updater::version());
        assert_eq!(state.presets.len(), 4);
        assert_eq!(state.colors.len(), 5);
        let invalid = call::<bool>(json!({"action":"add", "dataDir":dir, "today":"2026-12-22",
            "url":"http://example.com/calendar.ics","color":"#e14955","name":"测试"}));
        assert!(invalid.is_err());
        let empty: Option<AlmanacRecord> = call(json!({"action":"almanac","dataDir":dir,
            "today":"2026-12-22","date":"2026-12-22","apiKey":""}))
        .unwrap();
        assert!(empty.is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
