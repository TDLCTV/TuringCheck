//! Tests of undo and redo, of the sections, of the export and import, and of the change of data folder.

use turingcheck_core::api::{dispatch, Ctx};
use turingcheck_core::location;
use turingcheck_core::util::new_id;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

/// A software data folder and a project, both temporary.
struct Env {
    ctx: Ctx,
    root: PathBuf,
}

impl Env {
    /// Creates the folders of one test, with files stored in the project and no pointer written.
    fn new() -> Env {
        let root = std::env::temp_dir().join(format!("turingcheck-hist-{}", new_id()));
        fs::create_dir_all(root.join("alpha")).unwrap();
        let env = Env { ctx: Ctx { data_dir: root.join("data") }, root };
        env.settings(json!({}));
        env.on("alpha", "open_project", json!({ "remember": true, "force": true }));
        env
    }

    /// Saves settings changed from the defaults.
    fn settings(&self, mut v: Value) {
        v["pointer_mode"] = json!("never");
        if v["files_location"].is_null() {
            v["files_location"] = json!("project");
        }
        dispatch(&self.ctx, "set_settings", &json!({ "settings": v })).unwrap();
    }

    /// Runs a command on a project of this test.
    fn run(&self, project: &str, cmd: &str, mut args: Value) -> Result<Value, String> {
        args["path"] = json!(self.root.join(project).to_string_lossy());
        dispatch(&self.ctx, cmd, &args)
    }

    /// Runs a command that must succeed.
    fn on(&self, project: &str, cmd: &str, args: Value) -> Value {
        self.run(project, cmd, args).unwrap_or_else(|e| panic!("{cmd}: {e}"))
    }

    /// Runs a command on the first project.
    fn call(&self, cmd: &str, args: Value) -> Value {
        self.on("alpha", cmd, args)
    }

    /// Creates a checklist with lines written as `section/text`; returns its identifier and theirs.
    fn list(&self, title: &str, lines: &[&str]) -> (String, Vec<String>) {
        let id = self.call("create_checklist", json!({ "title": title }))["result"].as_str().unwrap().to_string();
        let ids = lines
            .iter()
            .map(|l| {
                let (section, text) = l.split_once('/').unwrap();
                self.call("add_item", json!({ "checklist": id, "text": text, "section": section }))["result"].as_str().unwrap().to_string()
            })
            .collect();
        (id, ids)
    }

    /// Returns what the user sees: each checklist with its lines as `section/text/status`.
    fn view(&self) -> Vec<(String, Vec<String>)> {
        let state = self.call("open_project", json!({}))["state"].clone();
        let text = |v: &Value| v.as_str().unwrap().to_string();
        let mut out: Vec<_> = state["checklists"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| (text(&c["title"]), c["items"].as_array().unwrap().iter().map(|i| format!("{}/{}/{}", text(&i["section"]), text(&i["text"]), text(&i["status"]))).collect()))
            .collect();
        out.sort();
        out
    }
}

impl Drop for Env {
    /// Removes the folders of the test.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Every kind of action goes back exactly, and comes again exactly.
#[test]
fn undo_and_redo_every_action() {
    let e = Env::new();
    let (a, ids) = e.list("A", &["one/x", "one/y", "two/z"]);
    let (b, _) = e.list("B", &["/b"]);
    let steps = [
        ("delete_item", json!({ "checklist": a, "item": ids[0] })),
        ("set_status", json!({ "checklist": a, "item": ids[1], "status": "failed" })),
        ("add_note", json!({ "checklist": a, "item": ids[1], "text": "broken" })),
        ("place_item", json!({ "checklist": a, "item": ids[2], "to": b, "section": "" })),
        ("set_status", json!({ "checklist": a, "item": ids[1], "status": "passed" })),
        ("reorder_checklists", json!({ "ids": [b] })),
        ("update_checklist", json!({ "checklist": b, "title": "B2", "context": "c" })),
        ("delete_checklist", json!({ "checklist": b })),
        ("clear_archive", json!({})),
    ];
    let archived = || e.call("open_project", json!({}))["state"]["archive_count"].clone();
    let mut seen = vec![(e.view(), archived())];
    for (cmd, args) in &steps {
        e.call(cmd, args.clone());
        seen.push((e.view(), archived()));
    }
    for n in (0..steps.len()).rev() {
        assert_eq!(e.call("undo", json!({}))["result"]["cmd"], steps[n].0);
        assert_eq!((e.view(), archived()), seen[n], "undo of {}", steps[n].0);
    }
    for n in 0..steps.len() {
        e.call("redo", json!({}));
        assert_eq!((e.view(), archived()), seen[n + 1], "redo of {}", steps[n].0);
    }
    assert!(e.run("alpha", "redo", json!({})).unwrap_err().starts_with("nothing_redo"));
}

/// What an AI wrote after an action stays; the action is refused only when its own line changed.
#[test]
fn undo_keeps_the_work_of_the_ai() {
    let e = Env::new();
    let (a, ids) = e.list("A", &["/x", "/y"]);
    e.call("delete_item", json!({ "checklist": a, "item": ids[0] }));
    e.call("ai_note", json!({ "checklist": a, "item": ids[1], "text": "from the AI" }));
    e.call("ai_add_lines", json!({ "checklist": a, "items": [{ "text": "new" }] }));
    let state = e.call("undo", json!({}))["state"].clone();
    let items = state["checklists"][0]["items"].as_array().unwrap().clone();
    assert_eq!(items.iter().map(|i| i["text"].as_str().unwrap()).collect::<Vec<_>>(), ["x", "y", "new"]);
    assert_eq!(items[1]["notes"][0]["text"], "from the AI");
    // The line itself changed since: refused, and the earlier actions stay reachable.
    e.call("set_severity", json!({ "checklist": a, "item": ids[1], "severity": "blocking" }));
    e.call("ai_note", json!({ "checklist": a, "item": ids[1], "text": "again" }));
    assert!(e.run("alpha", "undo", json!({})).unwrap_err().starts_with("undo_conflict"));
    // Removing the line the AI wrote on is refused too; the action before it is not.
    assert!(e.run("alpha", "undo", json!({})).unwrap_err().starts_with("undo_conflict"));
    assert_eq!(e.call("undo", json!({}))["result"]["cmd"], "add_item");
    assert_eq!(e.view()[0].1, ["/y/todo", "/new/todo"]);
}

/// Deleted files come back with their line, whatever the way it left, and are erased when the program closes.
#[test]
fn undo_brings_the_files_back() {
    for policy in ["delete", "keep_all"] {
        let e = Env::new();
        e.settings(json!({ "attachment_policy": policy }));
        let (a, ids) = e.list("A", &["/x"]);
        let line = json!({ "checklist": a, "item": ids[0] });
        let mut quote = line.clone();
        quote["text"] = json!("evidence");
        e.call("attach_quote", quote);
        let file = || e.call("open_project", json!({}))["state"]["checklists"][0]["items"][0]["notes"][0]["attachments"][0].clone();
        let path = e.root.join("alpha/turingcheck").join(file()["file"].as_str().unwrap());
        assert!(path.is_file());
        for (cmd, status) in [("delete_item", ""), ("delete_checklist", ""), ("ignore_item", ""), ("set_status", "passed")] {
            let mut args = line.clone();
            args["status"] = json!(status);
            for _ in 0..2 {
                e.call(cmd, args.clone());
                assert!(!path.exists(), "{policy} {cmd}");
                e.call("undo", json!({}));
                assert!(path.is_file() && file()["kept"] == true, "{policy} {cmd}");
                e.call("redo", json!({}));
                assert!(!path.exists());
                e.call("undo", json!({}));
            }
            assert_eq!(fs::read_to_string(&path).unwrap().contains("evidence"), true);
        }
        e.call("delete_item", line);
        dispatch(&e.ctx, "clean_archives", &json!({})).unwrap();
        assert!(!e.root.join("alpha/turingcheck/attachments/.trash").exists());
        assert!(e.run("alpha", "undo", json!({})).unwrap_err().starts_with("nothing_undo"));
    }
}

/// Zero turns the history off, and its size is limited.
#[test]
fn undo_limit() {
    let e = Env::new();
    e.settings(json!({ "undo_limit": 2 }));
    e.list("A", &["/x", "/y", "/z"]);
    e.call("undo", json!({}));
    e.call("undo", json!({}));
    assert!(e.run("alpha", "undo", json!({})).is_err());
    e.settings(json!({ "undo_limit": 0 }));
    e.list("B", &["/x"]);
    assert!(e.run("alpha", "undo", json!({})).is_err());
}

/// Sections move inside a checklist and to another one, and a pinned one stays when it is empty.
#[test]
fn sections_move_and_stay() {
    let e = Env::new();
    let (a, ids) = e.list("A", &["one/x", "two/y", "one/z", "/free"]);
    let (b, _) = e.list("B", &["two/b"]);
    e.call("move_section", json!({ "checklist": a, "section": "two", "to": a, "before": "one" }));
    assert_eq!(e.view()[0].1, ["/free/todo", "two/y/todo", "one/x/todo", "one/z/todo"]);
    e.call("pin_section", json!({ "checklist": a, "section": "one", "pinned": true }));
    e.call("place_item", json!({ "checklist": a, "item": ids[0], "to": b, "section": "" }));
    let state = e.call("place_item", json!({ "checklist": a, "item": ids[2], "to": b, "section": "" }))["state"].clone();
    let list = state["checklists"].as_array().unwrap().iter().find(|c| c["id"] == json!(a)).unwrap().clone();
    assert!(list["sections"].as_array().unwrap().iter().any(|s| s["name"] == "one" && s["pinned"] == true));
    // Same name on the other side: the lines join it.
    e.call("move_section", json!({ "checklist": a, "section": "two", "to": b, "before": "" }));
    assert_eq!(e.view()[1].1, ["/x/todo", "/z/todo", "two/b/todo", "two/y/todo"]);
    e.call("undo", json!({}));
    assert_eq!(e.view()[0].1, ["/free/todo", "two/y/todo"]);
    // An empty pinned section moves too, and keeps the checklist when its last line leaves.
    e.call("move_section", json!({ "checklist": a, "section": "one", "to": b, "before": "two" }));
    e.call("pin_section", json!({ "checklist": a, "section": "kept", "pinned": true }));
    e.call("archive_checklist", json!({ "checklist": a }));
    assert_eq!(e.view().len(), 2);
    assert!(e.run("alpha", "move_section", json!({ "checklist": a, "section": "none", "to": b })).unwrap_err().starts_with("section_missing"));
}

/// An export brings everything to another project, twice without doubles, and can be undone.
#[test]
fn export_then_import() {
    let e = Env::new();
    let (a, ids) = e.list("A", &["one/x", "/y", "/z"]);
    e.call("attach_quote", json!({ "checklist": a, "item": ids[0], "text": "evidence" }));
    e.call("ignore_item", json!({ "checklist": a, "item": ids[2] }));
    e.call("journal_add", json!({ "kind": "idea", "title": "idea" }));
    let file = e.root.join("out").to_string_lossy().to_string();
    let out = e.call("export_data", json!({ "scope": "project", "file": file, "files": true, "settings": true }));
    let zip = out["file"].as_str().unwrap().to_string();
    assert!(zip.ends_with(".zip"));
    let info = dispatch(&e.ctx, "import_info", &json!({ "file": zip })).unwrap();
    assert_eq!((info["projects"][0]["lines"].clone(), info["projects"][0]["archived"].clone()), (json!(2), json!(1)));
    fs::create_dir_all(e.root.join("beta")).unwrap();
    e.on("beta", "open_project", json!({ "force": true }));
    let into = json!({ "file": zip, "into": e.root.join("beta").to_string_lossy() });
    let done = dispatch(&e.ctx, "import_data", &into).unwrap()["projects"][0].clone();
    assert_eq!(done, json!({ "name": "beta", "lists": 1, "lines": 2, "archived": 1, "journal": 1, "files": 1 }));
    let state = e.on("beta", "open_project", json!({}))["state"].clone();
    let att = &state["checklists"][0]["items"][0]["notes"][0]["attachments"][0];
    assert!(att["kept"] == true && e.root.join("beta/turingcheck").join(att["file"].as_str().unwrap()).is_file());
    let again = dispatch(&e.ctx, "import_data", &into).unwrap()["projects"][0].clone();
    assert_eq!(again["lines"].as_u64().unwrap() + again["archived"].as_u64().unwrap() + again["journal"].as_u64().unwrap(), 0);
    let state = e.on("beta", "undo", json!({}))["state"].clone();
    assert_eq!((state["checklists"].as_array().unwrap().len(), state["archive_count"].clone()), (0, json!(0)));
    // The settings alone: no project and no folder name in the file, and they come back as they were.
    e.settings(json!({ "undo_limit": 7, "pinch_speed": 2.5 }));
    let out = dispatch(&e.ctx, "export_data", &json!({ "scope": "settings", "file": e.root.join("set.zip").to_string_lossy() })).unwrap();
    assert_eq!(out["projects"], json!(0));
    let info = dispatch(&e.ctx, "import_info", &json!({ "file": out["file"] })).unwrap();
    assert_eq!((info["projects"].clone(), info["settings"].clone()), (json!([]), json!(true)));
    e.settings(json!({ "undo_limit": 50, "pinch_speed": 99 }));
    let back = dispatch(&e.ctx, "import_data", &json!({ "file": out["file"], "settings": true })).unwrap()["config"]["settings"].clone();
    assert_eq!((back["undo_limit"].clone(), back["pinch_speed"].clone()), (json!(7.0), json!(2.5)));
    // Any other file is refused.
    let other = e.root.join("other.zip");
    fs::write(&other, b"no").unwrap();
    assert!(dispatch(&e.ctx, "import_info", &json!({ "file": other.to_string_lossy() })).unwrap_err().starts_with("import_file"));
}

/// The data moves to another folder; the old one goes away only at the next start, and existing data is never replaced.
#[test]
fn data_folder_moves() {
    let e = Env::new();
    e.settings(json!({ "files_location": "app" }));
    let (a, ids) = e.list("A", &["/x"]);
    e.call("attach_quote", json!({ "checklist": a, "item": ids[0], "text": "evidence" }));
    std::env::set_var("TURINGCHECK_LOCATION", e.root.join("location.json"));
    let target = e.root.join("elsewhere");
    let go = |args: Value| dispatch(&e.ctx, "set_data_dir", &args);
    assert!(go(json!({ "kind": "custom", "folder": "relative" })).is_err());
    assert!(go(json!({ "kind": "custom", "folder": e.ctx.data_dir.join("in").to_string_lossy() })).is_err());
    go(json!({ "kind": "custom", "folder": target.to_string_lossy(), "remove_old": true })).unwrap();
    assert_eq!(location::default_data_dir(), target);
    assert!(e.ctx.data_dir.join("config.json").is_file());
    location::finish_change(&target);
    assert!(!e.ctx.data_dir.exists());
    let moved = Ctx { data_dir: target.clone() };
    let state = dispatch(&moved, "open_project", &json!({ "path": e.root.join("alpha").to_string_lossy() })).unwrap()["state"].clone();
    let att = &state["checklists"][0]["items"][0]["notes"][0]["attachments"][0];
    assert!(PathBuf::from(state["files_dir"].as_str().unwrap()).join(att["file"].as_str().unwrap()).is_file());
    // A folder with TuringCheck data is only used as it is, on request; the old one then stays.
    let third = e.root.join("third");
    fs::create_dir_all(&third).unwrap();
    fs::write(third.join("config.json"), "{}").unwrap();
    let args = json!({ "kind": "custom", "folder": third.to_string_lossy(), "remove_old": true });
    assert!(dispatch(&moved, "set_data_dir", &args).unwrap_err().starts_with("data_exists"));
    let mut args = args;
    args["use_existing"] = json!(true);
    dispatch(&moved, "set_data_dir", &args).unwrap();
    location::finish_change(&third);
    assert_eq!(fs::read_to_string(third.join("config.json")).unwrap(), "{}");
    assert!(target.join("config.json").is_file());
    std::env::remove_var("TURINGCHECK_LOCATION");
}
