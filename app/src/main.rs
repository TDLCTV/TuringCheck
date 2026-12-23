//! TuringCheck window: shows the interface and forwards its commands to the engine.
//! Also owns what only a desktop window can do: pinned window, global shortcuts,
//! screen capture, notifications and the counter on the taskbar icon.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod capture;

use base64::Engine;
use turingcheck_core::api::{default_data_dir, dispatch, open, Ctx};
use turingcheck_core::location::finish_change;
use turingcheck_core::clip::encode_png;
use turingcheck_core::settings::Config;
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
}

/// Runs one engine command for the interface.
#[tauri::command(async)]
fn call(state: State<AppState>, cmd: String, args: Value) -> Result<Value, String> {
    dispatch(&state.ctx, &cmd, &args)
}

/// Opens the system folder picker and returns the chosen folder.
#[tauri::command(async)]
fn pick_folder() -> Option<String> {
    rfd::FileDialog::new().pick_folder().map(|p| p.to_string_lossy().to_string())
}

/// Asks where to write an export file and returns the chosen path.
#[tauri::command(async)]
fn pick_save(name: String) -> Option<String> {
    rfd::FileDialog::new().set_file_name(name).add_filter("TuringCheck (.zip)", &["zip"]).save_file().map(|p| p.to_string_lossy().to_string())
}

/// Asks for an export file to import and returns its path.
#[tauri::command(async)]
fn pick_export() -> Option<String> {
    rfd::FileDialog::new().add_filter("TuringCheck (.zip)", &["zip"]).pick_file().map(|p| p.to_string_lossy().to_string())
}

/// Starts the program again, after a change of data folder.
#[tauri::command(async)]
fn restart(app: AppHandle) {
    app.restart();
}

/// Opens the file explorer on a folder, or on the folder of a file with that file selected.
fn explore(target: &Path) -> Result<(), String> {
    if !target.exists() {
        return Err("file_missing|This file no longer exists".into());
    }
    let mut command = if cfg!(windows) {
        let mut c = Command::new("explorer");
        if target.is_file() {
            // Explorer only understands the quotes around the path, not around the whole argument.
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                let mut plain = target.to_string_lossy().replace('/', "\\");
                if let Some(rest) = plain.strip_prefix("\\\\?\\UNC\\") {
                    plain = format!("\\\\{rest}");
                } else if let Some(rest) = plain.strip_prefix("\\\\?\\") {
                    plain = rest.to_string();
                }
                c.raw_arg(format!("/select,\"{plain}\""));
            }
        } else {
            c.arg(target);
        }
        c
    } else {
        if target.is_file() && select_in_file_manager(target) {
            return Ok(());
        }
        let mut c = Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" });
        c.arg(if target.is_file() { target.parent().unwrap_or(target) } else { target });
        c
    };
    let mut child = command.spawn().map_err(|e| format!("reveal|{e}"))?;
    // Waiting for its end keeps no dead process behind on Linux.
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Asks the file manager of a Linux desktop to open the folder of a file with that file selected; false when it cannot.
fn select_in_file_manager(target: &Path) -> bool {
    if !cfg!(target_os = "linux") {
        return false;
    }
    let Ok(full) = std::fs::canonicalize(target) else { return false };
    Command::new("dbus-send")
        .args(["--session", "--print-reply", "--reply-timeout=3000", "--dest=org.freedesktop.FileManager1", "/org/freedesktop/FileManager1", "org.freedesktop.FileManager1.ShowItems"])
        .arg(format!("array:string:{}", file_url(&full.to_string_lossy())))
        .arg("string:")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Writes a full path as a `file://` address, with every special character encoded.
fn file_url(path: &str) -> String {
    let mut out = String::from("file://");
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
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

/// Shows the data folder of a project, or one of its embedded files, in the file explorer.
#[tauri::command(async)]
fn reveal(state: State<AppState>, path: String, file: String) -> Result<(), String> {
    let project = open(&state.ctx, &Config::load(&state.ctx.data_dir), &path)?;
    let target = if file.is_empty() { project.base() } else { project.attachment_path(&file)? };
    explore(&target)
}

/// Shows any existing file (a report, for example) in the file explorer.
#[tauri::command(async)]
fn reveal_path(file: String) -> Result<(), String> {
    explore(Path::new(&file))
}

/// Called by the interface once it is drawn; in hidden self-test mode, records the result and quits.
#[tauri::command(async)]
fn ui_ready(app: AppHandle, state: State<AppState>, report: Value) {
    if let Some(file) = &state.smoke_file {
        let _ = std::fs::write(file, json!({ "ui_ready": true, "report": report }).to_string());
        app.exit(0);
    }
}

/// Shows a notification: through Windows, in TuringCheck's own small window, or both, as the settings say.
#[tauri::command(async)]
fn notify(app: AppHandle, state: State<AppState>, title: String, body: String) {
    let s = Config::load(&state.ctx.data_dir).settings;
    if s.notify_style != "turingcheck" {
        let _ = app.notification().builder().title(title.clone()).body(body.clone()).show();
    }
    if s.notify_style != "windows" {
        show_toast(&app, &title, &body, s.notify_seconds);
    }
}

/// Number of the last own notification window, so that an older timer does not close a newer one.
static TOAST_TURN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Shows TuringCheck's own notification: a small window in the bottom right corner that never takes the keyboard
/// and is not hidden by the "do not disturb" mode of Windows.
fn show_toast(app: &AppHandle, title: &str, body: &str, seconds: f64) {
    if let Some(old) = app.get_webview_window("toast") {
        let _ = old.destroy();
    }
    let turn = TOAST_TURN.fetch_add(1, Ordering::SeqCst) + 1;
    let data = serde_json::json!({ "title": title, "body": body }).to_string();
    let (w, h) = (380.0, 96.0);
    let mut builder = WebviewWindowBuilder::new(app, "toast", WebviewUrl::App("toast.html".into()))
        .title("TuringCheck — notification")
        .inner_size(w, h)
        .decorations(false)
        // GTK gives a fixed window its own minimum height, twice the one wanted here.
        .resizable(cfg!(target_os = "linux"))
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .initialization_script(&format!("window.__TOAST__ = {data};"));
    if let Some(m) = app.primary_monitor().ok().flatten() {
        let (scale, area) = (m.scale_factor(), m.work_area());
        let x = (area.position.x as f64 + area.size.width as f64) / scale - w - 16.0;
        let y = (area.position.y as f64 + area.size.height as f64) / scale - h - 16.0;
        builder = builder.position(x, y);
    }
    if let Ok(window) = builder.build() {
        round_corners(&window);
        let handle = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs_f64(seconds.clamp(1.0, 120.0)));
            if TOAST_TURN.load(Ordering::SeqCst) == turn {
                if let Some(window) = handle.get_webview_window("toast") {
                    let _ = window.destroy();
                }
            }
        });
    }
}

/// Click on the own notification: closes it, and opens the main window when asked.
#[tauri::command]
fn toast_click(app: AppHandle, open: bool) {
    if let Some(window) = app.get_webview_window("toast") {
        let _ = window.destroy();
    }
    if open {
        if let Some(main) = app.get_webview_window("main") {
            let _ = main.unminimize();
            let _ = main.show();
            let _ = main.set_focus();
        }
    }
}

/// Draws the small round counter put on the taskbar icon.
#[cfg(windows)]
fn badge_image(count: u32) -> Image<'static> {
    const SIZE: usize = 32;
    // 3x5 digits, one bit per pixel, rows from top to bottom.
    const FONT: [[u8; 5]; 10] = [
        [7, 5, 5, 5, 7], [2, 6, 2, 2, 7], [7, 1, 7, 4, 7], [7, 1, 7, 1, 7], [5, 5, 7, 1, 1],
        [7, 4, 7, 1, 7], [7, 4, 7, 5, 7], [7, 1, 2, 2, 2], [7, 5, 7, 5, 7], [7, 5, 7, 1, 7],
    ];
    let mut rgba = vec![0u8; SIZE * SIZE * 4];
    let center = (SIZE as f32 - 1.0) / 2.0;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let d = ((x as f32 - center).powi(2) + (y as f32 - center).powi(2)).sqrt();
            // Soft edge over one pixel.
            let alpha = ((center + 0.5 - d).clamp(0.0, 1.0) * 255.0) as u8;
            rgba[(y * SIZE + x) * 4..(y * SIZE + x) * 4 + 4].copy_from_slice(&[255, 59, 92, alpha]);
        }
    }
    let text: Vec<usize> = count.min(99).to_string().bytes().map(|b| (b - b'0') as usize).collect();
    let scale = if text.len() == 1 { 4 } else { 3 };
    let width = text.len() * 3 * scale + (text.len() - 1) * scale;
    let (left, top) = ((SIZE - width) / 2, (SIZE - 5 * scale) / 2);
    for (n, digit) in text.iter().enumerate() {
        for (row, bits) in FONT[*digit].iter().enumerate() {
            for col in 0..3 {
                if bits & (4 >> col) == 0 {
                    continue;
                }
                for dy in 0..scale {
                    for dx in 0..scale {
                        let (x, y) = (left + n * 4 * scale + col * scale + dx, top + row * scale + dy);
                        rgba[(y * SIZE + x) * 4..(y * SIZE + x) * 4 + 4].copy_from_slice(&[255, 255, 255, 255]);
                    }
                }
            }
        }
    }
    Image::new_owned(rgba, SIZE as u32, SIZE as u32)
}

/// Shows the number of lines to test on the taskbar icon (0 removes it).
#[tauri::command(async)]
fn set_badge(app: AppHandle, count: u32) {
    #[cfg(windows)]
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_overlay_icon(if count == 0 { None } else { Some(badge_image(count)) });
    }
    // Shown by the docks that support it (Ubuntu, KDE), when the program is in the menu of applications.
    #[cfg(not(windows))]
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_badge_count(if count == 0 { None } else { Some(count as i64) });
    }
}

/// Returns the window currently in front, as a number (0 when unknown).
fn foreground_window() -> isize {
    #[cfg(windows)]
    // SAFETY: plain Win32 call without arguments.
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() as isize
    }
    #[cfg(not(windows))]
    0
}

/// Gives the keyboard back to the window that was in front before a global shortcut.
#[tauri::command(async)]
fn restore_focus(state: State<AppState>) {
    let previous = state.previous_window.swap(0, Ordering::SeqCst);
    #[cfg(windows)]
    if previous != 0 {
        // SAFETY: the handle comes from GetForegroundWindow; a closed window makes the call fail harmlessly.
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow(previous as _);
        }
    }
    #[cfg(not(windows))]
    let _ = previous;
}

/// Captures every screen into one picture laid out like the desktop (as the system snipping tool does).
fn capture_desktop() -> Result<Vec<u8>, String> {
    let shots = capture::screens()?;
    if shots.is_empty() {
        return Err("capture|No screen found".into());
    }
    let left = shots.iter().map(|s| s.x as i64).min().unwrap_or(0);
    let top = shots.iter().map(|s| s.y as i64).min().unwrap_or(0);
    let right = shots.iter().map(|s| s.x as i64 + s.width as i64).max().unwrap_or(0);
    let bottom = shots.iter().map(|s| s.y as i64 + s.height as i64).max().unwrap_or(0);
    let (w, h) = ((right - left) as usize, (bottom - top) as usize);
    if w == 0 || h == 0 || w.saturating_mul(h) > 120_000_000 {
        return Err("capture|Screen area too large".into());
    }
    let mut rgba = vec![0u8; w * h * 4];
    for s in &shots {
        let (ox, oy) = ((s.x as i64 - left) as usize, (s.y as i64 - top) as usize);
        for row in 0..s.height {
            let dst = ((oy + row) * w + ox) * 4;
            rgba[dst..dst + s.width * 4].copy_from_slice(&s.rgba[row * s.width * 4..(row + 1) * s.width * 4]);
        }
    }
    encode_png(w, h, &rgba)
}

/// Captures all the screens, with the TuringCheck windows hidden, and returns the picture as a PNG data URL.
#[tauri::command(async)]
fn capture_screen(app: AppHandle, window: WebviewWindow) -> Result<String, String> {
    let visible: Vec<WebviewWindow> = app.webview_windows().into_values().filter(|w| w.is_visible().unwrap_or(false)).collect();
    for w in &visible {
        let _ = w.hide();
    }
    // Let the system repaint what was behind the windows.
    std::thread::sleep(Duration::from_millis(350));
    let shot = capture_desktop();
    for w in &visible {
        let _ = w.show();
    }
    let _ = window.unminimize();
    let _ = window.set_focus();
    Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(shot?)))
}

/// Registers the global shortcuts chosen in the settings; test shortcuts only exist while the pinned window is open.
/// Those that do not change are left alone: on Linux, a key still held down would otherwise trigger its action again.
fn register_shortcuts(app: &AppHandle) {
    // One change at a time, whichever window or thread asks for it.
    static TURN: Mutex<()> = Mutex::new(());
    let _turn = TURN.lock().unwrap_or_else(|p| p.into_inner());
    let state = app.state::<AppState>();
    let manager = app.global_shortcut();
    let s = Config::load(&state.ctx.data_dir).settings;
    let mut wanted: Vec<(Shortcut, String)> = Vec::new();
    if s.global_shortcuts && state.smoke_file.is_none() {
        let mut names = vec![("overlay", s.shortcut_overlay), ("capture", s.shortcut_capture)];
        if state.overlay_open.load(Ordering::SeqCst) {
            names.extend([("validate", s.shortcut_validate), ("fail", s.shortcut_fail), ("skip", s.shortcut_skip), ("ignore", s.shortcut_ignore), ("note", s.shortcut_note)]);
        }
        for (name, text) in names {
            let Ok(shortcut) = text.parse::<Shortcut>() else { continue };
            // The same keys chosen twice only do the first action.
            if !wanted.iter().any(|(w, _)| *w == shortcut) {
                wanted.push((shortcut, name.to_string()));
            }
        }
    }
    let before = state.shortcuts.lock().unwrap_or_else(|p| p.into_inner()).clone();
    // Never `unregister_all`: it blocks the whole program on Linux when a key is released at the same time.
    for (old, _) in before.iter().filter(|(b, _)| !wanted.iter().any(|(w, _)| w == b)) {
        let _ = manager.unregister(*old);
    }
    // A shortcut already taken by another program is simply skipped.
    wanted.retain(|(w, _)| before.iter().any(|(b, _)| b == w) || manager.register(*w).is_ok());
    *state.shortcuts.lock().unwrap_or_else(|p| p.into_inner()) = wanted;
}

/// Re-reads the shortcuts after a change of settings.
#[tauri::command(async)]
fn apply_shortcuts(app: AppHandle) {
    register_shortcuts(&app);
    // The background effect of the widget follows the setting without reopening it.
    if let Some(window) = app.get_webview_window("overlay") {
        apply_widget_effect(&window, &Config::load(&app.state::<AppState>().ctx.data_dir).settings.widget_effect);
    }
}

/// Asks Windows 11 to round the corners of a window without a frame (ignored on older systems).
#[cfg(windows)]
fn round_corners(window: &WebviewWindow) {
    use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
    if let Ok(hwnd) = window.hwnd() {
        let pref = DWMWCP_ROUND;
        // SAFETY: the handle comes from a live window and the value is a plain integer of the size given.
        unsafe { DwmSetWindowAttribute(hwnd.0 as _, DWMWA_WINDOW_CORNER_PREFERENCE as u32, &pref as *const _ as *const _, std::mem::size_of_val(&pref) as u32) };
    }
}

/// Does nothing on systems without this window option.
#[cfg(not(windows))]
fn round_corners(_window: &WebviewWindow) {}

/// Blurs what is behind a see-through window, also while another program is the active one.
/// The system backdrops of Windows 11 turn solid on an inactive window, so the older accent policy is used.
#[cfg(windows)]
fn glass(window: &WebviewWindow, state: u32, flags: u32, color: u32) {
    #[repr(C)]
    struct AccentPolicy {
        state: u32,
        flags: u32,
        color: u32,
        animation: u32,
    }
    #[repr(C)]
    struct CompositionData {
        attribute: u32,
        data: *mut core::ffi::c_void,
        size: usize,
    }
    type SetAttribute = unsafe extern "system" fn(*mut core::ffi::c_void, *mut CompositionData) -> i32;
    const ACCENT_POLICY: u32 = 19;
    if let Ok(hwnd) = window.hwnd() {
        // Colour as alpha, blue, green, red: a faint dark tint, the page adds its own.
        let mut policy = AccentPolicy { state, flags, color, animation: 0 };
        let mut data = CompositionData { attribute: ACCENT_POLICY, data: &mut policy as *mut _ as *mut _, size: std::mem::size_of::<AccentPolicy>() };
        // SAFETY: the function is looked up by name because the system libraries do not declare it; it has had this
        // signature since Windows 10. The handle comes from a live window and both structures live until the call returns.
        unsafe {
            use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
            let user32 = GetModuleHandleA(c"user32.dll".as_ptr() as _);
            if user32.is_null() {
                return;
            }
            if let Some(found) = GetProcAddress(user32, c"SetWindowCompositionAttribute".as_ptr() as _) {
                let set: SetAttribute = std::mem::transmute(found);
                set(hwnd.0 as _, &mut data);
            }
        }
    }
}

/// Uses the blur of the system on other platforms.
#[cfg(not(windows))]
fn glass(_window: &WebviewWindow, _state: u32, _flags: u32, _color: u32) {}

/// Draws the chosen background effect behind the pinned widget: `none`, `blur`, `acrylic` or `system`.
fn apply_widget_effect(window: &WebviewWindow, effect: &str) {
    // Accent states of Windows: 0 off, 3 blur, 4 acrylic blur.
    let accent = match effect {
        "blur" => 3,
        "acrylic" => 4,
        _ => 0,
    };
    if cfg!(windows) {
        let system = if effect == "system" { Some(EffectsBuilder::new().effect(Effect::Acrylic).color(Color(18, 18, 28, 30)).build()) } else { None };
        let _ = window.set_effects(system);
        glass(window, accent, 2, 0x1E1C_1212);
    } else {
        let blur = if effect == "none" { None } else { Some(EffectsBuilder::new().effect(Effect::Blur).color(Color(18, 18, 28, 30)).build()) };
        let _ = window.set_effects(blur);
    }
}

/// Saves a picture of the screen area covered by a window, for the widget self-test.
fn shoot_window(window: &WebviewWindow, file: &Path) -> Result<(), String> {
    let pos = window.outer_position().map_err(|e| e.to_string())?;
    let size = window.outer_size().map_err(|e| e.to_string())?;
    let (cx, cy) = (pos.x + size.width as i32 / 2, pos.y + size.height as i32 / 2);
    let shot = capture::screens()?.into_iter().find(|s| (s.x..s.x + s.width as i32).contains(&cx) && (s.y..s.y + s.height as i32).contains(&cy)).ok_or("window outside the screens")?;
    let (mx, my, iw, ih) = (shot.x, shot.y, shot.width as i32, shot.height as i32);
    let (x0, y0) = ((pos.x - mx).clamp(0, iw), (pos.y - my).clamp(0, ih));
    let (x1, y1) = ((x0 + size.width as i32).min(iw), (y0 + size.height as i32).min(ih));
    let (w, h) = ((x1 - x0).max(0) as usize, (y1 - y0).max(0) as usize);
    if w == 0 || h == 0 {
        return Err("window outside the screen".into());
    }
    let raw = &shot.rgba;
    let mut rgba = Vec::with_capacity(w * h * 4);
    for row in 0..h {
        let from = ((y0 as usize + row) * iw as usize + x0 as usize) * 4;
        rgba.extend_from_slice(&raw[from..from + w * 4]);
    }
    std::fs::write(file, encode_png(w, h, &rgba)?).map_err(|e| e.to_string())
}

/// Self-test of the pinned widget (`TURINGCHECK_WIDGET_TEST=<folder>`): opens it without the main window, tries each
/// background effect, saves a picture of each and of what is behind, then quits.
fn widget_test(app: AppHandle, folder: PathBuf) {
    std::thread::sleep(Duration::from_millis(1500));
    toggle_overlay_window(&app);
    std::thread::sleep(Duration::from_millis(3000));
    let mut log = String::new();
    if let Some(window) = app.get_webview_window("overlay") {
        for effect in ["none", "blur", "acrylic", "system"] {
            apply_widget_effect(&window, effect);
            std::thread::sleep(Duration::from_millis(900));
            log.push_str(&format!("{effect}: {:?}\n", shoot_window(&window, &folder.join(format!("widget-{effect}.png")))));
        }
        let _ = window.hide();
        std::thread::sleep(Duration::from_millis(500));
        let _ = window.show();
        let _ = window.hide();
        log.push_str(&format!("behind: {:?}\n", shoot_window(&window, &folder.join("widget-behind.png"))));
    } else {
        log.push_str("no widget\n");
    }
    show_toast(&app, "TuringCheck", "Self-test of the notification window", 30.0);
    std::thread::sleep(Duration::from_millis(1800));
    match app.get_webview_window("toast") {
        Some(toast) => log.push_str(&format!("toast: {:?}\n", shoot_window(&toast, &folder.join("toast.png")))),
        None => log.push_str("no toast window\n"),
    }
    let _ = std::fs::write(folder.join("widget-test.txt"), log);
    app.exit(0);
}

/// Lets Windows show the notifications of a program that was not installed: it only accepts them from a declared name.
#[cfg(windows)]
fn register_notifications(identifier: &str) {
    use std::os::windows::process::CommandExt;
    const NO_WINDOW: u32 = 0x0800_0000;
    let key = format!("HKCU\\Software\\Classes\\AppUserModelId\\{identifier}");
    let _ = Command::new("reg").args(["add", &key, "/v", "DisplayName", "/t", "REG_SZ", "/d", "TuringCheck", "/f"]).creation_flags(NO_WINDOW).status();
}

/// Other systems need no declaration.
#[cfg(not(windows))]
fn register_notifications(_identifier: &str) {}

/// The pinned widget is too small for the picture editor: the main window captures for the line it shows.
#[tauri::command(async)]
fn forward_capture(app: AppHandle, line: Value) {
    let _ = app.emit_to("main", "capture-line", line);
}

/// Opens the pinned widget (no frame, see-through, always on top), or closes it when it is open.
fn toggle_overlay_window(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Some(window) = app.get_webview_window("overlay") {
        let _ = window.close();
        return;
    }
    let s = Config::load(&state.ctx.data_dir).settings;
    let mut builder = WebviewWindowBuilder::new(app, "overlay", WebviewUrl::App("index.html".into()))
        .title("TuringCheck — quick test")
        .disable_drag_drop_handler()
        .inner_size(s.overlay_width, 220.0)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .initialization_script("window.__OVERLAY__ = true;");
    // Starts in the top right corner of the screen where the mouse is.
    let monitor = app.cursor_position().ok().and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten()).or_else(|| app.primary_monitor().ok().flatten());
    if let Some(m) = monitor {
        let (scale, area) = (m.scale_factor(), m.work_area());
        let x = (area.position.x as f64 + area.size.width as f64) / scale - s.overlay_width - 16.0;
        builder = builder.position(x.max(area.position.x as f64 / scale), area.position.y as f64 / scale + 16.0);
    }
    if let Ok(window) = builder.build() {
        apply_widget_effect(&window, &s.widget_effect);
        round_corners(&window);
        state.overlay_open.store(true, Ordering::SeqCst);
        register_shortcuts(app);
    }
}

/// Gives the pinned widget the height of its content, never larger than the screen, and keeps it inside the screen.
#[tauri::command(async)]
fn overlay_fit(app: AppHandle, state: State<AppState>, height: f64) {
    let Some(window) = app.get_webview_window("overlay") else { return };
    let Ok(Some(monitor)) = window.current_monitor() else { return };
    if !height.is_finite() {
        return;
    }
    let width = Config::load(&state.ctx.data_dir).settings.overlay_width;
    let (scale, area) = (monitor.scale_factor(), monitor.work_area());
    let margin = 16.0 * scale;
    let w = (width * scale).min(area.size.width as f64 - margin).max(1.0);
    let h = (height.clamp(60.0, 10_000.0) * scale).min(area.size.height as f64 - margin).max(1.0);
    let _ = window.set_size(PhysicalSize::new(w.round() as u32, h.round() as u32));
    if let Ok(pos) = window.outer_position() {
        let (left, top) = (area.position.x as f64, area.position.y as f64);
        let x = (pos.x as f64).min(left + area.size.width as f64 - w).max(left);
        let y = (pos.y as f64).min(top + area.size.height as f64 - h).max(top);
        if x.round() as i32 != pos.x || y.round() as i32 != pos.y {
            let _ = window.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
        }
    }
}

/// Lets the user move the pinned widget with the mouse (it has no title bar).
#[tauri::command]
fn overlay_drag(app: AppHandle) {
    if let Some(window) = app.get_webview_window("overlay") {
        let _ = window.start_dragging();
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

/// Opens or closes the pinned window (button of the interface).
#[tauri::command(async)]
fn toggle_overlay(app: AppHandle) {
    toggle_overlay_window(&app);
}

/// Runs the action of a global shortcut pressed while any program is in front.
fn on_shortcut(app: &AppHandle, name: &str) {
    let state = app.state::<AppState>();
    let overlay = app.get_webview_window("overlay");
    match name {
        "overlay" => toggle_overlay_window(app),
        "capture" => {
            state.previous_window.store(foreground_window(), Ordering::SeqCst);
            let target = if overlay.is_some() { "overlay" } else { "main" };
            let _ = app.emit_to(target, "shortcut", name);
        }
        "note" => {
            state.previous_window.store(foreground_window(), Ordering::SeqCst);
            if let Some(window) = overlay {
                let _ = window.set_focus();
                let _ = app.emit_to("overlay", "shortcut", name);
            }
        }
        _ => {
            let _ = app.emit_to("overlay", "shortcut", name);
            let _ = app.emit_to("main", "refresh", ());
        }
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
        .manage(AppState { ctx, smoke_file, shortcuts: Mutex::new(Vec::new()), overlay_open: AtomicBool::new(false), closing: AtomicBool::new(false), previous_window: AtomicIsize::new(0) })
        .invoke_handler(tauri::generate_handler![
            call, pick_folder, pick_save, pick_export, restart, reveal, reveal_path, ui_ready, notify, set_badge, restore_focus, capture_screen, apply_shortcuts, toggle_overlay, overlay_fit, overlay_drag, quit, forward_capture, toast_click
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
