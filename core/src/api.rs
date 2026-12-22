//! Single entry point used by the window and by the test server: one command name, JSON in, JSON out.

use crate::model::{ClipContent, Status};
use crate::settings::{Config, Settings};
use crate::store::{name_taken, waiting, Project, DIR, MARKERS, HIDDEN_DIR, LEGACY_DIRS};
use crate::util::{is_safe_id, path_key, slugify, stable_hash, write_atomic};
use base64::Engine;
use crate::{backup, clip, err, history, instructions, location, Res};
pub use crate::location::default_data_dir;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Serialises every command: two commands never touch the files at the same time.
static LOCK: Mutex<()> = Mutex::new(());

/// Where the software keeps its own configuration.
pub struct Ctx {
    pub data_dir: PathBuf,
}

/// Builds the message to paste in a chat assistant that cannot read the files (ChatGPT in a browser, for example).
fn chat_prompt(waiting: &str, french: bool) -> String {
    let intro = if french {
        "Tu m'aides à développer un logiciel. J'utilise TuringCheck pour les vérifications qu'un humain doit faire à la main.\nTu ne peux pas lire mes fichiers : je te colle ci-dessous ce qui t'attend, et je collerai ta réponse dans TuringCheck.\n\nCe que j'attends de toi :\n1. Pour chaque ligne en attente, lis mes notes, corrige ou réponds, puis donne une réponse dans `answers` (`close: true` quand tu penses que c'est réglé).\n2. Après une modification que je dois vérifier moi-même, propose des vérifications précises et observables dans `new_checklists`.\n3. Si une note parle d'une capture ou d'un fichier, demande-moi de te l'envoyer ici.\n\nTermine TOUJOURS ta réponse par un seul bloc de code JSON à ce format exact (listes vides si rien) :"
    } else {
        "You are helping me build software. I use TuringCheck for the checks a human must do by hand.\nYou cannot read my files: below is what is waiting for you, and I will paste your answer back into TuringCheck.\n\nWhat I expect from you:\n1. For each waiting line, read my notes, fix or answer, then give an answer in `answers` (`close: true` when you think it is dealt with).\n2. After a change I must check myself, propose precise, observable checks in `new_checklists`.\n3. If a note mentions a screenshot or a file, ask me to send it here.\n\nALWAYS end your answer with one JSON code block in this exact format (empty lists if nothing):"
    };
    let format = "```json\n{\n  \"turingcheck\": 1,\n  \"answers\": [\n    { \"checklist\": \"<checklist id>\", \"line\": \"<line id>\", \"note\": \"what you did or answer\", \"close\": true }\n  ],\n  \"new_checklists\": [\n    { \"title\": \"...\", \"context\": \"...\", \"items\": [ { \"text\": \"what to verify\", \"steps\": \"how to test\", \"expected\": \"what must be seen\" } ] }\n  ]\n}\n```";
    let ids = if french {
        "L'identifiant d'une checklist est le nom de son fichier sans `.json` ; celui d'une ligne est le code entre accents graves au début de la ligne. Pour ajouter des lignes à une checklist existante, mets son identifiant dans `\"checklist\"` à la place de `\"title\"`."
    } else {
        "The id of a checklist is its file name without `.json`; the id of a line is the code between backticks at the start of the line. To add lines to an existing checklist, put its id in `\"checklist\"` instead of `\"title\"`."
    };
    format!("{intro}\n\n{format}\n\n{ids}\n\n---\n\n{}", waiting.trim())
}

/// Applies the answer of a chat assistant pasted by the user: notes, closed lines and new checklists.
/// Each entry is applied on its own, so one wrong id does not lose the rest.
fn chat_import(ctx: &Ctx, args: &Value) -> Res<Value> {
    let text = arg(args, "text")?;
    let path = arg(args, "path")?;
    // The answer is the first JSON object that carries the "turingcheck" key; the text around it is ignored.
    let found = text.match_indices('{').find_map(|(start, _)| {
        let value = serde_json::Deserializer::from_str(&text[start..]).into_iter::<Value>().next()?.ok()?;
        (value.get("turingcheck").is_some() || value.get("checkdeck").is_some()).then_some(value)
    });
    let Some(data) = found else { return err("chat_no_json", "No TuringCheck answer block was found in this text") };
    let list = |key: &str| data.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
    let (mut notes, mut closed, mut checklists, mut lines) = (0, 0, 0, 0);
    let mut errors: Vec<String> = Vec::new();
    for a in list("answers") {
        let target = json!({ "path": path, "checklist": a["checklist"], "item": a["line"], "text": a["note"].as_str().unwrap_or("") });
        let close = a["close"].as_bool().unwrap_or(false);
        if !close && target["text"].as_str().unwrap_or("").trim().is_empty() {
            continue;
        }
        match dispatch(ctx, if close { "ai_close" } else { "ai_note" }, &target) {
            Ok(_) if close => closed += 1,
            Ok(_) => notes += 1,
            Err(e) => errors.push(format!("{}: {}", a["line"].as_str().unwrap_or("?"), e.split('|').nth(1).unwrap_or(&e))),
        }
    }
    for c in list("new_checklists") {
        let existing = c["checklist"].as_str().unwrap_or("").trim().to_string();
        let mut call = json!({ "path": path, "items": c["items"], "title": c["title"], "context": c["context"].as_str().unwrap_or("") });
        if !existing.is_empty() {
            call["checklist"] = json!(existing);
        }
        match dispatch(ctx, if existing.is_empty() { "ai_add_checklist" } else { "ai_add_lines" }, &call) {
            Ok(out) => {
                checklists += usize::from(existing.is_empty());
                lines += out["result"]["lines"].as_array().map(Vec::len).unwrap_or(0);
            }
            Err(e) => errors.push(format!("{}: {}", c["title"].as_str().unwrap_or(&existing), e.split('|').nth(1).unwrap_or(&e))),
        }
    }
    Ok(json!({ "notes": notes, "closed": closed, "checklists": checklists, "lines": lines, "errors": errors }))
}

/// Returns the path of the MCP server shipped next to the executable, or an empty text when it is absent.
fn mcp_path() -> String {
    let name = if cfg!(windows) { "turingcheck-mcp.exe" } else { "turingcheck-mcp" };
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join(name))).filter(|p| p.is_file()).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Reads a required text argument.
fn arg<'a>(args: &'a Value, key: &str) -> Res<&'a str> {
    match args.get(key).and_then(Value::as_str) {
        Some(s) => Ok(s),
        None => err("bad_argument", format!("Missing argument: {key}")),
    }
}

/// Reads an optional text argument, empty when absent.
fn opt<'a>(args: &'a Value, key: &str) -> &'a str {
    args.get(key).and_then(Value::as_str).unwrap_or("")
}

/// Removes trailing separators so the same folder is always written the same way.
fn tidy_path(path: &str) -> String {
    let t = path.trim().trim_matches('"');
    let cut = t.trim_end_matches(['\\', '/']);
    if cut.len() <= 2 { t.to_string() } else { cut.to_string() }
}

/// Returns true when two paths name the same folder (case is ignored, as on Windows).
fn same_path(a: &str, b: &str) -> bool {
    a.replace('/', "\\").eq_ignore_ascii_case(&b.replace('/', "\\"))
}

/// Returns the last part of a path, for display.
fn folder_name(path: &str) -> String {
    Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| path.to_string())
}

/// Returns true when a folder is a project: it has a usual project file, or TuringCheck data.
/// A sub-folder that is merely *named* `turingcheck` (a project of that name) does not count.
fn is_project_dir(dir: &Path) -> bool {
    MARKERS.iter().any(|m| dir.join(m).exists()) || has_data(dir)
}

/// Returns true when a folder holds TuringCheck data (and not a project that happens to be named `turingcheck`).
fn has_data(dir: &Path) -> bool {
    let data = dir.join(DIR);
    (data.join("checklists").is_dir() && !name_taken(&data))
        || LEGACY_DIRS.iter().chain([&HIDDEN_DIR]).any(|n| dir.join(n).join("checklists").is_dir() && !name_taken(&dir.join(n)))
}

/// Lists the project folders found below a workspace folder.
pub fn scan_workspace(root: &Path, depth: usize) -> Vec<Value> {
    const SKIP: [&str; 6] = ["node_modules", "target", "dist", "build", "vendor", "release"];
    /// Walks one level of folders and collects the projects.
    fn walk(dir: &Path, left: usize, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        let mut dirs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        dirs.sort();
        for d in dirs {
            let name = d.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if name.starts_with('.') || name.starts_with('_') || SKIP.contains(&name.as_str()) || out.len() >= 500 {
                continue;
            }
            if is_project_dir(&d) {
                out.push(d);
            } else if left > 1 {
                walk(&d, left - 1, out);
            }
        }
    }
    let mut found = Vec::new();
    walk(root, depth.max(1), &mut found);
    found
        .iter()
        .map(|p| {
            let path = p.to_string_lossy().to_string();
            json!({ "name": folder_name(&path), "path": path, "initialized": has_data(p), "linked": instructions::is_linked(p) })
        })
        .collect()
}

/// Lists the projects of the sidebar and the initialized projects of the workspaces.
fn known_projects(cfg: &Config) -> Vec<String> {
    let depth = cfg.settings.workspace_scan_depth as usize;
    let mut paths = cfg.projects.clone();
    for w in &cfg.workspaces {
        paths.extend(scan_workspace(Path::new(w), depth).iter().filter(|p| p["initialized"] == true).filter_map(|p| p["path"].as_str().map(String::from)));
    }
    let mut seen = std::collections::HashSet::new();
    paths.retain(|p| seen.insert(path_key(p)));
    paths
}

/// Opens a project with the storage place of its embedded files and the answer given about the pointers.
pub fn open(ctx: &Ctx, cfg: &Config, path: &str) -> Res<Project> {
    let mut p = Project::new(path)?;
    let key = format!("{}-{}", slugify(&folder_name(path)), stable_hash(&path_key(path)));
    let inside = p.base();
    let app = ctx.data_dir.join("files").join(&key);
    let appdata = std::env::var("APPDATA").map(PathBuf::from).unwrap_or_else(|_| ctx.data_dir.clone()).join("TuringCheck").join("files").join(&key);
    let temp = std::env::temp_dir().join("TuringCheck").join("files").join(&key);
    // Where the files were kept under the former name: they are brought back like after a change of setting.
    let former = [std::env::var("APPDATA").map(PathBuf::from).unwrap_or_else(|_| ctx.data_dir.clone()), std::env::temp_dir()].map(|d| d.join("Checkdeck").join("files").join(&key));
    p.files = match cfg.settings.files_location.as_str() {
        "project" => inside.clone(),
        "appdata" => appdata.clone(),
        "temp" => temp.clone(),
        _ => app.clone(),
    };
    p.other_files = vec![inside, app, appdata, temp];
    p.other_files.extend(former);
    p.pointers = match cfg.settings.pointer_mode.as_str() {
        "auto" => Some(true),
        "never" => Some(false),
        _ => cfg.pointer_choice.get(&path_key(path)).copied(),
    };
    Ok(p)
}

/// Lists the checklist models saved next to the software.
fn templates(ctx: &Ctx) -> Vec<Value> {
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
fn config_value(cfg: &Config, ctx: &Ctx) -> Value {
    let depth = cfg.settings.workspace_scan_depth as usize;
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "data_dir": ctx.data_dir.to_string_lossy(),
        "data_kind": location::kind_of(&ctx.data_dir),
        "data_beside": location::beside_dir().map(|d| d.to_string_lossy().to_string()),
        "data_user": location::user_dir().map(|d| d.to_string_lossy().to_string()),
        "mcp_path": mcp_path(),
        "templates": templates(ctx),
        "settings": cfg.settings,
        "defaults": Settings::default(),
        "bounds": Settings::bounds(),
        "projects": cfg.projects.iter().map(|p| json!({ "path": p, "name": folder_name(p), "exists": Path::new(p).is_dir(), "initialized": true, "linked": instructions::is_linked(Path::new(p)) })).collect::<Vec<_>>(),
        "workspaces": cfg.workspaces.iter().map(|w| json!({
            "path": w, "name": folder_name(w), "exists": Path::new(w).is_dir(),
            "projects": scan_workspace(Path::new(w), depth),
        })).collect::<Vec<_>>(),
        "last_project": cfg.last_project,
    })
}

/// Returns the settings, the models and the lists of projects, for an export file.
fn portable_settings(ctx: &Ctx, cfg: &Config) -> Value {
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
fn take_settings(ctx: &Ctx, cfg: &mut Config, v: &Value) -> Res<()> {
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
fn matching_project(cfg: &Config, exported: &Value) -> Option<String> {
    let known = known_projects(cfg);
    let path = exported["path"].as_str().unwrap_or("");
    if let Some(p) = known.iter().find(|p| same_path(p, path)) {
        return Some(p.clone());
    }
    let name = exported["name"].as_str().unwrap_or("").to_lowercase();
    let mut same = known.iter().filter(|p| folder_name(p).to_lowercase() == name);
    same.next().filter(|_| same.next().is_none()).cloned()
}

/// Runs one command and returns its JSON result.
pub fn dispatch(ctx: &Ctx, cmd: &str, args: &Value) -> Res<Value> {
    if cmd == "chat_import" {
        return chat_import(ctx, args);
    }
    let _guard = LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let mut cfg = Config::load(&ctx.data_dir);
    let settings = cfg.settings.clone();
    crate::util::set_git_module(settings.module_git);

    // Commands about the software itself.
    match cmd {
        "get_config" => return Ok(config_value(&cfg, ctx)),
        "set_settings" => {
            cfg.settings = Settings::from_value(args.get("settings").unwrap_or(&Value::Null));
            cfg.save(&ctx.data_dir)?;
            return Ok(config_value(&cfg, ctx));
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
            return Ok(config_value(&cfg, ctx));
        }
        "remove_workspace" => {
            let path = tidy_path(arg(args, "path")?);
            cfg.workspaces.retain(|w| !same_path(w, &path));
            cfg.save(&ctx.data_dir)?;
            return Ok(config_value(&cfg, ctx));
        }
        "remove_project" => {
            let path = tidy_path(arg(args, "path")?);
            cfg.projects.retain(|p| !same_path(p, &path));
            if same_path(&cfg.last_project, &path) {
                cfg.last_project.clear();
            }
            cfg.save(&ctx.data_dir)?;
            return Ok(config_value(&cfg, ctx));
        }
        "delete_template" => {
            let id = arg(args, "template")?;
            if is_safe_id(id) {
                let _ = fs::remove_file(ctx.data_dir.join("templates").join(format!("{id}.json")));
            }
            return Ok(config_value(&cfg, ctx));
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
            return Ok(json!({ "data_dir": dir.to_string_lossy() }));
        }
        "export_data" => {
            let flag = |key: &str| args.get(key).and_then(Value::as_bool).unwrap_or(false);
            let paths = if opt(args, "scope") == "project" { vec![tidy_path(arg(args, "path")?)] } else { known_projects(&cfg) };
            let projects: Vec<Project> = paths.iter().filter_map(|p| open(ctx, &cfg, p).ok()).filter(|p| p.base().join("checklists").is_dir()).collect();
            let mut file = PathBuf::from(arg(args, "file")?.trim().trim_matches('"'));
            if file.extension().and_then(|e| e.to_str()).map(|e| !e.eq_ignore_ascii_case("zip")).unwrap_or(true) {
                file = PathBuf::from(format!("{}.zip", file.display()));
            }
            let extra = if flag("settings") { portable_settings(ctx, &cfg) } else { Value::Null };
            backup::export(&projects, &file, flag("files"), &extra)?;
            let size = fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
            return Ok(json!({ "file": file.to_string_lossy(), "projects": projects.len(), "bytes": size }));
        }
        "import_info" => {
            let mut info = backup::Import::open(arg(args, "file")?)?.manifest;
            for p in info["projects"].as_array_mut().into_iter().flatten() {
                p["target"] = json!(matching_project(&cfg, p));
            }
            return Ok(info);
        }
        "import_data" => {
            // Into the project `into`, or each exported project into the known one it matches.
            let mut import = backup::Import::open(arg(args, "file")?)?;
            if args.get("settings").and_then(Value::as_bool).unwrap_or(false) {
                let v = import.settings();
                if v.is_object() {
                    take_settings(ctx, &mut cfg, &v)?;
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
            return Ok(json!({ "projects": done, "skipped": skipped, "config": config_value(&cfg, ctx) }));
        }
        "watch" => {
            // What the AI can change in every known project, for the notifications.
            let projects: Vec<Value> = known_projects(&cfg)
                .iter()
                .filter_map(|p| {
                    let project = Project::new(p).ok()?;
                    if !project.base().join("checklists").is_dir() {
                        return None;
                    }
                    let (lists, _) = project.load_checklists();
                    let closed: Vec<Value> = project.archive().iter().filter(|e| e.reason == "ai_resolved").map(|e| json!({ "id": e.item.id, "text": e.item.text })).collect();
                    Some(json!({ "path": p, "name": folder_name(p), "checklists": lists, "closed": closed }))
                })
                .collect();
            return Ok(json!({ "projects": projects }));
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
            return Ok(json!({ "removed": removed }));
        }
        "get_session" => {
            // What the window was showing when it closed, to reopen at the same place.
            let text = fs::read_to_string(ctx.data_dir.join("session.json")).unwrap_or_default();
            return Ok(serde_json::from_str::<Value>(&text).ok().filter(Value::is_object).unwrap_or_else(|| json!({})));
        }
        "set_session" => {
            let session = args.get("session").filter(|s| s.is_object()).cloned().unwrap_or_else(|| json!({}));
            let text = session.to_string();
            if text.len() > 2_000_000 {
                return err("bad_argument", "Session too large");
            }
            write_atomic(&ctx.data_dir.join("session.json"), text.as_bytes()).map_err(|e| format!("config_write|{e}"))?;
            return Ok(Value::Null);
        }
        "get_counts" => {
            // Lines waiting for the user in every known project, for the badges.
            let paths = known_projects(&cfg);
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
                let (lists, _) = project.load_checklists();
                let todo = waiting(&lists);
                let failed = lists.iter().flat_map(|c| &c.items).filter(|i| i.status == Status::Failed).count();
                total += todo;
                out.insert(p, json!({ "waiting": todo, "failed": failed }));
            }
            return Ok(json!({ "projects": out, "total": total }));
        }
        _ => {}
    }

    // Commands about one project.
    let path = tidy_path(arg(args, "path")?);
    let mut project = open(ctx, &cfg, &path)?;
    let cl = opt(args, "checklist");
    let item = opt(args, "item");
    let note = opt(args, "note");
    let mut result = Value::Null;
    let limit = settings.undo_limit as usize;
    project.undoable = limit > 0 && history::TRACKED.contains(&cmd);
    let before = project.undoable.then(|| history::snapshot(&project));
    match cmd {
        "undo" | "redo" => result = history::go(&project, cmd == "redo")?,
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
                let in_workspace = cfg.workspaces.iter().any(|w| {
                    scan_workspace(Path::new(w), settings.workspace_scan_depth as usize)
                        .iter()
                        .any(|p| same_path(p["path"].as_str().unwrap_or(""), &path))
                });
                if !listed && !in_workspace {
                    cfg.projects.push(path.clone());
                }
                cfg.last_project = path.clone();
                cfg.save(&ctx.data_dir)?;
            }
        }
        "create_checklist" => result = json!(project.create_checklist(arg(args, "title")?, opt(args, "context"), opt(args, "mode"), "user")?.id),
        "update_checklist" => {
            let origin = if args.get("version").is_some() || args.get("branch").is_some() { Some((opt(args, "version"), opt(args, "branch"))) } else { None };
            project.update_checklist(cl, arg(args, "title")?, opt(args, "context"), opt(args, "mode"), origin)?
        },
        "delete_checklist" => project.delete_checklist(cl)?,
        "set_pinned" => project.set_pinned(cl, args.get("pinned").and_then(Value::as_bool).unwrap_or(false))?,
        "archive_checklist" => result = json!({ "archived": project.archive_checklist(cl, &settings)?.len() }),
        "set_section" => project.set_section(cl, item, opt(args, "section"))?,
        "set_zone" => project.set_zone(cl, item, opt(args, "zone"))?,
        "zones" => result = json!(project.zones()),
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
        "place_item" => project.place_item(cl, item, arg(args, "to")?, opt(args, "before"), args.get("section").and_then(Value::as_str))?,
        "reorder_checklists" => {
            let ids: Vec<String> = args.get("ids").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect()).unwrap_or_default();
            project.reorder_checklists(&ids)?;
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
            let status = match arg(args, "status")? {
                "todo" => Status::Todo,
                "passed" => Status::Passed,
                "failed" => Status::Failed,
                "resolved" => Status::Resolved,
                "review" => Status::Review,
                other => return err("bad_status", format!("Unknown status: {other}")),
            };
            result = json!({ "archived": project.set_status(cl, item, status, &settings)? });
        }
        "set_pointer_choice" => {
            let allow = args.get("allow").and_then(Value::as_bool).unwrap_or(false);
            cfg.pointer_choice.insert(path_key(&path), allow);
            cfg.save(&ctx.data_dir)?;
            project = open(ctx, &cfg, &path)?;
            project.ensure(&settings)?;
        }
        "set_severity" => project.set_severity(cl, item, opt(args, "severity"))?,
        "set_tags" => {
            let tags: Vec<String> = args.get("tags").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect()).unwrap_or_default();
            project.set_tags(cl, item, &tags)?
        }
        "ignore_item" => result = json!({ "archived": project.ignore_item(cl, item, &settings)? }),
        "abandon_item" => result = json!({ "archived": project.abandon_item(cl, item, &settings)? }),
        "ack_highlight" => project.ack_highlight(cl, item, args.get("read").and_then(Value::as_bool).unwrap_or(true))?,
        "ai_highlight" => {
            project.set_highlight(cl, item, arg(args, "text")?, args.get("important").and_then(Value::as_bool).unwrap_or(false))?;
            result = json!({ "outcome": "highlighted until the user confirms reading; the confirmation comes back as a note of the user" });
        }
        "mark_seen" => {
            let items: Option<Vec<String>> = args.get("items").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect());
            result = json!(project.mark_seen(cl, items.as_deref())?);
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
            let v = json!({ "title": title, "context": c.context, "mode": c.mode, "sections": c.sections, "items": items });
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
            for it in v["items"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
                let Some(line) = it["text"].as_str().filter(|t| !t.trim().is_empty()) else { continue };
                let added = project.add_item(&c.id, line, it["steps"].as_str().unwrap_or(""), it["expected"].as_str().unwrap_or(""))?;
                let tags: Vec<String> = it["tags"].as_array().map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect()).unwrap_or_default();
                if !tags.is_empty() {
                    project.set_tags(&c.id, &added.id, &tags)?;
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
            result = json!(c.id);
        }
        "export_report" => {
            let (file, text) = project.report(opt(args, "version"), opt(args, "lang") == "fr")?;
            result = json!({ "file": file.to_string_lossy(), "text": text });
        }
        // Commands for AI assistants (used by the MCP server): same effect as editing the files by hand.
        "chat_export" => {
            project.ensure(&settings)?;
            project.sweep(&settings)?;
            project.write_inbox()?;
            let waiting = fs::read_to_string(project.base().join("AI_TODO.md")).unwrap_or_default();
            return Ok(json!(chat_prompt(&waiting, opt(args, "lang") == "fr")));
        }
        "ai_todo" => {
            project.ensure(&settings)?;
            project.sweep(&settings)?;
            project.write_inbox()?;
            let mut text = format!("Project: {path}\n\n{}", fs::read_to_string(project.base().join("AI_TODO.md")).unwrap_or_default());
            // The assistant may have been started in another folder: say where else lines are waiting.
            let others: Vec<String> = known_projects(&cfg)
                .iter()
                .filter(|p| !same_path(p, &path))
                .filter_map(|p| {
                    let other = Project::new(p).ok()?;
                    let inbox = fs::read_to_string(other.base().join("AI_TODO.md")).ok()?;
                    let lines = inbox.lines().filter(|l| l.starts_with("- `")).count();
                    (lines > 0).then(|| format!("- `{p}` — {lines} line(s)"))
                })
                .collect();
            if !others.is_empty() {
                text.push_str("\n## Other projects with lines waiting\n\nCall this tool again with `project` set to one of these folders:\n\n");
                text.push_str(&others.join("\n"));
                text.push('\n');
            }
            return Ok(json!(text));
        }
        "ai_add_checklist" | "ai_add_lines" => {
            project.ensure(&settings)?;
            let id = if cmd == "ai_add_checklist" {
                let c = project.create_checklist(arg(args, "title")?, opt(args, "context"), opt(args, "mode"), "ai")?;
                if !opt(args, "version").is_empty() {
                    project.update_checklist(&c.id, &c.title, &c.context, "", Some((opt(args, "version"), &c.branch)))?;
                }
                c.id
            } else {
                project.load_checklist(cl)?.id
            };
            let mut lines = Vec::new();
            for it in args.get("items").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]) {
                let text = it.as_str().or_else(|| it["text"].as_str()).unwrap_or("");
                if !text.trim().is_empty() {
                    let line = project.add_item(&id, text, it["steps"].as_str().unwrap_or(""), it["expected"].as_str().unwrap_or(""))?.id;
                    if let Some(section) = it["section"].as_str().filter(|s| !s.trim().is_empty()) {
                        project.set_section(&id, &line, section)?;
                    }
                    if let Some(zone) = it["zone"].as_str().filter(|s| !s.trim().is_empty()) {
                        project.set_zone(&id, &line, zone)?;
                    }
                    lines.push(line);
                }
            }
            project.mark_unseen(&id, &lines)?;
            result = json!({ "checklist": id, "lines": lines });
        }
        "ai_note" => result = json!(project.add_note(cl, item, arg(args, "text")?, "ai")?.id),
        "ai_close" => {
            if !opt(args, "text").trim().is_empty() {
                project.add_note(cl, item, opt(args, "text"), "ai")?;
            }
            let double = project.load_checklist(cl)?.mode == "double";
            let archived = project.set_status(cl, item, if double { Status::Review } else { Status::Resolved }, &settings)?;
            let outcome = match (&archived, double) {
                (Some(_), _) => "archived",
                (None, true) => "waiting for the user to confirm",
                (None, false) => "sent back to the user to test again",
            };
            result = json!({ "outcome": outcome });
        }
        "ai_line" => {
            let c = project.load_checklist(cl)?;
            let Some(it) = c.items.iter().find(|i| i.id == item) else { return err("item_missing", "This line no longer exists") };
            let mut v = json!(it);
            v["files_folder"] = json!(project.files_label());
            v["checklist"] = json!({ "id": c.id, "title": c.title, "mode": c.mode, "version": c.version, "branch": c.branch });
            return Ok(v);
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
        "read_attachment" => return project.read_attachment(arg(args, "file")?),
        "get_archive" => {
            let mut entries = project.archive();
            entries.reverse();
            return Ok(json!(entries));
        }
        "restore_entry" => project.restore(arg(args, "entry")?)?,
        "delete_entry" => project.delete_entry(arg(args, "entry")?)?,
        "clear_archive" => project.clear_archive()?,
        "get_instructions" => {
            let pointers: Vec<Value> = instructions::targets(&settings)
                .iter()
                .map(|t| json!({ "file": t.0, "wanted": t.1, "present": instructions::has_pointer(&project.root().join(t.0)) }))
                .collect();
            return Ok(json!({
                "file": project.base().join("AI_INSTRUCTIONS.md").to_string_lossy(),
                "text": instructions::text(&settings, &project.files_label(), project.dir_name()),
                "pointers": pointers,
            }));
        }
        other => return err("unknown_command", format!("Unknown command: {other}")),
    }
    if let Some(before) = before {
        history::record(&project, cmd, &before, limit);
    }
    project.write_inbox()?;
    let mut state = project.state();
    state["history"] = history::info(&project);
    Ok(json!({ "state": state, "result": result }))
}
