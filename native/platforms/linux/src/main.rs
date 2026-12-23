use chrono::{Datelike, Local, Months, NaiveDate};
use gtk::{glib, prelude::*, Align, Button, Label, Orientation, ResponseType};
use opencalendar_core::{month, Day, Request};
use serde::{Deserialize, Serialize};
use std::{
    cell::{Cell, RefCell},
    fs,
    path::PathBuf,
    rc::Rc,
};

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
enum Surface {
    #[default]
    Glass,
    White,
    Blue,
    Mint,
    Pink,
    Dark,
}

const COLORS: [(Surface, &str, &str); 6] = [
    (Surface::Glass, "渐变玻璃", "glass"),
    (Surface::White, "纯白", "white"),
    (Surface::Blue, "雾蓝", "blue"),
    (Surface::Mint, "薄荷绿", "mint"),
    (Surface::Pink, "浅粉", "pink"),
    (Surface::Dark, "深灰蓝", "dark"),
];

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
struct Settings {
    surface: Surface,
    monday_first: bool,
    hide_lunar: bool,
    hide_badges: bool,
    hide_holidays: bool,
}

struct Calendar {
    selected: Cell<NaiveDate>,
    settings: Cell<Settings>,
    file: PathBuf,
    title: Label,
    body: gtk::Box,
    ics: RefCell<String>,
}

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("com.local.OpenCalendar.Preview")
        .build();
    app.connect_activate(open);
    app.run()
}

fn open(app: &gtk::Application) {
    if let Some(window) = app.active_window() {
        window.present();
        return;
    }
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("OpenCalendar")
        .default_width(420)
        .resizable(false)
        .decorated(false)
        .build();
    window.add_css_class("calendar-window");
    let css = gtk::CssProvider::new();
    css.load_from_data(include_str!("calendar.css"));
    gtk::style_context_add_provider_for_display(
        &gtk::prelude::WidgetExt::display(&window),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let file = glib::user_config_dir().join("opencalendar-native/settings.json");
    let settings: Settings = fs::read(&file)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    let calendar = Rc::new(Calendar {
        selected: Cell::new(Local::now().date_naive()),
        settings: Cell::new(settings),
        file,
        title: Label::new(None),
        body: gtk::Box::new(Orientation::Vertical, 12),
        ics: Default::default(),
    });

    let content = gtk::Box::new(Orientation::Vertical, 12);
    let surface = glass(&content);
    surface.set_css_classes(&["surface", COLORS[settings.surface as usize].2]);
    let bar = gtk::Box::new(Orientation::Horizontal, 4);
    calendar.title.set_xalign(0.0);
    calendar.title.set_hexpand(true);
    calendar.title.add_css_class("month-title");
    bar.append(&calendar.title);
    let navigation = gtk::Box::new(Orientation::Horizontal, 0);
    navigation.add_css_class("lens");
    for (icon, name, offset) in [
        ("go-previous-symbolic", "上个月", -1),
        ("", "今天", 0),
        ("go-next-symbolic", "下个月", 1),
    ] {
        let button = if offset == 0 {
            Button::with_label(name)
        } else {
            Button::from_icon_name(icon)
        };
        button.set_tooltip_text(Some(name));
        let view = calendar.clone();
        button.connect_clicked(move |_| {
            let date = view.selected.get();
            view.select(match offset {
                -1 => date - Months::new(1),
                1 => date + Months::new(1),
                _ => Local::now().date_naive(),
            });
        });
        navigation.append(&button);
    }
    bar.append(&navigation);
    bar.append(&calendar.preferences(&surface, &window));
    let close = Button::from_icon_name("window-close-symbolic");
    close.set_tooltip_text(Some("关闭"));
    let parent = window.downgrade();
    close.connect_clicked(move |_| {
        if let Some(window) = parent.upgrade() {
            window.close();
        }
    });
    bar.append(&close);
    let handle = gtk::WindowHandle::new();
    handle.set_child(Some(&bar));
    content.append(&handle);
    content.append(&calendar.body);
    calendar.render();
    let mut today = Local::now().date_naive();
    let weak = Rc::downgrade(&calendar);
    glib::timeout_add_seconds_local(60, move || {
        let Some(calendar) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        let next = Local::now().date_naive();
        if next != today {
            if calendar.selected.get() == today {
                calendar.selected.set(next);
            }
            today = next;
            calendar.render();
        }
        glib::ControlFlow::Continue
    });
    window.set_child(Some(&surface));
    window.present();
}

fn glass(content: &gtk::Box) -> gtk::Overlay {
    let surface = gtk::Overlay::new();
    surface.set_overflow(gtk::Overflow::Hidden);
    let light = gtk::DrawingArea::new();
    surface.set_child(Some(&light));
    surface.add_overlay(content);
    surface.set_measure_overlay(content, true);

    let point = Rc::new(Cell::new((80.0, 0.0)));
    let position = point.clone();
    light.set_draw_func(move |_, cr, _, _| {
        let (x, y) = position.get();
        let glow = gtk::cairo::RadialGradient::new(x, y, 0.0, x, y, 150.0);
        glow.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, 0.23);
        glow.add_color_stop_rgba(1.0, 1.0, 1.0, 1.0, 0.0);
        let _ = cr.set_source(&glow);
        let _ = cr.paint();
    });
    if surface.settings().property::<bool>("gtk-enable-animations") {
        let motion = gtk::EventControllerMotion::new();
        motion.connect_motion(move |_, x, y| {
            point.set((x, y));
            light.queue_draw();
        });
        surface.add_controller(motion);
    }
    surface
}

impl Calendar {
    fn select(self: &Rc<Self>, date: NaiveDate) {
        if (1901..=2099).contains(&date.year()) {
            self.selected.set(date);
            self.render();
        }
    }

    fn render(self: &Rc<Self>) {
        let settings = self.settings.get();
        let date = self.selected.get();
        let request = Request {
            today: Local::now().date_naive().to_string(),
            selected: date.to_string(),
            monday_first: settings.monday_first,
            show_holidays: !settings.hide_holidays,
            ics: self.ics.borrow().clone(),
        };
        let Some(data) = month(&request) else {
            self.title.set_label("无法读取月历");
            return;
        };
        self.title.set_label(&data.title);
        while let Some(child) = self.body.first_child() {
            self.body.remove(&child);
        }
        let grid = gtk::Grid::builder()
            .column_homogeneous(true)
            .row_spacing(3)
            .build();
        self.body.append(&grid);
        for (column, name) in data.weekdays.iter().enumerate() {
            let label = Label::new(Some(name));
            label.set_hexpand(true);
            label.add_css_class("weekday");
            if matches!(name.as_str(), "周六" | "周日") {
                label.add_css_class("holiday");
            }
            grid.attach(&label, column as i32, 0, 1, 1);
        }
        for (index, day) in data.days.iter().enumerate() {
            let col = index % 7;
            let button = self.day_button(day, &request);
            grid.attach(&button, col as i32, (index / 7 + 1) as i32, 1, 1);
            if day.date == request.selected {
                self.body
                    .append(&self.details(day, &data.weekdays[col], &data.countdown));
            }
        }
    }

    fn day_button(self: &Rc<Self>, day: &Day, request: &Request) -> Button {
        let settings = self.settings.get();
        let button = Button::new();
        button.set_halign(Align::Center);
        button.add_css_class("day");
        if !day.in_month {
            button.add_css_class("muted");
        } else if day.badge == "休" {
            button.add_css_class("holiday");
        }
        if day.date == request.today {
            button.add_css_class("today");
        } else if day.date == request.selected {
            button.add_css_class("selected");
        }
        let face = gtk::Box::new(Orientation::Vertical, 0);
        face.set_valign(Align::Center);
        face.append(&Label::new(Some(&day.day.to_string())));
        if !settings.hide_lunar {
            let caption = Label::new(Some(&day.label));
            caption.add_css_class("caption");
            caption.set_ellipsize(gtk::pango::EllipsizeMode::End);
            face.append(&caption);
        }
        let tile = gtk::Overlay::new();
        tile.set_child(Some(&face));
        if !settings.hide_badges && !day.badge.is_empty() {
            let badge = Label::new(Some(&day.badge));
            badge.set_halign(Align::End);
            badge.set_valign(Align::Start);
            badge.add_css_class(if day.badge == "休" { "rest" } else { "work" });
            tile.add_overlay(&badge);
        }
        if !day.events.is_empty() {
            let dot = gtk::Box::new(Orientation::Horizontal, 0);
            dot.set_halign(Align::Center);
            dot.set_valign(Align::End);
            dot.add_css_class("event-dot");
            tile.add_overlay(&dot);
            button.set_tooltip_text(Some(&day.events.join("\n")));
        }
        button.set_child(Some(&tile));
        let target = day.date.parse::<NaiveDate>().unwrap();
        button.set_sensitive((1901..=2099).contains(&target.year()));
        let weak = Rc::downgrade(self);
        button.connect_clicked(move |_| {
            if let Some(view) = weak.upgrade() {
                view.select(target);
            }
        });
        button
    }

    fn details(&self, day: &Day, weekday: &str, countdown: &str) -> gtk::Box {
        let date = self.selected.get();
        let details = gtk::Box::new(Orientation::Vertical, 6);
        details.set_css_classes(&["lens", "details"]);
        let line = gtk::Box::new(Orientation::Horizontal, 7);
        let stamp = Label::new(Some(&format!("{}月{}日", date.month(), date.day())));
        stamp.add_css_class("stamp");
        line.append(&stamp);
        line.append(&Label::new(Some(weekday)));
        let occasion = Label::new(Some(&day.occasion));
        occasion.add_css_class("holiday");
        occasion.set_hexpand(true);
        occasion.set_xalign(0.0);
        occasion.set_ellipsize(gtk::pango::EllipsizeMode::End);
        line.append(&occasion);
        line.append(&Label::new(Some(&day.lunar)));
        details.append(&line);
        let events = if !self.ics.borrow().is_empty() && day.events.is_empty() {
            "当天没有订阅事件".into()
        } else {
            day.events.join("、")
        };
        for text in [events.as_str(), countdown] {
            if !text.is_empty() {
                let label = Label::new(Some(text));
                label.set_xalign(0.0);
                label.set_ellipsize(gtk::pango::EllipsizeMode::End);
                label.set_tooltip_text(Some(text));
                details.append(&label);
            }
        }
        details
    }

    fn update(self: &Rc<Self>, edit: impl FnOnce(&mut Settings)) {
        let mut settings = self.settings.get();
        edit(&mut settings);
        self.settings.set(settings);
        let save = fs::create_dir_all(self.file.parent().unwrap())
            .and_then(|_| fs::write(&self.file, serde_json::to_vec(&settings)?));
        if let Err(error) = save {
            eprintln!("保存设置失败：{error}");
        }
        self.render();
    }

    fn preferences(
        self: &Rc<Self>,
        surface: &gtk::Overlay,
        window: &gtk::ApplicationWindow,
    ) -> gtk::MenuButton {
        let menu = gtk::MenuButton::builder()
            .icon_name("emblem-system-symbolic")
            .build();
        menu.set_tooltip_text(Some("个性化"));
        let popover = gtk::Popover::new();
        let panel = gtk::Box::new(Orientation::Vertical, 8);
        let options = self.settings.get();
        let color = gtk::DropDown::from_strings(&COLORS.map(|(_, name, _)| name));
        color.set_selected(options.surface as u32);
        let view = self.clone();
        let surface = surface.downgrade();
        color.connect_selected_notify(move |button| {
            let (style, _, class) = COLORS[button.selected() as usize];
            if let Some(surface) = surface.upgrade() {
                surface.set_css_classes(&["surface", class]);
            }
            view.update(|settings| settings.surface = style);
        });
        panel.append(&Label::new(Some("全局底色")));
        panel.append(&color);
        let toggles: [(&str, bool, fn(&mut Settings, bool)); 4] = [
            ("周一为每周开始", options.monday_first, |s, b| {
                s.monday_first = b
            }),
            ("显示农历", !options.hide_lunar, |s, b| {
                s.hide_lunar = !b
            }),
            ("显示休班标记", !options.hide_badges, |s, b| {
                s.hide_badges = !b
            }),
            ("法定节假日", !options.hide_holidays, |s, b| {
                s.hide_holidays = !b
            }),
        ];
        for (name, active, edit) in toggles {
            let button = gtk::CheckButton::with_label(name);
            button.set_active(active);
            let view = self.clone();
            button.connect_toggled(move |b| view.update(|s| edit(s, b.is_active())));
            panel.append(&button);
        }
        let load = Button::with_label("打开本地日历 (.ics)");
        load.set_tooltip_text(Some("显示非重复的全天事件，本次运行有效"));
        let clear = Button::with_label("移除本地日历");
        clear.set_visible(false);
        let view = self.clone();
        clear.connect_clicked(move |button| {
            view.ics.borrow_mut().clear();
            button.set_visible(false);
            view.render();
        });
        panel.append(&load);
        panel.append(&clear);
        let view = self.clone();
        let parent = window.downgrade();
        load.connect_clicked(move |_| {
            let dialog = gtk::FileChooserNative::new(
                Some("选择全天事件日历"),
                parent.upgrade().as_ref(),
                gtk::FileChooserAction::Open,
                Some("打开"),
                Some("取消"),
            );
            let filter = gtk::FileFilter::new();
            filter.add_pattern("*.ics");
            dialog.add_filter(&filter);
            let view = view.clone();
            let clear = clear.clone();
            dialog.connect_response(move |dialog, response| {
                if response == ResponseType::Accept {
                    if let Some(path) = dialog.file().and_then(|file| file.path()) {
                        match fs::read_to_string(path) {
                            Ok(text) => {
                                view.ics.replace(text);
                                clear.set_visible(true);
                                view.render();
                            }
                            Err(error) => eprintln!("读取日历失败：{error}"),
                        }
                    }
                }
                dialog.destroy();
            });
            dialog.show();
        });
        popover.set_child(Some(&panel));
        menu.set_popover(Some(&popover));
        menu
    }
}
