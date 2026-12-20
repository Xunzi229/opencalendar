use tauri::{
  menu::Menu, AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl,
  WebviewWindow, WebviewWindowBuilder, Wry,
};

const HEIGHT: f64 = 28.0;

// Windows 通知区域只能显示固定尺寸的图标，长日期由独立透明窗口承载。
pub fn set_enabled(app: &AppHandle, enabled: bool) -> tauri::Result<()> {
  match (enabled, app.get_webview_window("clock")) {
    (true, None) => {
      WebviewWindowBuilder::new(app, "clock", WebviewUrl::App("index.html?view=clock".into()))
        .title("OpenCalendar 时钟")
        .inner_size(180.0, HEIGHT)
        .decorations(false)
        .resizable(false)
        .transparent(true)
        .shadow(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .focused(false)
        .visible(false)
        .build()?;
    }
    (false, Some(window)) => {
      app.tray_by_id("calendar-tray").unwrap().set_visible(true)?;
      window.destroy()?;
    }
    _ => {}
  }
  Ok(())
}

#[tauri::command]
pub fn place_taskbar_clock(window: WebviewWindow, width: f64, ratio: Option<f64>) -> tauri::Result<()> {
  let Some(screen) = window.primary_monitor()? else { return Ok(()); };
  let scale = screen.scale_factor();
  let size = screen.size();
  let work = screen.work_area();
  let top = work.position.y - screen.position().y;
  let bottom = size.height as i32 - top - work.size.height as i32;
  let height = (HEIGHT * scale).round() as i32;
  let y = if top > bottom {
    (top - height) / 2
  } else {
    size.height as i32 - (bottom.max(height) + height) / 2
  };
  let width = (width * scale).ceil().min(size.width as f64);
  let left = ratio.unwrap_or(0.72) * size.width as f64 - width / 2.0;
  let x = left.clamp(0.0, size.width as f64 - width).round() as i32;
  let bounds = PhysicalSize::new(width as u32, height as u32);
  if window.outer_size()? != bounds {
    window.set_size(bounds)?;
  }
  window.set_position(PhysicalPosition::new(screen.position().x + x, screen.position().y + y))?;
  if !window.is_visible()? {
    window.show()?;
    window.app_handle().tray_by_id("calendar-tray").unwrap().set_visible(false)?;
  }
  Ok(())
}

pub fn anchor(window: &WebviewWindow) -> Option<(f64, f64, f64, f64)> {
  let p = window.outer_position().ok()?;
  let s = window.outer_size().ok()?;
  Some((p.x as f64, p.y as f64, s.width as f64, s.height as f64))
}

#[tauri::command]
pub fn toggle_clock_calendar(window: WebviewWindow) {
  super::toggle_main_window(window.app_handle(), anchor(&window));
}

#[tauri::command]
pub fn clock_menu(window: WebviewWindow) -> tauri::Result<()> {
  window.popup_menu(window.state::<Menu<Wry>>().inner())
}
