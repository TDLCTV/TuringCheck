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

/// Decodes a PNG file into its width, its height and its 8-bit RGBA pixels.
pub fn decode_png(bytes: &[u8]) -> Res<(usize, usize, Vec<u8>)> {
    let bad = |e: png::DecodingError| format!("bad_image|{e}");
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().map_err(bad)?;
    let mut out = vec![0; reader.output_buffer_size().ok_or("bad_image|Picture too large")?];
    let info = reader.next_frame(&mut out).map_err(bad)?;
    if info.color_type != png::ColorType::Rgba {
        return err("bad_image", "Unexpected picture format");
    }
    out.truncate(info.buffer_size());
    Ok((info.width as usize, info.height as usize, out))
}

#[cfg(test)]
mod tests {
    /// A picture is the same after being written and read again.
    #[test]
    fn png_round_trip() {
        let rgba = [1, 2, 3, 255, 40, 50, 60, 128];
        let file = super::encode_png(2, 1, &rgba).unwrap();
        assert_eq!(super::decode_png(&file).unwrap(), (2, 1, rgba.to_vec()));
        assert!(super::decode_png(b"not a picture").is_err());
    }
}
