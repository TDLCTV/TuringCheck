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

/// Takes the settings of an export file; the models and the folders are added to the ones already there.
pub(super) fn take_settings(ctx: &Ctx, cfg: &mut Config, v: &Value) -> Res<()> {
    cfg.settings = Settings::from_value(&v["settings"]);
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
    Ok(())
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
