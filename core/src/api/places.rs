//! Commands about the settings, the projects, the workspaces and the labels used everywhere.

use super::*;

/// Runs a command of this group; returns nothing when the command belongs to another group.
pub(super) fn run(ctx: &Ctx, cfg: &mut Config, settings: &Settings, cmd: &str, args: &Value) -> Res<Option<Value>> {
    match cmd {
        "get_config" => return Ok(Some(config_value(&cfg, ctx))),
        "refresh_places" => {
            // Reads the projects again: renamed and copied folders are followed, new ones prepared if asked.
            let before = cfg.project_ids.clone();
            let moved = identity::follow_projects(ctx, cfg);
            if !moved.is_empty() || before != cfg.project_ids {
                cfg.save(&ctx.data_dir)?;
            }
            for (_, to) in &moved {
                if let Ok(project) = open(ctx, cfg, to) {
                    let _ = project.write_inbox();
                }
            }
            let created = if settings.auto_instructions { identity::init_new_projects(ctx, cfg) } else { 0 };
            let mut out = config_value(cfg, ctx);
            out["moved"] = json!(moved);
            out["created"] = json!(created);
            return Ok(Some(out));
        }
        "set_settings" => {
            cfg.settings = Settings::from_value(args.get("settings").unwrap_or(&Value::Null));
            cfg.save(&ctx.data_dir)?;
            return Ok(Some(config_value(&cfg, ctx)));
        }
        "add_workspace" => {
            let path = tidy_path(arg(args, "path")?);
            if !Path::new(&path).is_dir() {
                return err("folder_missing", format!("Folder not found: {path}"));
            }
            if !cfg.workspaces.iter().any(|w| same_path(w, &path)) {
                cfg.workspaces.push(path);
                cfg.save(&ctx.data_dir)?;
            }
            return Ok(Some(config_value(&cfg, ctx)));
        }
        "remove_workspace" => {
            let path = tidy_path(arg(args, "path")?);
            cfg.workspaces.retain(|w| !same_path(w, &path));
            cfg.save(&ctx.data_dir)?;
            return Ok(Some(config_value(&cfg, ctx)));
        }
        "remove_project" => {
            for path in folders(args)? {
                cfg.projects.retain(|p| !same_path(p, &path));
                if same_path(&cfg.last_project, &path) {
                    cfg.last_project.clear();
                }
            }
            cfg.save(&ctx.data_dir)?;
            return Ok(Some(config_value(&cfg, ctx)));
        }
        "restore_projects" => {
            // Takes back a removal: the listed projects return, in the order given.
            let list = folders(args)?;
            cfg.projects.retain(|p| !list.iter().any(|l| same_path(l, p)));
            let others = std::mem::replace(&mut cfg.projects, list);
            cfg.projects.extend(others);
            cfg.save(&ctx.data_dir)?;
            return Ok(Some(config_value(&cfg, ctx)));
        }
        "hide_projects" => {
            let key = path_key(&tidy_path(arg(args, "workspace")?));
            let on = args.get("hidden").and_then(Value::as_bool).unwrap_or(true);
            let list = cfg.hidden.entry(key.clone()).or_default();
            for p in folders(args)?.iter().map(|p| path_key(p)) {
                list.retain(|x| *x != p);
                if on {
                    list.push(p);
                }
            }
            if list.is_empty() {
                // Nothing is hidden any more: the filter goes back to its normal state.
                cfg.hidden.remove(&key);
                cfg.show_hidden.retain(|w| *w != key);
            }
            cfg.save(&ctx.data_dir)?;
            return Ok(Some(config_value(&cfg, ctx)));
        }
        "show_hidden" => {
            let key = path_key(&tidy_path(arg(args, "path")?));
            cfg.show_hidden.retain(|w| *w != key);
            if args.get("on").and_then(Value::as_bool).unwrap_or(true) {
                cfg.show_hidden.push(key);
            }
            cfg.save(&ctx.data_dir)?;
            return Ok(Some(config_value(&cfg, ctx)));
        }
        "fold_workspace" => {
            // Folds or unfolds a workspace of the left column. The interface already shows it: nothing is read again.
            let key = path_key(&tidy_path(arg(args, "path")?));
            cfg.folded.retain(|w| *w != key);
            if args.get("on").and_then(Value::as_bool).unwrap_or(true) {
                cfg.folded.push(key);
            }
            cfg.save(&ctx.data_dir)?;
            return Ok(Some(json!(true)));
        }
        "set_place_tags" => {
            // Labels of projects and workspaces: `tags` replaces them, `add` and `remove` change them.
            let (add, remove) = (bulk::texts(args, "add"), bulk::texts(args, "remove"));
            for key in folders(args)?.iter().map(|p| path_key(p)) {
                let now = cfg.place_tags.remove(&key).unwrap_or_default();
                let next = if args.get("tags").is_some_and(Value::is_array) { clean_tags(&bulk::texts(args, "tags")) } else { bulk::changed_tags(&now, &add, &remove) };
                if !next.is_empty() {
                    cfg.place_tags.insert(key, next);
                }
            }
            cfg.save(&ctx.data_dir)?;
            return Ok(Some(config_value(&cfg, ctx)));
        }
        "tag_usage" => {
            // How many elements carry each label, in every known project.
            let mut counts = std::collections::BTreeMap::new();
            for p in known_projects(&cfg) {
                let Ok(project) = open(ctx, &cfg, &p) else { continue };
                if project.base().join("checklists").is_dir() {
                    bulk::count_tags(&project, &mut counts);
                }
            }
            for t in cfg.place_tags.values().flatten() {
                counts.entry(t.to_lowercase()).or_insert_with(|| (t.clone(), 0)).1 += 1;
            }
            return Ok(Some(counts.into_values().map(|(name, count)| json!({ "name": name, "count": count })).collect()));
        }
        "replace_tag" => {
            // Renames a label (or removes it when `to` is empty) in the catalogue and everywhere it is used.
            let from = arg(args, "from")?.to_string();
            let to = clean_tags(&[opt(args, "to").to_string()]).pop();
            let exists = to.as_ref().is_some_and(|t| cfg.settings.tag_catalog.iter().any(|d| d.name.to_lowercase() == t.to_lowercase() && d.name.to_lowercase() != from.to_lowercase()));
            match &to {
                Some(name) if !exists => cfg.settings.tag_catalog.iter_mut().filter(|d| d.name.to_lowercase() == from.to_lowercase()).for_each(|d| d.name = name.clone()),
                _ => cfg.settings.tag_catalog.retain(|d| d.name.to_lowercase() != from.to_lowercase()),
            }
            let places = cfg.place_tags.clone();
            for tags in cfg.place_tags.values_mut().filter(|l| l.iter().any(|t| t.to_lowercase() == from.to_lowercase())) {
                *tags = clean_tags(&tags.iter().filter_map(|t| if t.to_lowercase() == from.to_lowercase() { to.clone() } else { Some(t.clone()) }).collect::<Vec<_>>());
            }
            cfg.place_tags.retain(|_, l| !l.is_empty());
            let (mut changed, mut count) = (Vec::new(), 0);
            if !args.get("catalog_only").and_then(Value::as_bool).unwrap_or(false) {
                for p in known_projects(&cfg) {
                    let Ok(project) = open(ctx, &cfg, &p) else { continue };
                    if !project.base().join("checklists").is_dir() {
                        continue;
                    }
                    let before = history::snapshot(&project);
                    let n = bulk::replace_tag(&project, &from, to.as_deref())?;
                    if n > 0 {
                        count += n;
                        if settings.undo_limit >= 1.0 {
                            history::record(&project, "replace_tag", &before, settings.undo_limit as usize);
                        }
                        project.write_inbox()?;
                        changed.push(p);
                    }
                }
            } else {
                cfg.place_tags = places.clone();
            }
            cfg.save(&ctx.data_dir)?;
            // `before` lets the interface take the whole change back.
            return Ok(Some(json!({ "config": config_value(&cfg, ctx), "changed": changed, "count": count, "before": { "tag_catalog": settings.tag_catalog, "place_tags": places } })));
        }
        "restore_tags" => {
            // Takes back `replace_tag`: the catalogue, the labels of the folders, then each project it changed.
            let b = &args["before"];
            let mut v = json!(cfg.settings);
            v["tag_catalog"] = b["tag_catalog"].clone();
            cfg.settings = Settings::from_value(&v);
            if let Some(map) = b["place_tags"].as_object() {
                cfg.place_tags = map.iter().map(|(k, l)| (k.clone(), clean_tags(&bulk::texts(&json!({ "l": l }), "l")))).filter(|(_, l)| !l.is_empty()).collect();
            }
            cfg.save(&ctx.data_dir)?;
            for p in bulk::texts(args, "changed") {
                let project = open(ctx, &cfg, &p)?;
                if history::info(&project)["undo"] == "replace_tag" {
                    history::go(&project, false)?;
                    project.write_inbox()?;
                }
            }
            return Ok(Some(config_value(&cfg, ctx)));
        }
        "watch" => {
            // What the AI can change in every known project, for the notifications.
            let projects: Vec<Value> = watched_projects(&cfg)
                .iter()
                .filter_map(|p| {
                    let project = Project::new(p).ok()?;
                    if !project.base().join("checklists").is_dir() {
                        return None;
                    }
                    let (lists, _) = project.read_checklists();
                    let closed: Vec<Value> = project.archive().iter().filter(|e| e.reason == "ai_resolved").map(|e| json!({ "id": e.item.id, "text": e.item.text, "aside": is_aside(&e.category) })).collect();
                    Some(json!({ "path": p, "name": folder_name(p), "groups": groups(&lists, cfg.settings.checks_aside), "checklists": lists, "closed": closed }))
                })
                .collect();
            return Ok(Some(json!({ "projects": projects })));
        }
        "get_counts" => {
            // Lines waiting for the user in every known project, for the badges.
            let paths = known_projects(&cfg);
            let counted: Vec<String> = without_hidden(&cfg, paths.clone()).iter().map(|p| path_key(p)).collect();
            let mut out = serde_json::Map::new();
            let mut total = 0;
            for p in paths {
                if out.contains_key(&p) {
                    continue;
                }
                let Ok(project) = Project::new(&p) else { continue };
                if !project.base().join("checklists").is_dir() {
                    continue;
                }
                let (lists, _) = project.read_checklists();
                let todo = waiting_counted(&lists, cfg.settings.checks_aside, cfg.settings.checks_count);
                let failed = crate::store::for_ai(&lists);
                total += if counted.contains(&path_key(&p)) { todo } else { 0 };
                out.insert(p, json!({ "waiting": todo, "failed": failed }));
            }
            return Ok(Some(json!({ "projects": out, "total": total })));
        }
        _ => Ok(None),
    }
}
