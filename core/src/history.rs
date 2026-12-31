//! Undo and redo of what the user did in a project. Each command keeps the files it changed, before and after.
//! Going back only touches the lines that command changed: what an AI wrote in the meantime stays.
//! The history lives in memory: it ends when the program closes, and the files put aside are then deleted.

use crate::model::{ArchiveEntry, Checklist, JournalEntry};
use crate::store::{move_into, resolve_inside, Project, TRASH};
use crate::{err, Res};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;
use std::sync::Mutex;

/// Commands of the user that can be undone.
pub const TRACKED: [&str; 43] = [
    "create_checklist", "update_checklist", "delete_checklist", "set_pinned", "archive_checklist", "set_section", "set_zone",
    "journal_add", "journal_update", "journal_delete", "idea_to_line", "place_item", "reorder_checklists", "move_item", "add_item",
    "update_item", "delete_item", "set_status", "set_severity", "set_tags", "ignore_item", "abandon_item", "ack_highlight",
    "attach_png", "attach_quote", "attach_files", "attach_data", "paste", "delete_attachment", "add_note", "update_note", "delete_note",
    "restore_entry", "delete_entry", "clear_archive", "create_from_template", "pin_section", "move_section", "batch",
    "transfer", "mark_all", "set_category", "close_talk",
];

/// A data file cut into its rows (lines of a checklist, archived lines, journal entries), each known by its identifier.
#[derive(Clone, Default, PartialEq)]
struct Table {
    head: Map<String, Value>,
    rows: Vec<(String, Value)>,
}

/// The data files of a project at one moment, by relative path.
pub type Snapshot = BTreeMap<String, String>;

/// One data file changed by a command; `None` when the file did not exist.
struct Change {
    file: String,
    before: Option<Table>,
    after: Option<Table>,
}

/// One command that can be undone.
struct Step {
    cmd: String,
    changes: Vec<Change>,
    /// Something moved between two projects: the folder of the other one, and the mark its own step carries too.
    twin: Option<(String, String)>,
}

/// The commands that can be undone and redone in one project, the latest at the end.
#[derive(Default)]
struct Stack {
    undo: Vec<Step>,
    redo: Vec<Step>,
}

static HISTORY: Mutex<Option<HashMap<String, Stack>>> = Mutex::new(None);

/// Runs a function on the history of a project.
fn with_stack<T>(project: &Project, f: impl FnOnce(&mut Stack) -> T) -> T {
    let mut all = HISTORY.lock().unwrap_or_else(|p| p.into_inner());
    let key = crate::util::path_key(&project.root().to_string_lossy());
    f(all.get_or_insert_with(HashMap::new).entry(key).or_default())
}

/// Forgets the history of a project (the files put aside are being deleted).
pub fn forget(project: &Project) {
    with_stack(project, |s| *s = Stack::default());
}

/// Reads the data files of a project.
pub fn snapshot(project: &Project) -> Snapshot {
    // Loading first gives an identifier to the lines an AI wrote by hand.
    let _ = project.load_checklists();
    let base = project.base();
    let mut out = Snapshot::new();
    for entry in fs::read_dir(base.join("checklists")).map(|d| d.flatten().collect::<Vec<_>>()).unwrap_or_default() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with(".json") {
            if let Ok(text) = fs::read_to_string(entry.path()) {
                out.insert(format!("checklists/{name}"), text);
            }
        }
    }
    for file in ["archive/archive.jsonl", "journal/journal.jsonl"] {
        if let Ok(text) = fs::read_to_string(base.join(file)) {
            out.insert(file.into(), text);
        }
    }
    out
}

/// Cuts the text of a data file into rows; returns `None` when it cannot be read.
fn parse(file: &str, text: &str) -> Option<Table> {
    let id_of = |v: &Value| v["id"].as_str().unwrap_or("").to_string();
    if file.ends_with(".jsonl") {
        let rows = text.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).map(|v| (id_of(&v), v)).collect();
        return Some(Table { head: Map::new(), rows });
    }
    let Ok(Value::Object(mut head)) = serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}')) else { return None };
    let rows = match head.remove("items") {
        Some(Value::Array(items)) => items.into_iter().map(|v| (id_of(&v), v)).collect(),
        _ => Vec::new(),
    };
    Some(Table { head, rows })
}

/// Keeps what a command changed, so it can be undone; at most `limit` commands are kept.
pub fn record(project: &Project, cmd: &str, before: &Snapshot, limit: usize) {
    let after = snapshot(project);
    let mut files: Vec<&String> = before.keys().chain(after.keys()).collect();
    files.sort();
    files.dedup();
    let mut changes = Vec::new();
    for file in files {
        let (old, new) = (before.get(file), after.get(file));
        if old == new {
            continue;
        }
        let (b, a) = (old.map(|t| parse(file, t)), new.map(|t| parse(file, t)));
        if b == Some(None) || a == Some(None) {
            continue;
        }
        changes.push(Change { file: file.clone(), before: b.flatten(), after: a.flatten() });
    }
    if changes.is_empty() {
        return;
    }
    with_stack(project, |s| {
        s.redo.clear();
        s.undo.push(Step { cmd: cmd.into(), changes, twin: None });
        let extra = s.undo.len().saturating_sub(limit);
        s.undo.drain(..extra);
    });
}

/// Ties the latest command of a project to the one that did the other half of the work in another project.
pub fn tie(project: &Project, cmd: &str, other: &str, mark: &str) {
    with_stack(project, |s| {
        if let Some(step) = s.undo.last_mut().filter(|x| x.cmd == cmd && x.twin.is_none()) {
            step.twin = Some((other.into(), mark.into()));
        }
    });
}

/// Returns the other project and the mark of the next command to undo (or to redo), when it was done in two projects.
pub fn twin(project: &Project, redo: bool) -> Option<(String, String)> {
    with_stack(project, |s| if redo { s.redo.last() } else { s.undo.last() }.and_then(|x| x.twin.clone()))
}

/// Forgets the next command to undo (or to redo): it can no longer be taken back.
pub fn drop_next(project: &Project, redo: bool) {
    with_stack(project, |s| if redo { s.redo.pop() } else { s.undo.pop() });
}

/// Undoes or redoes a command done in two projects: both halves, or none.
pub fn go_both(project: &Project, other: Option<&Project>, mark: &str, redo: bool) -> Res<Value> {
    let Some(other) = other.filter(|o| twin(o, redo).is_some_and(|t| t.1 == mark)) else {
        drop_next(project, redo);
        return err("undo_conflict", "Something changed since in the other project: this action cannot be undone or redone any more");
    };
    if let Err(e) = go(other, redo) {
        drop_next(project, redo);
        return Err(e);
    }
    go(project, redo).map_err(|e| {
        // This half failed: the other one goes back to where it was.
        let _ = go(other, !redo);
        e
    })
}

/// Returns the next command to undo and to redo (empty texts when there is none), for the buttons.
pub fn info(project: &Project) -> Value {
    with_stack(project, |s| {
        let last = |v: &[Step]| v.last().map(|x| x.cmd.clone()).unwrap_or_default();
        json!({ "undo": last(&s.undo), "redo": last(&s.redo), "undo_count": s.undo.len(), "redo_count": s.redo.len() })
    })
}

/// Returns a row without the fields that change on their own (dates, "new" mark, presence of a file).
fn bare(v: &Value) -> Value {
    match v {
        Value::Object(o) => Value::Object(o.iter().filter(|(k, _)| !["updated", "unseen", "kept"].contains(&k.as_str())).map(|(k, x)| (k.clone(), bare(x))).collect()),
        Value::Array(a) => Value::Array(a.iter().map(bare).collect()),
        other => other.clone(),
    }
}

/// Finds a row by its identifier.
fn row<'a>(t: &'a Table, id: &str) -> Option<&'a Value> {
    t.rows.iter().find(|r| r.0 == id).map(|r| &r.1)
}

/// Returns true when two rows say the same thing (both absent counts as the same).
fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    a.map(bare) == b.map(bare)
}

/// Lists the identifiers of the rows that differ between two versions of a file.
fn changed(from: &Table, to: &Table) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for (id, _) in from.rows.iter().chain(&to.rows) {
        if !ids.contains(id) && row(from, id) != row(to, id) {
            ids.push(id.clone());
        }
    }
    ids
}

/// Brings the present content of a file from the state `from` to the state `to`, keeping what changed elsewhere since.
/// Fails when a row to change is no longer as the command left it.
fn merge(now: Option<Table>, from: &Option<Table>, to: &Option<Table>) -> Res<Option<Table>> {
    const CONFLICT: &str = "Something changed since: this action cannot be undone or redone any more";
    let empty = Table::default();
    let (a, b) = (from.as_ref().unwrap_or(&empty), to.as_ref().unwrap_or(&empty));
    let Some(mut now) = now else {
        // The file is gone: fine when it was gone too, or when going back brings it back whole.
        return if from.is_none() || to.is_none() { Ok(to.clone()) } else { err("undo_conflict", CONFLICT) };
    };
    let order = |t: &Table, other: &Table| -> Vec<String> { t.rows.iter().map(|r| r.0.clone()).filter(|id| row(other, id).is_some()).collect() };
    let kept_order = order(&now, a) == order(a, &now);
    for id in changed(a, b) {
        let present = row(&now, &id).cloned();
        let wanted = row(b, &id);
        if same(present.as_ref(), wanted) {
            continue;
        }
        if !same(present.as_ref(), row(a, &id)) {
            return err("undo_conflict", CONFLICT);
        }
        match (wanted, now.rows.iter().position(|r| r.0 == id)) {
            (None, _) => now.rows.retain(|r| r.0 != id),
            (Some(v), Some(at)) => now.rows[at].1 = v.clone(),
            (Some(v), None) => {
                // Back after the row it followed.
                let place = b.rows.iter().position(|r| r.0 == id).unwrap_or(0);
                let at = b.rows[..place].iter().rev().find_map(|p| now.rows.iter().position(|r| r.0 == p.0)).map(|i| i + 1).unwrap_or(0);
                now.rows.insert(at, (id.clone(), v.clone()));
            }
        }
    }
    if to.is_none() {
        // The command had created this file: it goes away unless something else was added to it.
        return if now.rows.is_empty() { Ok(None) } else { err("undo_conflict", CONFLICT) };
    }
    if kept_order && now.rows.len() == b.rows.len() && b.rows.iter().all(|r| row(&now, &r.0).is_some()) {
        now.rows.sort_by_key(|r| b.rows.iter().position(|x| x.0 == r.0));
    }
    if from.is_some() {
        let keys: Vec<String> = a.head.keys().chain(b.head.keys()).cloned().collect();
        for k in keys {
            if a.head.get(&k) != b.head.get(&k) && now.head.get(&k) == a.head.get(&k) {
                match b.head.get(&k) {
                    Some(v) => now.head.insert(k, v.clone()),
                    None => now.head.remove(&k),
                };
            }
        }
    }
    Ok(Some(now))
}

/// Lists the embedded files of a row still marked as kept: (line identifier, file name) and relative path.
fn files_of(v: &Value) -> Vec<((String, String), String)> {
    let item = if v["item"].is_object() { &v["item"] } else { v };
    let id = item["id"].as_str().unwrap_or("");
    let notes = item["notes"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    notes
        .iter()
        .flat_map(|n| n["attachments"].as_array().map(Vec::as_slice).unwrap_or(&[]))
        .filter(|a| a["kept"] != json!(false))
        .filter_map(|a| Some(((id.to_string(), a["name"].as_str()?.to_string()), a["file"].as_str()?.to_string())))
        .collect()
}

/// Marks as removed the files of a row that are not on the disk.
fn mark_missing(v: &mut Value, root: &Path) {
    let item = if v["item"].is_object() { &mut v["item"] } else { v };
    let Some(notes) = item.get_mut("notes").and_then(Value::as_array_mut) else { return };
    for a in notes.iter_mut().filter_map(|n| n.get_mut("attachments")).filter_map(Value::as_array_mut).flatten() {
        let there = a["file"].as_str().and_then(|f| resolve_inside(root, f).ok()).map(|p| p.is_file()).unwrap_or(false);
        if !there {
            a["kept"] = json!(false);
        }
    }
}

/// Puts the embedded files where the state `to` expects them; the ones it no longer uses are put aside.
fn move_files(project: &Project, from: &[&Value], to: &[&Value]) {
    let root = &project.files;
    let trash = root.join(TRASH);
    let had: Vec<_> = from.iter().flat_map(|v| files_of(v)).collect();
    let wants: Vec<_> = to.iter().flat_map(|v| files_of(v)).collect();
    for (key, file) in &wants {
        let Ok(target) = resolve_inside(root, file) else { continue };
        if target.exists() {
            continue;
        }
        let old = had.iter().find(|h| h.0 == *key).map(|h| h.1.as_str());
        let places = [old.and_then(|o| resolve_inside(root, o).ok()), resolve_inside(&trash, file).ok(), old.and_then(|o| resolve_inside(&trash, o).ok())];
        if let Some(source) = places.into_iter().flatten().find(|p| p.is_file()) {
            let _ = move_into(&source, &target);
        }
    }
    for (_, file) in had.iter().filter(|h| !wants.iter().any(|w| w.0 == h.0)) {
        if let (Ok(source), Ok(target)) = (resolve_inside(root, file), resolve_inside(&trash, file)) {
            if source.is_file() {
                let _ = move_into(&source, &target);
            }
        }
    }
}

/// Writes a data file from its rows, or deletes it.
fn write(project: &Project, file: &str, table: Option<Table>) -> Res<()> {
    let bad = |e: serde_json::Error| format!("undo_write|{e}");
    let Some(table) = table else {
        return fs::remove_file(project.base().join(file)).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(format!("undo_write|{e}")) });
    };
    let rows: Value = table.rows.into_iter().map(|r| r.1).collect();
    match file {
        "archive/archive.jsonl" => project.save_archive(&serde_json::from_value::<Vec<ArchiveEntry>>(rows).map_err(bad)?),
        "journal/journal.jsonl" => project.save_journal(&serde_json::from_value::<Vec<JournalEntry>>(rows).map_err(bad)?),
        _ => {
            let mut head = table.head;
            head.insert("items".into(), rows);
            project.save_checklist(&serde_json::from_value::<Checklist>(Value::Object(head)).map_err(bad)?)
        }
    }
}

/// Undoes the latest command (or redoes the latest undone one) and returns its name.
/// A command that can no longer be undone is forgotten, so the ones before it stay reachable.
pub fn go(project: &Project, redo: bool) -> Res<Value> {
    let Some(step) = with_stack(project, |s| if redo { s.redo.pop() } else { s.undo.pop() }) else {
        return err(if redo { "nothing_redo" } else { "nothing_undo" }, "There is nothing left to undo or redo");
    };
    let current = snapshot(project);
    let mut results = Vec::new();
    let (mut old_rows, mut new_rows) = (Vec::new(), Vec::new());
    let empty = Table::default();
    for c in &step.changes {
        let (from, to) = if redo { (&c.before, &c.after) } else { (&c.after, &c.before) };
        let now = match current.get(&c.file) {
            Some(text) => match parse(&c.file, text) {
                Some(t) => Some(t),
                None => return err("undo_conflict", "This file cannot be read any more"),
            },
            None => None,
        };
        // Every file is checked before the first one is written.
        results.push((c.file.clone(), merge(now, from, to)?));
        let (a, b) = (from.as_ref().unwrap_or(&empty), to.as_ref().unwrap_or(&empty));
        for id in changed(a, b) {
            old_rows.extend(row(a, &id));
            new_rows.extend(row(b, &id));
        }
    }
    move_files(project, &old_rows, &new_rows);
    let touched: Vec<String> = new_rows.iter().filter_map(|v| v["id"].as_str()).map(String::from).collect();
    // What is added is written before what is removed: a failure can duplicate a line, never lose it.
    results.sort_by_key(|(_, t)| t.is_none());
    for (file, mut table) in results {
        if let Some(t) = &mut table {
            t.rows.iter_mut().filter(|r| touched.contains(&r.0)).for_each(|r| mark_missing(&mut r.1, &project.files));
        }
        write(project, &file, table)?;
    }
    let cmd = step.cmd.clone();
    with_stack(project, |s| if redo { s.undo.push(step) } else { s.redo.push(step) });
    Ok(json!({ "cmd": cmd }))
}
