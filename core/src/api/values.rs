//! What the engine sends to the interface, and the settings that travel in an export.

use super::*;

/// Returns the path of the MCP server shipped next to the executable, or an empty text when it is absent.
pub(super) fn mcp_path() -> String {
    let name = if cfg!(windows) { "turingcheck-mcp.exe" } else { "turingcheck-mcp" };
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join(name))).filter(|p| p.is_file()).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Lists the checklist models saved next to the software.
pub(super) fn templates(ctx: &Ctx) -> Vec<Value> {
    let mut out: Vec<Value> = fs::read_dir(ctx.data_dir.join("templates"))
        .map(|d| d.flatten().collect::<Vec<_>>())
        .unwrap_or_default()
        .iter()
        .filter_map(|e| {
            let id = e.file_name().to_string_lossy().strip_suffix(".json")?.to_string();
            let v: Value = serde_json::from_str(&fs::read_to_string(e.path()).ok()?).ok()?;
            Some(json!({ "id": id, "title": v["title"], "mode": v["mode"], "lines": v["items"].as_array().map(Vec::len).unwrap_or(0) }))
        })
        .collect();
    out.sort_by(|a, b| a["title"].as_str().cmp(&b["title"].as_str()));
    out
}

/// Returns the configuration as shown by the interface.
pub(super) fn config_value(cfg: &Config, ctx: &Ctx) -> Value {
    let depth = cfg.settings.workspace_scan_depth as usize;
    let tags = |path: &str| cfg.place_tags.get(&path_key(path)).cloned().unwrap_or_default();
    json!({
        "update_kind": update::kind(),
        "version": update::CURRENT,
        "platform": std::env::consts::OS,
        "data_dir": ctx.data_dir.to_string_lossy(),
        "data_kind": location::kind_of(&ctx.data_dir),
        "data_beside": location::beside_dir().map(|d| d.to_string_lossy().to_string()),
        "data_user": location::user_dir().map(|d| d.to_string_lossy().to_string()),
        "mcp_path": mcp_path(),
        "templates": templates(ctx),
        "settings": cfg.settings,
        "defaults": Settings::default(),
        "bounds": Settings::bounds(),
        "projects": cfg.projects.iter().map(|p| json!({ "tags": tags(p), "path": p, "name": folder_name(p), "exists": Path::new(p).is_dir(), "initialized": true, "linked": instructions::is_linked(Path::new(p)) })).collect::<Vec<_>>(),
        "workspaces": cfg.workspaces.iter().map(|w| json!({
            "path": w, "name": folder_name(w), "exists": Path::new(w).is_dir(),
            "tags": tags(w),
            "show_hidden": cfg.show_hidden.contains(&path_key(w)),
            "folded": cfg.folded.contains(&path_key(w)),
            "projects": scan_workspace(Path::new(w), depth).into_iter().map(|mut p| {
                let path = p["path"].as_str().unwrap_or("").to_string();
                p["hidden"] = json!(cfg.is_hidden(w, &path));
                p["tags"] = json!(tags(&path));
                p
            }).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "last_project": cfg.last_project,
        "low_power": cfg.settings.performance == "light" || (cfg.settings.performance == "auto" && cfg!(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))),
    })
}

/// Returns the settings, the models and the lists of projects, for an export file.
pub(super) fn portable_settings(ctx: &Ctx, cfg: &Config) -> Value {
    let models: serde_json::Map<String, Value> = templates(ctx)
        .iter()
        .filter_map(|m| {
            let id = m["id"].as_str()?;
            let text = fs::read_to_string(ctx.data_dir.join("templates").join(format!("{id}.json"))).ok()?;
            Some((id.to_string(), serde_json::from_str(&text).ok()?))
        })
        .collect();
    json!({ "settings": cfg.settings, "templates": models, "projects": cfg.projects, "workspaces": cfg.workspaces })
}

/// Keeps as they are the settings a file must never decide: what is written for the assistants (rules of the user, rules
/// of the labels), where the files are kept, and any choice that would delete more, write in more files or use the
/// network. Returns the names of the settings of the file that were left out.
fn guard_settings(new: &mut Settings, old: &Settings) -> Vec<&'static str> {
    let mut kept: Vec<&'static str> = Vec::new();
    let mut keep = |name: &'static str, refused: bool| {
        if refused {
            kept.push(name);
        }
        refused
    };
    if keep("custom_instructions", new.custom_instructions != old.custom_instructions) {
        new.custom_instructions = old.custom_instructions.clone();
    }
    let mut rules_changed = false;
    for tag in &mut new.tag_catalog {
        let mine = old.tag_catalog.iter().find(|t| t.name.to_lowercase() == tag.name.to_lowercase());
        let (rule, on, ask) = mine.map(|t| (t.rule.clone(), t.rule_on, t.rule_ask)).unwrap_or_default();
        rules_changed |= (&tag.rule, tag.rule_on, tag.rule_ask) != (&rule, on, ask);
        (tag.rule, tag.rule_on, tag.rule_ask) = (rule, on, ask);
    }
    keep("tag_catalog.rule", rules_changed);
    if keep("files_location", new.files_location != old.files_location) {
        new.files_location = old.files_location.clone();
    }
    if keep("pointer_mode", new.pointer_mode == "auto" && old.pointer_mode != "auto") {
        new.pointer_mode = old.pointer_mode.clone();
    }
    for (name, new_on, old_on) in [
        ("instruction_claude_md", &mut new.instruction_claude_md, old.instruction_claude_md),
        ("instruction_agents_md", &mut new.instruction_agents_md, old.instruction_agents_md),
        ("instruction_gemini_md", &mut new.instruction_gemini_md, old.instruction_gemini_md),
        ("instruction_copilot", &mut new.instruction_copilot, old.instruction_copilot),
        ("instruction_cursor", &mut new.instruction_cursor, old.instruction_cursor),
        ("auto_instructions", &mut new.auto_instructions, old.auto_instructions),
        ("remove_empty_checklists", &mut new.remove_empty_checklists, old.remove_empty_checklists),
        ("module_update", &mut new.module_update, old.module_update),
    ] {
        if keep(name, *new_on && !old_on) {
            *new_on = false;
        }
    }
    if !new.module_update {
        new.update_asked = old.update_asked;
    }
    // From the choice that keeps the most to the one that deletes the most.
    let deletes = |policy: &str| ["keep_all", "keep_limited", "keep_session", "delete"].iter().position(|p| *p == policy).unwrap_or(0);
    if keep("attachment_policy", deletes(&new.attachment_policy) > deletes(&old.attachment_policy)) {
        new.attachment_policy = old.attachment_policy.clone();
    }
    if keep("keep_limit_value", new.keep_limit_bytes() < old.keep_limit_bytes()) {
        (new.keep_limit_value, new.keep_limit_unit) = (old.keep_limit_value, old.keep_limit_unit.clone());
    }
    let (soon, now) = (new.archive_expire_secs(), old.archive_expire_secs());
    if keep("archive_expire_value", soon > 0 && (now == 0 || soon < now)) {
        (new.archive_expire_value, new.archive_expire_unit) = (old.archive_expire_value, old.archive_expire_unit.clone());
    }
    kept
}

/// Takes the settings of an export file, except those a file must never decide (`guard_settings`), whose names are
/// returned; the models and the folders are added to the ones already there.
pub(super) fn take_settings(ctx: &Ctx, cfg: &mut Config, v: &Value) -> Res<Vec<&'static str>> {
    let mut settings = Settings::from_value(&v["settings"]);
    let kept = guard_settings(&mut settings, &cfg.settings);
    cfg.settings = settings;
    for (key, list) in [("projects", &mut cfg.projects), ("workspaces", &mut cfg.workspaces)] {
        for path in v[key].as_array().map(Vec::as_slice).unwrap_or(&[]).iter().filter_map(Value::as_str) {
            // A folder of another computer that does not exist here is left out.
            if Path::new(path).is_dir() && !list.iter().any(|p| same_path(p, path)) {
                list.push(path.to_string());
            }
        }
    }
    cfg.save(&ctx.data_dir)?;
    for (id, model) in v["templates"].as_object().into_iter().flatten().filter(|(id, _)| is_safe_id(id)) {
        let file = ctx.data_dir.join("templates").join(format!("{id}.json"));
        if !file.exists() {
            write_atomic(&file, format!("{model:#}").as_bytes()).map_err(|e| format!("template_write|{e}"))?;
        }
    }
    Ok(kept)
}

/// Finds the known project an exported one goes to: the same folder, or the only project of that name.
pub(super) fn matching_project(cfg: &Config, exported: &Value) -> Option<String> {
    let known = known_projects(cfg);
    let path = exported["path"].as_str().unwrap_or("");
    if let Some(p) = known.iter().find(|p| same_path(p, path)) {
        return Some(p.clone());
    }
    let name = exported["name"].as_str().unwrap_or("").to_lowercase();
    let mut same = known.iter().filter(|p| folder_name(p).to_lowercase() == name);
    same.next().filter(|_| same.next().is_none()).cloned()
}

/// Lists the lines of a project that carry a label (every labelled line when `tag` is empty), for the assistants.
pub(super) fn tagged_lines(project: &Project, tag: &str) -> Vec<Value> {
    let wanted = |tags: &[String]| if tag.is_empty() { !tags.is_empty() } else { tags.iter().any(|t| t.to_lowercase() == tag.to_lowercase()) };
    let mut out = Vec::new();
    for c in &project.load_checklists().0 {
        if wanted(&c.tags) {
            out.push(json!({ "checklist": c.id, "title": c.title, "tags": c.tags }));
        }
        for it in c.items.iter().filter(|i| wanted(&i.tags)) {
            out.push(json!({ "checklist": c.id, "item": it.id, "text": it.text, "status": it.status, "section": it.section, "tags": it.tags }));
        }
    }
    out
}
