//! Reads the system clipboard and encodes pictures as PNG.

use crate::model::ClipContent;
use crate::{err, Res};

/// Reads what the clipboard holds: copied files first, then text, then a picture.
pub fn read() -> Res<ClipContent> {
    let mut cb = arboard::Clipboard::new().map_err(|e| format!("clipboard_error|{e}"))?;
    if let Ok(files) = cb.get().file_list() {
        if !files.is_empty() {
            return Ok(ClipContent::Files(files));
        }
    }
    if let Ok(text) = cb.get_text() {
        if !text.trim().is_empty() {
            return Ok(ClipContent::Text(text));
        }
    }
    if let Ok(img) = cb.get_image() {
        if img.width > 0 && img.height > 0 {
            return Ok(ClipContent::Image { width: img.width, height: img.height, rgba: img.bytes.into_owned() });
        }
    }
    err("clipboard_empty", "The clipboard holds no picture, text or file")
}

/// Encodes an 8-bit RGBA picture as a PNG file.
pub fn encode_png(width: usize, height: usize, rgba: &[u8]) -> Res<Vec<u8>> {
    if width == 0 || height == 0 || width > 65_535 || height > 65_535 || rgba.len() != width * height * 4 {
        return err("bad_image", "Invalid picture data");
    }
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, width as u32, height as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().map_err(|e| format!("bad_image|{e}"))?;
        writer.write_image_data(rgba).map_err(|e| format!("bad_image|{e}"))?;
    }
    Ok(out)
}
