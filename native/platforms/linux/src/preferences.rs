use crate::{config::Startup, ui::*, Calendar};
use chrono::{Datelike, NaiveDate};
use gtk::{gdk, gio, glib, prelude::*, Align, Button, Label};
use opencalendar_core::clock::Clock;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Page {
    Appearance,
    Subscriptions,
    Almanac,
    Startup,
    About,
}

const PAGES: [(Page, &str, Symbol); 5] = [
    (Page::Appearance, "个性化", Symbol::Appearance),
    (Page::Subscriptions, "节日订阅", Symbol::Subscriptions),
    (Page::Almanac, "黄历服务", Symbol::Sun),
    (Page::Startup, "启动项", Symbol::Power),
    (Page::About, "关于", Symbol::About),
];

pub struct Preferences {
    pub window: gtk::ApplicationWindow,
    pub page: Cell<Page>,
    pub panel: gtk::Box,
    pub modal: Cell<bool>,
    pub editor: gtk::Box,
    key_draft: RefCell<Option<String>>,
    pub tray_open: Cell<bool>,
    pub scroll: gtk::ScrolledWindow,
    pub clock_preview: glib::WeakRef<Label>,
    pub tooltip_preview: glib::WeakRef<Label>,
    nav: Vec<Button>,
    updated: gtk::DrawingArea,
    title: Label,
    week: Label,
    day: Label,
    version: Label,
    pub feedback: Label,
    complete: Button,
    close: Button,
}

impl Preferences {
    pub fn new(app: &gtk::Application) -> Self {
        let root = row(0);
        root.add_css_class("settings");
        let sidebar = column(5);
        sidebar.add_css_class("sidebar");
        sidebar.set_hexpand(false);
        let brand = row(5);
        brand.add_css_class("brand");
        let date = column(0);
        date.set_css_classes(&["lens", "date-icon"]);
        let week = Label::new(None);
        let day = Label::new(None);
        week.add_css_class("date-week");
        day.add_css_class("date-day");
        date.append(&week);
        date.append(&day);
        brand.append(&date);
        let name = column(0);
        name.append(&label("OpenCalendar", "product"));
        name.append(&label("偏好设置", "small"));
        brand.append(&name);
        sidebar.append(&drag_area(&brand));
        let updated = dot("#e5484d", 7);
        let mut nav = Vec::new();
        for (id, title, symbol) in PAGES {
            let button = Button::new();
            button.add_css_class("nav");
            let line = row(10);
            line.append(&icon(symbol, 18));
            let text = label(title, "");
            text.set_hexpand(true);
            line.append(&text);
            if id == Page::About {
                line.append(&updated);
            }
            button.set_child(Some(&line));
            sidebar.append(&button);
            nav.push(button);
        }
        root.append(&sidebar);
        let right = column(0);
        right.set_hexpand(true);
        let header = row(12);
        header.add_css_class("header");
        let title = label("", "title");
        title.set_hexpand(true);
        let close = icon_button(Symbol::Close, "关闭设置");
        close.add_css_class("close");
        header.append(&title);
        header.append(&close);
        right.append(&drag_area(&header));
        let panel = column(10);
        panel.add_css_class("page");
        let feedback = wrapped("", "hint");
        feedback.set_visible(false);
        let scroll = gtk::ScrolledWindow::builder()
            .child(&panel)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        right.append(&scroll);
        let footer = row(12);
        footer.add_css_class("bottom-bar");
        let version = flexible("", "small");
        let complete = Button::with_label("完成");
        complete.add_css_class("action");
        footer.append(&version);
        footer.append(&complete);
        right.append(&footer);
        root.append(&right);
        let window = window(app, "日历设置", 580, 460, &root);
        Self {
            window,
            nav,
            title,
            updated,
            week,
            day,
            version,
            complete,
            close,
            panel,
            scroll,
            feedback,
            page: Cell::new(Page::Appearance),
            modal: Cell::new(false),
            editor: column(10),
            key_draft: RefCell::default(),
            tray_open: Cell::new(false),
            clock_preview: glib::WeakRef::new(),
            tooltip_preview: glib::WeakRef::new(),
        }
    }

    pub fn subscription_list_open(&self) -> bool {
        self.page.get() == Page::Subscriptions && self.editor.first_child().is_none()
    }

    pub fn update_clock(&self, clock: &Clock) {
        if let Some(label) = self.clock_preview.upgrade() {
            label.set_label(&clock.text);
        }
        if let Some(label) = self.tooltip_preview.upgrade() {
            label.set_label(&clock.tooltip);
        }
    }

    pub fn update_date(&self, clock: &Clock) {
        let date: NaiveDate = clock.date.parse().unwrap();
        self.week.set_label(&clock.weekday);
        self.day.set_label(&date.day().to_string());
    }

    pub fn feedback(&self, text: &str, error: bool) {
        if text.is_empty() && self.subscription_list_open() {
            self.feedback.set_css_classes(&["hint"]);
            self.feedback
                .set_label("已显示的日历每天自动更新，不影响法定休班和假期倒计时。");
            self.feedback.set_visible(true);
            return;
        }
        self.feedback
            .set_css_classes(&["hint", if error { "error" } else { "success" }]);
        self.feedback.set_label(text);
        self.feedback.set_visible(!text.is_empty());
    }

    pub fn scroll_to_end(&self) {
        let adjustment = self.scroll.vadjustment();
        glib::idle_add_local_once(move || adjustment.set_value(adjustment.upper()));
    }

    pub fn busy(&self, busy: bool) {
        self.panel.set_sensitive(!busy);
        self.complete.set_sensitive(!busy);
        self.close.set_sensitive(!busy);
        for button in &self.nav {
            button.set_sensitive(!busy);
        }
    }
}

impl Calendar {
    pub fn connect_preferences(self: &Rc<Self>) {
        let prefs = &self.prefs;
        for button in [&prefs.complete, &prefs.close] {
            self.on_click(button, |view| view.prefs.window.close());
        }
        let weak = Rc::downgrade(self);
        prefs.window.connect_close_request(move |window| {
            if let Some(view) = weak.upgrade().filter(|v| v.prefs.close.is_sensitive()) {
                window.hide();
                clear(&view.prefs.panel);
                clear(&view.prefs.editor);
                view.prefs.key_draft.take();
                view.prefs.tray_open.set(false);
                view.prefs.page.set(Page::Appearance);
                if view.tray.borrow().is_none() {
                    view.show();
                }
            }
            glib::Propagation::Stop
        });
        for (i, button) in prefs.nav.iter().enumerate() {
            self.on_click(button, move |view| view.switch_page(PAGES[i].0));
            let keys = gtk::EventControllerKey::new();
            let weak = Rc::downgrade(self);
            keys.connect_key_pressed(move |_, key, _, _| {
                let count = PAGES.len();
                let index = match key {
                    gdk::Key::Down => (i + 1) % count,
                    gdk::Key::Up => (i + count - 1) % count,
                    gdk::Key::Home => 0,
                    gdk::Key::End => count - 1,
                    _ => return glib::Propagation::Proceed,
                };
                if let Some(view) = weak.upgrade() {
                    view.prefs.nav[index].grab_focus();
                    view.switch_page(PAGES[index].0);
                }
                glib::Propagation::Stop
            });
            button.add_controller(keys);
        }
        let weak = Rc::downgrade(self);
        prefs.window.connect_is_active_notify(move |window| {
            if let Some(view) = weak
                .upgrade()
                .filter(|v| window.is_active() && v.prefs.page.get() == Page::Startup)
            {
                view.render_page();
            }
        });
    }

    pub fn show_preferences(self: &Rc<Self>, page: Option<Page>) {
        self.window.hide();
        self.tick(false);
        self.prefs.update_date(&self.clock.borrow());
        self.prefs
            .updated
            .set_visible(self.state.borrow().update.available);
        let target = page.unwrap_or(self.prefs.page.get());
        if self.prefs.panel.first_child().is_none() || self.prefs.page.get() != target {
            self.switch_page(target);
        }
        self.prefs.window.present();
    }

    fn switch_page(self: &Rc<Self>, target: Page) {
        let prefs = &self.prefs;
        prefs.page.set(target);
        prefs.feedback("", false);
        for (index, button) in prefs.nav.iter().enumerate() {
            let (id, text, _) = PAGES[index];
            if id == target {
                prefs.title.set_label(text);
                button.add_css_class("active");
            } else {
                button.remove_css_class("active");
            }
        }
        if target == Page::About {
            prefs.version.set_label("github.com/Xunzi229/opencalendar");
        } else {
            prefs
                .version
                .set_label(&format!("OpenCalendar · {}", self.state.borrow().version));
        }
        prefs.version.set_selectable(target == Page::About);
        self.render_page();
        prefs.scroll.vadjustment().set_value(0.);
    }

    pub fn render_page(self: &Rc<Self>) {
        clear(&self.prefs.panel);
        match self.prefs.page.get() {
            Page::Appearance => self.appearance(),
            Page::Subscriptions if self.prefs.subscription_list_open() => {
                return self.subscriptions()
            }
            Page::Subscriptions => self.prefs.panel.append(&self.prefs.editor),
            Page::Almanac => self.almanac_settings(),
            Page::Startup => self.startup(),
            Page::About => self.about(),
        }
        self.prefs.panel.append(&self.prefs.feedback);
    }

    pub fn refresh_about(self: &Rc<Self>) {
        if self.prefs.page.get() == Page::About {
            self.render_page();
        }
    }

    pub fn update_badge(self: &Rc<Self>) {
        self.prefs
            .updated
            .set_visible(self.state.borrow().update.available);
        if self.window.is_visible() {
            self.render();
        }
    }

    fn almanac_settings(self: &Rc<Self>) {
        let panel = &self.prefs.panel;
        let intro = row(10);
        intro.append(&icon(Symbol::Sun, 32));
        intro.append(&heading("每日黄历", "在日期详情中查看宜忌、干支和生肖。"));
        panel.append(&intro);
        let group = card(8);
        group.append(&label("TianAPI Key", "heading"));
        let entry = gtk::PasswordEntry::builder()
            .placeholder_text("请输入 TianAPI Key")
            .show_peek_icon(true)
            .build();
        entry.set_text(
            self.prefs
                .key_draft
                .borrow()
                .as_deref()
                .unwrap_or(&self.settings.borrow().api_key),
        );
        let weak = Rc::downgrade(self);
        entry.connect_changed(move |entry| {
            if let Some(view) = weak.upgrade() {
                view.prefs.key_draft.replace(Some(entry.text().into()));
                view.prefs.feedback("", false);
            }
        });
        group.append(&entry);
        group.append(&wrapped(
            "未配置或 Key 失效时，黄历面板会自动隐藏。",
            "hint",
        ));
        let actions = row(9);
        actions.set_halign(Align::End);
        let clear = self.button("清除", "action", |view| view.save_key(String::new()));
        let save = self.button("保存", "action", {
            let entry = entry.clone();
            move |view| view.save_key(entry.text().trim().to_string())
        });
        save.add_css_class("primary");
        let target = save.downgrade();
        entry.connect_activate(move |_| {
            if let Some(save) = target.upgrade() {
                save.grab_focus();
                save.emit_clicked();
            }
        });
        actions.append(&clear);
        actions.append(&save);
        group.append(&actions);
        panel.append(&group);
        panel.append(&label("农历、法定假期和节日订阅无需密钥。", "hint"));
    }

    fn save_key(self: &Rc<Self>, key: String) {
        let cleared = key.is_empty();
        if self.save(|s| s.api_key = key) {
            self.almanac.take();
            self.prefs.key_draft.take();
            self.render_page();
            self.prefs.feedback(
                if cleared {
                    "TianAPI Key 已清除"
                } else {
                    "TianAPI Key 已保存"
                },
                false,
            );
        }
    }

    fn startup(self: &Rc<Self>) {
        let panel = &self.prefs.panel;
        let group = card(12);
        let state = Startup::current().and_then(|startup| startup.enabled());
        let toggle = self.toggle(
            "开机自动启动",
            matches!(state, Ok(true)),
            |view, enabled| {
                let result = Startup::current().and_then(|item| item.set(enabled));
                view.render_page();
                view.prefs
                    .feedback(result.err().as_deref().unwrap_or(""), true);
            },
        );
        let line = row(10);
        line.append(&heading(
            "开机自动启动",
            "登录电脑后在后台运行 OpenCalendar。",
        ));
        line.append(&toggle);
        group.append(&line);
        let status = row(7);
        status.add_css_class("separated");
        match state {
            Ok(enabled) => {
                status.append(&dot(if enabled { "#27be7a" } else { "#8793a5" }, 7));
                status.append(&label(
                    if enabled {
                        "已开启，下次登录时自动启动"
                    } else {
                        "未开启"
                    },
                    "hint",
                ));
            }
            Err(error) => {
                toggle.set_sensitive(false);
                status.append(&wrapped(&format!("无法读取系统启动项。{error}"), "error"));
                status.append(&self.button("重新检测", "text-action", |view| view.render_page()));
            }
        }
        group.append(&status);
        panel.append(&group);
        panel.append(&label("从托盘打开日历", "heading"));
        let instructions = card(10);
        for (symbol, action, effect) in [
            (Symbol::Subscriptions, "点击日期图标", "显示或隐藏月历"),
            (Symbol::Menu, "右键点击图标", "打开托盘菜单"),
        ] {
            let line = row(9);
            line.append(&icon(symbol, 18));
            line.append(&flexible(action, ""));
            line.append(&label(effect, "hint"));
            instructions.append(&line);
        }
        panel.append(&instructions);
        if self.tray.borrow().is_none() {
            panel.append(&wrapped(
                "当前桌面未提供系统托盘，月历将作为独立窗口显示。",
                "hint",
            ));
        }
    }

    fn about(self: &Rc<Self>) {
        let panel = &self.prefs.panel;
        let state = self.state.borrow();
        let update = &state.update;
        let brand = row(10);
        brand.set_halign(Align::Center);
        let date = column(0);
        date.set_css_classes(&["lens", "date-icon", "large"]);
        let week = Label::new(Some(&self.clock.borrow().weekday));
        week.add_css_class("date-week");
        date.append(&week);
        let today = Label::new(Some(&self.today.get().day().to_string()));
        today.add_css_class("date-day");
        date.append(&today);
        brand.append(&date);
        let logo = column(1);
        logo.append(&label("OpenCalendar", "logo"));
        logo.append(&label(&format!("版本 {}", state.version), "hint"));
        brand.append(&logo);
        panel.append(&brand);

        let group = card(8);
        group.add_css_class("compact");
        let line = row(8);
        let checking = self.checking.get();
        let title = if checking {
            "正在检查更新…".into()
        } else if update.available {
            format!("发现新版本 {}", update.latest)
        } else if update.failed {
            "检查更新失败".into()
        } else if !update.latest.is_empty() {
            "已是最新版本".into()
        } else {
            "软件更新".into()
        };
        let hint = if update.available && !update.failed {
            "下载后请退出当前应用，再安装桌面正式版。".into()
        } else if update.failed {
            "请检查网络连接后重试".into()
        } else if !update.date.is_empty() {
            format!("上次检查 · {}", update.date)
        } else {
            "从 GitHub 获取最新正式版".into()
        };
        line.append(&heading(&title, &hint));
        let action = if update.available {
            let url = update.download_url.clone();
            self.button("下载桌面正式版", "action", move |view| {
                view.visit(&url)
            })
        } else {
            self.button(
                if checking {
                    "检查中…"
                } else if update.failed {
                    "重新检查"
                } else {
                    "检查更新"
                },
                "action",
                |view| view.check_update(true),
            )
        };
        action.add_css_class("primary");
        action.set_sensitive(!checking);
        line.append(&action);
        group.append(&line);
        let automatic = row(8);
        automatic.add_css_class("separated");
        automatic.append(&flexible("每天自动检查更新", ""));
        automatic.append(&self.toggle(
            "每天自动检查更新",
            !self.settings.borrow().skip_updates,
            |view, enabled| {
                view.save(|settings| settings.skip_updates = !enabled);
            },
        ));
        group.append(&automatic);
        if !update.release_url.is_empty() {
            let links = row(12);
            let url = update.release_url.clone();
            links.append(&self.button("查看发布说明 ↗", "text-action", move |view| {
                view.visit(&url)
            }));
            if update.available {
                let refresh = self.button("重新检查", "text-action", |view| {
                    view.check_update(true)
                });
                refresh.set_sensitive(!checking);
                links.append(&refresh);
            }
            group.append(&links);
        }
        panel.append(&group);

        let features = gtk::Grid::builder()
            .column_homogeneous(true)
            .column_spacing(12)
            .row_spacing(9)
            .build();
        features.set_css_classes(&["card", "lens", "compact"]);
        for (index, (symbol, title, description)) in [
            (Symbol::Moon, "农历月历", "公历与农历，一眼可见"),
            (Symbol::Subscriptions, "节日订阅", "按地区或日历链接添加"),
            (Symbol::Sun, "黄历宜忌", "按需连接黄历服务"),
            (Symbol::Tray, "托盘常驻", "需要时，随手打开"),
        ]
        .into_iter()
        .enumerate()
        {
            let line = row(8);
            line.append(&icon(symbol, 18));
            let text = column(2);
            text.append(&label(title, "strong"));
            text.append(&label(description, "small"));
            line.append(&text);
            features.attach(&line, index as i32 % 2, index as i32 / 2, 1, 1);
        }
        panel.append(&features);
    }

    fn visit(&self, url: &str) {
        if gio::AppInfo::launch_default_for_uri(url, gio::AppLaunchContext::NONE).is_err() {
            self.prefs
                .feedback("无法打开浏览器，请前往 GitHub 下载。", true);
        }
    }
}
