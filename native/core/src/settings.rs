use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Request {
    pub today: String,
    pub selected: String,
    pub view_month: String,
    pub data_dir: String,
    pub monday_first: bool,
    pub show_holidays: bool,
    pub ics: String,
    pub ics_name: String,
}

impl Default for Request {
    fn default() -> Self {
        Self {
            today: String::new(),
            selected: String::new(),
            view_month: String::new(),
            data_dir: String::new(),
            monday_first: false,
            show_holidays: true,
            ics: String::new(),
            ics_name: String::new(),
        }
    }
}
