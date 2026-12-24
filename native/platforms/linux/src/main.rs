mod appearance;
mod calendar;
mod config;
mod icons;
mod preferences;
mod service;
mod subscriptions;
mod tray;
mod ui;

use chrono::{Datelike, NaiveDate};
use config::Settings;
use gtk::{gdk, gio, glib, prelude::*};
use opencalendar_core::{clock::Clock, AlmanacRecord};
use preferences::Preferences;
use service::State;
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
};

struct Calendar {
    window: gtk::ApplicationWindow,
    scroll: gtk::ScrolledWindow,
    body: gtk::Box,
    prefs: Preferences,
    css: gtk::CssProvider,
    tray: RefCell<Option<ksni::blocking::Handle<tray::Tray>>>,
    clock: RefCell<Clock>,
    today: Cell<NaiveDate>,
    selected: Cell<NaiveDate>,
    viewing: Cell<NaiveDate>,
    holiday: Cell<Option<usize>>,
    settings: RefCell<Settings>,
    dir: PathBuf,
    state: RefCell<State>,
    almanac: RefCell<Option<AlmanacRecord>>,
    checking: Cell<bool>,
    ics: RefCell<String>,
    ics_name: RefCell<String>,
}

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("com.local.OpenCalendar.Preview")
        .build();
    app.connect_startup(open);
    app.run_with_args(&["opencalendar-gtk"])
}

fn open(app: &gtk::Application) {
    let dir = glib::user_config_dir().join("opencalendar-native");
    let settings = Settings::load(&dir);
    let clock = settings.clock();
    let today: NaiveDate = clock.date.parse().unwrap();
    let css = gtk::CssProvider::new();
    ui::theme(&css, &settings.surface);
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().unwrap(),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let body = ui::column(0);
    let scroll = ui::scrolling(&body, 900);
    let window = ui::calendar_window(app, &scroll);
    window.connect_realize({
        let scroll = scroll.clone();
        move |window| {
            if let Some(monitor) = window
                .surface()
                .and_then(|s| s.display().monitor_at_surface(&s))
            {
                let area = monitor
                    .downcast_ref::<gdk4_x11::X11Monitor>()
                    .map(|x| x.workarea())
                    .unwrap_or_else(|| monitor.geometry());
                scroll.set_max_content_height(area.height() - 2);
            }
        }
    });
    let view = Rc::new(Calendar {
        window,
        body,
        scroll,
        css,
        prefs: Preferences::new(app),
        tray: RefCell::new(tray::start(&settings, &clock)),
        clock: RefCell::new(clock),
        today: Cell::new(today),
        selected: Cell::new(today),
        viewing: Cell::new(today.with_day(1).unwrap()),
        holiday: Cell::new(None),
        settings: RefCell::new(settings),
        state: RefCell::new(State::load(&dir)),
        dir,
        checking: Cell::new(false),
        ics: RefCell::default(),
        ics_name: RefCell::default(),
        almanac: RefCell::default(),
    });
    view.connect_windows(app);
    view.connect_preferences();
    view.check_update(false);
    let weak = Rc::downgrade(&view);
    glib::timeout_add_seconds_local(1, move || {
        let Some(view) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        view.tick(false);
        glib::ControlFlow::Continue
    });
    let first = Cell::new(true);
    app.connect_activate(move |_| {
        if !first.replace(false) || view.tray.borrow().is_none() {
            view.show();
        }
    });
}

impl Calendar {
    fn connect_windows(self: &Rc<Self>, app: &gtk::Application) {
        for name in ["show", "toggle", "settings", "quit", "no-tray"] {
            let action = gio::SimpleAction::new(name, Some(glib::VariantTy::STRING));
            let view = self.clone();
            action.connect_activate(move |_, parameter| {
                if let Some(token) = parameter.and_then(|p| p.str()).filter(|s| !s.is_empty()) {
                    let window = if name == "settings" {
                        &view.prefs.window
                    } else {
                        &view.window
                    };
                    window.set_startup_id(token);
                }
                match name {
                    "quit" => view.quit(),
                    "settings" => view.show_preferences(None),
                    "toggle" if view.window.is_visible() => view.window.hide(),
                    "no-tray" => {
                        view.tray.take();
                        view.show();
                    }
                    _ => view.show(),
                }
            });
            app.add_action(&action);
        }
        for window in [&self.window, &self.prefs.window] {
            let weak = Rc::downgrade(self);
            window.connect_is_active_notify(move |w| {
                let Some(view) = weak.upgrade() else { return };
                if !w.is_active() && view.tray.borrow().is_some() && !view.prefs.modal.get() {
                    // GTK 在 X11 打开弹出菜单时会先短暂释放焦点。
                    let target = w.clone();
                    glib::idle_add_local_once(move || {
                        if !target.is_active() {
                            target.hide();
                        }
                    });
                }
            });
            let keys = gtk::EventControllerKey::new();
            keys.set_propagation_phase(gtk::PropagationPhase::Capture);
            let target = window.downgrade();
            keys.connect_key_pressed(move |_, key, _, _| {
                if key == gdk::Key::Escape {
                    if let Some(window) = target.upgrade() {
                        if let Some(popup) = GtkWindowExt::focus(&window)
                            .and_then(|w| w.ancestor(gtk::Popover::static_type()))
                            .and_downcast::<gtk::Popover>()
                        {
                            popup.popdown();
                        } else {
                            window.close();
                        }
                    }
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            });
            window.add_controller(keys);
        }
        let weak = Rc::downgrade(self);
        self.window.connect_close_request(move |window| {
            if let Some(view) = weak.upgrade() {
                if view.tray.borrow().is_none() {
                    view.quit();
                } else {
                    window.hide();
                }
            }
            glib::Propagation::Stop
        });
        let system = gtk::Settings::default().unwrap();
        for property in ["gtk-theme-name", "gtk-application-prefer-dark-theme"] {
            let weak = Rc::downgrade(self);
            system.connect_notify_local(Some(property), move |_, _| {
                if let Some(view) = weak.upgrade() {
                    ui::theme(&view.css, &view.settings.borrow().surface);
                    view.tick(true);
                }
            });
        }
        let weak = Rc::downgrade(self);
        gio::NetworkMonitor::default().connect_network_changed(move |_, online| {
            if let Some(view) = weak.upgrade().filter(|_| online) {
                view.sync();
            }
        });
    }

    fn quit(&self) {
        if let Some(app) = self.window.application() {
            app.quit();
        }
    }

    fn show(self: &Rc<Self>) {
        self.prefs.window.hide();
        self.tick(false);
        GtkWindowExt::set_focus(&self.window, None::<&gtk::Widget>);
        self.select(self.today.get());
        self.scroll.vadjustment().set_value(0.);
        self.window.present();
        self.sync();
    }

    fn tick(self: &Rc<Self>, redraw: bool) {
        let clock = self.settings.borrow().clock();
        let old = self.clock.replace(clock);
        let changed = {
            let settings = self.settings.borrow();
            let clock = self.clock.borrow();
            let changed = old.date != clock.date;
            let icon = redraw || changed;
            if icon
                || old.tooltip != clock.tooltip
                || (settings.tray.clock && old.text != clock.text)
            {
                if let Some(handle) = self.tray.borrow().as_ref() {
                    tray::refresh(handle, &settings, &clock, icon);
                }
                self.prefs.update_clock(&clock);
            }
            changed
        };
        if changed {
            let next = self.clock.borrow().date.parse().unwrap();
            let previous = self.today.replace(next);
            if self.selected.get() == previous {
                self.selected.set(next);
                if self.viewing.get() == previous.with_day(1).unwrap() {
                    self.viewing.set(next.with_day(1).unwrap());
                }
            }
            self.almanac();
            self.render();
            self.sync();
            self.check_update(false);
            self.prefs.update_date(&self.clock.borrow());
        }
    }

    fn save(self: &Rc<Self>, edit: impl FnOnce(&mut Settings)) -> bool {
        let mut settings = self.settings.borrow().clone();
        edit(&mut settings);
        if let Err(error) = settings.save(&self.dir) {
            self.prefs
                .feedback(&format!("保存失败，请检查本地存储后重试。{error}"), true);
            return false;
        }
        let previous = self.settings.replace(settings);
        let settings = self.settings.borrow();
        if settings.surface != previous.surface {
            ui::theme(&self.css, &settings.surface);
        }
        if settings.hide_holidays {
            self.holiday.set(None);
        }
        if previous.hide_holidays && !settings.hide_holidays {
            self.sync();
        }
        if previous.skip_updates && !settings.skip_updates {
            self.check_update(false);
        }
        let redraw = settings.surface != previous.surface
            || settings.tray.style != previous.tray.style
            || settings.tray.clock != previous.tray.clock;
        self.tick(redraw);
        if self.window.is_visible() {
            self.render();
        }
        true
    }
}
