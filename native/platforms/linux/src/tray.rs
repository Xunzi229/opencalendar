use crate::config::{Settings, Surface};
use chrono::{Datelike, NaiveDate};
use gtk::{
    cairo, gdk,
    gdk_pixbuf::{Pixbuf, PixbufLoader},
    gio, glib,
    prelude::*,
};
use ksni::{
    blocking::{Handle, TrayMethods},
    menu::StandardItem,
    Icon, MenuItem, ToolTip,
};
use opencalendar_core::clock::Clock;
use std::f64::consts::FRAC_PI_2;

pub const STYLES: [(&str, &str); 4] = [
    ("original", "原始样式"),
    ("day", "纯日号"),
    ("monthDay", "月/日"),
    ("weekday", "星期"),
];

pub struct Tray {
    icon: Icon,
    title: String,
    label: String,
}

fn activate(action: &'static str) {
    let token = ksni::current_xdg_activation_token().unwrap_or_default();
    glib::idle_add_once(move || {
        if let Some(app) = gio::Application::default() {
            app.activate_action(action, Some(&token.to_variant()));
        }
    });
}

impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "OpenCalendar.Native".into()
    }

    fn title(&self) -> String {
        self.title.clone()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: self.title.clone(),
            ..Default::default()
        }
    }

    fn x_ayatana_label(&self) -> String {
        self.label.clone()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        vec![self.icon.clone()]
    }

    fn activate(&mut self, _: i32, _: i32) {
        activate("toggle");
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let item = |title: &str, icon: &[u8], action| {
            StandardItem {
                label: title.into(),
                icon_data: icon.to_vec(),
                activate: Box::new(move |_| activate(action)),
                ..Default::default()
            }
            .into()
        };
        vec![
            item(
                "显示日历",
                include_bytes!("../../../../src-tauri/icons/menu/show.png"),
                "show",
            ),
            item(
                "设置…",
                include_bytes!("../../../../src-tauri/icons/menu/settings.png"),
                "settings",
            ),
            MenuItem::Separator,
            item(
                "退出 OpenCalendar",
                include_bytes!("../../../../src-tauri/icons/menu/quit.png"),
                "quit",
            ),
        ]
    }

    fn watcher_offline(&self, _: ksni::OfflineReason) -> bool {
        activate("no-tray");
        false
    }
}

pub fn start(settings: &Settings, clock: &Clock) -> Option<Handle<Tray>> {
    Tray {
        icon: icon(settings, clock),
        title: clock.tooltip.clone(),
        label: if settings.tray.clock {
            clock.text.clone()
        } else {
            String::new()
        },
    }
    .spawn()
    .ok()
}

pub fn refresh(handle: &Handle<Tray>, settings: &Settings, clock: &Clock, redraw: bool) {
    let new_icon = redraw.then(|| icon(settings, clock));
    handle.update(|tray| {
        if let Some(icon) = new_icon {
            tray.icon = icon
        }
        tray.title.clone_from(&clock.tooltip);
        if settings.tray.clock {
            tray.label.clone_from(&clock.text)
        } else {
            tray.label.clear()
        }
    });
}

fn icon(settings: &Settings, clock: &Clock) -> Icon {
    let image = render(&settings.surface, &settings.tray.style, clock);
    let mut data = image.read_pixel_bytes().to_vec();
    // StatusNotifier 传输 ARGB，GdkPixbuf 使用 RGBA。
    for pixel in data.as_chunks_mut::<4>().0 {
        pixel.rotate_right(1)
    }
    Icon {
        width: image.width(),
        height: image.height(),
        data,
    }
}

pub fn render(surface: &Surface, style: &str, clock: &Clock) -> Pixbuf {
    let date: NaiveDate = clock.date.parse().unwrap();
    let dark = surface.dark();
    if style == "original" && *surface == Surface::Glass && !dark {
        macro_rules! date_icons {
            ($($day:literal),*) => { [$(include_bytes!(concat!("../../../../src-tauri/icons/dates/", $day, ".png")).as_slice()),*] };
        }
        let dates = date_icons!(
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31
        );
        let loader = PixbufLoader::with_type("png").unwrap();
        loader.write(dates[date.day() as usize - 1]).unwrap();
        loader.close().unwrap();
        return loader.pixbuf().unwrap();
    }

    let image = cairo::ImageSurface::create(cairo::Format::ARgb32, 64, 64).unwrap();
    let cr = cairo::Context::new(&image).unwrap();
    for (i, (x, y)) in [(56., 8.), (56., 56.), (8., 56.), (8., 8.)]
        .into_iter()
        .enumerate()
    {
        let end = i as f64 * FRAC_PI_2;
        cr.arc(x, y, 8., end - FRAC_PI_2, end);
    }
    cr.close_path();
    cr.clip_preserve();
    if let Some(color) = surface.color() {
        cr.set_source_color(&color);
    } else {
        let gradient = cairo::LinearGradient::new(0., 0., 64., 64.);
        for (stop, light, night) in [
            (0., "#ffffff", "#435a78"),
            (0.4, "#d2ebff", "#203659"),
            (0.7, "#ded9ff", "#342b58"),
            (1., "#bdf4f1", "#19494f"),
        ] {
            let c = gdk::RGBA::parse(if dark { night } else { light }).unwrap();
            gradient.add_color_stop_rgb(stop, c.red() as f64, c.green() as f64, c.blue() as f64);
        }
        cr.set_source(&gradient).unwrap();
    }
    cr.fill_preserve().unwrap();
    cr.set_source_rgba(1., 1., 1., if dark { 0.27 } else { 0.65 });
    cr.set_line_width(4.);
    cr.stroke().unwrap();
    let text = |label: &str, size: f64, y: f64, color: &str| {
        cr.set_source_color(&gdk::RGBA::parse(color).unwrap());
        cr.select_font_face(
            if style == "weekday" {
                "Noto Sans CJK SC"
            } else {
                "Sans"
            },
            cairo::FontSlant::Normal,
            cairo::FontWeight::Bold,
        );
        cr.set_font_size(size);
        let metrics = cr.text_extents(label).unwrap();
        cr.save().unwrap();
        cr.translate(32., y);
        cr.scale((59. / metrics.width()).min(1.), 1.);
        cr.move_to(
            -metrics.x_bearing() - metrics.width() / 2.,
            -metrics.y_bearing() - metrics.height() / 2.,
        );
        cr.show_text(label).unwrap();
        cr.restore().unwrap();
    };
    let ink = if dark { "#ffffff" } else { "#15161a" };
    let day = date.day().to_string();
    match style {
        "monthDay" => {
            cr.set_source_color(&gdk::RGBA::parse("#ce2441").unwrap());
            cr.rectangle(0., 0., 64., 29.);
            cr.fill().unwrap();
            text(&date.month().to_string(), 28., 15., "#ffffff");
            text(&day, 35., 47., ink);
        }
        "weekday" => {
            let color = if date.weekday().number_from_monday() >= 6 {
                if dark {
                    "#ff929c"
                } else {
                    "#ce2441"
                }
            } else {
                ink
            };
            text(clock.weekday.trim_start_matches('周'), 53., 32., color);
        }
        "day" => text(&day, 51., 32., ink),
        _ => {
            cr.set_source_color(&gdk::RGBA::parse("#e5484d").unwrap());
            cr.rectangle(0., 0., 64., 10.);
            cr.fill().unwrap();
            text(&day, 50., 38., ink);
        }
    }
    gdk::pixbuf_get_from_surface(&image, 0, 0, 64, 64).unwrap()
}
