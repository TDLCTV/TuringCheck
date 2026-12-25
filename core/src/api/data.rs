//! Commands about the data of TuringCheck: folder, export and import, models, session, cleaning.

use super::*;

/// Runs a command of this group; returns nothing when the command belongs to another group.
pub(super) fn run(ctx: &Ctx, cfg: &mut Config, settings: &Settings, cmd: &str, args: &Value) -> Res<Option<Value>> {
    match cmd {
        "delete_template" => {
            let id = arg(args, "template")?;
            if is_safe_id(id) {
                let _ = fs::remove_file(ctx.data_dir.join("templates").join(format!("{id}.json")));
            }
            return Ok(Some(config_value(&cfg, ctx)));
        }
        "set_data_dir" => {
            let flag = |key: &str| args.get(key).and_then(Value::as_bool).unwrap_or(false);
            let dir = location::change(&ctx.data_dir, arg(args, "kind")?, opt(args, "folder"), flag("use_existing"), flag("remove_old"))?;
            let moved = Ctx { data_dir: dir.clone() };
            if !flag("use_existing") {
                // The instructions given to the AI name the folder of the embedded files: they follow it.
                for p in known_projects(&cfg) {
                    let Ok(project) = open(&moved, &cfg, &p) else { continue };
                    if project.base().join("checklists").is_dir() {
                        let _ = project.ensure(&settings).and_then(|_| project.write_inbox());
                    }
                }
            }
            return Ok(Some(json!({ "data_dir": dir.to_string_lossy() })));
        }
        "export_data" => {
            let flag = |key: &str| args.get(key).and_then(Value::as_bool).unwrap_or(false);
            // The scope "settings" writes the settings and the models alone, without any project or folder name.
            let alone = opt(args, "scope") == "settings";
            let paths = if alone { Vec::new() } else if opt(args, "scope") == "project" { vec![tidy_path(arg(args, "path")?)] } else { known_projects(&cfg) };
            let projects: Vec<Project> = paths.iter().filter_map(|p| open(ctx, &cfg, p).ok()).filter(|p| p.base().join("checklists").is_dir()).collect();
            let mut file = PathBuf::from(arg(args, "file")?.trim().trim_matches('"'));
            if file.extension().and_then(|e| e.to_str()).map(|e| !e.eq_ignore_ascii_case("zip")).unwrap_or(true) {
                file = PathBuf::from(format!("{}.zip", file.display()));
            }
            let mut extra = if alone || flag("settings") { portable_settings(ctx, &cfg) } else { Value::Null };
            if alone {
                extra["projects"] = json!([]);
                extra["workspaces"] = json!([]);
            }
            backup::export(&projects, &file, flag("files"), &extra)?;
            let size = fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
            return Ok(Some(json!({ "file": file.to_string_lossy(), "projects": projects.len(), "bytes": size })));
        }
        "import_info" => {
            let mut info = backup::Import::open(arg(args, "file")?)?.manifest;
            for p in info["projects"].as_array_mut().into_iter().flatten() {
                p["target"] = json!(matching_project(&cfg, p));
            }
            return Ok(Some(info));
        }
        "import_data" => {
            // Into the project `into`, or each exported project into the known one it matches.
            let mut import = backup::Import::open(arg(args, "file")?)?;
            // The settings of the file that were left out, because a file must never decide them.
            let mut kept_settings = Vec::new();
            if args.get("settings").and_then(Value::as_bool).unwrap_or(false) {
                let v = import.settings();
                if v.is_object() {
                    kept_settings = take_settings(ctx, cfg, &v)?;
                }
            }
            let listed = import.manifest["projects"].as_array().cloned().unwrap_or_default();
            let (mut done, mut skipped) = (Vec::new(), Vec::new());
            for (n, exported) in listed.iter().enumerate() {
                let into = tidy_path(opt(args, "into"));
                let target = if into.is_empty() { matching_project(&cfg, exported) } else { Some(into) };
                let Some(target) = target else {
                    skipped.push(exported["name"].clone());
                    continue;
                };
                let project = open(ctx, &cfg, &target)?;
                project.ensure(&cfg.settings)?;
                let before = history::snapshot(&project);
                let added = import.add_to(n, &project);
                // Also kept when the import stopped halfway: what was added can be undone.
                if cfg.settings.undo_limit >= 1.0 {
                    history::record(&project, "import_data", &before, cfg.settings.undo_limit as usize);
                }
                let added = added?;
                project.write_inbox()?;
                done.push(json!({ "name": folder_name(&target), "lists": added.lists, "lines": added.lines, "archived": added.archived, "journal": added.journal, "files": added.files }));
            }
            return Ok(Some(json!({ "projects": done, "skipped": skipped, "kept_settings": kept_settings, "config": config_value(&cfg, ctx) })));
        }
        "clean_archives" => {
            // At start and at exit: files kept "until TuringCheck closes" go away; the age rule applies to every project.
            let exit = settings.attachment_policy == "keep_session";
            let age = if settings.attachment_policy == "delete" { 0 } else { settings.archive_expire_secs() };
            let mut removed = 0;
            // The files deleted by an action were only put aside while it could be undone.
            for p in known_projects(&cfg) {
                let Ok(project) = open(ctx, &cfg, &p) else { continue };
                history::forget(&project);
                project.purge_trash();
                if (exit || age > 0) && project.base().join("archive").is_dir() {
                    removed += project.expire_files(age, exit).unwrap_or(0);
                }
            }
            return Ok(Some(json!({ "removed": removed })));
        }
        "get_session" => {
            // What the window was showing when it closed, to reopen at the same place.
            let text = fs::read_to_string(ctx.data_dir.join("session.json")).unwrap_or_default();
            return Ok(Some(serde_json::from_str::<Value>(&text).ok().filter(Value::is_object).unwrap_or_else(|| json!({}))));
        }
        "set_session" => {
            let session = args.get("session").filter(|s| s.is_object()).cloned().unwrap_or_else(|| json!({}));
            let text = session.to_string();
            if text.len() > 2_000_000 {
                return err("bad_argument", "Session too large");
            }
            write_atomic(&ctx.data_dir.join("session.json"), text.as_bytes()).map_err(|e| format!("config_write|{e}"))?;
            return Ok(Some(Value::Null));
        }
        _ => Ok(None),
    }
}
