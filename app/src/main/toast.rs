//! Notifications and the counter on the taskbar icon.

use super::*;

/// Shows a notification: through Windows, in TuringCheck's own small window, or both, as the settings say.
#[tauri::command(async)]
pub(super) fn notify(app: AppHandle, state: State<AppState>, title: String, body: String) {
    let s = Config::load(&state.ctx.data_dir).settings;
    if s.notify_style != "turingcheck" {
        let _ = app.notification().builder().title(title.clone()).body(body.clone()).show();
    }
    if s.notify_style != "windows" {
        show_toast(&app, &title, &body, &s.language, s.notify_seconds);
    }
}

/// Number of the last own notification window: each one has its own name (`toast-<number>`), so that the timer of a
/// notification always closes that one, even when several arrive at the same moment.
static TOAST_TURN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Held while a notification replaces the one before: two at the same moment are shown one after the other.
static TOAST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Returns the notification windows that are open.
pub(super) fn toasts(app: &AppHandle) -> Vec<tauri::WebviewWindow> {
    app.webview_windows().into_iter().filter(|(label, _)| label.starts_with("toast-")).map(|(_, window)| window).collect()
}

/// Shows TuringCheck's own notification: a small window in the bottom right corner that never takes the keyboard
/// and is not hidden by the "do not disturb" mode of Windows. `lang` is the language of the settings (`auto`, `en` or `fr`).
pub(super) fn show_toast(app: &AppHandle, title: &str, body: &str, lang: &str, seconds: f64) {
    let _one = TOAST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for old in toasts(app) {
        let _ = old.destroy();
    }
    let label = format!("toast-{}", TOAST_TURN.fetch_add(1, Ordering::SeqCst) + 1);
    let data = serde_json::json!({ "title": title, "body": body, "lang": lang }).to_string();
    let (w, h) = (380.0, 96.0);
    let mut builder = WebviewWindowBuilder::new(app, &label, WebviewUrl::App("toast.html".into()))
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
            // A busy computer may refuse once: the window is asked to close until it is gone.
            for _ in 0..20 {
                let Some(window) = handle.get_webview_window(&label) else { break };
                let _ = window.destroy();
                std::thread::sleep(Duration::from_millis(500));
            }
        });
    }
}

/// Click on the own notification: closes it, and opens the main window when asked.
#[tauri::command]
pub(super) fn toast_click(app: AppHandle, open: bool) {
    for window in toasts(&app) {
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
pub(super) fn badge_image(count: u32) -> Image<'static> {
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
pub(super) fn set_badge(app: AppHandle, count: u32) {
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

/// Changes the title of the main window.
#[tauri::command]
pub(super) fn set_title(app: AppHandle, title: String) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_title(&title.chars().take(120).collect::<String>());
    }
}

/// Lets Windows show the notifications of a program that was not installed: it only accepts them from a declared name.
#[cfg(windows)]
pub(super) fn register_notifications(identifier: &str) {
    use std::os::windows::process::CommandExt;
    const NO_WINDOW: u32 = 0x0800_0000;
    let key = format!("HKCU\\Software\\Classes\\AppUserModelId\\{identifier}");
    let _ = Command::new("reg").args(["add", &key, "/v", "DisplayName", "/t", "REG_SZ", "/d", "TuringCheck", "/f"]).creation_flags(NO_WINDOW).status();
}

/// Other systems need no declaration.
#[cfg(not(windows))]
pub(super) fn register_notifications(_identifier: &str) {}
