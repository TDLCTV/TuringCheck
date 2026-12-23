//! Pictures of the screens.

use super::*;

/// Captures every screen into one picture laid out like the desktop (as the system snipping tool does).
pub(super) fn capture_desktop() -> Result<Vec<u8>, String> {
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
pub(super) fn capture_screen(app: AppHandle, window: WebviewWindow) -> Result<String, String> {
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

/// Saves a picture of the screen area covered by a window, for the widget self-test.
pub(super) fn shoot_window(window: &WebviewWindow, file: &Path) -> Result<(), String> {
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
