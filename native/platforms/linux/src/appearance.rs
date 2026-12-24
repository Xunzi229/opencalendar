use crate::{
    calendar::{day_cell, weekday},
    config::{Settings, Surface, COLORS},
    tray,
    ui::*,
    Calendar,
};
use gtk::{gdk, glib, prelude::*, Align, Button, Label, ResponseType};
use opencalendar_core::{
    clock::{zones, Zone},
    month, Request,
};
use std::{cell::RefCell, rc::Rc};

impl Calendar {
    pub fn appearance(self: &Rc<Self>) {
        let settings = self.settings.borrow();
        let panel = &self.prefs.panel;
        panel.append(&self.preview(&settings));
        let group = card(5);
        group.add_css_class("compact");
        let zone = row(10);
        let title = label("时区", "heading");
        title.set_hexpand(true);
        zone.append(&title);
        zone.append(&self.zone_picker(&settings.time_zone));
        group.append(&zone);
        group.append(&self.swatches(&settings.surface));
        let enabled = !settings.hide_holidays;
        let hint = if enabled {
            "以「休」「班」区分放假和调休补班"
        } else {
            "请先在「节日订阅」中启用法定节假日"
        };
        for (title, hint, active, lunar) in [
            (
                "显示农历",
                "在日期下方显示农历或内置节日名称",
                !settings.hide_lunar,
                true,
            ),
            (
                "显示休班标记",
                hint,
                enabled && !settings.hide_badges,
                false,
            ),
        ] {
            let line = row(10);
            line.add_css_class("separated");
            line.append(&heading(title, hint));
            let toggle = self.toggle(title, active, move |view, on| {
                view.change_appearance(|s| {
                    if lunar {
                        s.hide_lunar = !on
                    } else {
                        s.hide_badges = !on
                    }
                });
            });
            toggle.set_sensitive(lunar || enabled);
            line.append(&toggle);
            group.append(&line);
        }
        panel.append(&group);
        panel.append(&self.tray_appearance(&settings));
        panel.append(&label("更改会自动保存，并同步到月历和托盘。", "hint"));
    }

    fn change_appearance(self: &Rc<Self>, edit: impl FnOnce(&mut Settings)) {
        if self.save(edit) {
            self.prefs.feedback("", false);
        }
        self.render_page();
    }

    fn preview(self: &Rc<Self>, settings: &Settings) -> gtk::Box {
        let preview = column(2);
        preview.add_css_class("preview");
        let top = row(5);
        top.append(&label("月历预览", "strong"));
        top.append(&flexible("2026年2月", "hint"));
        let choice = row(0);
        choice.add_css_class("segments");
        choice.append(&label("每周起始日", "hint"));
        for (value, text) in [(false, "周日"), (true, "周一")] {
            let option = self.button(text, "segment", move |view| {
                view.change_appearance(|s| s.monday_first = value)
            });
            if value == settings.monday_first {
                option.add_css_class("chosen");
            }
            choice.append(&option);
        }
        top.append(&choice);
        preview.append(&top);
        let request = Request {
            today: "2026-02-11".into(),
            selected: "2026-02-11".into(),
            monday_first: settings.monday_first,
            show_holidays: !settings.hide_holidays,
            ..Default::default()
        };
        let sample = month(&request).unwrap();
        let week = sample
            .days
            .chunks(7)
            .find(|week| week.iter().any(|d| d.date == request.today))
            .unwrap();
        let grid = row(0);
        grid.set_homogeneous(true);
        for day in week {
            let slot = column(3);
            slot.append(&weekday(&day.weekday));
            let button = day_cell(day, &request, settings);
            button.set_can_target(false);
            button.set_focusable(false);
            slot.append(&button);
            grid.append(&slot);
        }
        preview.append(&grid);
        preview
    }

    fn zone_picker(self: &Rc<Self>, selected: &str) -> gtk::MenuButton {
        let text = zones(selected)
            .into_iter()
            .find(|item| item.zone == selected)
            .map_or("跟随系统", |item| item.label);
        let line = row(7);
        line.append(&flexible(text, ""));
        line.append(&label(&self.clock.borrow().offset, "hint"));
        line.append(&icon(Symbol::Down, 12));
        let choices = column(5);
        choices.set_width_request(272);
        let search = gtk::Entry::builder()
            .placeholder_text("搜索城市、时区或 UTC 时差")
            .build();
        choices.append(&search);
        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::Browse);
        list.set_placeholder(Some(&label("未找到匹配的时区", "hint")));
        let scroll = scrolling(&list, 184);
        choices.append(&scroll);
        let menu = picker(&line, &choices, false);
        menu.add_css_class("zone");
        let popover = menu.popover().unwrap();
        let options = Rc::new(RefCell::new(Vec::<Zone>::new()));
        let rows = list.clone();
        let visible = options.clone();
        let current = selected.to_string();
        let viewport = scroll.clone();
        search.connect_changed(move |entry| {
            while let Some(child) = rows.row_at_index(0) {
                rows.remove(&child);
            }
            let zones = zones(&entry.text());
            let mut active = 0;
            for (i, option) in zones.iter().enumerate() {
                let line = row(6);
                line.append(&flexible(option.label, ""));
                line.append(&label(&option.offset, "hint"));
                rows.append(&line);
                if option.zone == current && entry.text().is_empty() {
                    active = i as i32;
                }
            }
            visible.replace(zones);
            center_row(&rows, &viewport, active);
        });
        popover.connect_show(move |_| {
            if search.text().is_empty() {
                search.emit_by_name::<()>("changed", &[]);
            } else {
                search.set_text("");
            }
            search.grab_focus();
        });
        let weak = Rc::downgrade(self);
        let pop = popover.downgrade();
        list.connect_row_activated(move |_, row| {
            if let Some(menu) = pop.upgrade() {
                menu.popdown();
            }
            if let Some(view) = weak.upgrade() {
                view.change_appearance(|s| {
                    s.time_zone = options.borrow()[row.index() as usize].zone.into()
                });
                view.prefs.update_date(&view.clock.borrow());
            }
        });
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed(move |_, key, _, _| {
            match key {
                gdk::Key::Return | gdk::Key::KP_Enter => {
                    if let Some(row) = list.selected_row() {
                        row.emit_activate();
                    }
                }
                gdk::Key::Up | gdk::Key::Down => {
                    if let Some(selected) = list.selected_row() {
                        let index = selected.index() + if key == gdk::Key::Down { 1 } else { -1 };
                        if let Some(next) = list.row_at_index(index) {
                            list.select_row(Some(&next));
                            let y = next.allocation().y() as f64;
                            scroll.vadjustment().clamp_page(y, y + next.height() as f64);
                        }
                    }
                }
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
        popover.add_controller(keys);
        menu
    }

    fn swatches(self: &Rc<Self>, surface: &Surface) -> gtk::Box {
        let line = row(11);
        line.add_css_class("separated");
        let title = label("全局底色", "heading");
        title.set_hexpand(true);
        line.append(&title);
        for (i, (color, name)) in COLORS.into_iter().enumerate() {
            let button = Button::new();
            button.add_css_class("swatch");
            button.add_css_class(&format!("preset-{i}"));
            if &color == surface {
                button.add_css_class("selected");
            }
            button.set_tooltip_text(Some(name));
            button.update_property(&[gtk::accessible::Property::Label(name)]);
            self.on_click(&button, move |view| {
                view.change_appearance(|s| s.surface = color.clone())
            });
            line.append(&button);
        }
        let custom = Button::new();
        custom.set_css_classes(&["swatch", "custom"]);
        custom.set_tooltip_text(Some("自定义底色"));
        custom.update_property(&[gtk::accessible::Property::Label("自定义底色")]);
        if matches!(surface, Surface::Custom(_)) {
            custom.add_css_class("selected");
        }
        self.on_click(&custom, |view| {
            let dialog = gtk::ColorChooserDialog::new(Some("自定义底色"), Some(&view.prefs.window));
            dialog.set_use_alpha(false);
            dialog.set_rgba(
                &view
                    .settings
                    .borrow()
                    .surface
                    .color()
                    .unwrap_or(gdk::RGBA::WHITE),
            );
            dialog.set_modal(true);
            view.prefs.modal.set(true);
            let view = view.clone();
            dialog.connect_response(move |dialog, response| {
                if response == ResponseType::Ok {
                    let color = dialog.rgba().to_string();
                    view.change_appearance(|s| s.surface = Surface::Custom(color));
                }
                dialog.destroy();
                view.prefs.modal.set(false);
                view.prefs.window.present();
            });
            dialog.present();
        });
        line.append(&custom);
        line
    }

    fn tray_appearance(self: &Rc<Self>, settings: &Settings) -> gtk::Box {
        let tray = &settings.tray;
        let clock = self.clock.borrow();
        let group = card(8);
        group.add_css_class("tray-card");
        let summary = row(9);
        let description = if tray.clock {
            summary.append(&icon(Symbol::Clock, 20));
            "自定义格式"
        } else {
            summary.append(&self.tray_preview(settings, &tray.style, 20));
            tray::STYLES
                .iter()
                .find(|(id, _)| id == &tray.style)
                .map_or("原始样式", |(_, label)| label)
        };
        let title = label("托盘图标", "heading");
        title.set_hexpand(true);
        summary.append(&title);
        summary.append(&label(description, "hint"));
        let open = self.prefs.tray_open.get();
        summary.append(&icon(if open { Symbol::Up } else { Symbol::Down }, 12));
        let header = Button::new();
        header.add_css_class("tray-heading");
        header.set_child(Some(&summary));
        self.on_click(&header, move |view| {
            view.prefs.tray_open.set(!open);
            view.render_page();
            if !open {
                view.prefs.scroll_to_end();
            }
        });
        group.append(&header);
        if !open {
            return group;
        }

        let styles = row(6);
        styles.set_homogeneous(true);
        for (id, title) in tray::STYLES {
            let option = Button::new();
            let content = column(4);
            content.append(&self.tray_preview(settings, id, 24));
            content.append(&Label::new(Some(title)));
            option.set_child(Some(&content));
            option.add_css_class("tray-style");
            if !tray.clock && id == tray.style {
                option.add_css_class("chosen");
            }
            self.on_click(&option, move |view| {
                view.change_appearance(|s| {
                    s.tray.clock = false;
                    s.tray.style = id.into();
                })
            });
            styles.append(&option);
        }
        group.append(&styles);
        let custom = row(8);
        custom.add_css_class("separated");
        custom.append(&heading("自定义格式", "能否显示取决于桌面面板。"));
        custom.append(&self.toggle("自定义格式", tray.clock, |view, enabled| {
            view.change_appearance(|s| s.tray.clock = enabled);
            if enabled {
                view.prefs.scroll_to_end();
            }
        }));
        group.append(&custom);
        if tray.clock {
            group.append(&self.pattern(&tray.clock_format, true));
            let text = wrapped(&clock.text, "blue");
            self.prefs.clock_preview.set(Some(&text));
            group.append(&text);
            group.append(&wrapped(
                "试试 MM-DD 或 HH:mm:ss。时 HH / H　分 mm / m　秒 ss / s",
                "hint",
            ));
        }
        let line = label("悬停日期格式", "strong");
        line.add_css_class("separated");
        group.append(&line);
        group.append(&self.pattern(&tray.format, false));
        let tooltip = wrapped(&clock.tooltip, "blue");
        self.prefs.tooltip_preview.set(Some(&tooltip));
        group.append(&tooltip);
        group.append(&wrapped(&format!("年 YYYY / YY　月 MM / M　日 DD / D\n星期 ddd（{}）或 dddd（{}）。留空使用默认格式。", clock.weekday, clock.weekday.replace('周', "星期")), "hint"));
        let reset = self.button("恢复托盘默认设置", "text-action", |view| {
            view.change_appearance(|s| s.tray = Default::default())
        });
        reset.set_halign(Align::End);
        group.append(&reset);
        group
    }

    fn pattern(self: &Rc<Self>, text: &str, clock: bool) -> gtk::Entry {
        let field = gtk::Entry::builder()
            .text(text)
            .max_length(if clock { 48 } else { 32 })
            .placeholder_text(if clock {
                "YYYY-MM-DD HH:mm:ss"
            } else {
                "日历 · YYYY-MM-DD"
            })
            .build();
        let weak = Rc::downgrade(self);
        field.connect_changed(move |entry| {
            if let Some(view) = weak.upgrade() {
                view.save(|s| {
                    let target = if clock {
                        &mut s.tray.clock_format
                    } else {
                        &mut s.tray.format
                    };
                    *target = entry.text().to_string();
                });
            }
        });
        field
    }

    fn tray_preview(&self, settings: &Settings, style: &str, size: i32) -> gtk::Image {
        let pixbuf = tray::render(&settings.surface, style, &self.clock.borrow());
        let image = gtk::Image::from_paintable(Some(&gdk::Texture::for_pixbuf(&pixbuf)));
        image.set_pixel_size(size);
        image
    }
}
