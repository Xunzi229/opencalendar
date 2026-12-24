pub use crate::icons::{icon, Symbol};
use crate::{config::Surface, Calendar};
use gdk4_x11::{X11Display, X11Monitor, X11Surface};
use gtk::{gdk, glib, prelude::*, Align, Button, Label, Orientation, PolicyType};
use std::{cell::Cell, rc::Rc};

pub fn row(spacing: i32) -> gtk::Box {
    gtk::Box::new(Orientation::Horizontal, spacing)
}
pub fn column(spacing: i32) -> gtk::Box {
    gtk::Box::new(Orientation::Vertical, spacing)
}

pub fn clear(panel: &gtk::Box) {
    while let Some(child) = panel.first_child() {
        panel.remove(&child);
    }
}

pub fn label(text: &str, class: &str) -> Label {
    let label = Label::new(Some(text));
    label.set_xalign(0.);
    if !class.is_empty() {
        label.add_css_class(class);
    }
    label
}

pub fn flexible(text: &str, class: &str) -> Label {
    let label = label(text, class);
    label.set_hexpand(true);
    label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    label.set_tooltip_text(Some(text));
    label
}

pub fn wrapped(text: &str, class: &str) -> Label {
    let label = label(text, class);
    label.set_wrap(true);
    label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    label.set_hexpand(true);
    label
}

pub fn heading(title: &str, hint: &str) -> gtk::Box {
    let text = column(1);
    text.set_hexpand(true);
    text.append(&label(title, "heading"));
    if !hint.is_empty() {
        text.append(&wrapped(hint, "hint"));
    }
    text
}

pub fn card(spacing: i32) -> gtk::Box {
    let panel = column(spacing);
    panel.set_css_classes(&["lens", "card"]);
    panel
}

pub fn scrolling(child: &impl IsA<gtk::Widget>, height: i32) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .child(child)
        .hscrollbar_policy(PolicyType::Never)
        .max_content_height(height)
        .propagate_natural_height(true)
        .build()
}

pub fn drag_area(child: &gtk::Box) -> gtk::WindowHandle {
    let handle = gtk::WindowHandle::new();
    handle.set_child(Some(child));
    handle
}

pub fn center_row(list: &gtk::ListBox, scroll: &gtk::ScrolledWindow, index: i32) {
    let Some(row) = list.row_at_index(index) else {
        return;
    };
    list.select_row(Some(&row));
    let adjustment = scroll.vadjustment();
    glib::idle_add_local_once(move || {
        adjustment.set_value((index as f64 + 0.5) * 30. - adjustment.page_size() / 2.);
    });
}

pub fn icon_button(name: Symbol, title: &str) -> Button {
    let button = Button::new();
    button.set_child(Some(&icon(name, 18)));
    button.set_tooltip_text(Some(title));
    button.update_property(&[gtk::accessible::Property::Label(title)]);
    button
}

pub fn dot(color: &str, size: i32) -> gtk::DrawingArea {
    let dot = gtk::DrawingArea::builder()
        .content_width(size)
        .content_height(size)
        .valign(Align::Center)
        .halign(Align::Center)
        .build();
    let color = gdk::RGBA::parse(color).unwrap();
    dot.set_draw_func(move |_, cr, w, h| {
        cr.set_source_color(&color);
        cr.arc(
            w as f64 / 2.,
            h as f64 / 2.,
            size as f64 / 2.,
            0.,
            std::f64::consts::TAU,
        );
        let _ = cr.fill();
    });
    dot
}

pub fn picker(
    child: &impl IsA<gtk::Widget>,
    content: &impl IsA<gtk::Widget>,
    up: bool,
) -> gtk::MenuButton {
    let popover = gtk::Popover::builder()
        .child(content)
        .has_arrow(false)
        .position(if up {
            gtk::PositionType::Top
        } else {
            gtk::PositionType::Bottom
        })
        .build();
    popover.add_css_class("picker");
    let button = gtk::MenuButton::builder()
        .popover(&popover)
        .direction(if up {
            gtk::ArrowType::Up
        } else {
            gtk::ArrowType::Down
        })
        .build();
    button.set_child(Some(child));
    button
}

impl Calendar {
    pub fn on_click(self: &Rc<Self>, button: &Button, action: impl Fn(&Rc<Self>) + 'static) {
        let weak = Rc::downgrade(self);
        button.connect_clicked(move |button| {
            if let Some(pop) = button
                .ancestor(gtk::Popover::static_type())
                .and_downcast::<gtk::Popover>()
            {
                pop.popdown();
            }
            if let Some(view) = weak.upgrade() {
                action(&view);
            }
        });
    }

    pub fn button(
        self: &Rc<Self>,
        text: &str,
        class: &str,
        action: impl Fn(&Rc<Self>) + 'static,
    ) -> Button {
        let button = Button::with_label(text);
        if !class.is_empty() {
            button.add_css_class(class);
        }
        self.on_click(&button, action);
        button
    }

    pub fn toggle(
        self: &Rc<Self>,
        title: &str,
        active: bool,
        action: impl Fn(&Rc<Self>, bool) + 'static,
    ) -> gtk::Switch {
        let toggle = gtk::Switch::builder()
            .active(active)
            .valign(Align::Center)
            .build();
        toggle.update_property(&[gtk::accessible::Property::Label(title)]);
        let weak = Rc::downgrade(self);
        toggle.connect_state_set(move |_, enabled| {
            if let Some(view) = weak.upgrade() {
                action(&view, enabled);
            }
            glib::Propagation::Proceed
        });
        toggle
    }
}

pub fn theme(css: &gtk::CssProvider, surface: &Surface) {
    let colors = if surface.dark() {
        include_str!("dark.css")
    } else {
        include_str!("light.css")
    };
    let custom = match surface.color() {
        Some(color) => format!(".surface, .picker > contents {{ background: {color}; }}"),
        None => String::new(),
    };
    css.load_from_data(&format!(
        "{colors}\n{}\n{custom}",
        include_str!("calendar.css")
    ));
}

pub fn calendar_window(
    app: &gtk::Application,
    scroll: &gtk::ScrolledWindow,
) -> gtk::ApplicationWindow {
    let frame = gtk::Overlay::new();
    frame.set_child(Some(scroll));
    let window = window(app, "OpenCalendar", 420, -1, &frame);
    let edge = gtk::DrawingArea::builder()
        .content_width(8)
        .halign(Align::Start)
        .build();
    edge.set_cursor_from_name(Some("ew-resize"));
    let drag = gtk::GestureDrag::new();
    let initial = Rc::new(Cell::new(420));
    let start = initial.clone();
    let target = window.downgrade();
    drag.connect_drag_begin(move |_, _, _| {
        if let Some(window) = target.upgrade() {
            start.set(window.width());
        }
    });
    let target = window.downgrade();
    drag.connect_drag_update(move |_, dx, _| {
        if let Some(window) = target.upgrade() {
            // X11 固定右边缘，拖动期间左边缘随窗口宽度一同移动。
            let width = if WidgetExt::display(&window).is::<X11Display>() {
                window.width()
            } else {
                initial.get()
            };
            window.set_default_size((width - dx.round() as i32).clamp(380, 630), -1);
        }
    });
    edge.add_controller(drag);
    frame.add_overlay(&edge);
    window
}

pub fn window(
    app: &gtk::Application,
    title: &str,
    width: i32,
    height: i32,
    content: &impl IsA<gtk::Widget>,
) -> gtk::ApplicationWindow {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title(title)
        .default_width(width)
        .default_height(height)
        .resizable(false)
        .decorated(false)
        .hide_on_close(true)
        .child(&glass(content))
        .build();
    window.add_css_class("calendar-window");
    window.connect_realize(|window| {
        let Some(surface) = window.surface() else {
            return;
        };
        let Ok(x11) = surface.downcast::<X11Surface>() else {
            return;
        };
        let display = x11.display().downcast::<X11Display>().unwrap();
        x11.connect_layout(move |surface, width, height| {
            let Some(monitor) = display
                .monitor_at_surface(surface)
                .and_downcast::<X11Monitor>()
            else {
                return;
            };
            let area = monitor.workarea();
            let scale = surface.scale_factor();
            let x = area.x() + (area.width() - width - 1).max(0);
            let y = area.y() + (area.height() - height - 1).max(0);
            // GTK4 的 Wayland 后端由合成器定位。X11 仍按原版贴工作区右下角。
            unsafe {
                x11::xlib::XMoveWindow(display.xdisplay(), surface.xid(), x * scale, y * scale);
            }
        });
    });
    window
}

fn glass(content: &impl IsA<gtk::Widget>) -> gtk::Overlay {
    let surface = gtk::Overlay::new();
    surface.add_css_class("surface");
    surface.set_overflow(gtk::Overflow::Hidden);
    let light = gtk::DrawingArea::new();
    surface.set_child(Some(&light));
    surface.add_overlay(content);
    surface.set_measure_overlay(content, true);
    let point = Rc::new(Cell::new(None));
    let position = point.clone();
    light.set_draw_func(move |area, cr, width, _| {
        let (x, y) = position.get().unwrap_or((width as f64 * 0.22, 0.));
        let color = area
            .style_context()
            .lookup_color("shine")
            .unwrap_or(gdk::RGBA::WHITE);
        cr.translate(x, y);
        cr.scale(165., 130.);
        let glow = gtk::cairo::RadialGradient::new(0., 0., 0., 0., 0., 1.);
        glow.add_color_stop_rgba(0., 1., 1., 1., color.alpha() as f64);
        glow.add_color_stop_rgba(1., 1., 1., 1., 0.);
        let _ = cr.set_source(&glow);
        let _ = cr.paint();
    });
    if surface.settings().is_gtk_enable_animations() {
        let motion = gtk::EventControllerMotion::new();
        let position = point.clone();
        let glow = light.clone();
        motion.connect_motion(move |_, x, y| {
            position.set(Some((x, y)));
            glow.queue_draw();
        });
        motion.connect_leave(move |_| {
            point.set(None);
            light.queue_draw();
        });
        surface.add_controller(motion);
    }
    surface
}
