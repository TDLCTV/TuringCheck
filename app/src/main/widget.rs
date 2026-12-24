//! Pinned widget: window, background effect, position.

use super::*;

/// Asks Windows 11 to round the corners of a window without a frame (ignored on older systems).
#[cfg(windows)]
pub(super) fn round_corners(window: &WebviewWindow) {
    use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
    if let Ok(hwnd) = window.hwnd() {
        let pref = DWMWCP_ROUND;
        // SAFETY: the handle comes from a live window and the value is a plain integer of the size given.
        unsafe { DwmSetWindowAttribute(hwnd.0 as _, DWMWA_WINDOW_CORNER_PREFERENCE as u32, &pref as *const _ as *const _, std::mem::size_of_val(&pref) as u32) };
    }
}

/// Does nothing on systems without this window option.
#[cfg(not(windows))]
pub(super) fn round_corners(_window: &WebviewWindow) {}

/// Blurs what is behind a see-through window, also while another program is the active one.
/// The system backdrops of Windows 11 turn solid on an inactive window, so the older accent policy is used.
#[cfg(windows)]
pub(super) fn glass(window: &WebviewWindow, state: u32, flags: u32, color: u32) {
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
pub(super) fn glass(_window: &WebviewWindow, _state: u32, _flags: u32, _color: u32) {}

/// Draws the chosen background effect behind the pinned widget: `none`, `blur`, `acrylic` or `system`.
pub(super) fn apply_widget_effect(window: &WebviewWindow, effect: &str) {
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

/// Self-test of the pinned widget (`TURINGCHECK_WIDGET_TEST=<folder>`): opens it without the main window, tries each
/// background effect, saves a picture of each and of what is behind, then quits.
pub(super) fn widget_test(app: AppHandle, folder: PathBuf) {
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
    show_toast(&app, "TuringCheck", "Self-test of the notification window", "auto", 30.0);
    std::thread::sleep(Duration::from_millis(1800));
    match app.get_webview_window("toast") {
        Some(toast) => log.push_str(&format!("toast: {:?}\n", shoot_window(&toast, &folder.join("toast.png")))),
        None => log.push_str("no toast window\n"),
    }
    let _ = std::fs::write(folder.join("widget-test.txt"), log);
    app.exit(0);
}

/// The pinned widget is too small for the picture editor: the main window captures for the line it shows.
#[tauri::command(async)]
pub(super) fn forward_capture(app: AppHandle, line: Value) {
    let _ = app.emit_to("main", "capture-line", line);
}

/// Opens the pinned widget (no frame, see-through, always on top), or closes it when it is open.
pub(super) fn toggle_overlay_window(app: &AppHandle) {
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
pub(super) fn overlay_fit(app: AppHandle, state: State<AppState>, height: f64) {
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
pub(super) fn overlay_drag(app: AppHandle) {
    if let Some(window) = app.get_webview_window("overlay") {
        let _ = window.start_dragging();
    }
}

/// Opens or closes the pinned window (button of the interface).
#[tauri::command(async)]
pub(super) fn toggle_overlay(app: AppHandle) {
    toggle_overlay_window(&app);
}
