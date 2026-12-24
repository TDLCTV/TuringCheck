//! Tests of labels, of actions on several elements at once and of hidden projects.

use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use turingcheck_core::api::{dispatch, Ctx};
use turingcheck_core::util::new_id;

/// A temporary data folder and a workspace with two projects.
struct Env {
    ctx: Ctx,
    root: PathBuf,
}

impl Env {
    /// Creates the folders of one test.
    fn new() -> Env {
        let root = std::env::temp_dir().join(format!("turingcheck-groups-{}", new_id()));
        for name in ["one", "two"] {
            fs::create_dir_all(root.join("space").join(name).join(".git")).unwrap();
        }
        let env = Env { ctx: Ctx { data_dir: root.join("data") }, root };
        env.global("set_settings", json!({ "settings": { "files_location": "project", "pointer_mode": "auto" } }));
        env
    }

    /// Returns the folder of a project.
    fn project(&self, name: &str) -> String {
        self.root.join("space").join(name).to_string_lossy().to_string()
    }

    /// Runs a command that is not about one project.
    fn global(&self, cmd: &str, args: Value) -> Value {
        dispatch(&self.ctx, cmd, &args).unwrap_or_else(|e| panic!("{cmd} failed: {e}"))
    }

    /// Runs a command on the first project.
    fn call(&self, cmd: &str, args: Value) -> Value {
        self.on("one", cmd, args)
    }

    /// Runs a command on a project.
    fn on(&self, name: &str, cmd: &str, mut args: Value) -> Value {
        args["path"] = json!(self.project(name));
        self.global(cmd, args)
    }

    /// Creates a checklist with lines and returns their identifiers.
    fn list(&self, name: &str, lines: &[&str]) -> (String, Vec<String>) {
        let cl = self.on(name, "create_checklist", json!({ "title": "List" }))["result"].as_str().unwrap().to_string();
        let ids = lines.iter().map(|t| self.on(name, "add_item", json!({ "checklist": cl, "text": t }))["result"].as_str().unwrap().to_string()).collect();
        (cl, ids)
    }

    /// Returns a checklist of the first project.
    fn load(&self, cl: &str) -> Value {
        self.call("open_project", json!({}))["state"]["checklists"].as_array().unwrap().iter().find(|c| c["id"] == cl).cloned().unwrap_or(Value::Null)
    }
}

impl Drop for Env {
    /// Removes the temporary folders.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// A group is one step of the history, and what no longer exists is only skipped.
#[test]
fn a_group_is_undone_at_once() {
    let env = Env::new();
    let (cl, ids) = env.list("one", &["a", "b", "c"]);
    let targets: Vec<Value> = ids.iter().map(|i| json!({ "checklist": cl, "item": i })).chain([json!({ "checklist": cl, "item": "gone" })]).collect();
    let out = env.call("batch", json!({ "action": "delete", "targets": targets }))["result"].clone();
    assert_eq!((&out["done"], &out["skipped"]), (&json!(3), &json!(1)));
    assert_eq!(env.load(&cl)["items"].as_array().unwrap().len(), 0);
    env.call("undo", json!({}));
    assert_eq!(env.load(&cl)["items"].as_array().unwrap().len(), 3);

    // Two lines leave for a new checklist, in one step too.
    let moved = env.call("batch", json!({ "action": "move", "new_title": "Other", "section": "S", "targets": targets[..2] }))["result"].clone();
    let other = env.load(moved["checklist"].as_str().unwrap());
    assert_eq!(other["items"].as_array().unwrap().len(), 2);
    assert_eq!(other["items"][0]["section"], "S");
    env.call("undo", json!({}));
    assert!(env.load(moved["checklist"].as_str().unwrap()).is_null());
    assert!(dispatch(&env.ctx, "batch", &json!({ "path": env.project("one"), "action": "delete", "targets": [] })).is_err());
    assert!(dispatch(&env.ctx, "batch", &json!({ "path": env.project("one"), "action": "format", "targets": targets })).is_err());
}

/// Labels go on every element, and renaming one changes it everywhere.
#[test]
fn labels_go_everywhere_and_can_be_renamed() {
    let env = Env::new();
    let (cl, ids) = env.list("one", &["a", "b"]);
    let (cl2, ids2) = env.list("two", &["z"]);
    env.call("set_section", json!({ "checklist": cl, "item": ids[0], "section": "Menu" }));
    env.call("add_note", json!({ "checklist": cl, "item": ids[0], "text": "note" }));
    let note = env.load(&cl)["items"][0]["notes"][0]["id"].clone();
    let entry = env.call("journal_add", json!({ "text": "hello" }))["result"]["id"].clone();
    for target in [
        json!({ "checklist": cl, "item": ids[0] }),
        json!({ "kind": "checklist", "checklist": cl }),
        json!({ "kind": "section", "checklist": cl, "section": "Menu" }),
        json!({ "kind": "note", "checklist": cl, "item": ids[0], "note": note }),
        json!({ "kind": "journal", "entry": entry }),
    ] {
        let mut args = target;
        args["add"] = json!(["Bug", "#bug"]);
        env.call("set_tags", args);
    }
    env.on("two", "set_tags", json!({ "checklist": cl2, "item": ids2[0], "tags": ["bug", "keep"] }));
    env.global("set_place_tags", json!({ "paths": [env.project("two")], "add": ["bug"] }));
    let c = env.load(&cl);
    assert_eq!(c["tags"], json!(["Bug"]));
    assert_eq!(c["sections"][0]["tags"], json!(["Bug"]));
    assert_eq!(c["items"][1]["notes"][0]["tags"], json!(["Bug"]));

    for name in ["one", "two"] {
        env.on(name, "open_project", json!({ "remember": true }));
    }
    let usage = env.global("tag_usage", json!({}));
    assert_eq!(usage.as_array().unwrap().iter().find(|t| t["name"].as_str().unwrap().to_lowercase() == "bug").unwrap()["count"], 7);
    let out = env.global("replace_tag", json!({ "from": "bug", "to": "defect" }));
    assert_eq!((&out["count"], out["changed"].as_array().unwrap().len()), (&json!(6), 2));
    assert!(out["config"]["settings"]["tag_catalog"].as_array().unwrap().iter().any(|t| t["name"] == "defect"));
    assert_eq!(env.load(&cl)["items"][1]["tags"], json!(["defect"]));
    // The whole change can be taken back.
    env.global("restore_tags", out);
    assert_eq!(env.load(&cl)["items"][1]["tags"], json!(["Bug"]));
    let two = env.on("two", "open_project", json!({}));
    assert_eq!(two["state"]["checklists"][0]["items"][0]["tags"], json!(["bug", "keep"]));
}

/// The assistants read and change labels, and tidy lines.
#[test]
fn assistants_use_labels() {
    let env = Env::new();
    let cl = env.call("ai_add_checklist", json!({ "title": "T", "tags": ["release"], "items": [{ "text": "a", "tags": ["bug"] }, { "text": "b" }] }))["result"].clone();
    let id = cl["checklist"].as_str().or(cl.as_str()).unwrap().to_string();
    let found = env.call("ai_tags", json!({ "tag": "bug" }));
    assert_eq!(found["tagged"].as_array().unwrap().len(), 1);
    assert_eq!(env.load(&id)["tags"], json!(["release"]));
    let item = found["tagged"][0]["item"].clone();
    env.call("ai_tags", json!({ "checklist": id, "item": item, "add": ["done"], "remove": ["bug"] }));
    assert_eq!(env.load(&id)["items"][0]["tags"], json!(["done"]));
    env.call("ai_organize", json!({ "targets": [{ "checklist": id, "item": item }], "new_title": "Finished" }));
    assert_eq!(env.load(&id)["items"].as_array().unwrap().len(), 1);
}

/// A hidden project leaves the counters, not the disk; a removed project comes back with one command.
#[test]
fn projects_are_hidden_and_shown_again() {
    let env = Env::new();
    env.list("one", &["a"]);
    env.list("two", &["b", "c"]);
    let space = env.root.join("space").to_string_lossy().to_string();
    env.global("add_workspace", json!({ "path": space }));
    let total = |env: &Env| env.global("get_counts", json!({}))["total"].as_u64().unwrap();
    assert_eq!(total(&env), 3);
    let cfg = env.global("hide_projects", json!({ "workspace": space, "paths": [env.project("two")] }));
    let hidden = |cfg: &Value| cfg["workspaces"][0]["projects"].as_array().unwrap().iter().filter(|p| p["hidden"] == true).count();
    assert_eq!(hidden(&cfg), 1);
    assert_eq!(total(&env), 1);
    assert_eq!(env.global("show_hidden", json!({ "path": space, "on": true }))["workspaces"][0]["show_hidden"], true);
    let cfg = env.global("hide_projects", json!({ "workspace": space, "paths": [env.project("two")], "hidden": false }));
    assert_eq!((hidden(&cfg), &cfg["workspaces"][0]["show_hidden"]), (0, &json!(false)));
    assert_eq!(total(&env), 3);

    // A project outside the workspace is in the list of projects.
    let outside = env.root.join("outside");
    fs::create_dir_all(&outside).unwrap();
    env.global("open_project", json!({ "path": outside.to_string_lossy(), "remember": true }));
    let before: Vec<Value> = env.global("get_config", json!({}))["projects"].as_array().unwrap().iter().map(|p| p["path"].clone()).collect();
    assert_eq!(env.global("remove_project", json!({ "paths": before }))["projects"].as_array().unwrap().len(), 0);
    assert_eq!(env.global("restore_projects", json!({ "paths": before }))["projects"].as_array().unwrap().len(), before.len());
    assert_eq!(before.len(), 1);
}

/// New settings stay inside their limits whatever is written.
#[test]
fn new_settings_are_checked() {
    let env = Env::new();
    let s = env.global("set_settings", json!({ "settings": { "lists_scale": 99, "sidebar_width": "x", "zoom_step": null, "update_skip": "<b>", "tag_catalog": [{ "name": " #A " }, { "name": "a" }, { "name": "" }, 4, { "name": "b", "color": "red" }] } }))["settings"].clone();
    assert_eq!((&s["lists_scale"], &s["sidebar_width"], &s["zoom_step"], &s["update_skip"]), (&json!(2.5), &json!(272.0), &json!(0.05), &json!("")));
    assert_eq!(s["tag_catalog"].as_array().unwrap().len(), 2);
    assert_eq!(s["tag_catalog"][1]["color"], "#7c6cff");
    let kept = env.global("set_settings", json!({ "settings": { "tag_catalog": [{ "name": "in-progress", "label": " en cours " }] } }))["settings"].clone();
    assert_eq!(kept["tag_catalog"][0]["label"], "en cours");
    assert_eq!(s["module_update"], false);
}

/// A rule of a label reaches the assistants: a labelled checklist counts for all its lines, an answer ends the request, a
/// new note of the user starts it again, and a built-in label never carries a rule.
#[test]
fn rules_of_labels_reach_the_assistants() {
    let env = Env::new();
    let catalog = json!([
        { "name": "bug", "color": "#ff5d73", "rule": "Never read", "rule_on": true, "rule_ask": true },
        { "name": "Details", "color": "#112233", "rule": "Explain it at length", "rule_on": true, "rule_ask": true },
        { "name": "Short", "color": "#112233", "rule": "One sentence", "rule_on": true }
    ]);
    let settings = |catalog: &Value| json!({ "settings": { "files_location": "project", "pointer_mode": "auto", "tag_catalog": catalog } });
    let cfg = env.global("set_settings", settings(&catalog));
    assert_eq!((&cfg["settings"]["tag_catalog"][0]["rule"], &cfg["settings"]["tag_catalog"][0]["rule_on"]), (&json!(""), &json!(false)));
    let file = |name: &str| fs::read_to_string(env.root.join("space/one/turingcheck").join(name)).unwrap();
    let (cl, ids) = env.list("one", &["first", "second"]);
    env.call("open_project", json!({}));
    assert!(file("AI_INSTRUCTIONS.md").contains("**Details**: Explain it at length") && !file("AI_INSTRUCTIONS.md").contains("Never read"));
    assert!(file("AI_TODO.md").contains("Nothing is waiting for you"));

    // Only the label that asks for an answer makes a line wait; a built-in one changes nothing.
    env.call("set_tags", json!({ "checklist": cl, "item": ids[0], "tags": ["Short", "bug"] }));
    assert!(file("AI_TODO.md").contains("Nothing is waiting for you"));

    // The label of the checklist counts for the lines without a label, and comes first.
    env.call("set_tags", json!({ "kind": "checklist", "checklist": cl, "tags": ["details"] }));
    let todo = file("AI_TODO.md");
    assert!(todo.contains(&ids[0]) && todo.contains(&ids[1]) && todo.contains("rules to follow: `Details`, `Short`"), "{todo}");
    assert_eq!(todo.matches("Explain it at length").count(), 1);

    // Answered: no longer asked. A new note of the user asks again.
    env.call("ai_note", json!({ "checklist": cl, "item": ids[1], "text": "Here is the detail" }));
    assert!(!file("AI_TODO.md").contains(&ids[1]));
    env.call("add_note", json!({ "checklist": cl, "item": ids[1], "text": "And why?" }));
    assert!(file("AI_TODO.md").contains(&ids[1]));

    // A journal entry too; an older list stays as it was; a rule turned off is silent.
    let entry = env.call("ai_journal", json!({ "title": "Limit", "text": "Two columns." }))["result"]["id"].as_str().unwrap().to_string();
    env.call("set_tags", json!({ "kind": "journal", "entry": entry, "tags": ["Details"] }));
    assert!(file("AI_TODO.md").contains(&entry));
    env.call("ai_journal_reply", json!({ "entry": entry, "reply": "Because of the paper." }));
    assert!(!file("AI_TODO.md").contains(&entry));
    env.call("set_inbox", json!({ "style": "complete" }));
    assert!(!file("AI_TODO.md").contains("Explain it"));
    env.call("set_inbox", json!({ "style": "" }));
    let mut off = catalog.clone();
    off[1]["rule_on"] = json!(false);
    env.global("set_settings", settings(&off));
    env.call("open_project", json!({}));
    assert!(!file("AI_TODO.md").contains("Explain it") && !file("AI_INSTRUCTIONS.md").contains("Explain it"));
}

/// What is shown always follows the files, even when an assistant writes them by hand, and a folded workspace is remembered.
#[test]
fn screens_follow_the_files_and_workspaces_fold() {
    let env = Env::new();
    let (cl, _) = env.list("one", &["a"]);
    let space = env.root.join("space").to_string_lossy().to_string();
    env.global("add_workspace", json!({ "path": space }));
    let path = env.root.join("space/one/turingcheck/checklists").join(format!("{cl}.json"));
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
    let write = |text: &str, date: std::time::SystemTime| {
        fs::write(&path, text).unwrap();
        fs::File::options().write(true).open(&path).unwrap().set_modified(date).unwrap();
    };
    let first = fs::read_to_string(&path).unwrap();
    write(&first, old);
    let total = || env.global("get_counts", json!({}))["total"].as_u64().unwrap();
    assert_eq!((total(), total()), (1, 1));
    // Same size, another date: read again.
    write(&first.replace("\"text\": \"a\"", "\"text\": \"b\""), old + std::time::Duration::from_secs(5));
    assert_eq!(env.load(&cl)["items"][0]["text"], "b");
    fs::remove_file(&path).unwrap();
    assert_eq!(total(), 0);

    // A project of a workspace is not added to the list of projects; one below another project, or too deep, is.
    env.on("one", "open_project", json!({ "remember": true }));
    assert_eq!(env.global("get_config", json!({}))["projects"], json!([]));
    fs::create_dir_all(env.root.join("space/one/inside/.git")).unwrap();
    env.on("one/inside", "open_project", json!({ "remember": true }));
    assert_eq!(env.global("get_config", json!({}))["projects"].as_array().unwrap().len(), 1);

    env.global("fold_workspace", json!({ "path": space, "on": true }));
    assert_eq!(env.global("get_config", json!({}))["workspaces"][0]["folded"], true);
    env.global("fold_workspace", json!({ "path": space, "on": false }));
    assert_eq!(env.global("get_config", json!({}))["workspaces"][0]["folded"], false);
}
