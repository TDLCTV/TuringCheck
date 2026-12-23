//! Global shortcuts.

use super::*;

/// Returns the window currently in front, as a number (0 when unknown).
pub(super) fn foreground_window() -> isize {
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
pub(super) fn restore_focus(state: State<AppState>) {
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

/// Registers the global shortcuts chosen in the settings; test shortcuts only exist while the pinned window is open.
/// Those that do not change are left alone: on Linux, a key still held down would otherwise trigger its action again.
pub(super) fn register_shortcuts(app: &AppHandle) {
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
pub(super) fn apply_shortcuts(app: AppHandle) {
    register_shortcuts(&app);
    // The background effect of the widget follows the setting without reopening it.
    if let Some(window) = app.get_webview_window("overlay") {
        apply_widget_effect(&window, &Config::load(&app.state::<AppState>().ctx.data_dir).settings.widget_effect);
    }
}

/// Runs the action of a global shortcut pressed while any program is in front.
pub(super) fn on_shortcut(app: &AppHandle, name: &str) {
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
