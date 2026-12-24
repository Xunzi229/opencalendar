use crate::{
    service::{Marker, Preset},
    ui::*,
    Calendar,
};
use chrono::{DateTime, Utc};
use gtk::{glib, prelude::*, Align, Button, ResponseType};
use opencalendar_core::{clock::local_time, month, SubscriptionInfo};
use serde_json::{json, Value};
use std::{cell::Cell, fs, path::Path, rc::Rc};

impl Calendar {
    pub fn subscriptions(self: &Rc<Self>) {
        let settings = self.settings.borrow();
        let state = self.state.borrow();
        let panel = &self.prefs.panel;
        let holidays = row(8);
        holidays.set_css_classes(&["lens", "card", "compact"]);
        holidays.append(&heading(
            "启用法定节假日",
            "中国大陆放假调休和假期倒计时，独立于下方订阅。",
        ));
        holidays.append(&self.toggle(
            "启用法定节假日",
            !settings.hide_holidays,
            |view, show| {
                view.save(|s| s.hide_holidays = !show);
                view.render_page();
            },
        ));
        panel.append(&holidays);

        let title = row(8);
        title.append(&flexible(
            if state.subscriptions.is_empty() {
                "Apple 节假日日历"
            } else {
                "我的订阅"
            },
            "heading",
        ));
        let add = self.button("＋ 订阅链接", "action", |view| view.editor(None));
        add.add_css_class("blue");
        add.set_sensitive(!state.colors.is_empty());
        title.append(&add);
        panel.append(&title);
        panel.append(&self.prefs.feedback);
        if !state.subscription_error.is_empty() {
            panel.append(&wrapped(&state.subscription_error, "error"));
        }
        let sources = card(0);
        sources.add_css_class("sources");
        for source in &state.subscriptions {
            sources.append(&self.subscription(source, &settings.time_zone));
        }
        if !state.subscriptions.is_empty() {
            panel.append(&sources);
        }
        let mut removed = Vec::new();
        let available = card(0);
        available.add_css_class("sources");
        for preset in &state.presets {
            if state
                .subscriptions
                .iter()
                .any(|item| item.url == preset.url)
            {
                continue;
            }
            if settings.removed_apple_calendar_urls.contains(&preset.url) {
                removed.push(preset);
            } else {
                available.append(&self.preset(preset));
            }
        }
        if !state.subscriptions.is_empty()
            && (available.first_child().is_some() || !removed.is_empty())
        {
            panel.append(&label("Apple 节假日日历", "strong"));
        }
        if available.first_child().is_some() {
            panel.append(&available);
        }
        if !removed.is_empty() {
            let expander = gtk::Expander::new(Some(&format!("已移除的预设（{}）", removed.len())));
            let list = card(0);
            list.add_css_class("sources");
            for preset in removed {
                let line = row(9);
                line.add_css_class("source");
                line.append(&flexible(&preset.name, ""));
                let url = preset.url.clone();
                line.append(&self.button("恢复", "text-action", move |view| {
                    view.save(|s| s.removed_apple_calendar_urls.retain(|item| item != &url));
                    view.render_page();
                }));
                list.append(&line);
            }
            expander.set_child(Some(&list));
            panel.append(&expander);
        }
        panel.append(&wrapped(
            "订阅只读，无需登录 Apple 账户。覆盖年份由订阅源提供。",
            "hint",
        ));

        let local = row(8);
        local.add_css_class("separated");
        let name = self.ics_name.borrow();
        local.append(&flexible(
            if name.is_empty() {
                "本地日历 · 本次运行有效"
            } else {
                &name
            },
            "hint",
        ));
        if !name.is_empty() {
            local.append(&self.button("移除", "text-action", |view| {
                view.ics.take();
                view.ics_name.take();
                view.render_page();
                view.render();
                view.prefs.feedback("已移除本地日历", false);
            }));
        }
        local.append(&self.button("打开本地日历 (.ics)", "action", |view| {
            view.import_file()
        }));
        panel.append(&local);
    }

    fn subscription(self: &Rc<Self>, source: &SubscriptionInfo, zone: &str) -> gtk::Box {
        let line = row(9);
        line.add_css_class("source");
        let marker = dot(&source.color, 10);
        if !source.enabled {
            marker.set_opacity(0.45);
        }
        line.append(&marker);
        let title = column(1);
        title.append(&flexible(&source.name, ""));
        let message = if source.enabled {
            local_time(
                DateTime::<Utc>::from_timestamp_millis(source.updated_at).unwrap(),
                zone,
            )
            .format("%-m/%-d %H:%M 更新")
            .to_string()
        } else {
            "已隐藏，暂停自动更新".into()
        };
        title.append(&label(&message, "small"));
        if !source.error.is_empty() {
            let error = label("更新失败，已保留缓存", "small");
            error.add_css_class("error");
            error.set_tooltip_text(Some(&source.error));
            title.append(&error);
        }
        line.append(&title);
        let url = source.url.clone();
        line.append(&self.source_action(Symbol::Refresh, "刷新", move |view| {
            view.modify(json!({"action":"refresh", "url":url}), "已更新订阅");
        }));
        let item = source.clone();
        line.append(&self.source_action(Symbol::Edit, "编辑", move |view| {
            view.editor(Some(item.clone()))
        }));
        let item = source.clone();
        let toggle = self.toggle(&format!("显示{}", source.name), source.enabled, move |view, on| {
            view.modify(json!({"action":"edit", "url":item.url, "name":item.name, "color":item.color, "enabled":on}), "");
        });
        toggle.set_tooltip_text(Some(if source.enabled {
            "隐藏并暂停自动更新"
        } else {
            "显示并恢复自动更新"
        }));
        line.append(&toggle);
        line
    }

    fn preset(self: &Rc<Self>, preset: &Preset) -> gtk::Box {
        let line = row(9);
        line.add_css_class("source");
        line.append(&dot(&preset.color, 10));
        line.append(&flexible(&preset.name, ""));
        let item = preset.clone();
        let subscribe = self.button("＋ 订阅", "text-action", move |view| {
            view.modify(
                json!({"action":"add", "url":item.url, "name":item.name, "color":item.color}),
                &format!("已添加{}", item.name),
            )
        });
        subscribe.add_css_class("subscribe");
        line.append(&subscribe);
        let url = preset.url.clone();
        let remove = self.source_action(Symbol::Remove, "移除", move |view| {
            view.save(|s| s.removed_apple_calendar_urls.push(url.clone()));
            view.render_page();
        });
        remove.set_tooltip_text(Some("从预设列表移除"));
        remove.add_css_class("quiet");
        line.append(&remove);
        line
    }

    fn source_action(
        self: &Rc<Self>,
        symbol: Symbol,
        name: &str,
        action: impl Fn(&Rc<Self>) + 'static,
    ) -> Button {
        let button = Button::new();
        button.add_css_class("text-action");
        let content = row(4);
        content.append(&icon(symbol, 15));
        content.append(&label(name, ""));
        button.set_child(Some(&content));
        self.on_click(&button, action);
        button
    }

    fn editor(self: &Rc<Self>, source: Option<SubscriptionInfo>) {
        let prefs = &self.prefs;
        let form = column(10);
        prefs.editor.append(&form);
        prefs.feedback("", false);
        let editing = source.is_some();
        form.append(&label(
            if editing {
                "编辑订阅"
            } else {
                "通过链接订阅"
            },
            "heading",
        ));
        let fields = card(12);
        let url = gtk::Entry::builder()
            .hexpand(true)
            .placeholder_text("https:// 或 webcal://")
            .build();
        let name = gtk::Entry::builder()
            .hexpand(true)
            .placeholder_text(if editing {
                "请输入日历名称"
            } else {
                "可选，默认使用订阅源名称"
            })
            .build();
        let address = row(10);
        if let Some(item) = &source {
            name.set_text(&item.name);
            address.append(&label("来源域名", ""));
            let host = glib::Uri::parse(&item.url, glib::UriFlags::NONE)
                .unwrap()
                .host()
                .unwrap();
            address.append(&flexible(&host, "hint"));
        } else {
            address.append(&label("订阅地址", ""));
            address.append(&url);
        }
        fields.append(&address);
        let named = row(10);
        named.append(&label("日历名称", ""));
        named.append(&name);
        fields.append(&named);
        let state = self.state.borrow();
        let index = source
            .as_ref()
            .and_then(|s| state.colors.iter().position(|c| c.value == s.color))
            .unwrap_or_else(|| state.subscriptions.len() % state.colors.len());
        let selected = Rc::new(Cell::new(index));
        fields.append(&markers(&state.colors, &selected));
        form.append(&fields);
        if !editing {
            form.append(&wrapped(
                "仅导入 ICS 中的全天事件。链接和节日保存在本机，请使用可信来源。",
                "hint",
            ));
        }

        let actions = row(9);
        if let Some(item) = source.clone() {
            let remove = self.button("取消订阅", "text-action", move |view| {
                view.confirm_remove(item.clone())
            });
            remove.add_css_class("error");
            actions.append(&remove);
        }
        let space = row(0);
        space.set_hexpand(true);
        actions.append(&space);
        actions.append(&self.button("取消", "action", |view| {
            clear(&view.prefs.editor);
            view.prefs.feedback("", false);
            view.render_page();
        }));
        let required = if editing { &name } else { &url };
        let save = Button::with_label(if editing { "保存" } else { "订阅" });
        save.set_css_classes(&["action", "primary"]);
        save.set_sensitive(!required.text().trim().is_empty());
        let target = save.downgrade();
        required.connect_changed(move |entry| {
            if let Some(save) = target.upgrade() {
                save.set_sensitive(!entry.text().trim().is_empty());
            }
        });
        for input in [&url, &name] {
            let target = save.downgrade();
            input.connect_activate(move |_| {
                if let Some(save) = target.upgrade().filter(|b| b.is_sensitive()) {
                    save.grab_focus();
                    save.emit_clicked();
                }
            });
        }
        actions.append(&save);
        form.append(&actions);
        self.render_page();
        required.grab_focus();
        self.on_click(&save, move |view| {
            let name = name.text().trim().to_string();
            let color = view.state.borrow().colors[selected.get()].value.clone();
            if let Some(item) = &source {
                view.modify(json!({"action":"edit", "url":item.url,"name":name,"color":color,"enabled":item.enabled}), "已保存更改");
            } else {
                view.modify(json!({"action":"add", "url":url.text().as_str(),"name":name,"color":color}), "已添加订阅");
            }
        });
    }

    fn confirm_remove(self: &Rc<Self>, source: SubscriptionInfo) {
        self.prefs.feedback("", false);
        self.prefs.editor.first_child().unwrap().hide();
        let panel = column(10);
        self.prefs.editor.append(&panel);
        panel.append(&label("取消订阅", "heading"));
        let confirm = card(6);
        confirm.append(&wrapped(&source.name, "strong"));
        confirm.append(&wrapped("移除订阅及本机缓存？这不会影响来源日历。", "hint"));
        panel.append(&confirm);
        let actions = row(9);
        actions.set_halign(Align::End);
        let url = source.url;
        actions.append(&self.button("返回", "action", move |view| {
            let editor = &view.prefs.editor;
            editor.remove(&editor.last_child().unwrap());
            editor.first_child().unwrap().show();
            view.prefs.feedback("", false);
        }));
        let remove = self.button("确认移除", "action", move |view| {
            view.modify(json!({"action":"remove", "url":url}), "已取消订阅");
        });
        remove.add_css_class("error");
        actions.append(&remove);
        panel.append(&actions);
    }

    fn modify(self: &Rc<Self>, request: Value, success: &str) {
        self.prefs.busy(true);
        self.prefs.feedback("正在更新订阅…", false);
        let message = success.to_string();
        self.request::<bool>(request, move |view, result| {
            view.prefs.busy(false);
            if result.is_ok() {
                clear(&view.prefs.editor);
            }
            view.reload_sources();
            match result {
                Ok(_) => view.prefs.feedback(&message, false),
                Err(message) => view.prefs.feedback(&message, true),
            }
        });
    }

    fn import_file(self: &Rc<Self>) {
        let dialog = gtk::FileChooserNative::new(
            Some("选择全天事件日历"),
            Some(&self.prefs.window),
            gtk::FileChooserAction::Open,
            Some("打开"),
            Some("取消"),
        );
        let filter = gtk::FileFilter::new();
        filter.add_pattern("*.ics");
        filter.add_pattern("*.ICS");
        dialog.add_filter(&filter);
        dialog.set_modal(true);
        self.prefs.modal.set(true);
        let view = self.clone();
        glib::spawn_future_local(async move {
            if dialog.run_future().await == ResponseType::Accept {
                if let Some(path) = dialog.file().and_then(|file| file.path()) {
                    match view.read_ics(&path) {
                        Ok(()) => {
                            view.render_page();
                            view.render();
                            view.prefs.feedback("已导入本地日历，本次运行有效。", false);
                        }
                        Err(error) => view.prefs.feedback(&error, true),
                    }
                }
            }
            dialog.destroy();
            view.prefs.modal.set(false);
            view.prefs.window.present();
        });
    }

    fn read_ics(&self, path: &Path) -> Result<(), String> {
        let mut request = self.month_request();
        request.ics = fs::read_to_string(path).map_err(|e| format!("无法读取日历。{e}"))?;
        if request.ics.is_empty() {
            return Err("日历文件为空".into());
        }
        request.ics_name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let error = month(&request).unwrap().ics_error;
        if !error.is_empty() {
            return Err(error);
        }
        self.ics.replace(request.ics);
        self.ics_name.replace(request.ics_name);
        Ok(())
    }
}

fn markers(colors: &[Marker], selected: &Rc<Cell<usize>>) -> gtk::Box {
    let line = row(12);
    line.append(&label("标记颜色", ""));
    let mut first = None;
    for (index, color) in colors.iter().enumerate() {
        let option = gtk::ToggleButton::new();
        option.add_css_class("marker");
        option.set_child(Some(&dot(&color.value, 20)));
        option.set_tooltip_text(Some(&color.name));
        option.update_property(&[gtk::accessible::Property::Label(&color.name)]);
        if let Some(previous) = &first {
            option.set_group(Some(previous));
        } else {
            first = Some(option.clone());
        }
        option.set_active(selected.get() == index);
        let selected = selected.clone();
        option.connect_toggled(move |button| {
            if button.is_active() {
                selected.set(index);
            }
        });
        line.append(&option);
    }
    line
}
