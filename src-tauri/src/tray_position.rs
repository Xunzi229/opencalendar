// Work areas can span fractional logical pixels on scaled displays.
pub fn fit_size(
  requested: (f64, f64),
  work: (f64, f64),
  gap: f64,
) -> (f64, f64) {
  (
    requested.0.min((work.0 - 2.0 * gap).floor()),
    requested.1.min((work.1 - 2.0 * gap).floor()),
  )
}

// 自动隐藏的菜单栏或托盘溢出区可能占用工作区，展开时只使用图标一侧的空间。
#[cfg(any(target_os = "macos", target_os = "windows", test))]
pub fn available_height(tray_y: f64, tray_height: f64, work_y: f64, work_height: f64) -> f64 {
  let above = tray_y - work_y;
  let below = work_y + work_height - (tray_y + tray_height);
  above.max(below).min(work_height)
}

// All inputs are physical desktop pixels. Work areas can have negative origins.
#[cfg(any(target_os = "macos", target_os = "windows", test))]
pub fn near_tray(
  tray: (f64, f64, f64, f64),
  window: (f64, f64),
  work: (f64, f64, f64, f64),
  gap: f64,
) -> (i32, i32) {
  let left = work.0 + gap;
  let top = work.1 + gap;
  let right = (work.0 + work.2 - window.0 - gap).max(left);
  let bottom = (work.1 + work.3 - window.1 - gap).max(top);
  let x = (tray.0 + tray.2 / 2.0 - window.0 / 2.0).clamp(left, right);
  let y = if tray.1 + tray.3 / 2.0 < work.1 + work.3 / 2.0 {
    tray.1 + tray.3 + gap
  } else {
    tray.1 - window.1 - gap
  };
  (x.round() as i32, y.clamp(top, bottom).round() as i32)
}

// Inputs use the same coordinate space (logical pixels in the desktop caller).
pub fn bottom_right(
  window: (f64, f64),
  work: (f64, f64, f64, f64),
  gap: f64,
) -> (f64, f64) {
  (
    (work.0 + work.2 - window.0 - gap).max(work.0),
    (work.1 + work.3 - window.1 - gap).max(work.1),
  )
}

#[cfg(test)]
mod tests {
  use super::{available_height, bottom_right, fit_size, near_tray};

  #[test]
  fn leaves_normal_calendar_and_settings_sizes_unchanged() {
    let work = (1920.0, 1040.0);
    assert_eq!(fit_size((420.0, 540.0), work, 1.0), (420.0, 540.0));
    assert_eq!(fit_size((580.0, 460.0), work, 12.0), (580.0, 460.0));
  }

  #[test]
  fn fits_expanded_details_on_a_scaled_secondary_monitor() {
    let work = (-1280.0, 0.0, 1280.0, 1040.0 / 1.5);
    let size = fit_size((420.0, 800.0), (work.2, work.3), 1.0);
    assert_eq!(size, (420.0, 691.0));
    let (x, y) = bottom_right(size, work, 1.0);
    assert_eq!(x, -421.0);
    assert!(y >= 1.0);
    assert_eq!(y + size.1 + 1.0, work.3);
  }

  #[test]
  fn keeps_both_margins_on_a_narrow_retina_display() {
    let (width, height) = fit_size((420.0, 700.0), (400.0, 600.0), 6.0);
    assert_eq!((width, height), (388.0, 588.0));
    let position = near_tray((750.0, 0.0, 48.0, 48.0), (width * 2.0, height * 2.0),
      (0.0, 48.0, 800.0, 1200.0), 12.0);
    assert_eq!(position, (12, 60));
  }

  #[test]
  fn keeps_calendar_one_pixel_above_taskbar_after_resize() {
    let work = (0.0, 0.0, 1920.0, 1040.0);
    assert_eq!(bottom_right((420.0, 540.0), work, 1.0), (1499.0, 499.0));
    assert_eq!(bottom_right((420.0, 650.0), work, 1.0), (1499.0, 389.0));
  }

  #[test]
  fn scales_taskbar_gap_with_high_dpi_and_negative_monitor_origin() {
    // A 150% monitor to the left of the primary display, in logical pixels.
    let work = (-1280.0, 0.0, 1280.0, 1040.0 / 1.5);
    let (x, y) = bottom_right((420.0, 540.0), work, 1.0);
    assert_eq!(x, -421.0);
    assert!(((work.1 + work.3 - y - 540.0) * 1.5 - 1.5).abs() < 0.001);
  }

  #[test]
  fn clamps_oversized_calendar_to_work_area_origin() {
    assert_eq!(bottom_right((420.0, 540.0), (-320.0, 24.0, 320.0, 300.0), 1.0), (-320.0, 24.0));
  }

  #[test]
  fn centers_below_menu_bar_and_stays_anchored_after_resize() {
    let tray = (700.0, 0.0, 24.0, 24.0);
    let work = (0.0, 24.0, 1440.0, 876.0);
    assert_eq!(near_tray(tray, (420.0, 540.0), work, 6.0), (502, 30));
    assert_eq!(near_tray(tray, (420.0, 650.0), work, 6.0), (502, 30));
  }

  #[test]
  fn expanded_calendar_keeps_clear_of_tray_inside_work_area() {
    let work = (0.0, 0.0, 1024.0, 681.0);
    for (tray_y, expected_y) in [(0.0, 26), (661.0, 6)] {
      let height = available_height(tray_y, 20.0, work.1, work.3);
      let size = fit_size((420.0, 720.0), (work.2, height), 6.0);
      assert_eq!(size, (420.0, 649.0));
      assert_eq!(near_tray((502.0, tray_y, 20.0, 20.0), size, work, 6.0), (302, expected_y));
    }
    assert_eq!(available_height(-24.0, 24.0, 0.0, 681.0), 681.0);
  }

  #[test]
  fn centers_above_taskbar_and_stays_anchored_after_resize() {
    let tray = (1496.0, 1048.0, 24.0, 24.0);
    let work = (0.0, 0.0, 1920.0, 1040.0);
    assert_eq!(near_tray(tray, (420.0, 540.0), work, 1.0), (1298, 499));
    assert_eq!(near_tray(tray, (420.0, 650.0), work, 1.0), (1298, 389));
  }

  #[test]
  fn centers_above_taskbar_on_scaled_monitor_with_negative_origin() {
    let tray = (-720.0, -48.0, 36.0, 36.0);
    let work = (-1920.0, -1080.0, 1920.0, 1020.0);
    assert_eq!(near_tray(tray, (630.0, 810.0), work, 1.5), (-1017, -872));
  }

  #[test]
  fn stays_above_tray_inside_work_area_near_right_edge() {
    let tray = (1880.0, 990.0, 24.0, 24.0);
    let work = (0.0, 0.0, 1920.0, 1040.0);
    assert_eq!(near_tray(tray, (420.0, 540.0), work, 1.0), (1499, 449));
  }

  #[test]
  fn clamps_to_right_edge_on_retina_monitor() {
    assert_eq!(near_tray((2800.0, 0.0, 48.0, 48.0), (840.0, 1080.0),
      (0.0, 48.0, 2880.0, 1752.0), 12.0), (2028, 60));
  }

  #[test]
  fn supports_secondary_monitor_with_negative_origin() {
    assert_eq!(near_tray((-1900.0, -200.0, 24.0, 24.0), (420.0, 540.0),
      (-1920.0, -176.0, 1920.0, 1056.0), 6.0), (-1914, -170));
  }

  #[test]
  fn oversized_window_does_not_panic() {
    assert_eq!(near_tray((100.0, 0.0, 24.0, 24.0), (420.0, 540.0),
      (0.0, 24.0, 320.0, 300.0), 6.0), (6, 30));
  }
}
