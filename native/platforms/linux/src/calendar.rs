use crate::{config::Settings, preferences::Page, ui::*, Calendar};
use chrono::{Datelike, Months, NaiveDate};
use gtk::{gdk, glib, prelude::*, Align, Button, Label};
use opencalendar_core::{month, Day, Month, Request};
use std::rc::Rc;

const FIRST_YEAR: i32 = 1901;
const LAST_YEAR: i32 = 2099;

impl Calendar {
    pub fn select(self: &Rc<Self>, date: NaiveDate) {
        self.selected.set(date);
        self.viewing.set(date.with_day(1).unwrap());
        self.holiday.set(None);
        self.almanac();
        self.render();
    }

    fn browse(self: &Rc<Self>, date: NaiveDate, keep_holiday: bool) {
        self.viewing.set(date);
        if !keep_holiday {
            self.holiday.set(None);
        }
        if let Some(index) = self.holiday.get() {
            let model = month(&self.month_request()).unwrap();
            if let Ok(date) = model.holidays[index].start_date.parse() {
                self.selected.set(date);
                self.viewing.set(date.with_day(1).unwrap());
                self.almanac();
            }
        }
        self.render();
    }

    pub fn month_request(&self) -> Request {
        let settings = self.settings.borrow();
        Request {
            today: self.today.get().to_string(),
            selected: self.selected.get().to_string(),
            view_month: self.viewing.get().format("%Y-%m").to_string(),
            data_dir: self.dir.to_string_lossy().into_owned(),
            monday_first: settings.monday_first,
            show_holidays: !settings.hide_holidays,
            ics: self.ics.borrow().clone(),
            ics_name: self.ics_name.borrow().clone(),
        }
    }

    pub fn render(self: &Rc<Self>) {
        let request = self.month_request();
        let model = month(&request).unwrap();
        let focus = GtkWindowExt::focus(&self.window)
            .filter(|widget| widget.has_css_class("day"))
            .map(|widget| widget.widget_name());
        clear(&self.body);
        self.body.append(&drag_area(&self.toolbar()));
        if let Some(active) = self.holiday.get() {
            let item = &model.holidays[active];
            let text = if item.start_date.is_empty() {
                "当前年份暂无该节假日数据"
            } else {
                &item.status
            };
            self.body.append(&label(text, "status"));
        }
        let grid = self.grid(&model, &request, focus.as_deref());
        self.body.append(&grid);
        if focus.is_some() {
            grid.child_focus(gtk::DirectionType::TabForward);
        }
        self.body.append(&self.details(&model));
        self.body.append(&self.footer(&model));
        self.window
            .set_default_size(self.window.default_width(), -1);
    }

    fn toolbar(self: &Rc<Self>) -> gtk::Box {
        let date = self.viewing.get();
        let bar = row(10);
        bar.add_css_class("calendar-toolbar");
        let title = row(0);
        title.set_hexpand(true);
        title.add_css_class("month-title");
        title.append(&self.years(date));
        let month_label = row(5);
        month_label.append(&Label::new(Some(&format!("{}月", date.month()))));
        month_label.append(&icon(Symbol::Down, 12));
        let months = gtk::Grid::builder()
            .column_homogeneous(true)
            .row_spacing(2)
            .column_spacing(2)
            .build();
        for n in 1..=12 {
            let button = self.button(&format!("{n}月"), "option", move |view| {
                view.browse(date.with_month(n).unwrap(), false);
            });
            button.set_width_request(56);
            if n == date.month() {
                button.add_css_class("chosen");
            }
            months.attach(&button, (n as i32 - 1) % 3, (n as i32 - 1) / 3, 1, 1);
        }
        title.append(&picker(&month_label, &months, false));
        bar.append(&title);

        let navigation = row(0);
        navigation.set_css_classes(&["lens", "navigation"]);
        let previous = icon_button(Symbol::Previous, "上个月");
        let next = icon_button(Symbol::Next, "下个月");
        for (button, target) in [
            (&previous, date - Months::new(1)),
            (&next, date + Months::new(1)),
        ] {
            button.set_sensitive((FIRST_YEAR..=LAST_YEAR).contains(&target.year()));
            self.on_click(button, move |view| view.browse(target, false));
        }
        navigation.append(&previous);
        navigation.append(&self.button("今天", "today-link", |view| view.select(view.today.get())));
        navigation.append(&next);
        bar.append(&navigation);

        let update = &self.state.borrow().update;
        let name = if update.available {
            format!("设置 · 发现新版本 {}", update.latest)
        } else {
            "设置".into()
        };
        let gear = icon_button(Symbol::Settings, &name);
        gear.set_css_classes(&["lens", "gear"]);
        self.on_click(&gear, |view| view.show_preferences(None));
        let badge = gtk::Overlay::new();
        badge.set_child(Some(&gear));
        if update.available {
            let marker = dot("#e5484d", 8);
            marker.set_halign(Align::End);
            marker.set_valign(Align::Start);
            marker.set_can_target(false);
            badge.add_overlay(&marker);
        }
        bar.append(&badge);
        if self.tray.borrow().is_none() {
            let close = icon_button(Symbol::Close, "退出 OpenCalendar");
            self.on_click(&close, |view| view.quit());
            bar.append(&close);
        }
        bar
    }

    fn years(self: &Rc<Self>, date: NaiveDate) -> gtk::MenuButton {
        let list = gtk::ListBox::new();
        list.set_width_request(104);
        let scroll = scrolling(&list, 250);
        let menu = picker(
            &Label::new(Some(&format!("{}年", date.year()))),
            &scroll,
            false,
        );
        let popover = menu.popover().unwrap();
        let active = date.year() - FIRST_YEAR;
        let rows = list.clone();
        popover.connect_show(move |_| {
            if rows.first_child().is_none() {
                for year in FIRST_YEAR..=LAST_YEAR {
                    rows.append(&Label::new(Some(&format!("{year}年"))));
                }
            }
            center_row(&rows, &scroll, active);
        });
        let weak = Rc::downgrade(self);
        let pop = popover.downgrade();
        list.connect_row_activated(move |_, row| {
            if let Some(pop) = pop.upgrade() {
                pop.popdown();
            }
            if let Some(view) = weak.upgrade() {
                view.browse(date.with_year(FIRST_YEAR + row.index()).unwrap(), true);
            }
        });
        menu
    }

    fn grid(self: &Rc<Self>, model: &Month, request: &Request, focus: Option<&str>) -> gtk::Grid {
        let grid = gtk::Grid::builder()
            .column_homogeneous(true)
            .row_spacing(if model.has_enabled_subscriptions {
                2
            } else {
                3
            })
            .build();
        grid.add_css_class("month-grid");
        grid.update_property(&[gtk::accessible::Property::Label(
            "月历，使用方向键移动，按回车选择日期",
        )]);
        let settings = self.settings.borrow();
        for (index, name) in model.weekdays.iter().enumerate() {
            grid.attach(&weekday(name), index as i32, 0, 1, 1);
        }
        let mut buttons = Vec::with_capacity(42);
        let tab_day = focus.unwrap_or(&request.selected);
        for (index, day) in model.days.iter().enumerate() {
            let button = day_cell(day, request, &settings);
            let date: NaiveDate = day.date.parse().unwrap();
            button.set_sensitive((FIRST_YEAR..=LAST_YEAR).contains(&date.year()));
            button.set_widget_name(&day.date);
            button.set_focusable(if focus.is_some() || model.selected.in_month {
                day.date == tab_day
            } else {
                day.in_month && day.day == 1
            });
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |button| {
                button.set_focusable(true);
                button.grab_focus();
                if let Some(view) = weak.upgrade() {
                    view.select(date);
                }
            });
            let slot = column(1);
            slot.append(&button);
            if model.has_enabled_subscriptions {
                let dots = row(2);
                dots.set_halign(Align::Center);
                dots.set_height_request(5);
                if !day.in_month {
                    dots.set_opacity(0.55);
                }
                for color in &day.dots {
                    dots.append(&dot(color, 5));
                }
                slot.append(&dots);
            }
            grid.attach(&slot, (index % 7) as i32, (index / 7 + 1) as i32, 1, 1);
            buttons.push(button);
        }
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed(move |_, key, _, _| {
            let step = match key {
                gdk::Key::Left => -1,
                gdk::Key::Right => 1,
                gdk::Key::Up => -7,
                gdk::Key::Down => 7,
                _ => return glib::Propagation::Proceed,
            };
            if let Some(index) = buttons.iter().position(|b| b.has_focus()) {
                if let Some(next) = buttons
                    .get((index as i32 + step) as usize)
                    .filter(|b| b.is_sensitive())
                {
                    next.set_focusable(true);
                    next.grab_focus();
                    buttons[index].set_focusable(false);
                }
            }
            glib::Propagation::Stop
        });
        grid.add_controller(keys);
        grid
    }

    fn details(&self, model: &Month) -> gtk::Box {
        let day = &model.selected;
        let date = self.selected.get();
        let info = self.almanac.borrow();
        let panel = column(6);
        panel.set_css_classes(&["lens", "details"]);
        let line = row(8);
        let date_pattern = if date.year() == self.viewing.get().year() {
            "%-m月%-d日"
        } else {
            "%Y年%-m月%-d日"
        };
        line.append(&label(&date.format(date_pattern).to_string(), "stamp"));
        let today = if date == self.today.get() {
            "今天 · "
        } else {
            ""
        };
        line.append(&label(&format!("{today}{}", day.weekday), "hint"));
        line.append(&flexible(&day.occasion, "occasion"));
        let moon = row(5);
        moon.add_css_class("hint");
        moon.append(&icon(Symbol::Moon, 14));
        let lunar = info
            .as_ref()
            .filter(|a| !a.lunar_month_label.is_empty() && !a.lunar_day_label.is_empty())
            .map(|a| format!("{}{}", a.lunar_month_label, a.lunar_day_label))
            .unwrap_or_else(|| day.lunar.clone());
        moon.append(&label(&lunar, "hint"));
        line.append(&moon);
        panel.append(&line);
        let extra = row(8);
        if model.missing_schedule {
            extra.append(&label("放假安排尚未收录", "hint"));
        }
        if let Some(a) = info.as_ref() {
            extra.append(&label(&format!("{} {}", a.ganzhi_year, a.zodiac), "hint"));
        }
        if extra.first_child().is_some() {
            panel.append(&extra);
        }

        if !day.groups.is_empty() {
            let events = column(6);
            events.add_css_class("detail-lines");
            for group in &day.groups {
                let line = row(9);
                line.append(&dot(&group.color, 8));
                line.append(&wrapped(&group.events, "event"));
                line.append(&event_source(&group.name));
                events.append(&line);
            }
            panel.append(&events);
        }
        if let Some(a) = info.as_ref() {
            let almanac = column(6);
            almanac.add_css_class("detail-lines");
            for (tag, text, class) in [("宜", &a.good, "rest"), ("忌", &a.bad, "work")] {
                let line = row(8);
                let badge = Label::new(Some(tag));
                badge.set_css_classes(&["almanac-tag", class]);
                badge.set_valign(Align::Start);
                line.append(&badge);
                line.append(&wrapped(text, "event"));
                almanac.append(&line);
            }
            panel.append(&almanac);
        }
        if !model.countdown.is_empty() {
            let clock = row(6);
            let image = icon(Symbol::Clock, 14);
            image.add_css_class("holiday");
            clock.append(&image);
            if let Some((before, days)) = model
                .countdown
                .strip_suffix(" 天")
                .and_then(|s| s.rsplit_once(' '))
            {
                clock.append(&label(before, "hint"));
                clock.append(&label(days, "count"));
                clock.append(&label("天", "hint"));
            } else {
                clock.append(&label(&model.countdown, "hint"));
            }
            panel.append(&clock);
        }
        panel
    }

    fn footer(self: &Rc<Self>, model: &Month) -> gtk::Box {
        let footer = row(3);
        footer.add_css_class("tools");
        let date = self.viewing.get();
        let selected = self.holiday.get();
        if !model.holidays.is_empty() {
            let options = column(0);
            let all = self.button("假期", "option", move |view| view.browse(date, false));
            if selected.is_none() {
                all.add_css_class("chosen");
            }
            options.append(&all);
            for (index, item) in model.holidays.iter().enumerate() {
                let button = self.button(&item.label, "option", move |view| {
                    view.holiday.set(Some(index));
                    view.browse(date, true);
                });
                if selected == Some(index) {
                    button.add_css_class("chosen");
                }
                button.set_sensitive(!item.start_date.is_empty());
                button.set_width_request(104);
                options.append(&button);
            }
            let title = selected
                .map(|n| model.holidays[n].label.as_str())
                .unwrap_or("假期");
            footer.append(&picker(&tool(Symbol::Flag, title, true), &options, true));
        }
        let face = tool(Symbol::Subscriptions, "订阅", model.has_subscriptions);
        if model.has_subscriptions {
            let menu = picker(&face, &self.events_menu(model), true);
            let button = menu.downgrade();
            menu.popover().unwrap().connect_show(move |popup| {
                if let Some(button) = button.upgrade() {
                    let x = button.allocation().x();
                    let center = (button.parent().unwrap().width() - button.width()) / 2;
                    popup.set_offset(center - x, 0);
                }
            });
            footer.append(&menu);
        } else {
            let open = Button::new();
            open.set_child(Some(&face));
            self.on_click(&open, |view| {
                view.show_preferences(Some(Page::Subscriptions))
            });
            footer.append(&open);
        }
        footer
    }

    fn events_menu(self: &Rc<Self>, model: &Month) -> gtk::Box {
        let panel = column(3);
        panel.set_width_request(366);
        let header = row(6);
        header.append(&flexible(
            &format!(
                "{} 月订阅 · {} 项",
                self.viewing.get().month(),
                model.month_events.len()
            ),
            "occasion-title",
        ));
        header.append(&self.button("管理订阅", "text-action", |view| {
            view.show_preferences(Some(Page::Subscriptions))
        }));
        panel.append(&header);
        if model.subscription_error {
            panel.append(&label(
                "部分日历更新失败，正显示缓存。可在管理订阅中重试。",
                "hint",
            ));
        }
        if model.month_events.is_empty() {
            panel.append(&Label::new(Some(if model.has_enabled_subscriptions {
                "本月没有订阅节日"
            } else {
                "所有订阅均已隐藏"
            })));
        } else {
            let rows = column(0);
            for event in &model.month_events {
                let jump: NaiveDate = event.jump_date.parse().unwrap();
                let button = Button::new();
                button.add_css_class("event-option");
                let line = row(9);
                line.append(&label(&format!("{:2} 日", jump.day()), "small"));
                line.append(&dot(&event.color, 8));
                line.append(&wrapped(&event.title, "event"));
                line.append(&event_source(&event.name));
                button.set_child(Some(&line));
                button.set_tooltip_text(Some(&format!(
                    "{} · {} · {}",
                    event.range, event.title, event.name
                )));
                self.on_click(&button, move |view| view.select(jump));
                rows.append(&button);
            }
            panel.append(&scrolling(&rows, 196));
        }
        panel
    }
}

fn event_source(text: &str) -> Label {
    let source = label(text, "small");
    source.set_ellipsize(gtk::pango::EllipsizeMode::End);
    source.set_max_width_chars(15);
    source.set_tooltip_text(Some(text));
    source
}

fn tool(symbol: Symbol, name: &str, arrow: bool) -> gtk::Box {
    let line = row(7);
    line.append(&icon(symbol, 16));
    line.append(&label(name, ""));
    if arrow {
        line.append(&icon(Symbol::Up, 12));
    }
    line
}

pub fn weekday(name: &str) -> Label {
    let day = Label::new(Some(name));
    day.set_hexpand(true);
    day.add_css_class("weekday");
    if matches!(name, "周六" | "周日") {
        day.add_css_class("holiday");
    }
    day
}

pub fn day_cell(day: &Day, request: &Request, settings: &Settings) -> Button {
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
    let face = column(0);
    face.set_valign(Align::Center);
    face.append(&Label::new(Some(&day.day.to_string())));
    let mut description = vec![day.date.clone()];
    if !settings.hide_lunar {
        let text = Label::new(Some(&day.label));
        text.add_css_class("caption");
        text.set_ellipsize(gtk::pango::EllipsizeMode::End);
        text.set_max_width_chars(5);
        face.append(&text);
        description.push(day.label.clone());
    }
    let tile = gtk::Overlay::new();
    tile.set_child(Some(&face));
    if !settings.hide_badges && !day.badge.is_empty() {
        let badge = Label::new(Some(&day.badge));
        badge.set_halign(Align::End);
        badge.set_valign(Align::Start);
        badge.set_css_classes(&["badge", if day.badge == "休" { "rest" } else { "work" }]);
        tile.add_overlay(&badge);
        description.push(day.badge.clone());
    }
    if !day.event_description.is_empty() {
        button.set_tooltip_text(Some(&day.event_description));
        description.push(day.event_description.clone());
    }
    button.update_property(&[gtk::accessible::Property::Label(&description.join(" "))]);
    button.set_child(Some(&tile));
    button
}
