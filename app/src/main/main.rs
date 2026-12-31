//! TuringCheck window: shows the interface and forwards its commands to the engine.
//! Also owns what only a desktop window can do: pinned window, global shortcuts,
//! screen capture, notifications and the counter on the taskbar icon.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod capture;
mod files;
mod shortcuts;
mod shots;
mod toast;
mod widget;

use shortcuts::*;
use shots::*;
use toast::*;
use widget::*;

use base64::Engine;
use turingcheck_core::api::{default_data_dir, dispatch, may_reveal, open, Ctx};
use turingcheck_core::location::finish_change;
use turingcheck_core::clip::encode_png;
use turingcheck_core::settings::Config;
use turingcheck_core::update;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::Mutex;
use std::time::Duration;
#[cfg(windows)]
use tauri::image::Image;
use tauri::window::{Color, Effect, EffectsBuilder};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tauri_plugin_notification::NotificationExt;

/// Shared state of the windows.
struct AppState {
    ctx: Ctx,
    /// File to write when the interface is ready, in hidden self-test mode.
    smoke_file: Option<PathBuf>,
    /// Global shortcuts currently registered, with the action each one triggers.
    shortcuts: Mutex<Vec<(Shortcut, String)>>,
    /// True while the pinned window exists.
    overlay_open: AtomicBool,
    /// True once the main window was asked to close and the interface is saving what was being written.
    closing: AtomicBool,
    /// Window that was in front when a global shortcut brought TuringCheck forward (0: none).
    previous_window: AtomicIsize,
    /// Export files written during this session: the only places outside of the data and the projects that can be shown.
    exports: Mutex<Vec<PathBuf>>,
}

/// Runs one engine command for the interface, and remembers the export file it wrote, if any.
#[tauri::command(async)]
fn call(state: State<AppState>, cmd: String, args: Value) -> Result<Value, String> {
    let out = dispatch(&state.ctx, &cmd, &args)?;
    if let Some(file) = out["file"].as_str().filter(|_| cmd == "export_data") {
        state.exports.lock().unwrap_or_else(|p| p.into_inner()).push(PathBuf::from(file));
    }
    Ok(out)
}

/// Starts the program again, after a change of data folder.
#[tauri::command(async)]
fn restart(app: AppHandle) {
    app.restart();
}

/// Puts the downloaded version in place, after a click of the user on "Install and restart".
#[tauri::command(async)]
fn install_update(app: AppHandle, state: State<AppState>) -> Result<(), String> {
    match update::install(&Config::load(&state.ctx.data_dir).settings)? {
        update::Next::Restart => app.restart(),
        update::Next::Quit => quit(app),
    }
    Ok(())
}

/// Opens the page of the releases in the browser of the user.
#[tauri::command(async)]
fn open_releases() -> Result<(), String> {
    let mut command = Command::new(if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" });
    let mut child = command.arg(update::page()).spawn().map_err(|e| format!("reveal|{e}"))?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Opens a web address written in a note in the browser of the user. Anything else than a plain web address is refused.
#[tauri::command(async)]
fn open_link(url: String) -> Result<(), String> {
    let web = url.starts_with("https://") || url.starts_with("http://");
    if !web || url.len() > 2000 || url.chars().any(|c| c.is_whitespace() || c.is_control() || "\"<>\\^`{|}".contains(c)) {
        return Err("bad_argument|This address cannot be opened".into());
    }
    let mut command = if cfg!(windows) { Command::new("rundll32") } else { Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" }) };
    if cfg!(windows) {
        command.arg("url.dll,FileProtocolHandler");
    }
    let mut child = command.arg(url).spawn().map_err(|e| format!("reveal|{e}"))?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Prepares the display of a Linux desktop, before any window exists. A variable already set by the user always wins.
#[cfg(target_os = "linux")]
fn prepare_display() {
    let set = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    // Wayland lets no program place a window, keep it on top or listen to global shortcuts: the pinned widget needs X11.
    if set("WAYLAND_DISPLAY") && set("DISPLAY") && !set("GDK_BACKEND") {
        std::env::set_var("GDK_BACKEND", "x11");
    }
    // With the NVIDIA driver, this drawing path of WebKitGTK often leaves the window blank.
    if Path::new("/proc/driver/nvidia/version").exists() && !set("WEBKIT_DISABLE_DMABUF_RENDERER") {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
}

/// Other systems need no preparation.
#[cfg(not(target_os = "linux"))]
fn prepare_display() {}

/// Called by the interface once it is drawn; in hidden self-test mode, records the result and quits.
#[tauri::command(async)]
fn ui_ready(app: AppHandle, state: State<AppState>, report: Value) {
    if let Some(file) = &state.smoke_file {
        let _ = std::fs::write(file, json!({ "ui_ready": true, "report": report }).to_string());
        app.exit(0);
    }
}

/// Closes the program once the interface has saved what was being written.
#[tauri::command(async)]
fn quit(app: AppHandle) {
    match app.get_webview_window("main") {
        Some(window) => {
            let _ = window.destroy();
        }
        None => app.exit(0),
    }
}

/// Starts the window, or runs `--sweep <project>` without any window.
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let ctx = Ctx { data_dir: default_data_dir() };
    if let Some(pos) = args.iter().position(|a| a == "--sweep") {
        let path = args.get(pos + 1).cloned().unwrap_or_default();
        let code = match dispatch(&ctx, "open_project", &json!({ "path": path })) {
            Ok(_) => 0,
            Err(e) => {
                eprintln!("{e}");
                1
            }
        };
        std::process::exit(code);
    }
    let smoke_file = std::env::var("TURINGCHECK_SMOKE").ok().filter(|s| !s.trim().is_empty()).map(PathBuf::from);
    let widget_folder = std::env::var("TURINGCHECK_WIDGET_TEST").ok().filter(|s| !s.trim().is_empty()).map(PathBuf::from);
    let hidden = smoke_file.is_some() || widget_folder.is_some();
    if !hidden {
        // The data folder was changed before this start: the old one can go now.
        finish_change(&ctx.data_dir);
        update::clean(&ctx.data_dir);
    }
    prepare_display();
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    let state = app.state::<AppState>();
                    let name = state.shortcuts.lock().unwrap_or_else(|p| p.into_inner()).iter().find(|(s, _)| s == shortcut).map(|(_, n)| n.clone());
                    if let Some(name) = name {
                        let app = app.clone();
                        // Windows are never created or focused from the shortcut thread itself.
                        std::thread::spawn(move || on_shortcut(&app, &name));
                    }
                })
                .build(),
        )
        .manage(AppState { ctx, smoke_file, shortcuts: Mutex::new(Vec::new()), overlay_open: AtomicBool::new(false), closing: AtomicBool::new(false), previous_window: AtomicIsize::new(0), exports: Mutex::new(Vec::new()) })
        .invoke_handler(tauri::generate_handler![
            call, install_update, open_releases, open_link, files::pick_folder, files::pick_save, files::pick_export, restart, files::reveal, files::reveal_path, ui_ready, toast::notify, toast::set_badge, toast::set_title, shortcuts::restore_focus, shots::capture_screen, shortcuts::apply_shortcuts, widget::toggle_overlay, widget::overlay_fit, widget::overlay_drag, quit, widget::forward_capture, toast::toast_click
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.app_handle().state::<AppState>();
                // The interface first saves the note being written; it then calls `quit`. A second request, or a short wait, closes anyway.
                if window.label() == "main" && state.smoke_file.is_none() && !state.closing.swap(true, Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = window.app_handle().emit_to("main", "closing", ());
                    let app = window.app_handle().clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(1500));
                        quit(app);
                    });
                }
                return;
            }
            if !matches!(event, WindowEvent::Destroyed) {
                return;
            }
            let app = window.app_handle();
            if window.label() == "overlay" {
                app.state::<AppState>().overlay_open.store(false, Ordering::SeqCst);
                register_shortcuts(app);
            } else if window.label() == "main" {
                // Files kept "until TuringCheck closes" go away now; the pinned window never keeps the program alive on its own.
                let _ = dispatch(&app.state::<AppState>().ctx, "clean_archives", &Value::Null);
                app.exit(0);
            }
        })
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("TuringCheck")
                // The page handles drag and drop itself (lines, checklists and dropped files).
                .disable_drag_drop_handler()
                .inner_size(1320.0, 860.0)
                .min_inner_size(920.0, 600.0)
                .visible(!hidden)
                .focused(!hidden)
                .build()?;
            if !hidden {
                let identifier = app.config().identifier.clone();
                std::thread::spawn(move || register_notifications(&identifier));
            }
            if let Some(folder) = widget_folder.clone() {
                let handle = app.handle().clone();
                std::thread::spawn(move || widget_test(handle, folder));
            }
            // Files left by a session that did not close properly, and files that are too old.
            if !hidden {
                let ctx = Ctx { data_dir: app.state::<AppState>().ctx.data_dir.clone() };
                std::thread::spawn(move || {
                    let _ = dispatch(&ctx, "clean_archives", &Value::Null);
                });
            }
            // The interface timers slow down when the window is minimized; this tick does not.
            let ticker = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
                let _ = ticker.emit_to("main", "watch", ());
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("TuringCheck could not start");
}
