//! Reads the pixels of the screens. On Linux this is done without PipeWire, which the usual library only needs for
//! video and which ties the program to recent systems.

/// Picture of one screen, with its place on the desktop.
pub struct Shot {
    pub x: i32,
    pub y: i32,
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

/// Captures every screen.
#[cfg(not(target_os = "linux"))]
pub fn screens() -> Result<Vec<Shot>, String> {
    let mut shots = Vec::new();
    for m in xcap::Monitor::all().map_err(|e| format!("capture|{e}"))? {
        let (Ok(x), Ok(y), Ok(image)) = (m.x(), m.y(), m.capture_image()) else { continue };
        shots.push(Shot { x, y, width: image.width() as usize, height: image.height() as usize, rgba: image.into_raw() });
    }
    Ok(shots)
}

/// Captures the whole desktop as one picture: through the desktop portal on Wayland, from the X server elsewhere.
#[cfg(target_os = "linux")]
pub fn screens() -> Result<Vec<Shot>, String> {
    let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
    let shot = if wayland { linux::from_portal() } else { linux::from_x11() };
    shot.map(|s| vec![s]).map_err(|e| format!("capture|{e}"))
}

#[cfg(target_os = "linux")]
mod linux {
    use super::Shot;
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{ConnectionExt, ImageFormat, ImageOrder};

    /// Result of a capture step, with any kind of error.
    type Res<T> = Result<T, Box<dyn std::error::Error>>;

    /// Asks the desktop for a screenshot; it may ask the user first. The file it writes is deleted once read.
    pub fn from_portal() -> Res<Shot> {
        let answer = pollster::block_on(async { ashpd::desktop::screenshot::Screenshot::request().interactive(false).modal(false).send().await?.response() })?;
        let file = answer.uri().to_file_path().map_err(|_| "The desktop gave no picture file")?;
        let bytes = std::fs::read(&file)?;
        let _ = std::fs::remove_file(&file);
        let (width, height, rgba) = turingcheck_core::clip::decode_png(&bytes)?;
        Ok(Shot { x: 0, y: 0, width, height, rgba })
    }

    /// Reads the root window of the X server, which covers every screen.
    pub fn from_x11() -> Res<Shot> {
        let (conn, number) = x11rb::connect(None)?;
        let setup = conn.setup();
        let screen = &setup.roots[number];
        let (width, height) = (screen.width_in_pixels, screen.height_in_pixels);
        let image = conn.get_image(ImageFormat::Z_PIXMAP, screen.root, 0, 0, width, height, !0)?.reply()?;
        let visual = screen.allowed_depths.iter().flat_map(|d| &d.visuals).find(|v| v.visual_id == image.visual).ok_or("Unknown screen format")?;
        let pixels = width as usize * height as usize;
        if image.data.len() != pixels * 4 {
            return Err("Only screens in 32 bits per pixel can be captured".into());
        }
        let little = setup.image_byte_order == ImageOrder::LSB_FIRST;
        // Keeps the eight highest bits of a colour, also on screens with ten bits per colour.
        let part = |pixel: u32, mask: u32| ((pixel & mask) >> (32 - mask.leading_zeros()).saturating_sub(8)) as u8;
        let mut rgba = Vec::with_capacity(pixels * 4);
        for p in image.data.chunks_exact(4) {
            let bytes = [p[0], p[1], p[2], p[3]];
            let pixel = if little { u32::from_le_bytes(bytes) } else { u32::from_be_bytes(bytes) };
            rgba.extend_from_slice(&[part(pixel, visual.red_mask), part(pixel, visual.green_mask), part(pixel, visual.blue_mask), 255]);
        }
        Ok(Shot { x: 0, y: 0, width: width as usize, height: height as usize, rgba })
    }
}
