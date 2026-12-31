//! Commands about a project, its checklists and their lines.

use super::*;

/// Moves or copies lines (`items`) or whole checklists (`lists`) to the project `to_path`. Lines go to the checklist
/// `to`, or to a new one (`new_title`). When two projects change, their two histories are tied together.
fn transfer(ctx: &Ctx, cfg: &Config, settings: &Settings, project: &Project, path: &str, args: &Value) -> Res<Value> {
    let place = tidy_path(arg(args, "to_path")?);
    let same = same_path(&place, path);
    let copy = args.get("copy").and_then(Value::as_bool).unwrap_or(false);
    let lists = bulk::texts(args, "lists");
    let lines: Vec<(String, String)> = args.get("items").and_then(Value::as_array).into_iter().flatten().filter_map(|t| Some((t["checklist"].as_str()?.to_string(), t["item"].as_str()?.to_string()))).collect();
    if lists.is_empty() == lines.is_empty() || lists.len() + lines.len() > bulk::MAX_TARGETS {
        return err("bad_argument", "Nothing is selected, or too many elements");
    }
    let other = open(ctx, cfg, &place)?;
    let limit = settings.undo_limit as usize;
    let before = (!same && limit > 0).then(|| history::snapshot(&other));
    if !same {
        other.ensure(settings)?;
    }
    let route = Route { to: if same { project } else { &other }, same, copy };
    let sent = if lists.is_empty() {
        let title = opt(args, "new_title").trim();
        let made = if title.is_empty() { None } else { Some(route.to.create_checklist(title, "", "simple", "user")?.id) };
        let out = project.send_lines(&route, &lines, made.as_deref().unwrap_or(opt(args, "to")));
        if let (Err(_), Some(id)) = (&out, &made) {
            let _ = route.to.delete_checklist(id);
        }
        out
    } else {
        project.send_lists(&route, &lists, opt(args, "suffix"))
    };
    let mut mark = String::new();
    if !same {
        // Also after a failure halfway: what was written there can be undone.
        if let Some(before) = before {
            history::record(&other, "transfer", &before, limit);
            if !copy && sent.is_ok() {
                mark = new_id();
                history::tie(&other, "transfer", path, &mark);
            }
        }
        other.write_inbox()?;
    }
    let sent = sent?;
    Ok(json!({ "done": sent.done, "skipped": sent.skipped, "checklist": sent.checklist, "to_path": place, "mark": mark }))
}

/// Runs a command of this group; returns nothing when the command belongs to another group.
pub(super) fn run(job: &mut Job) -> Res<Option<Out>> {
    let Job { ctx, cfg, settings, project, path, cmd, args } = job;
    let (ctx, settings, path, cmd, args): (&Ctx, &Settings, &str, &str, &Value) = (ctx, settings, path, cmd, args);
    let (cl, item) = (opt(args, "checklist"), opt(args, "item"));
    let mut result = Value::Null;
    match cmd {
        "undo" | "redo" => {
            let redo = cmd == "redo";
            result = match history::twin(&project, redo) {
                None => history::go(&project, redo)?,
                Some((place, mark)) => {
                    let other = open(ctx, cfg, &place).ok();
                    let done = history::go_both(&project, other.as_ref(), &mark, redo)?;
                    if let Some(other) = other {
                        other.write_inbox()?;
                    }
                    done
                }
            };
        }
        "list_names" => {
            // Only reads: a project that never used TuringCheck gets no file because its checklists were listed.
            let lists: Vec<Value> = project.read_checklists().0.iter().map(|c| json!({ "id": c.id, "title": c.title, "lines": c.items.len() })).collect();
            return Ok(Some(Out::Plain(json!(lists))));
        }
        "transfer" => result = transfer(ctx, cfg, &settings, &project, path, args)?,
        "mark_all" => result = bulk::mark_all(&project, opt(args, "what"), &settings)?,
        "pin_section" => project.pin_section(cl, arg(args, "section")?, args.get("pinned").and_then(Value::as_bool).unwrap_or(true))?,
        "move_section" => project.move_section(cl, arg(args, "section")?, arg(args, "to")?, opt(args, "before"))?,
        "open_project" => {
            let root = Path::new(&path);
            // A folder that only holds projects is offered as a workspace; the interface can insist.
            let forced = args.get("force").and_then(Value::as_bool).unwrap_or(false);
            if !forced && !is_project_dir(root) {
                let inside = scan_workspace(root, settings.workspace_scan_depth as usize).len();
                if inside >= 2 {
                    return err("holds_projects", format!("{inside} projects found in this folder: open it as a workspace"));
                }
            }
            project.ensure(&settings)?;
            let archived = project.sweep(&settings)?;
            let asked = settings.pointer_mode != "ask"
                || cfg.pointer_choice.contains_key(&path_key(&path))
                || instructions::targets(&settings).iter().any(|t| instructions::has_pointer(&project.root().join(t.0)));
            result = json!({ "archived": archived, "ask_pointers": !asked });
            // A background refresh never writes the configuration.
            if args.get("remember").and_then(Value::as_bool).unwrap_or(false) {
                let listed = cfg.projects.iter().any(|p| same_path(p, &path));
                let add = !listed && !cfg.workspaces.iter().any(|w| workspace_holds(w, path, settings.workspace_scan_depth as usize));
                if add {
                    cfg.projects.push(path.to_string());
                }
                if add || cfg.last_project != path {
                    cfg.last_project = path.to_string();
                    cfg.save(&ctx.data_dir)?;
                }
            }
        }
        "create_checklist" => {
            let id = project.create_checklist(arg(args, "title")?, opt(args, "context"), opt(args, "mode"), "user")?.id;
            if !opt(args, "category").trim().is_empty() {
                project.set_category(&id, opt(args, "category"))?;
            }
            result = json!(id);
        }
        "set_category" => project.set_category(cl, opt(args, "category"))?,
        "close_talk" => result = json!({ "archived": project.close_talk(cl, item, &settings)? }),
        "update_checklist" => {
            let origin = if args.get("version").is_some() || args.get("branch").is_some() { Some((opt(args, "version"), opt(args, "branch"))) } else { None };
            // How many validated lines came back as approved ideas (a checklist turned into a list of ideas).
            result = json!({ "revived": project.update_checklist(cl, arg(args, "title")?, opt(args, "context"), opt(args, "mode"), origin)? });
        },
        "delete_checklist" => project.delete_checklist(cl)?,
        "set_pinned" => project.set_pinned(cl, args.get("pinned").and_then(Value::as_bool).unwrap_or(false))?,
        "archive_checklist" => result = json!({ "archived": project.archive_checklist(cl, &settings)?.len() }),
        "set_section" => project.set_section(cl, item, opt(args, "section"))?,
        "set_zone" => project.set_zone(cl, item, opt(args, "zone"))?,
        "zones" => result = project.zones_view(),
        "place_item" => project.place_item(cl, item, arg(args, "to")?, opt(args, "before"), args.get("section").and_then(Value::as_str))?,
        "reorder_checklists" => {
            let ids: Vec<String> = args.get("ids").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect()).unwrap_or_default();
            project.reorder_checklists(&ids, args.get("category").and_then(Value::as_str).map(|name| (cl, name)))?;
        }
        "move_item" => {
            // To an existing checklist (`to`), or to a new one made for it (`new_title`).
            let title = opt(args, "new_title");
            let to = if title.trim().is_empty() { arg(args, "to")?.to_string() } else { project.create_checklist(title, "", "simple", "user")?.id };
            project.move_item(cl, item, &to)?;
            result = json!({ "checklist": to });
        }
        "add_item" => {
            let id = project.add_item(cl, arg(args, "text")?, opt(args, "steps"), opt(args, "expected"))?.id;
            if !opt(args, "section").trim().is_empty() {
                project.set_section(cl, &id, opt(args, "section"))?;
            }
            result = json!(id);
        }
        "update_item" => project.update_item(cl, item, arg(args, "text")?, opt(args, "steps"), opt(args, "expected"))?,
        "delete_item" => project.delete_item(cl, item)?,
        "set_status" => {
            let status = bulk::status_of(arg(args, "status")?)?;
            result = json!({ "archived": project.set_status(cl, item, status, &settings)? });
        }
        "set_pointer_choice" => {
            let allow = args.get("allow").and_then(Value::as_bool).unwrap_or(false);
            cfg.pointer_choice.insert(path_key(&path), allow);
            cfg.save(&ctx.data_dir)?;
            **project = open(ctx, cfg, path)?;
            project.ensure(&settings)?;
        }
        "set_guide" => {
            // An empty style gives the project back to the general setting.
            let style = opt(args, "style");
            if style.is_empty() {
                cfg.guide_choice.remove(&path_key(&path));
            } else if ["full", "light"].contains(&style) {
                cfg.guide_choice.insert(path_key(&path), style.to_string());
            } else {
                return err("bad_argument", "Unknown guide");
            }
            cfg.save(&ctx.data_dir)?;
            **project = open(ctx, cfg, path)?;
            project.ensure(&settings)?;
        }
        "set_inbox" => {
            // An empty style gives the project back to the general setting; the list is written again at the end of the command.
            let style = opt(args, "style");
            if style.is_empty() {
                cfg.inbox_choice.remove(&path_key(&path));
            } else if crate::store::is_inbox(style) {
                cfg.inbox_choice.insert(path_key(&path), style.to_string());
            } else {
                return err("bad_argument", "Unknown list");
            }
            cfg.save(&ctx.data_dir)?;
            **project = open(ctx, cfg, path)?;
        }
        "set_inbox_custom" => {
            // Saves the custom list of the project, or the general one, which this project then follows.
            let options = crate::store::InboxOptions::from_value(&args["options"]);
            let key = path_key(&path);
            if args.get("general").and_then(Value::as_bool).unwrap_or(false) {
                cfg.settings.inbox_custom = options;
                cfg.settings.inbox_style = "custom".into();
                cfg.inbox_custom.remove(&key);
                cfg.inbox_choice.remove(&key);
            } else {
                cfg.inbox_custom.insert(key.clone(), options);
                cfg.inbox_choice.insert(key, "custom".into());
            }
            cfg.save(&ctx.data_dir)?;
            **project = open(ctx, cfg, path)?;
        }
        "set_severity" => project.set_severity(cl, item, opt(args, "severity"))?,
        "set_tags" => bulk::set_tags(&project, args, args)?,
        "batch" => result = bulk::run(&project, args, &settings, "user")?,
        "ignore_item" => result = json!({ "archived": project.ignore_item(cl, item, &settings)? }),
        "abandon_item" => result = json!({ "archived": project.abandon_item(cl, item, &settings)? }),
        "ack_highlight" => project.ack_highlight(cl, item, args.get("read").and_then(Value::as_bool).unwrap_or(true))?,
        "mark_seen" => {
            let items: Option<Vec<String>> = args.get("items").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect());
            result = json!(project.mark_seen(cl, items.as_deref())?);
        }
        _ => return Ok(None),
    }
    Ok(Some(Out::State(result)))
}
