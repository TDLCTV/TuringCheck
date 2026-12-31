//! Commands about notes, files, the journal, the archive, models and reports.

use super::*;

/// Runs a command of this group; returns nothing when the command belongs to another group.
pub(super) fn run(job: &mut Job) -> Res<Option<Out>> {
    let Job { ctx, cfg, path, settings, project, cmd, args } = job;
    let (ctx, settings, cmd, args): (&Ctx, &Settings, &str, &Value) = (ctx, settings, cmd, args);
    let (cl, item, note) = (opt(args, "checklist"), opt(args, "item"), opt(args, "note"));
    let mut result = Value::Null;
    match cmd {
        "journal" => result = json!(project.journal()),
        "journal_add" | "ai_journal" => {
            project.ensure(&settings)?;
            let ai = cmd == "ai_journal";
            let kind = if opt(args, "kind") == "idea" { "idea" } else { "note" };
            result = json!(project.journal_add(kind, if ai { "ai" } else { "user" }, args)?);
        }
        "journal_update" | "ai_journal_reply" => project.journal_update(arg(args, "entry")?, args, if cmd == "ai_journal_reply" { "ai" } else { "user" })?,
        "journal_delete" => project.journal_delete(arg(args, "entry")?)?,
        "idea_to_line" => {
            let title = opt(args, "new_title");
            let to = if title.trim().is_empty() { arg(args, "to")?.to_string() } else { project.create_checklist(title, "", "simple", "user")?.id };
            result = json!({ "checklist": to, "line": project.idea_to_line(arg(args, "entry")?, &to)? });
        }
        "attach_png" => {
            let raw = arg(args, "data")?;
            let raw = raw.split_once("base64,").map(|x| x.1).unwrap_or(raw);
            let bytes = base64::engine::general_purpose::STANDARD.decode(raw.trim()).map_err(|_| "bad_argument|Invalid picture".to_string())?;
            if !bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
                return err("bad_argument", "Invalid picture");
            }
            let target = if note.is_empty() { None } else { Some(note) };
            result = json!(project.attach(cl, item, target, ClipContent::Png(bytes), &settings)?);
        }
        "attach_quote" => {
            let target = if note.is_empty() { None } else { Some(note) };
            result = json!(project.attach(cl, item, target, ClipContent::Text(arg(args, "text")?.to_string()), &settings)?);
        }
        "save_template" => {
            let c = project.load_checklist(cl)?;
            let title = { let t = opt(args, "title").trim(); if t.is_empty() { c.title.clone() } else { t.chars().take(200).collect() } };
            let id = slugify(&title);
            let items: Vec<Value> = c.items.iter().map(|i| json!({ "text": i.text, "steps": i.steps, "expected": i.expected, "tags": i.tags, "section": i.section, "zone": i.zone })).collect();
            let v = json!({ "title": title, "context": c.context, "mode": c.mode, "tags": c.tags, "sections": c.sections, "items": items });
            let text = serde_json::to_string_pretty(&v).map_err(|e| format!("template_write|{e}"))?;
            write_atomic(&ctx.data_dir.join("templates").join(format!("{id}.json")), text.as_bytes()).map_err(|e| format!("template_write|{e}"))?;
            result = json!({ "id": id, "templates": templates(ctx) });
        }
        "create_from_template" => {
            let id = arg(args, "template")?;
            if !is_safe_id(id) {
                return err("bad_id", "Invalid model identifier");
            }
            let text = fs::read_to_string(ctx.data_dir.join("templates").join(format!("{id}.json"))).map_err(|_| "template_missing|This model no longer exists".to_string())?;
            let v: Value = serde_json::from_str(&text).map_err(|e| format!("template_invalid|{e}"))?;
            let title = { let t = opt(args, "title").trim(); if t.is_empty() { v["title"].as_str().unwrap_or("Checklist") } else { t } };
            let c = project.create_checklist(title, v["context"].as_str().unwrap_or(""), v["mode"].as_str().unwrap_or("simple"), "user")?;
            if !opt(args, "category").trim().is_empty() {
                project.set_category(&c.id, opt(args, "category"))?;
            }
            for it in v["items"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
                let Some(line) = it["text"].as_str().filter(|t| !t.trim().is_empty()) else { continue };
                let added = project.add_item(&c.id, line, it["steps"].as_str().unwrap_or(""), it["expected"].as_str().unwrap_or(""))?;
                if !bulk::texts(it, "tags").is_empty() {
                    bulk::set_tags(&project, &json!({ "checklist": c.id, "item": added.id }), it)?;
                }
                if let Some(section) = it["section"].as_str().filter(|s| !s.is_empty()) {
                    project.set_section(&c.id, &added.id, section)?;
                }
                if let Some(zone) = it["zone"].as_str().filter(|s| !s.is_empty()) {
                    project.set_zone(&c.id, &added.id, zone)?;
                }
            }
            for name in v["sections"].as_array().into_iter().flatten().filter(|s| s["pinned"] == true).filter_map(|s| s["name"].as_str()).filter(|n| !n.trim().is_empty()) {
                project.pin_section(&c.id, name, true)?;
            }
            if !bulk::texts(&v, "tags").is_empty() {
                bulk::set_tags(&project, &json!({ "kind": "checklist", "checklist": c.id }), &v)?;
            }
            result = json!(c.id);
        }
        "export_report" => {
            let (file, text) = project.report(opt(args, "version"), opt(args, "lang") == "fr")?;
            result = json!({ "file": file.to_string_lossy(), "text": text });
        }
        "add_note" => result = json!(project.add_note(cl, item, arg(args, "text")?, "user")?.id),
        "update_note" => project.update_note(cl, item, note, arg(args, "text")?)?,
        "delete_note" => project.delete_note(cl, item, note)?,
        "paste" => {
            let content = clip::read()?;
            let target = if note.is_empty() { None } else { Some(note) };
            result = json!(project.attach(cl, item, target, content, &settings)?);
        }
        "attach_files" => {
            let files: Vec<PathBuf> = args
                .get("files")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(PathBuf::from).collect())
                .unwrap_or_default();
            let target = if note.is_empty() { None } else { Some(note) };
            result = json!(project.attach(cl, item, target, ClipContent::Files(files), &settings)?);
        }
        "attach_data" => {
            // A file dropped on the window arrives as its content: it goes through a temporary file.
            let raw = arg(args, "data")?;
            let raw = raw.split_once("base64,").map(|x| x.1).unwrap_or(raw);
            let bytes = base64::engine::general_purpose::STANDARD.decode(raw.trim()).map_err(|_| "bad_argument|Invalid file".to_string())?;
            let name: String = Path::new(opt(args, "name")).file_name().and_then(|n| n.to_str()).unwrap_or("").chars().filter(|c| !c.is_control()).take(120).collect();
            let dir = std::env::temp_dir().join(format!("turingcheck-drop-{}", stable_hash(&format!("{name}{}{:?}", bytes.len(), std::time::SystemTime::now()))));
            fs::create_dir_all(&dir).map_err(|e| format!("io|{e}"))?;
            let file = dir.join(if name.trim().is_empty() { "file" } else { name.as_str() });
            let target = if note.is_empty() { None } else { Some(note) };
            let out = fs::write(&file, &bytes).map_err(|e| format!("io|{e}")).and_then(|_| project.attach(cl, item, target, ClipContent::Files(vec![file.clone()]), &settings));
            let _ = fs::remove_dir_all(&dir);
            result = json!(out?);
        }
        "delete_attachment" => project.delete_attachment(cl, item, note, arg(args, "file")?)?,
        "read_attachment" => return Ok(Some(Out::Plain(project.read_attachment(arg(args, "file")?)?))),
        "get_archive" => {
            let mut entries = project.archive();
            entries.reverse();
            return Ok(Some(Out::Plain(json!(entries))));
        }
        "restore_entry" => project.restore(arg(args, "entry")?)?,
        "delete_entry" => project.delete_entry(arg(args, "entry")?)?,
        "clear_archive" => project.clear_archive()?,
        "inbox_preview" => return Ok(Some(Out::Plain(project.inbox_preview(&crate::store::InboxOptions::from_value(&args["options"]))))),
        "get_instructions" => {
            let pointers: Vec<Value> = instructions::targets(&settings)
                .iter()
                .map(|t| json!({ "file": t.0, "wanted": t.1, "present": instructions::has_pointer(&project.root().join(t.0)) }))
                .collect();
            // `first` is what the AI reads each time it needs the guide; the details of the light one come after it.
            let (label, dir) = (project.guide_files_label(), project.dir_name());
            let (first, more) = if project.light_guide { instructions::light(&settings, &label, dir) } else { (instructions::text(&settings, &label, dir), String::new()) };
            return Ok(Some(Out::Plain(json!({
                "file": project.base().join("AI_INSTRUCTIONS.md").to_string_lossy(),
                "first": crate::store::tokens(&first),
                "text": if more.is_empty() { first } else { format!("{first}\n\n{more}") },
                "guide": cfg.guide_choice.get(&path_key(path)),
                "light": project.light_guide,
                "inbox": cfg.inbox_choice.get(&path_key(path)),
                "inboxes": project.inbox_versions(),
                "pointers": pointers,
            }))));
        }
        _ => return Ok(None),
    }
    Ok(Some(Out::State(result)))
}
