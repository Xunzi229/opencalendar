use gtk::{cairo, prelude::*, Align};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

#[derive(Clone, Copy)]
pub enum Symbol {
    Appearance,
    Subscriptions,
    Sun,
    Power,
    About,
    Moon,
    Tray,
    Menu,
    Clock,
    Flag,
    Settings,
    Close,
    Previous,
    Next,
    Up,
    Down,
    Refresh,
    Edit,
    Remove,
}

// 不同桌面和精简系统的图标主题不一定包含日历、月亮等图标。
pub fn icon(symbol: Symbol, size: i32) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::builder()
        .content_width(size)
        .content_height(size)
        .halign(Align::Center)
        .valign(Align::Center)
        .build();
    area.set_draw_func(move |widget, cr, w, h| {
        cr.scale(w as f64 / 20., h as f64 / 20.);
        cr.set_source_color(&widget.style_context().color());
        cr.set_line_width(1.55);
        cr.set_line_cap(cairo::LineCap::Round);
        cr.set_line_join(cairo::LineJoin::Round);
        let line = |x: f64, y: f64, a: f64, b: f64| {
            cr.move_to(x, y);
            cr.line_to(a, b);
        };
        let circle = |x, y, radius| {
            cr.new_sub_path();
            cr.arc(x, y, radius, 0., TAU);
        };
        use Symbol::*;
        match symbol {
            Appearance => {
                for (y, x) in [(6., 8.), (14., 12.)] {
                    line(2.5, y, x - 2.5, y);
                    line(x + 2.5, y, 17.5, y);
                    circle(x, y, 2.5);
                }
            }
            Subscriptions | Tray => {
                for (n, (x, y)) in [(15., 6.5), (15., 14.5), (5., 14.5), (5., 6.5)]
                    .into_iter()
                    .enumerate()
                {
                    let angle = n as f64 * FRAC_PI_2;
                    cr.arc(x, y, 2.5, angle - FRAC_PI_2, angle);
                }
                cr.close_path();
                line(2.5, 8., 17.5, 8.);
                if matches!(symbol, Subscriptions) {
                    line(6., 2., 6., 5.5);
                    line(14., 2., 14., 5.5);
                    line(10., 10.5, 10., 14.5);
                    line(8., 12.5, 12., 12.5);
                }
            }
            Sun => {
                circle(10., 10., 3.75);
                for n in 0..8 {
                    let (s, c) = (n as f64 * PI / 4.).sin_cos();
                    line(10. + 6.5 * c, 10. + 6.5 * s, 10. + 8.3 * c, 10. + 8.3 * s);
                }
            }
            Power => {
                cr.arc(10., 10.5, 7., -0.87, PI + 0.87);
                line(10., 2., 10., 9.5);
            }
            About | Clock | Remove => {
                circle(10., 10., 7.75);
                match symbol {
                    About => {
                        line(10., 9.5, 10., 14.);
                        line(10., 6., 10., 6.3);
                    }
                    Clock => {
                        line(10., 5.5, 10., 10.);
                        cr.line_to(13., 11.8);
                    }
                    _ => line(6.5, 10., 13.5, 10.),
                }
            }
            Moon => {
                cr.move_to(7.7, 2.8);
                cr.curve_to(-1.4, 6.1, 3.2, 20.9, 13.3, 16.8);
                cr.curve_to(15.3, 16., 16.8, 14.1, 17.2, 12.3);
                cr.curve_to(10.7, 14., 6.3, 8.6, 7.7, 2.8);
            }
            Flag => {
                line(4., 18., 4., 3.);
                cr.curve_to(8., 0., 12., 6.5, 17., 3.);
                cr.line_to(17., 12.);
                cr.curve_to(12., 15., 8., 9., 4., 12.);
            }
            Settings => {
                circle(10., 10., 3.);
                cr.new_sub_path();
                for n in 0..24 {
                    let (s, c) = ((n as f64 - 0.5) * PI / 12.).sin_cos();
                    let r = if n % 4 < 2 { 8.65 } else { 6.65 };
                    cr.line_to(10. + r * s, 10. + r * c);
                }
                cr.close_path();
            }
            Menu => {
                for y in [5., 10., 15.] {
                    line(3., y, 17., y);
                }
            }
            Close => {
                line(5., 5., 15., 15.);
                line(5., 15., 15., 5.);
            }
            Next | Previous => {
                let x = if matches!(symbol, Next) { 7. } else { 13. };
                line(x, 4., 20. - x, 10.);
                cr.line_to(x, 16.);
            }
            Up | Down => {
                let y = if matches!(symbol, Up) { 13. } else { 7. };
                cr.set_line_width(2.);
                line(3.5, y, 10., 20. - y);
                cr.line_to(16.5, y);
            }
            Refresh => {
                cr.arc(10., 10., 7., 0.45, TAU - 0.45);
                line(13., 7., 17., 7.);
                cr.line_to(17., 3.);
            }
            Edit => {
                line(3., 17., 4., 12.);
                cr.line_to(13.5, 2.5);
                cr.line_to(17.5, 6.5);
                cr.line_to(8., 16.);
                cr.close_path();
                line(11., 5., 15., 9.);
            }
        }
        let _ = cr.stroke();
    });
    area
}
