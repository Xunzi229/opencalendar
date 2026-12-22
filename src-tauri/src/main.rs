#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
  fs,
  path::{Path, PathBuf},
  sync::{Arc, Mutex},
  time::{Duration, Instant},
};

mod autostart;
mod date_icon;
mod subscription;
mod tray_position;
mod update;

use chrono::{DateTime, Datelike, FixedOffset, Local, NaiveDate, TimeZone, Utc};
use reqwest::Client;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
#[cfg(not(target_os = "windows"))]
use tauri::LogicalPosition;
use tauri::{
  Position,
  Rect,
  tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
  App, AppHandle, Emitter, LogicalSize, Manager, Size, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};

const CLOCK_POLL_INTERVAL_SECONDS: u64 = 30;
const WINDOW_MARGIN: i32 = 12;
#[cfg(target_os = "macos")]
const POPUP_CORNER_RADIUS: f64 = 28.0;
const CALENDAR_TASKBAR_GAP: f64 = 1.0;
const DEFAULT_WINDOW_WIDTH: i32 = 420;
const DEFAULT_WINDOW_HEIGHT: i32 = 540;
const CALENDAR_MIN_WIDTH: f64 = 380.0;
const CALENDAR_MIN_HEIGHT: f64 = 360.0;
// Horizontal drag stops at 1.5 times the default width. Height follows the content.
const CALENDAR_MAX_WIDTH_RATIO: f64 = 1.5;
const SETTINGS_WINDOW_WIDTH: i32 = 580;
const SETTINGS_WINDOW_HEIGHT: i32 = 460;
const FOCUS_HIDE_DELAY_MILLIS: u64 = 350;
const TRAY_TOGGLE_SUPPRESS_MILLIS: u64 = 250;

struct TrayDate {
  date: NaiveDate,
  offset: Option<FixedOffset>,
  native_icon: bool,
}

struct AppState {
  autostart: Mutex<autostart::Autostart>,
  config_path: PathBuf,
  database_path: PathBuf,
  last_main_window_shown_at: Mutex<Option<Instant>>,
  last_main_window_hidden_at: Mutex<Option<Instant>>,
  main_window_took_focus: Mutex<bool>,
  tray_anchor: Mutex<Option<(f64, f64, f64, f64)>>,
  tray_date: Mutex<TrayDate>,
  title_clock: Mutex<Option<tauri::async_runtime::JoinHandle<()>>>,
  calendar_size: Mutex<(f64, f64)>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct AppConfig {
  #[serde(default)]
  tian_api_key: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ClockSnapshot {
  iso: String,
  date_key: String,
  timezone_offset: i32,
  time_zone: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AlmanacRecord {
  date: String,
  lunar_month_label: String,
  lunar_day_label: String,
  ganzhi_year: String,
  zodiac: String,
  festival: String,
  good: String,
  bad: String,
  updated_at: i64,
}

#[derive(Debug, Clone, Serialize)]
struct AlmanacResult {
  record: Option<AlmanacRecord>,
  source: String,
}

#[derive(Debug, Deserialize)]
struct TianApiResponse {
  code: i32,
  #[allow(dead_code)]
  msg: String,
  result: Option<TianApiResult>,
}

#[derive(Debug, Deserialize)]
struct TianApiResult {
  gregoriandate: Option<String>,
  festival: Option<String>,
  tiangandizhiyear: Option<String>,
  shengxiao: Option<String>,
  lubarmonth: Option<String>,
  lunarday: Option<String>,
  fitness: Option<String>,
  taboo: Option<String>,
}

impl AppState {
  fn read_config(&self) -> AppConfig {
    let content = match fs::read_to_string(&self.config_path) {
      Ok(content) => content,
      Err(_) => return AppConfig::default(),
    };

    serde_json::from_str(&content).unwrap_or_default()
  }

  fn api_key(&self) -> String {
    self.read_config().tian_api_key.unwrap_or_default().trim().to_string()
  }

  fn set_api_key(&self, value: &str) -> Result<(), String> {
    let key = value.trim();
    let mut config = self.read_config();

    if key.is_empty() {
      config.tian_api_key = None;
    } else {
      config.tian_api_key = Some(key.to_string());
    }

    let serialized = serde_json::to_string_pretty(&config).map_err(|error| error.to_string())?;
    fs::write(&self.config_path, serialized).map_err(|error| error.to_string())
  }
}

#[tauri::command]
fn get_clock_snapshot() -> ClockSnapshot {
  read_clock_snapshot()
}

#[tauri::command]
fn get_api_key(state: State<'_, Arc<AppState>>) -> String {
  state.api_key()
}

#[tauri::command]
fn set_api_key(app: AppHandle, state: State<'_, Arc<AppState>>, value: String) -> Result<(), String> {
  state.set_api_key(&value)?;
  app.emit("almanac-updated", Option::<AlmanacRecord>::None)
    .map_err(|error| error.to_string())?;
  Ok(())
}

#[tauri::command]
fn is_autostart_enabled(state: State<'_, Arc<AppState>>) -> Result<bool, String> {
  state.autostart.lock().map_err(|error| error.to_string())?.is_enabled()
}

#[tauri::command]
fn set_autostart_enabled(state: State<'_, Arc<AppState>>, enabled: bool) -> Result<bool, String> {
  state.autostart.lock().map_err(|error| error.to_string())?.set_enabled(enabled)
}

#[tauri::command]
fn close_current_window(window: WebviewWindow) -> Result<(), String> {
  window.close().map_err(|error| error.to_string())
}

#[tauri::command]
fn report_calendar_size(window: WebviewWindow, width: f64, height: f64) -> Result<(), String> {
  let max_width = DEFAULT_WINDOW_WIDTH as f64 * CALENDAR_MAX_WIDTH_RATIO;
  let requested = (
    width.clamp(CALENDAR_MIN_WIDTH, max_width),
    height.max(CALENDAR_MIN_HEIGHT),
  );
  let state = window.state::<Arc<AppState>>();
  *state.calendar_size.lock().map_err(|error| error.to_string())? = requested;
  position_popup_window(&window, requested).map_err(|error| error.to_string())
}

#[tauri::command]
async fn get_almanac(
  app: AppHandle,
  state: State<'_, Arc<AppState>>,
  date: String,
) -> Result<AlmanacResult, String> {
  let api_key = state.api_key();

  if api_key.is_empty() {
    return Ok(AlmanacResult {
      record: None,
      source: "none".to_string(),
    });
  }

  if let Some(record) = get_cached_record(&state.database_path, &date)? {
    if needs_today_refresh(&date, record.updated_at, Local::now().date_naive()) {
      let database_path = state.database_path.clone();
      let config_path = state.config_path.clone();
      let app_handle = app.clone();
      let requested_date = date.clone();

      tauri::async_runtime::spawn(async move {
        let key = read_api_key_from_path(&config_path);

        if key.is_empty() {
          return;
        }

        if let Ok(Some(fresh_record)) = fetch_and_cache(&database_path, &requested_date, &key).await {
          let _ = app_handle.emit("almanac-updated", Some(fresh_record));
        }
      });
    }

    return Ok(AlmanacResult {
      record: Some(record),
      source: "cache".to_string(),
    });
  }

  let record = fetch_and_cache(&state.database_path, &date, &api_key).await?;

  Ok(AlmanacResult {
    source: if record.is_some() {
      "network".to_string()
    } else {
      "none".to_string()
    },
    record,
  })
}

fn main() {
  #[allow(unused_mut)]
  let mut context = tauri::generate_context!();
  let app_dir = dirs::data_local_dir().expect("无法定位本地数据目录").join(&context.config().identifier);
  // 在创建窗口和托盘前持有锁，进程退出时系统自动释放。
  let Some(_instance) = lock_instance(&app_dir).expect("无法锁定日历实例") else {
    return;
  };

  #[cfg(any(target_os = "windows", target_os = "linux"))]
  if let Some(window) = context.config_mut().app.windows.iter_mut().find(|window| window.label == "main") {
    window.transparent = true;
    // Windows 无边框窗口开启原生阴影会留下 1px 白边。
    window.shadow = false;
  }

  #[allow(unused_mut)]
  let mut app = tauri::Builder::default()
    .on_window_event(|window, event| {
      if matches!(window.label(), "settings" | "tray-menu") && matches!(event, WindowEvent::Focused(false)) {
        // WebView2 重建窗口时，旧的失焦通知可能在窗口重新获焦后才送达。
        #[cfg(target_os = "windows")]
        if window.is_focused().unwrap_or(false) {
          return;
        }
        let _ = window.hide();
      }
    })
    .setup(|app| {
      let state = initialize_state(app)?;
      app.manage(Arc::new(state));
      build_tray(app)?;
      start_clock_broadcast(app.handle().clone());

      if let Some(window) = app.get_webview_window("main") {
        #[cfg(target_os = "macos")]
        install_popup_glass(&window);
        let app_handle = app.handle().clone();
        window.on_window_event(move |event| {
          let WindowEvent::Focused(focused) = event else {
            return;
          };
          let state = app_handle.state::<Arc<AppState>>();
          if *focused {
            if let Ok(mut took_focus) = state.main_window_took_focus.lock() {
              *took_focus = true;
            }
            return;
          }

          // 盖在其他应用上时窗口可能还没变成关键窗口。这时失焦是显示过程本身，不能立刻隐藏。
          let took_focus = state
            .main_window_took_focus
            .lock()
            .map(|flag| *flag)
            .unwrap_or(true);
          if !took_focus {
            return;
          }

          let should_hide = state
            .last_main_window_shown_at
            .lock()
            .ok()
            .and_then(|last| *last)
            .map(|instant| instant.elapsed() >= Duration::from_millis(FOCUS_HIDE_DELAY_MILLIS))
            .unwrap_or(true);

          if should_hide {
            hide_main_window(&app_handle);
          }
        });
      }

      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      get_clock_snapshot,
      get_api_key,
      set_api_key,
      is_autostart_enabled,
      set_autostart_enabled,
      close_current_window,
      open_settings,
      tray_menu_action,
      set_tray_appearance,
      set_tray_image,
      report_calendar_size,
      subscription::fetch_holiday_calendar,
      update::latest_release_tag,
      update::open_update,
      get_almanac
    ])
    .build(context)
    .expect("error while building tauri application");

  // setup 时事件循环已经按普通应用启动，窗口被分到自己的桌面空间。
  // 必须在 run 之前改成菜单栏应用，窗口才会出现在当前前台应用所在的空间。
  #[cfg(target_os = "macos")]
  app.set_activation_policy(tauri::ActivationPolicy::Accessory);

  app.run(|app, event| {
    if matches!(event, tauri::RunEvent::Resumed) {
      // Linux 冷启动时可能先收到 Resumed，首次图标由 setup 创建托盘时设置。
      if app.try_state::<Arc<AppState>>().is_none() {
        return;
      }
      update_date_icon(app);
      let _ = app.emit("clock-changed", read_clock_snapshot());
    }
  });
}

fn lock_instance(dir: &Path) -> std::io::Result<Option<fs::File>> {
  fs::create_dir_all(dir)?;
  let file = fs::File::options().write(true).create(true).truncate(false).open(dir.join("instance.lock"))?;
  match file.try_lock() {
    Ok(()) => Ok(Some(file)),
    Err(fs::TryLockError::WouldBlock) => Ok(None),
    Err(fs::TryLockError::Error(error)) => Err(error),
  }
}

fn initialize_state(app: &App) -> Result<AppState, Box<dyn std::error::Error>> {
  let app_dir = app.path().app_data_dir()?;
  fs::create_dir_all(&app_dir)?;
  let executable = std::env::current_exe()?;
  #[cfg(target_os = "linux")]
  let executable = app.env().appimage.map(PathBuf::from).unwrap_or(executable);

  let state = AppState {
    autostart: Mutex::new(autostart::Autostart::new(executable)?),
    config_path: app_dir.join("calendar.config.json"),
    database_path: app_dir.join("calendar-cache.sqlite"),
    last_main_window_shown_at: Mutex::new(None),
    last_main_window_hidden_at: Mutex::new(None),
    main_window_took_focus: Mutex::new(false),
    tray_anchor: Mutex::new(None),
    title_clock: Mutex::new(None),
    tray_date: Mutex::new(TrayDate {
      date: Local::now().date_naive(),
      offset: None,
      native_icon: true,
    }),
    calendar_size: Mutex::new((DEFAULT_WINDOW_WIDTH as f64, DEFAULT_WINDOW_HEIGHT as f64)),
  };

  initialize_database(&state.database_path)?;

  Ok(state)
}

fn initialize_database(path: &Path) -> Result<(), String> {
  let connection = Connection::open(path).map_err(|error| error.to_string())?;

  connection
    .execute_batch(
      "
      CREATE TABLE IF NOT EXISTS almanac_cache (
        date TEXT PRIMARY KEY,
        lunar_month_label TEXT NOT NULL,
        lunar_day_label TEXT NOT NULL,
        ganzhi_year TEXT NOT NULL,
        zodiac TEXT NOT NULL,
        festival TEXT NOT NULL,
        good TEXT NOT NULL,
        bad TEXT NOT NULL,
        updated_at INTEGER NOT NULL
      );
      ",
    )
    .map_err(|error| error.to_string())
}

// Linux 的 AppIndicator 不发送托盘点击事件，保留系统菜单。
#[cfg(target_os = "linux")]
fn native_tray_menu(app: &App) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
  use tauri::menu::{IconMenuItem, Menu, PredefinedMenuItem};
  let item = |id: &str, label: &str, png: &[u8]| {
    let icon = tauri::image::Image::from_bytes(png)?;
    IconMenuItem::with_id(app, id, label, true, Some(icon), None::<&str>)
  };
  let show = item("show", "显示日历", include_bytes!("../icons/menu/show.png"))?;
  let settings = item("settings", "设置…", include_bytes!("../icons/menu/settings.png"))?;
  let quit = item("quit", "退出 OpenCalendar", include_bytes!("../icons/menu/quit.png"))?;
  let divider = PredefinedMenuItem::separator(app)?;
  Menu::with_items(app, &[&show, &settings, &divider, &quit])
}

fn build_tray(app: &App) -> Result<(), Box<dyn std::error::Error>> {
  let app_handle = app.handle().clone();
  let today = app.state::<Arc<AppState>>().tray_date.lock().unwrap().date;
  let icon = date_icon::for_day(today.day())?;
  let tray_builder = TrayIconBuilder::with_id("calendar-tray")
    .show_menu_on_left_click(false)
    .icon(icon.clone())
    .tooltip(format!("日历 · {today}"));

  #[cfg(target_os = "linux")]
  let tray_builder = tray_builder
    .menu(&native_tray_menu(app)?)
    .on_menu_event(|app, event| handle_tray_action(app, event.id.as_ref()));

  tray_builder
    .on_tray_icon_event(move |tray, event| {
      let TrayIconEvent::Click { button, button_state: MouseButtonState::Up, rect, .. } = event else {
        return;
      };
      let app = tray.app_handle();
      let anchor = tray_anchor_from_rect(&rect);
      match button {
        MouseButton::Left => toggle_main_window(app, anchor),
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        MouseButton::Right => {
          let app = app.clone();
          tauri::async_runtime::spawn_blocking(move || {
            if let Err(error) = show_tray_menu(&app, anchor) {
              eprintln!("无法打开托盘菜单: {error}");
            }
          });
        }
        _ => {}
      }
    })
    .build(app)?;

  if let Some(window) = app_handle.get_webview_window("main") {
    let _ = window.set_icon(icon);
    let _ = window.hide();
  }

  Ok(())
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn show_tray_menu(app: &AppHandle, anchor: Option<(f64, f64, f64, f64)>) -> tauri::Result<()> {
  let size = (228.0, 144.0);
  let window = match app.get_webview_window("tray-menu") {
    Some(window) => window,
    None => build_popup_window(app, "tray-menu", "OpenCalendar", "index.html?view=tray-menu", size)?,
  };
  *app.state::<Arc<AppState>>().tray_anchor.lock().unwrap() = anchor;
  position_popup_window(&window, size)?;
  window.show()?;
  window.set_focus()
}

#[cfg_attr(target_os = "linux", tauri::command)]
#[cfg_attr(not(target_os = "linux"), tauri::command(async))]
fn tray_menu_action(window: WebviewWindow, action: String) -> Result<(), String> {
  window.hide().map_err(|error| error.to_string())?;
  handle_tray_action(window.app_handle(), &action);
  Ok(())
}

fn handle_tray_action(app: &AppHandle, action: &str) {
  match action {
    "show" => show_main_window(app, None),
    "settings" => {
      let _ = open_settings_window(app, false);
    }
    "quit" => app.exit(0),
    _ => {}
  }
}

fn show_main_window(app: &AppHandle, anchor: Option<(f64, f64, f64, f64)>) {
  if let Some(window) = app.get_webview_window("main") {
    if let Some(settings) = app.get_webview_window("settings") {
      let _ = settings.hide();
    }
    // 从菜单重开时重新查询图标位置，避免沿用上次点击的坐标。
    if let Ok(mut slot) = app.state::<Arc<AppState>>().tray_anchor.lock() {
      *slot = anchor;
    }
    if let Ok(mut last_shown_at) = app.state::<Arc<AppState>>().last_main_window_shown_at.lock() {
      *last_shown_at = Some(Instant::now());
    }
    if let Ok(mut took_focus) = app.state::<Arc<AppState>>().main_window_took_focus.lock() {
      *took_focus = false;
    }

    let requested = *app.state::<Arc<AppState>>().calendar_size.lock().unwrap();
    let _ = position_popup_window(&window, requested);
    update_date_icon(app);
    let _ = window.show();
    // 窗口必须成为 key window，点击别处或切换应用才会触发失焦隐藏。
    let _ = window.set_focus();
    let _ = window.emit("calendar-shown", read_clock_snapshot());
  }
}

fn hide_main_window(app: &AppHandle) {
  if let Some(window) = app.get_webview_window("main") {
    record_main_window_hidden_at(app);
    let _ = window.hide();
    let _ = window.emit("calendar-hidden", ());
  }
}

// Linux 必须在 GTK 主线程读取工作区，Windows 需要异步创建 WebView2 窗口。
#[cfg_attr(target_os = "linux", tauri::command)]
#[cfg_attr(not(target_os = "linux"), tauri::command(async))]
fn open_settings(window: WebviewWindow, subscriptions: bool) -> Result<(), String> {
  open_settings_window(window.app_handle(), subscriptions).map_err(|error| error.to_string())
}

fn open_settings_window(app: &AppHandle, subscriptions: bool) -> tauri::Result<()> {
  let size = (SETTINGS_WINDOW_WIDTH as f64, SETTINGS_WINDOW_HEIGHT as f64);
  let window = if let Some(window) = app.get_webview_window("settings") {
    if subscriptions {
      window.emit("show-subscriptions", ())?;
    }
    window
  } else {
    let url = if subscriptions { "index.html?view=settings&page=subscriptions" } else { "index.html?view=settings" };
    build_popup_window(app, "settings", "日历设置", url, size)?
  };
  let _ = position_popup_window(&window, size);
  // 从托盘菜单和月历进入设置都要先收起月历，不能依赖失焦事件。
  hide_main_window(app);
  window.show()?;
  window.set_focus()
}

fn build_popup_window(
  app: &AppHandle, label: &str, title: &str, url: &str, size: (f64, f64),
) -> tauri::Result<WebviewWindow> {
  #[allow(unused_mut)]
  let mut builder = WebviewWindowBuilder::new(
    app,
    label,
    WebviewUrl::App(url.into()),
  )
  .title(title)
  .decorations(false)
  .shadow(false)
  .inner_size(size.0, size.1)
  .resizable(false)
  .minimizable(false)
  .maximizable(false)
  .always_on_top(true)
  .skip_taskbar(true)
  .visible(false);

  #[cfg(any(target_os = "windows", target_os = "linux"))]
  {
    builder = builder.transparent(true);
  }

  let window = builder.build()?;
  #[cfg(target_os = "macos")]
  install_popup_glass(&window);
  Ok(window)
}

fn toggle_main_window(app: &AppHandle, anchor: Option<(f64, f64, f64, f64)>) {
  if let Some(window) = app.get_webview_window("main") {
    match window.is_visible() {
      Ok(true) => {
        hide_main_window(app);
      }
      _ => {
        let hidden_too_recently = app
          .state::<Arc<AppState>>()
          .last_main_window_hidden_at
          .lock()
          .ok()
          .and_then(|last| *last)
          .map(|instant| instant.elapsed() < Duration::from_millis(TRAY_TOGGLE_SUPPRESS_MILLIS))
          .unwrap_or(false);

        if hidden_too_recently {
          return;
        }

        show_main_window(app, anchor);
      }
    }
  }
}

#[cfg(target_os = "macos")]
fn install_popup_glass(window: &WebviewWindow) {
  use tauri::window::{Effect, EffectState, EffectsBuilder};

  let window = window.clone();
  run_on_main(move || {
    let Some(ns_window) = ns_window(&window) else {
      return;
    };
    configure_ns_window(&ns_window);
    // 每次调用都会插入一个 NSVisualEffectView，只在创建窗口时安装。
    let _ = window.set_effects(
      EffectsBuilder::new()
        .effect(Effect::Popover)
        .state(EffectState::Active)
        .radius(POPUP_CORNER_RADIUS)
        .build(),
    );
  });
}

#[cfg(target_os = "macos")]
fn ns_window(window: &WebviewWindow) -> Option<objc2::rc::Retained<objc2_app_kit::NSWindow>> {
  let ptr = window.ns_window().ok()?;
  unsafe { objc2::rc::Retained::retain(ptr.cast::<objc2_app_kit::NSWindow>()) }
}

#[cfg(target_os = "macos")]
fn configure_ns_window(ns_window: &objc2_app_kit::NSWindow) {
  // CanJoinAllSpaces 会让窗口常驻所有空间，切换空间时它先跟过去再被失焦隐藏，看起来像闪一下。
  // 弹出时会 makeKey 并激活应用，MoveToActiveSpace 只在这一刻把窗口挪到当前空间。
  ns_window.setLevel(objc2_app_kit::NSPopUpMenuWindowLevel);
  ns_window.setHidesOnDeactivate(false);
  ns_window.setCollectionBehavior(
    objc2_app_kit::NSWindowCollectionBehavior::MoveToActiveSpace
      | objc2_app_kit::NSWindowCollectionBehavior::CanJoinAllApplications
      | objc2_app_kit::NSWindowCollectionBehavior::FullScreenAuxiliary,
  );
  round_window_corners(ns_window);
}

#[cfg(target_os = "macos")]
fn run_on_main<F>(work: F)
where
  F: FnOnce() + Send + 'static,
{
  if objc2::MainThreadMarker::new().is_some() {
    work();
    return;
  }
  dispatch2::DispatchQueue::main().exec_sync(work);
}

#[cfg(target_os = "macos")]
fn round_window_corners(ns_window: &objc2_app_kit::NSWindow) {
  ns_window.setOpaque(false);
  ns_window.setBackgroundColor(Some(&objc2_app_kit::NSColor::clearColor()));
  ns_window.setHasShadow(false);

  let Some(content) = ns_window.contentView() else {
    return;
  };
  content.setWantsLayer(true);
  if let Some(layer) = content.layer() {
    layer.setCornerRadius(POPUP_CORNER_RADIUS);
    layer.setMasksToBounds(true);
  }
  clear_webview_background(&content);
  let subviews = content.subviews();
  for index in 0..subviews.count() {
    clear_webview_background(&subviews.objectAtIndex(index));
  }
  ns_window.invalidateShadow();
}

#[cfg(target_os = "macos")]
fn clear_webview_background(view: &objc2_app_kit::NSView) {
  use objc2::runtime::NSObjectProtocol;
  if !view.isKindOfClass(objc2::class!(WKWebView)) {
    return;
  }

  let key = objc2_foundation::NSString::from_str("drawsBackground");
  let no = objc2_foundation::NSNumber::numberWithBool(false);
  unsafe {
    let _: () = objc2::msg_send![view, setValue: &*no, forKey: &*key];
  }
}

fn position_popup_window(window: &WebviewWindow, requested: (f64, f64)) -> tauri::Result<()> {
  #[cfg(any(target_os = "macos", target_os = "windows"))]
  if position_window_near_tray(window, requested)? {
    return Ok(());
  }
  // 窗口已经显示时，读不到图标位置就保持原位。落到右下角会把一次正常弹出甩到屏幕边上。
  #[cfg(target_os = "macos")]
  if window.is_visible().unwrap_or(false) {
    if let Some(monitor) = window.current_monitor()? {
      let work = monitor.work_area().size.to_logical::<f64>(monitor.scale_factor());
      fit_window(window, (work.width, work.height), requested, 6.0)?;
    }
    return Ok(());
  }
  position_window_bottom_right(window, requested)
}

fn lock_calendar_height(window: &WebviewWindow, size: (f64, f64)) -> tauri::Result<()> {
  let min_width = CALENDAR_MIN_WIDTH.min(size.0);
  let max_width = (DEFAULT_WINDOW_WIDTH as f64 * CALENDAR_MAX_WIDTH_RATIO).max(size.0);
  let min_size = Size::Logical(LogicalSize::new(min_width, size.1));
  let max_size = Size::Logical(LogicalSize::new(max_width, size.1));
  // Same min and max height removes the vertical resize edges.
  window.set_min_size(Some(min_size))?;
  window.set_max_size(Some(max_size))?;
  Ok(())
}

fn fit_window(
  window: &WebviewWindow,
  work: (f64, f64),
  requested: (f64, f64),
  gap: f64,
) -> tauri::Result<(f64, f64)> {
  let size = tray_position::fit_size(requested, work, gap);
  if window.label() == "main" {
    lock_calendar_height(window, size)?;
  }
  let logical = LogicalSize::new(size.0, size.1);
  if window.outer_size()? != logical.to_physical::<u32>(window.scale_factor()?) {
    window.set_size(Size::Logical(logical))?;
  }
  Ok(size)
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn monitor_containing(window: &WebviewWindow, x: f64, y: f64) -> Option<tauri::Monitor> {
  window.available_monitors().ok()?.into_iter().find(|monitor| {
    let position = monitor.position();
    let size = monitor.size();
    let left = position.x as f64;
    let top = position.y as f64;
    x >= left && x < left + size.width as f64 && y >= top && y < top + size.height as f64
  })
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn tray_anchor(window: &WebviewWindow) -> Option<(f64, f64, f64, f64)> {
  if let Ok(slot) = window.app_handle().state::<Arc<AppState>>().tray_anchor.lock() {
    if slot.is_some() {
      return *slot;
    }
  }

  let tray = window.app_handle().tray_by_id("calendar-tray")?;
  tray.rect().ok().flatten().as_ref().and_then(tray_anchor_from_rect)
}

fn tray_anchor_from_rect(rect: &Rect) -> Option<(f64, f64, f64, f64)> {
  let origin = rect.position.to_physical::<f64>(1.0);
  let size = rect.size.to_physical::<f64>(1.0);
  // macOS 按标题内容分配宽度，Retina 下完整日期和时间可以超过 400 个物理像素。
  if size.width < 1.0 || (!cfg!(target_os = "macos") && size.width >= 400.0)
    || !(1.0..400.0).contains(&size.height) {
    return None;
  }
  Some((origin.x, origin.y, size.width, size.height))
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn position_window_near_tray(window: &WebviewWindow, requested: (f64, f64)) -> tauri::Result<bool> {
  let Some((origin_x, origin_y, tray_width, tray_height)) = tray_anchor(window) else {
    return Ok(false);
  };
  // monitor_from_point 按逻辑坐标比对，托盘矩形是物理像素，Retina 上会落到屏幕外或错误的显示器。
  let Some(monitor) = monitor_containing(window, origin_x + tray_width / 2.0, origin_y + tray_height / 2.0) else {
    return Ok(false);
  };
  let gap = if cfg!(target_os = "windows") { CALENDAR_TASKBAR_GAP } else { 6.0 };
  let scale = monitor.scale_factor();
  let area = monitor.work_area();
  let available = tray_position::available_height(
    origin_y, tray_height, area.position.y as f64, area.size.height as f64,
  );
  let (width, height) = fit_window(window, (area.size.width as f64 / scale, available / scale), requested, gap)?;
  let (x, y) = tray_position::near_tray(
    (origin_x, origin_y, tray_width, tray_height),
    (width * scale, height * scale),
    (area.position.x as f64, area.position.y as f64, area.size.width as f64, area.size.height as f64),
    gap * scale,
  );
  #[cfg(target_os = "windows")]
  let position = Position::Physical(tauri::PhysicalPosition::new(x, y));
  // macOS 窗口首次显示前 scale_factor 是 1，用显示器缩放转成逻辑坐标。
  #[cfg(target_os = "macos")]
  let position = Position::Logical(LogicalPosition::new(x as f64 / scale, y as f64 / scale));
  Ok(window.set_position(position).is_ok())
}

fn tray_now(offset: Option<FixedOffset>) -> DateTime<FixedOffset> {
  match offset {
    Some(zone) => Utc::now().with_timezone(&zone),
    None => Local::now().fixed_offset(),
  }
}

#[tauri::command]
fn set_tray_appearance(
  app: AppHandle,
  png: Option<Vec<u8>>,
  tooltip: String,
  clock: Option<String>,
  offset_minutes: Option<i16>,
) -> Result<(), String> {
  let offset = offset_minutes
    .map(|minutes| FixedOffset::east_opt(i32::from(minutes) * 60).ok_or("时区偏移无效"))
    .transpose()?;
  set_title_clock(&app, clock.as_deref(), offset)?;
  {
    let state = app.state::<Arc<AppState>>();
    let mut tray = state.tray_date.lock().unwrap();
    tray.offset = offset;
    tray.native_icon = png.is_none() && !(cfg!(target_os = "macos") && clock.is_some());
  }
  update_date_icon(&app);
  #[cfg(target_os = "macos")]
  if clock.is_some() {
    let tray = app.tray_by_id("calendar-tray").unwrap();
    tray.set_icon(None).map_err(|error| error.to_string())?;
    return tray.set_tooltip(Some(tooltip)).map_err(|error| error.to_string());
  }
  set_tray_image(app, png, tooltip)
}

#[tauri::command]
fn set_tray_image(app: AppHandle, png: Option<Vec<u8>>, tooltip: String) -> Result<(), String> {
  let tray = app.tray_by_id("calendar-tray").ok_or("找不到日历托盘")?;
  let icon = match png {
    Some(bytes) => tauri::image::Image::from_bytes(&bytes),
    None => date_icon::for_day(app.state::<Arc<AppState>>().tray_date.lock().unwrap().date.day()),
  }.map_err(|error| error.to_string())?;
  tray.set_icon(Some(icon)).map_err(|error| error.to_string())?;
  tray.set_tooltip(Some(tooltip)).map_err(|error| error.to_string())
}

fn set_title_clock(app: &AppHandle, pattern: Option<&str>, offset: Option<FixedOffset>) -> Result<(), String> {
  let state = app.state::<Arc<AppState>>();
  let mut task = state.title_clock.lock().unwrap();
  if let Some(previous) = task.take() {
    previous.abort();
  }
  #[cfg(not(target_os = "windows"))]
  let tray = app.tray_by_id("calendar-tray").unwrap();
  let Some(pattern) = pattern else {
    // tray-icon 0.21 在 macOS 上忽略 None，必须显式清空旧标题。
    #[cfg(target_os = "macos")]
    tray.set_title(Some("")).map_err(|error| error.to_string())?;
    #[cfg(target_os = "linux")]
    tray.set_title(None::<&str>).map_err(|error| error.to_string())?;
    return Ok(());
  };
  let items = chrono::format::StrftimeItems::new(pattern).parse_to_owned()
    .map_err(|error| error.to_string())?;
  #[cfg(target_os = "macos")]
  let initial = {
    let text = tray_now(offset).format_with_items(items.iter()).to_string();
    tray.set_title(Some(&text)).map_err(|error| error.to_string())?;
    // 纯日号、月日和星期由跨日通知更新，无需每秒计时。
    if !pattern.contains('%') { return Ok(()); }
    text
  };
  #[cfg(not(target_os = "macos"))]
  let initial = String::new();
  #[cfg(target_os = "windows")]
  let app = app.clone();
  *task = Some(tauri::async_runtime::spawn(async move {
    let mut last = initial;
    loop {
      let now = tray_now(offset);
      let next = now.format_with_items(items.iter()).to_string();
      if next != last {
        // Windows 的托盘不支持标题，使用和设置预览相同的画布绘制图标。
        #[cfg(target_os = "windows")]
        let _ = app.emit_to("main", "tray-clock", &next);
        #[cfg(not(target_os = "windows"))]
        let _ = tray.set_title(Some(&next));
        last = next;
      }
      tokio::time::sleep(Duration::from_millis(1000 - now.timestamp_subsec_millis() as u64)).await;
    }
  }));
  Ok(())
}

fn update_date_icon(app: &AppHandle) {
  let state = app.state::<Arc<AppState>>();
  let (today, icon, native_icon) = {
    let mut tray = state.tray_date.lock().unwrap();
    let today = tray_now(tray.offset).date_naive();
    let Ok(Some(icon)) = date_icon::for_changed_date(&mut tray.date, today) else { return; };
    (today, icon, tray.native_icon)
  };
  if native_icon {
    if let Some(tray) = app.tray_by_id("calendar-tray") {
      let _ = tray.set_icon(Some(icon.clone()));
      let _ = tray.set_tooltip(Some(format!("日历 · {today}")));
    }
  }
  if let Some(window) = app.get_webview_window("main") {
    let _ = window.set_icon(icon);
  }
}

fn record_main_window_hidden_at(app: &AppHandle) {
  if let Ok(mut last_hidden_at) = app.state::<Arc<AppState>>().last_main_window_hidden_at.lock() {
    *last_hidden_at = Some(Instant::now());
  }
}

fn position_window_bottom_right(window: &WebviewWindow, requested: (f64, f64)) -> tauri::Result<()> {
  let Some(monitor) = window.primary_monitor().ok().flatten() else {
    if window.label() == "main" {
      lock_calendar_height(window, requested)?;
    }
    return window.set_size(LogicalSize::new(requested.0, requested.1));
  };

  // 全部换成显示器的逻辑坐标，避开窗口首次显示前 scale_factor 为 1 的问题。
  let monitor_scale = monitor.scale_factor();
  let work_area = monitor.work_area();
  let work_x = work_area.position.x as f64 / monitor_scale;
  let work_y = work_area.position.y as f64 / monitor_scale;
  let work_width = work_area.size.width as f64 / monitor_scale;
  let work_height = work_area.size.height as f64 / monitor_scale;
  let gap = if cfg!(target_os = "windows") {
    CALENDAR_TASKBAR_GAP
  } else {
    WINDOW_MARGIN as f64
  };
  let window_size = fit_window(window, (work_width, work_height), requested, gap)?;
  let (x, y) = tray_position::bottom_right(
    window_size,
    (work_x, work_y, work_width, work_height),
    gap,
  );

  #[cfg(target_os = "windows")]
  let position = Position::Physical(tauri::PhysicalPosition::new(
    (x * monitor_scale).round() as i32,
    (y * monitor_scale).round() as i32,
  ));
  #[cfg(not(target_os = "windows"))]
  let position = Position::Logical(LogicalPosition::new(x, y));
  window.set_position(position)
}

fn start_clock_broadcast(app: AppHandle) {
  tauri::async_runtime::spawn(async move {
    let mut last = read_clock_snapshot();
    let mut last_custom_minute = None;

    loop {
      tokio::time::sleep(Duration::from_secs(CLOCK_POLL_INTERVAL_SECONDS)).await;

      let next = read_clock_snapshot();
      // 非系统时区由前端 Intl 识别夏令时变化和跨日，复用原有轮询。
      let custom_minute = app.state::<Arc<AppState>>().tray_date.lock().unwrap()
        .offset.map(|_| Utc::now().timestamp() / 60);

      if next.date_key != last.date_key
        || next.timezone_offset != last.timezone_offset
        || next.time_zone != last.time_zone
        || custom_minute != last_custom_minute
      {
        last_custom_minute = custom_minute;
        last = next.clone();
        update_date_icon(&app);
        let _ = app.emit("clock-changed", next);
      }
    }
  });
}

fn read_clock_snapshot() -> ClockSnapshot {
  let now = Local::now();

  ClockSnapshot {
    iso: now.to_rfc3339(),
    date_key: now.format("%Y-%m-%d").to_string(),
    timezone_offset: now.offset().local_minus_utc() / 60,
    time_zone: now.offset().to_string(),
  }
}

fn read_api_key_from_path(path: &Path) -> String {
  let content = match fs::read_to_string(path) {
    Ok(content) => content,
    Err(_) => return String::new(),
  };

  serde_json::from_str::<AppConfig>(&content)
    .ok()
    .and_then(|config| config.tian_api_key)
    .unwrap_or_default()
    .trim()
    .to_string()
}

fn get_cached_record(path: &Path, date: &str) -> Result<Option<AlmanacRecord>, String> {
  let connection = Connection::open(path).map_err(|error| error.to_string())?;

  connection
    .query_row(
      "
      SELECT
        date,
        lunar_month_label,
        lunar_day_label,
        ganzhi_year,
        zodiac,
        festival,
        good,
        bad,
        updated_at
      FROM almanac_cache
      WHERE date = ?1
      ",
      params![date],
      |row| {
        Ok(AlmanacRecord {
          date: row.get(0)?,
          lunar_month_label: row.get(1)?,
          lunar_day_label: row.get(2)?,
          ganzhi_year: row.get(3)?,
          zodiac: row.get(4)?,
          festival: row.get(5)?,
          good: row.get(6)?,
          bad: row.get(7)?,
          updated_at: row.get(8)?,
        })
      },
    )
    .optional()
    .map_err(|error| error.to_string())
}

async fn fetch_and_cache(path: &Path, date: &str, api_key: &str) -> Result<Option<AlmanacRecord>, String> {
  if api_key.trim().is_empty() {
    return Ok(None);
  }

  let client = Client::new();
  let response = client
    .get("https://apis.tianapi.com/lunar/index")
    .query(&[("key", api_key), ("date", date)])
    .send()
    .await
    .map_err(|error| error.to_string())?;

  let data: TianApiResponse = response.json().await.map_err(|error| error.to_string())?;

  if data.code != 200 {
    return Ok(None);
  }

  let Some(result) = data.result else {
    return Ok(None);
  };

  let record = AlmanacRecord {
    date: result.gregoriandate.unwrap_or_else(|| date.to_string()),
    lunar_month_label: result.lubarmonth.unwrap_or_default(),
    lunar_day_label: result.lunarday.unwrap_or_default(),
    ganzhi_year: result.tiangandizhiyear.unwrap_or_default(),
    zodiac: result.shengxiao.unwrap_or_default(),
    festival: result.festival.unwrap_or_default(),
    good: normalize_list(result.fitness),
    bad: normalize_list(result.taboo),
    updated_at: Local::now().timestamp_millis(),
  };

  if record.good.is_empty() || record.bad.is_empty() {
    return Ok(None);
  }

  let connection = Connection::open(path).map_err(|error| error.to_string())?;

  connection
    .execute(
      "
      INSERT INTO almanac_cache (
        date, lunar_month_label, lunar_day_label, ganzhi_year, zodiac, festival, good, bad, updated_at
      )
      VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
      ON CONFLICT(date) DO UPDATE SET
        lunar_month_label = excluded.lunar_month_label,
        lunar_day_label = excluded.lunar_day_label,
        ganzhi_year = excluded.ganzhi_year,
        zodiac = excluded.zodiac,
        festival = excluded.festival,
        good = excluded.good,
        bad = excluded.bad,
        updated_at = excluded.updated_at
      ",
      params![
        record.date,
        record.lunar_month_label,
        record.lunar_day_label,
        record.ganzhi_year,
        record.zodiac,
        record.festival,
        record.good,
        record.bad,
        record.updated_at,
      ],
    )
    .map_err(|error| error.to_string())?;

  Ok(Some(record))
}

fn normalize_list(value: Option<String>) -> String {
  value
    .unwrap_or_default()
    .replace('.', " ")
    .replace('\u{3002}', " ")
    .replace('/', " ")
    .split_whitespace()
    .collect::<Vec<_>>()
    .join(" ")
}

fn needs_today_refresh(date: &str, updated_at: i64, today: NaiveDate) -> bool {
  date == today.to_string()
    && Local.timestamp_millis_opt(updated_at).single().map(|time| time.date_naive()) != Some(today)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn rejects_duplicate_instance_until_first_exits() {
    let dir = std::env::temp_dir().join(format!("opencalendar-test-{}", std::process::id()));
    let first = lock_instance(&dir).unwrap().unwrap();
    assert!(lock_instance(&dir).unwrap().is_none());
    drop(first);
    assert!(lock_instance(&dir).unwrap().is_some());
    fs::remove_file(dir.join("instance.lock")).unwrap();
    fs::remove_dir(dir).unwrap();
  }

  #[cfg(target_os = "macos")]
  #[test]
  fn accepts_wide_retina_menu_bar_titles() {
    let rect = Rect {
      position: tauri::PhysicalPosition::new(1200, 0).into(),
      size: tauri::PhysicalSize::new(468, 48).into(),
    };
    let anchor = tray_anchor_from_rect(&rect).unwrap();
    assert_eq!(tray_position::near_tray(anchor, (840.0, 1080.0),
      (0.0, 48.0, 2880.0, 1752.0), 12.0), (1014, 60));
  }

  #[test]
  fn reuses_today_almanac_after_midnight_refresh() {
    let today = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
    let midnight = Local.from_local_datetime(&today.and_hms_opt(0, 0, 0).unwrap()).unwrap().timestamp_millis();
    assert!(needs_today_refresh("2027-01-01", midnight - 1, today));
    for _ in 0..20 {
      assert!(!needs_today_refresh("2027-01-01", midnight, today));
    }
    assert!(!needs_today_refresh("2026-12-31", midnight - 1, today));
    assert!(!needs_today_refresh("2027-01-02", midnight - 1, today));
  }
}
