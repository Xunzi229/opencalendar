use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Request {
    pub today: String,
    pub selected: String,
    pub monday_first: bool,
    pub show_holidays: bool,
    pub ics: String,
}

impl Default for Request {
    fn default() -> Self {
        Self {
            today: String::new(),
            selected: String::new(),
            monday_first: false,
            show_holidays: true,
            ics: String::new(),
        }
    }
}
