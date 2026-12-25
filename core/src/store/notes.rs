//! Notes of the lines and the files embedded in them.

use super::*;

impl Project {
    /// Adds a note to a line.
    pub fn add_note(&self, cl: &str, item: &str, text: &str, author: &str) -> Res<Note> {
        if clean(text).is_empty() {
            return err("empty_text", "The note is empty");
        }
        let note = Note {
            id: new_id(),
            author: if author == "ai" { "ai".into() } else { "user".into() },
            created: now_iso(),
            text: clean(text),
            attachments: vec![],
            ..Default::default()
        };
        let copy = note.clone();
        self.with_item(cl, item, move |it| {
            it.notes.push(note);
            Ok(())
        })?;
        Ok(copy)
    }

    /// Changes the text of a note.
    pub fn update_note(&self, cl: &str, item: &str, note: &str, text: &str) -> Res<()> {
        self.with_item(cl, item, |it| match it.notes.iter_mut().find(|n| n.id == note) {
            Some(n) => {
                n.text = clean(text);
                Ok(())
            }
            None => err("note_missing", "This note no longer exists"),
        })
    }

    /// Deletes a note and its embedded files.
    pub fn delete_note(&self, cl: &str, item: &str, note: &str) -> Res<()> {
        let base = self.files.clone();
        self.with_item(cl, item, |it| {
            let Some(pos) = it.notes.iter().position(|n| n.id == note) else {
                return err("note_missing", "This note no longer exists");
            };
            for a in it.notes.remove(pos).attachments {
                if let Ok(p) = resolve_file(&base, &a.file) {
                    let _ = self.discard(&p);
                }
            }
            Ok(())
        })
    }

    /// Embeds a picture, a quotation or files in a note of a line; without a note, a new one is created.
    pub fn attach(&self, cl: &str, item: &str, note: Option<&str>, content: ClipContent, settings: &Settings) -> Res<Note> {
        if !is_safe_id(item) {
            return err("bad_id", "Invalid line identifier");
        }
        // Fail early, before any file is written, if the line or the note is gone.
        let c = self.load_checklist(cl)?;
        let Some(existing) = c.items.iter().find(|i| i.id == item) else {
            return err("item_missing", "This line no longer exists");
        };
        if let Some(n) = note {
            if !existing.notes.iter().any(|x| x.id == n) {
                return err("note_missing", "This note no longer exists");
            }
        }
        let dir = self.item_dir(item);
        if link_below(&self.files, &dir) {
            return err("attach", "A link stands in the folder of the embedded files: it is never followed");
        }
        io("attach", fs::create_dir_all(&dir))?;
        let max = settings.max_attachment_bytes();
        let mut added: Vec<Attachment> = Vec::new();
        let store = |name: String, kind: &str, bytes: &[u8]| -> Res<Attachment> {
            if bytes.len() as u64 > max {
                return err("too_large", format!("{name} is larger than {} MB", settings.max_attachment_mb));
            }
            let path = unique_path(&dir, &name);
            io("attach", fs::write(&path, bytes))?;
            let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("file").to_string();
            Ok(Attachment { file: format!("attachments/{item}/{name}"), name, kind: kind.into(), size: bytes.len() as u64, kept: true, tags: Vec::new() })
        };
        match content {
            ClipContent::Image { width, height, rgba } => {
                let png = encode_png(width, height, &rgba)?;
                added.push(store(format!("screenshot-{}.png", now_stamp()), "image", &png)?);
            }
            ClipContent::Png(bytes) => added.push(store(format!("screenshot-{}.png", now_stamp()), "image", &bytes)?),
            ClipContent::Text(text) => {
                if text.trim().is_empty() {
                    return err("clipboard_empty", "Nothing to paste");
                }
                let name = format!("quote-{}.{}", now_stamp(), settings.quote_extension);
                added.push(store(name, "quote", text.as_bytes())?);
            }
            ClipContent::Files(paths) => {
                for path in paths {
                    if !path.is_file() {
                        continue;
                    }
                    let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                    let name = safe_file_name(path.file_name().and_then(|s| s.to_str()).unwrap_or("file"));
                    if size > max {
                        return err("too_large", format!("{name} is larger than {} MB", settings.max_attachment_mb));
                    }
                    let target = unique_path(&dir, &name);
                    io("attach", fs::copy(&path, &target))?;
                    let name = target.file_name().and_then(|s| s.to_str()).unwrap_or("file").to_string();
                    added.push(Attachment { file: format!("attachments/{item}/{name}"), kind: kind_of(&name).into(), name, size, kept: true, tags: Vec::new() });
                }
                if added.is_empty() {
                    return err("clipboard_empty", "No file to embed (folders are not accepted)");
                }
            }
        }
        let note_id = note.map(String::from);
        self.with_item(cl, item, move |it| {
            let target = match note_id {
                Some(id) => it.notes.iter_mut().find(|n| n.id == id),
                None => None,
            };
            match target {
                Some(n) => {
                    n.attachments.extend(added);
                    Ok(n.clone())
                }
                None => {
                    let n = Note { id: new_id(), author: "user".into(), created: now_iso(), text: String::new(), attachments: added, ..Default::default() };
                    it.notes.push(n.clone());
                    Ok(n)
                }
            }
        })
    }

    /// Removes one embedded file from a note; a note left empty is removed too.
    pub fn delete_attachment(&self, cl: &str, item: &str, note: &str, file: &str) -> Res<()> {
        let base = self.files.clone();
        self.with_item(cl, item, |it| {
            let Some(pos) = it.notes.iter().position(|n| n.id == note) else {
                return err("note_missing", "This note no longer exists");
            };
            let n = &mut it.notes[pos];
            let before = n.attachments.len();
            n.attachments.retain(|a| a.file != file);
            if n.attachments.len() == before {
                return err("file_missing", "This file no longer exists");
            }
            if let Ok(p) = resolve_file(&base, file) {
                let _ = self.discard(&p);
            }
            if n.attachments.is_empty() && n.text.trim().is_empty() {
                it.notes.remove(pos);
            }
            Ok(())
        })
    }

    /// Returns an embedded file for display: a data URL for pictures, the text for quotations. Only a real file of the
    /// folders of embedded files is read, never one reached through a link.
    pub fn read_attachment(&self, file: &str) -> Res<Value> {
        let path = resolve_file(&self.files, file)?;
        let size = fs::symlink_metadata(&path).ok().filter(|m| m.is_file()).map(|m| m.len()).ok_or_else(|| "file_missing|This file no longer exists".to_string())?;
        let lower = file.to_lowercase();
        let mime = [(".png", "image/png"), (".jpg", "image/jpeg"), (".jpeg", "image/jpeg"), (".gif", "image/gif"), (".webp", "image/webp"), (".bmp", "image/bmp")]
            .iter()
            .find(|(ext, _)| lower.ends_with(ext))
            .map(|(_, m)| *m);
        if let Some(mime) = mime {
            if size > 40 * 1_048_576 {
                return Ok(json!({ "kind": "too_large", "size": size }));
            }
            let bytes = io("file_read", fs::read(&path))?;
            let data = base64::engine::general_purpose::STANDARD.encode(bytes);
            return Ok(json!({ "kind": "image", "data_url": format!("data:{mime};base64,{data}"), "size": size }));
        }
        let bytes = io("file_read", fs::read(&path))?;
        let head = &bytes[..bytes.len().min(64 * 1024)];
        if head.contains(&0) {
            return Ok(json!({ "kind": "binary", "size": size }));
        }
        Ok(json!({ "kind": "text", "text": String::from_utf8_lossy(head).trim_start_matches('\u{feff}'), "truncated": bytes.len() > head.len(), "size": size }))
    }

    /// Returns the absolute path of an embedded file, checked to be inside the folders of embedded files and reached without a link.
    pub fn attachment_path(&self, file: &str) -> Res<PathBuf> {
        resolve_file(&self.files, file)
    }
}
