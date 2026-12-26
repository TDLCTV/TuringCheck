//! Tests of what moves or is copied between projects, and of the marks given to a whole project.

use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use turingcheck_core::api::{dispatch, Ctx};
use turingcheck_core::util::new_id;

/// A temporary data folder and two projects.
struct Env {
    ctx: Ctx,
    root: PathBuf,
}

impl Drop for Env {
    /// Removes the folders of the test.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl Env {
    /// Creates the folders of one test.
    fn new() -> Env {
        let root = std::env::temp_dir().join(format!("turingcheck-transfer-{}", new_id()));
        for name in ["one", "two"] {
            fs::create_dir_all(root.join(name).join(".git")).unwrap();
        }
        let env = Env { ctx: Ctx { data_dir: root.join("data") }, root };
        dispatch(&env.ctx, "set_settings", &json!({ "settings": { "files_location": "project", "pointer_mode": "never" } })).unwrap();
        env
    }

    /// Returns the folder of a project.
    fn place(&self, name: &str) -> String {
        self.root.join(name).to_string_lossy().to_string()
    }

    /// Runs a command on a project and returns its answer, or the error.
    fn attempt(&self, name: &str, cmd: &str, mut args: Value) -> Result<Value, String> {
        args["path"] = json!(self.place(name));
        dispatch(&self.ctx, cmd, &args)
    }

    /// Runs a command that must succeed.
    fn on(&self, name: &str, cmd: &str, args: Value) -> Value {
        self.attempt(name, cmd, args).unwrap_or_else(|e| panic!("{cmd} failed: {e}"))
    }

    /// Creates a checklist with lines and returns their identifiers.
    fn list(&self, name: &str, mode: &str, lines: &[&str]) -> (String, Vec<String>) {
        let cl = self.on(name, "create_checklist", json!({ "title": "List", "mode": mode }))["result"].as_str().unwrap().to_string();
        let ids = lines.iter().map(|t| self.on(name, "add_item", json!({ "checklist": cl, "text": t }))["result"].as_str().unwrap().to_string()).collect();
        (cl, ids)
    }

    /// Returns the checklists of a project.
    fn lists(&self, name: &str) -> Vec<Value> {
        self.on(name, "open_project", json!({}))["state"]["checklists"].as_array().unwrap().clone()
    }

    /// Returns every line of a project.
    fn lines(&self, name: &str) -> Vec<Value> {
        self.lists(name).iter().flat_map(|c| c["items"].as_array().unwrap().clone()).collect()
    }

    /// Embeds a small file in a line.
    fn attach(&self, name: &str, cl: &str, item: &str) {
        self.on(name, "attach_data", json!({ "checklist": cl, "item": item, "note": "", "name": "log.txt", "data": "data:text/plain;base64,aGVsbG8=" }));
    }

    /// Returns the path of the first embedded file of a line, once checked that it is on the disk.
    fn file_of(&self, name: &str, line: &Value) -> PathBuf {
        let file = line["notes"][0]["attachments"][0]["file"].as_str().unwrap();
        let path = self.root.join(name).join("turingcheck").join(file);
        assert_eq!(fs::read_to_string(&path).unwrap(), "hello", "{file}");
        path
    }
}

/// A line moved to another project takes its notes and files with it; one undo brings everything back, from either side.
#[test]
fn a_line_moves_to_another_project_and_back() {
    let env = Env::new();
    let (a, ids) = env.list("one", "simple", &["first", "second"]);
    let (b, _) = env.list("two", "simple", &["there"]);
    env.attach("one", &a, &ids[0]);
    let old = env.file_of("one", &env.lines("one")[0]);
    let send = json!({ "to_path": env.place("two"), "to": b, "items": [{ "checklist": a, "item": ids[0] }] });
    env.on("one", "transfer", send.clone());
    assert_eq!(env.lines("one").len(), 1);
    let there = env.lines("two");
    assert_eq!((there.len(), &there[1]["id"]), (2, &json!(ids[0])), "the line keeps its identifier");
    env.file_of("two", &there[1]);
    assert!(!old.exists(), "the file left with its line");

    for side in ["one", "two"] {
        env.on(side, "undo", json!({}));
        assert_eq!((env.lines("one").len(), env.lines("two").len()), (2, 1), "undone from {side}");
        env.file_of("one", &env.lines("one")[0]);
        env.on(side, "redo", json!({}));
        assert_eq!((env.lines("one").len(), env.lines("two").len()), (1, 2), "redone from {side}");
        env.file_of("two", &env.lines("two")[1]);
    }

    // Something else was done there since: nothing is half undone, and no line is lost or doubled.
    env.on("two", "add_item", json!({ "checklist": b, "text": "later" }));
    assert!(env.attempt("one", "undo", json!({})).is_err());
    assert_eq!((env.lines("one").len(), env.lines("two").len()), (1, 3));
}

/// A copy has its own identifiers and its own files, in the same project or in another one.
#[test]
fn a_copied_line_is_independent() {
    let env = Env::new();
    let (a, ids) = env.list("one", "simple", &["first"]);
    env.attach("one", &a, &ids[0]);
    let items = json!([{ "checklist": a, "item": ids[0] }]);
    env.on("one", "transfer", json!({ "to_path": env.place("one"), "to": a, "copy": true, "items": items }));
    env.on("one", "transfer", json!({ "to_path": env.place("two"), "new_title": "Made", "copy": true, "items": items }));
    let (one, two) = (env.lines("one"), env.lines("two"));
    assert_eq!((one.len(), two.len()), (2, 1));
    assert!(one[1]["id"] != one[0]["id"] && two[0]["id"] != one[0]["id"]);
    env.on("one", "delete_item", json!({ "checklist": a, "item": ids[0] }));
    env.file_of("one", &env.lines("one")[0]);
    env.file_of("two", &two[0]);
}

/// Whole checklists move with their sections; the origin of the former project is not kept, and a state that has no
/// meaning in another kind of checklist is not either.
#[test]
fn checklists_and_states_follow_the_rules_of_their_new_place() {
    let env = Env::new();
    let (a, ids) = env.list("one", "double", &["work"]);
    env.on("one", "set_section", json!({ "checklist": a, "item": ids[0], "section": "Part" }));
    env.on("one", "update_checklist", json!({ "checklist": a, "title": "List", "version": "9.9.9", "branch": "old" }));
    env.on("one", "set_status", json!({ "checklist": a, "item": ids[0], "status": "review" }));
    env.on("one", "transfer", json!({ "to_path": env.place("two"), "lists": [a] }));
    assert!(env.lists("one").is_empty());
    let c = env.lists("two")[0].clone();
    assert_eq!((&c["mode"], &c["items"][0]["section"], &c["items"][0]["status"]), (&json!("double"), &json!("Part"), &json!("review")));
    assert!(c["version"] != "9.9.9" && c["branch"] != "old");

    let (b, _) = env.list("one", "simple", &[]);
    env.on("two", "transfer", json!({ "to_path": env.place("one"), "to": b, "items": [{ "checklist": c["id"], "item": ids[0] }] }));
    assert_eq!(env.lines("one")[0]["status"], "todo");

    env.on("one", "transfer", json!({ "to_path": env.place("one"), "lists": [b], "copy": true, "suffix": "(copy)" }));
    let titles: Vec<Value> = env.lists("one").iter().map(|c| c["title"].clone()).collect();
    assert!(titles.contains(&json!("List (copy)")), "{titles:?}");
}

/// Wrong requests change nothing, and listing the checklists of a project creates nothing in it.
#[test]
fn wrong_transfers_are_refused() {
    let env = Env::new();
    let (a, ids) = env.list("one", "simple", &["first"]);
    assert_eq!(env.on("two", "list_names", json!({})), json!([]));
    assert!(!env.root.join("two").join("turingcheck").exists());
    let items = json!([{ "checklist": a, "item": ids[0] }]);
    for bad in [json!({ "to_path": env.place("two") }), json!({ "to_path": env.place("two"), "to": "none", "items": items }), json!({ "to_path": env.place("none"), "new_title": "x", "items": items }),
        json!({ "to_path": env.place("two"), "to": "../x", "items": items }), json!({ "to_path": env.place("one"), "lists": [a] }), json!({ "to_path": env.place("two"), "new_title": "x", "items": [{ "checklist": a, "item": "gone" }] })] {
        assert!(env.attempt("one", "transfer", bad.clone()).is_err(), "{bad}");
    }
    assert_eq!((env.lines("one").len(), env.lists("two").len()), (1, 0));
}

/// The marks of a whole project: lines and journal, in one step that can be undone.
#[test]
fn a_whole_project_is_marked_at_once() {
    let env = Env::new();
    env.list("one", "simple", &["a", "b"]);
    env.list("one", "ideas", &["idea"]);
    for title in ["n1", "n2"] {
        env.on("one", "journal_add", json!({ "kind": "idea", "title": title }));
    }
    assert_eq!(env.on("one", "mark_all", json!({ "what": "failed" }))["result"]["done"], 2, "ideas are never declined as problems");
    env.on("one", "undo", json!({}));
    assert!(env.lines("one").iter().all(|l| l["status"] == "todo"));
    env.on("one", "mark_all", json!({ "what": "unread" }));
    env.on("one", "mark_all", json!({ "what": "read" }));
    assert_eq!(env.on("one", "open_project", json!({}))["state"]["journal_unread"], 0);
    assert_eq!(env.on("one", "mark_all", json!({ "what": "ignore" }))["result"]["done"], 3);
    assert!(env.lines("one").is_empty());
    assert!(env.attempt("one", "mark_all", json!({ "what": "other" })).is_err());
}

/// A line waiting for the confirmation of the user comes back to the AI when the user writes on it, until it answers.
#[test]
fn a_note_on_a_line_to_confirm_reaches_the_ai() {
    let env = Env::new();
    let (a, ids) = env.list("one", "double", &["work"]);
    env.on("one", "set_status", json!({ "checklist": a, "item": ids[0], "status": "review" }));
    let todo = || fs::read_to_string(env.root.join("one").join("turingcheck").join("AI_TODO.md")).unwrap();
    assert!(!todo().contains(&ids[0]));
    env.on("one", "add_note", json!({ "checklist": a, "item": ids[0], "text": "and the details?" }));
    assert!(todo().contains("who wrote since") && todo().contains("and the details?"));
}
