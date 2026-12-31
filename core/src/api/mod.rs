//! Single entry point used by the window and by the test server: one command name, JSON in, JSON out.

mod assistant;
mod chat;
mod content;
mod data;
mod find;
mod identity;
mod lines;
mod places;
mod values;

pub use find::{allowed_project, may_reveal, open, scan_workspace};
use chat::*;
use find::*;
use values::*;
use crate::model::{ClipContent, Status};
use crate::settings::{Config, Settings};
use crate::store::groups::{groups, is_aside, waiting_counted};
use crate::store::{clean_tags, name_taken, Project, Route, DIR, MARKERS, HIDDEN_DIR, LEGACY_DIRS};
use crate::util::{is_safe_id, path_key, new_id, slugify, stable_hash, write_atomic};
use base64::Engine;
use crate::{backup, bulk, clip, err, history, instructions, location, update, Res};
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

/// One command about a project, with what its group may use.
struct Job<'a> {
    ctx: &'a Ctx,
    cfg: &'a mut Config,
    settings: &'a Settings,
    project: &'a mut Project,
    path: &'a str,
    cmd: &'a str,
    args: &'a Value,
}

/// Answer of a command about a project.
enum Out {
    /// Sent with the new state of the project; the command may be undone.
    State(Value),
    /// Sent as it is: nothing changed.
    Plain(Value),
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

/// Returns true when two paths name the same folder (the case is ignored on Windows only).
fn same_path(a: &str, b: &str) -> bool {
    path_key(a) == path_key(b)
}

/// Returns the last part of a path, for display.
fn folder_name(path: &str) -> String {
    Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| path.to_string())
}

/// Reads the folders a command is about: the list `paths`, or the single `path`.
fn folders(args: &Value) -> Res<Vec<String>> {
    let list: Vec<String> = bulk::texts(args, "paths").iter().map(|p| tidy_path(p)).filter(|p| !p.is_empty()).collect();
    if list.is_empty() { Ok(vec![tidy_path(arg(args, "path")?)]) } else { Ok(list) }
}

/// Runs one command and returns its JSON result.
pub fn dispatch(ctx: &Ctx, cmd: &str, args: &Value) -> Res<Value> {
    if cmd == "chat_import" {
        return chat_import(ctx, args);
    }
    // The update module talks to the network: it never holds the lock, so the rest keeps working meanwhile.
    if cmd.starts_with("update_") && cmd != "update_checklist" && cmd != "update_item" && cmd != "update_note" {
        return update::command(&ctx.data_dir, &Config::load(&ctx.data_dir).settings, cmd, args);
    }
    let _guard = LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let mut cfg = Config::load(&ctx.data_dir);
    let settings = cfg.settings.clone();
    crate::util::set_git_module(settings.module_git);

    // Commands about the software itself.
    for group in [places::run, data::run] {
        if let Some(value) = group(ctx, &mut cfg, &settings, cmd, args)? {
            return Ok(value);
        }
    }

    // Commands about one project.
    let path = tidy_path(arg(args, "path")?);
    let mut project = open(ctx, &cfg, &path)?;
    let limit = settings.undo_limit as usize;
    project.undoable = limit > 0 && history::TRACKED.contains(&cmd);
    let before = project.undoable.then(|| history::snapshot(&project));
    let mut job = Job { ctx, cfg: &mut cfg, settings: &settings, project: &mut project, path: &path, cmd, args };
    let mut out = None;
    for group in [lines::run, content::run, assistant::run] {
        out = group(&mut job)?;
        if out.is_some() {
            break;
        }
    }
    let result = match out {
        Some(Out::State(value)) => value,
        Some(Out::Plain(value)) => return Ok(value),
        None => return err("unknown_command", format!("Unknown command: {cmd}")),
    };
    if let Some(before) = before {
        history::record(&project, cmd, &before, limit);
        if let Some(mark) = result["mark"].as_str().filter(|m| cmd == "transfer" && !m.is_empty()) {
            history::tie(&project, cmd, result["to_path"].as_str().unwrap_or(""), mark);
        }
    }
    project.write_inbox()?;
    let mut state = project.state();
    state["history"] = history::info(&project);
    Ok(json!({ "state": state, "result": result }))
}
