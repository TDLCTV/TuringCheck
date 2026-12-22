//! End-to-end tests of the engine, through the same command entry point as the interface.

use turingcheck_core::api::{dispatch, Ctx};
use turingcheck_core::model::ClipContent;
use turingcheck_core::settings::{Config, Settings};
use turingcheck_core::store::Project;
use turingcheck_core::util::new_id;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

/// A temporary software data folder and a temporary project folder.
struct Env {
    ctx: Ctx,
    project: PathBuf,
    root: PathBuf,
}

impl Env {
    /// Creates empty folders for one test.
    fn new() -> Env {
        let root = std::env::temp_dir().join(format!("turingcheck-test-{}", new_id()));
        let project = root.join("my-project");
        fs::create_dir_all(&project).unwrap();
        let env = Env { ctx: Ctx { data_dir: root.join("data") }, project, root };
        // The older tests expect the files inside the project and the pointers written without a question.
        env.settings(json!({}));
        env
    }

    /// Runs a command on the test project and returns its result.
    fn call(&self, cmd: &str, mut args: Value) -> Value {
        args["path"] = json!(self.project.to_string_lossy());
        dispatch(&self.ctx, cmd, &args).unwrap_or_else(|e| panic!("{cmd} failed: {e}"))
    }

    /// Runs a command that must fail and returns its error code.
    fn fail(&self, cmd: &str, mut args: Value) -> String {
        args["path"] = json!(self.project.to_string_lossy());
        dispatch(&self.ctx, cmd, &args).unwrap_err().split('|').next().unwrap().to_string()
    }

    /// Saves settings changed from the defaults.
    fn settings(&self, mut changes: Value) -> Settings {
        for (key, value) in [("files_location", "project"), ("pointer_mode", "auto")] {
            if changes.get(key).is_none() {
                changes[key] = json!(value);
            }
        }
        let out = dispatch(&self.ctx, "set_settings", &json!({ "settings": changes })).unwrap();
        Settings::from_value(&out["settings"])
    }

    /// Returns a path inside the `turingcheck` folder.
    fn data(&self, rel: &str) -> PathBuf {
        self.project.join("turingcheck").join(rel)
    }

    /// Creates a checklist with one line and returns both identifiers.
    fn line(&self, text: &str) -> (String, String) {
        let cl = self.call("create_checklist", json!({ "title": "Release 1.0" }))["result"].as_str().unwrap().to_string();
        let item = self.call("add_item", json!({ "checklist": cl, "text": text }))["result"].as_str().unwrap().to_string();
        (cl, item)
    }
}

impl Drop for Env {
    /// Removes the temporary folders.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// A small opaque red picture.
fn picture() -> ClipContent {
    ClipContent::Image { width: 4, height: 3, rgba: [255, 0, 0, 255].repeat(12) }
}

#[test]
fn opening_a_project_creates_its_files_and_the_ai_instructions() {
    let env = Env::new();
    fs::write(env.project.join("CLAUDE.md"), "# My rules\n\nKeep this.\n").unwrap();
    let out = env.call("open_project", json!({ "remember": true }));
    assert!(env.data("checklists").is_dir() && env.data("attachments").is_dir() && env.data("archive").is_dir());
    assert!(fs::read_to_string(env.data(".gitignore")).unwrap().contains("attachments/"));
    let text = fs::read_to_string(env.data("AI_INSTRUCTIONS.md")).unwrap();
    assert!(text.contains("not automatic") && text.contains("\"status\": \"resolved\"") && text.contains("attachments"));
    let claude = fs::read_to_string(env.project.join("CLAUDE.md")).unwrap();
    assert!(claude.starts_with("# My rules\n\nKeep this.") && claude.contains("turingcheck:start"));
    assert!(fs::read_to_string(env.project.join("AGENTS.md")).unwrap().contains("AI_INSTRUCTIONS.md"));
    assert_eq!(out["state"]["name"], "my-project");
    let cfg = Config::load(&env.ctx.data_dir);
    assert_eq!(cfg.projects.len(), 1);
    assert_eq!(cfg.last_project, cfg.projects[0]);

    // Opening twice changes nothing; a refresh does not write the configuration.
    env.call("open_project", json!({}));
    assert_eq!(fs::read_to_string(env.project.join("CLAUDE.md")).unwrap(), claude);
    assert_eq!(claude.matches("turingcheck:start").count(), 1);

    // Turning the pointers off removes only the TuringCheck block.
    env.settings(json!({ "instruction_claude_md": false, "instruction_agents_md": false, "custom_instructions": "Always test on two screens." }));
    env.call("open_project", json!({}));
    assert_eq!(fs::read_to_string(env.project.join("CLAUDE.md")).unwrap(), "# My rules\n\nKeep this.\n");
    assert!(!env.project.join("AGENTS.md").exists());
    assert!(fs::read_to_string(env.data("AI_INSTRUCTIONS.md")).unwrap().contains("Always test on two screens."));
}

#[test]
fn a_minimal_file_written_by_an_ai_is_completed() {
    let env = Env::new();
    env.call("open_project", json!({}));
    fs::write(
        env.data("checklists/2026-12-22-export.json"),
        r#"{ "title": "Export", "items": [ { "text": "Dialog is centred", "steps": "File > Export" }, { "text": "Second", "status": "weird" } ] }"#,
    )
    .unwrap();
    let state = env.call("open_project", json!({}))["state"].clone();
    let c = &state["checklists"][0];
    assert_eq!(c["id"], "2026-12-22-export");
    assert_eq!(c["source"], "ai");
    assert_eq!(c["items"][0]["status"], "todo");
    assert_eq!(c["items"][1]["status"], "todo");
    assert!(!c["items"][0]["id"].as_str().unwrap().is_empty());
    assert_ne!(c["items"][0]["id"], c["items"][1]["id"]);
    assert_eq!(state["counts"]["todo"], 2);
}

#[test]
fn a_broken_file_is_reported_and_left_untouched() {
    let env = Env::new();
    env.call("open_project", json!({}));
    fs::write(env.data("checklists/broken.json"), "{ not json").unwrap();
    let state = env.call("open_project", json!({}))["state"].clone();
    assert_eq!(state["errors"][0]["file"], "broken.json");
    assert_eq!(fs::read_to_string(env.data("checklists/broken.json")).unwrap(), "{ not json");
}

#[test]
fn notes_and_embedded_files_are_stored_in_the_project() {
    let env = Env::new();
    env.call("open_project", json!({}));
    let (cl, item) = env.line("The window keeps its size");
    let ids = json!({ "checklist": cl, "item": item });
    let mut with_text = ids.clone();
    with_text["text"] = json!("It shrinks after a restart");
    let note = env.call("add_note", with_text)["result"].as_str().unwrap().to_string();

    let p = Project::new(&env.project.to_string_lossy()).unwrap();
    let s = Settings::default();
    // A screenshot joins the existing note; a quotation and a file create their own notes.
    let n = p.attach(&cl, &item, Some(&note), picture(), &s).unwrap();
    assert_eq!(n.attachments[0].kind, "image");
    let quote = p.attach(&cl, &item, None, ClipContent::Text("error 42: \"disk\"".into()), &s).unwrap();
    assert!(quote.attachments[0].name.starts_with("quote-") && quote.attachments[0].name.ends_with(".md"));
    let log = env.root.join("app.log");
    fs::write(&log, "line 1\nline 2\n").unwrap();
    let file = p.attach(&cl, &item, None, ClipContent::Files(vec![log.clone(), log.clone()]), &s).unwrap();
    assert_eq!(file.attachments.len(), 2);
    assert_eq!(file.attachments[1].name, "app-2.log");

    let img = env.call("read_attachment", json!({ "file": n.attachments[0].file }));
    assert!(img["data_url"].as_str().unwrap().starts_with("data:image/png;base64,iVBOR"));
    let txt = env.call("read_attachment", json!({ "file": quote.attachments[0].file }));
    assert_eq!(txt["text"], "error 42: \"disk\"");
    assert!(env.data(&file.attachments[0].file).is_file());

    // What an AI reads: the checklist file names every note and file.
    let raw = fs::read_to_string(env.data(&format!("checklists/{cl}.json"))).unwrap();
    assert!(raw.contains("It shrinks after a restart") && raw.contains(&n.attachments[0].file));

    // Refused inputs.
    assert_eq!(env.fail("read_attachment", json!({ "file": "../../CLAUDE.md" })), "bad_path");
    assert_eq!(env.fail("read_attachment", json!({ "file": "C:\\Windows\\win.ini" })), "bad_path");
    assert_eq!(env.fail("add_item", json!({ "checklist": cl, "text": "   " })), "empty_text");
    assert_eq!(env.fail("add_item", json!({ "checklist": "../x", "text": "a" })), "bad_id");
    assert_eq!(env.fail("set_status", json!({ "checklist": cl, "item": item, "status": "nope" })), "bad_status");
    let tiny = Settings::from_value(&json!({ "max_attachment_mb": 0.1 }));
    let big = ClipContent::Text("x".repeat(200_000));
    assert!(p.attach(&cl, &item, None, big, &tiny).unwrap_err().starts_with("too_large"));

    // Removing one file, then the note.
    let mut del = ids.clone();
    del["note"] = json!(file.id);
    del["file"] = json!(file.attachments[0].file);
    env.call("delete_attachment", del);
    assert!(!env.data(&file.attachments[0].file).exists());
    let mut del_note = ids.clone();
    del_note["note"] = json!(note);
    env.call("delete_note", del_note);
    assert!(!env.data(&n.attachments[0].file).exists());
}

#[test]
fn a_line_validated_by_the_user_is_archived_and_its_files_deleted() {
    let env = Env::new();
    env.settings(json!({ "attachment_policy": "delete" }));
    env.call("open_project", json!({}));
    let (cl, item) = env.line("Sound plays on the left speaker");
    let p = Project::new(&env.project.to_string_lossy()).unwrap();
    let note = p.attach(&cl, &item, None, picture(), &Settings::default()).unwrap();
    assert!(env.data(&note.attachments[0].file).is_file());

    let out = env.call("set_status", json!({ "checklist": cl, "item": item, "status": "passed" }));
    assert_eq!(out["result"]["archived"]["reason"], "user_validated");
    assert!(!env.data(&format!("attachments/{item}")).exists(), "files are deleted when the setting says so");
    assert!(!env.data(&format!("checklists/{cl}.json")).exists(), "an emptied checklist is removed");
    assert_eq!(out["state"]["archive_count"], 1);

    let archive = fs::read_to_string(env.data("archive/archive.jsonl")).unwrap();
    assert_eq!(archive.lines().count(), 1);
    let entry: Value = serde_json::from_str(archive.lines().next().unwrap()).unwrap();
    assert_eq!(entry["item"]["text"], "Sound plays on the left speaker");
    assert_eq!(entry["item"]["notes"][0]["attachments"][0]["kept"], false);
    assert_eq!(entry["files_kept"], false);
    assert_eq!(entry["checklist_title"], "Release 1.0");
}

#[test]
fn a_line_resolved_by_the_ai_is_archived_with_its_notes() {
    let env = Env::new();
    env.call("open_project", json!({}));
    let (cl, item) = env.line("Animation is smooth");
    env.call("add_item", json!({ "checklist": cl, "text": "Other line" }));
    env.call("add_note", json!({ "checklist": cl, "item": item, "text": "Stutters at the end" }));
    let out = env.call("set_status", json!({ "checklist": cl, "item": item, "status": "failed" }));
    assert_eq!(out["result"]["archived"], Value::Null);
    assert_eq!(out["state"]["counts"]["failed"], 1);

    // The AI edits the file: it answers with a note and closes the line.
    let file = env.data(&format!("checklists/{cl}.json"));
    let mut doc: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    doc["items"][0]["status"] = json!("resolved");
    doc["items"][0]["notes"].as_array_mut().unwrap().push(json!({ "author": "ai", "text": "Fixed the easing curve" }));
    fs::write(&file, doc.to_string()).unwrap();

    let out = env.call("open_project", json!({}));
    assert_eq!(out["result"]["archived"][0]["reason"], "ai_resolved");
    assert_eq!(out["state"]["checklists"][0]["items"].as_array().unwrap().len(), 1);
    assert_eq!(out["state"]["checklists"][0]["items"][0]["text"], "Other line");
    let entries = env.call("get_archive", json!({}));
    assert_eq!(entries[0]["item"]["notes"][0]["text"], "Stutters at the end");
    assert_eq!(entries[0]["item"]["notes"][1]["author"], "ai");

    // With archiving turned off, lines stay where they are.
    env.settings(json!({ "archive_on_pass": false, "archive_on_resolved": false }));
    let other = out["state"]["checklists"][0]["items"][0]["id"].as_str().unwrap().to_string();
    let out = env.call("set_status", json!({ "checklist": cl, "item": other, "status": "passed" }));
    assert_eq!(out["state"]["counts"]["passed"], 1);
    assert_eq!(out["state"]["archive_count"], 1);
}

#[test]
fn kept_files_follow_the_size_limit_and_can_be_restored() {
    let env = Env::new();
    env.call("open_project", json!({}));
    let s = env.settings(json!({ "attachment_policy": "keep_all" }));
    let p = Project::new(&env.project.to_string_lossy()).unwrap();
    let (cl, a) = env.line("First");
    let note = p.attach(&cl, &a, None, ClipContent::Text("a".repeat(700_000)), &s).unwrap();
    let out = env.call("set_status", json!({ "checklist": cl, "item": a, "status": "passed" }));
    let entry_a = out["result"]["archived"]["id"].as_str().unwrap().to_string();
    let kept = out["result"]["archived"]["item"]["notes"][0]["attachments"][0]["file"].as_str().unwrap().to_string();
    assert_eq!(kept, format!("archive/files/{entry_a}/{}", note.attachments[0].name));
    assert!(env.data(&kept).is_file());
    assert_eq!(out["state"]["archive_bytes"], 700_000);

    // Restoring brings the line, its note and its file back.
    env.call("restore_entry", json!({ "entry": entry_a }));
    let state = env.call("open_project", json!({}))["state"].clone();
    assert_eq!(state["archive_count"], 0);
    let item = &state["checklists"][0]["items"][0];
    assert_eq!(item["status"], "todo");
    assert!(env.data(item["notes"][0]["attachments"][0]["file"].as_str().unwrap()).is_file());

    // A 1 MB limit keeps the newest files only.
    let s = env.settings(json!({ "attachment_policy": "keep_limited", "keep_limit_value": 1, "keep_limit_unit": "MB" }));
    assert_eq!(s.keep_limit_bytes(), 1_048_576);
    let cl = state["checklists"][0]["id"].as_str().unwrap().to_string();
    let b = env.call("add_item", json!({ "checklist": cl, "text": "Second" }))["result"].as_str().unwrap().to_string();
    p.attach(&cl, &b, None, ClipContent::Text("b".repeat(700_000)), &s).unwrap();
    let first = item["id"].as_str().unwrap();
    let old = env.call("set_status", json!({ "checklist": cl, "item": first, "status": "passed" }))["result"]["archived"]["id"].as_str().unwrap().to_string();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let out = env.call("set_status", json!({ "checklist": cl, "item": b, "status": "passed" }));
    let new = out["result"]["archived"]["id"].as_str().unwrap().to_string();
    assert!(!env.data(&format!("archive/files/{old}")).exists(), "oldest files removed");
    assert!(env.data(&format!("archive/files/{new}")).is_dir(), "newest files kept");
    assert_eq!(out["state"]["archive_bytes"], 700_000);
    let entries = env.call("get_archive", json!({}));
    assert_eq!(entries[1]["files_kept"], false);
    assert_eq!(entries[1]["item"]["notes"][0]["attachments"][0]["kept"], false);

    env.call("delete_entry", json!({ "entry": new }));
    assert!(!env.data(&format!("archive/files/{new}")).exists());
    env.call("clear_archive", json!({}));
    assert_eq!(env.call("get_archive", json!({})).as_array().unwrap().len(), 0);
}

#[test]
fn wrong_settings_fall_back_to_safe_values() {
    let d = Settings::default();
    let s = Settings::from_value(&json!({
        "language": "xx", "theme": 3, "accent": "red", "animations": "yes", "ui_scale": 99,
        "attachment_policy": null, "keep_limit_value": -5, "keep_limit_unit": "TB",
        "max_attachment_mb": "big", "refresh_seconds": 0, "workspace_scan_depth": 2.6, "custom_instructions": 12
    }));
    assert_eq!(s.language, d.language);
    assert_eq!(s.theme, d.theme);
    assert_eq!(s.accent, d.accent);
    assert_eq!(s.animations, d.animations);
    assert_eq!(s.ui_scale, 1.6);
    assert_eq!(s.attachment_policy, "keep_session");
    assert_eq!(s.keep_limit_value, 0.0);
    assert_eq!(s.keep_limit_unit, "MB");
    assert_eq!(s.max_attachment_mb, d.max_attachment_mb);
    assert_eq!(s.refresh_seconds, 0.5);
    assert_eq!(s.workspace_scan_depth, 3.0);
    assert_eq!(s.custom_instructions, "");
    assert_eq!(Settings::from_value(&Value::Null), d);
    assert_eq!(Settings::from_value(&json!({ "keep_limit_value": 2, "keep_limit_unit": "GB" })).keep_limit_bytes(), 2_147_483_648);
}

#[test]
fn a_folder_of_projects_with_one_named_turingcheck_is_a_workspace() {
    let env = Env::new();
    let hub = env.root.join("hub");
    for name in ["alpha", "turingcheck", "gamma"] {
        fs::create_dir_all(hub.join("projects").join(name).join(".git")).unwrap();
    }
    // The project named like the data folder does not turn its parent into a project.
    let found = turingcheck_core::api::scan_workspace(&hub, 2);
    let names: Vec<&str> = found.iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["alpha", "gamma", "turingcheck"]);
    // A folder of projects is offered as a workspace.
    let parent = hub.join("projects");
    assert!(dispatch(&env.ctx, "open_project", &json!({ "path": parent.to_string_lossy() })).unwrap_err().starts_with("holds_projects|"));
    assert!(dispatch(&env.ctx, "open_project", &json!({ "path": hub.to_string_lossy() })).unwrap_err().starts_with("holds_projects|"));
    // Opened as a project anyway: the name `turingcheck` is taken, so the hidden folder is used and the project of that name is left alone.
    let out = dispatch(&env.ctx, "open_project", &json!({ "path": parent.to_string_lossy(), "force": true })).unwrap();
    assert!(out["state"]["data_dir"].as_str().unwrap().ends_with(".turingcheck"));
    assert!(parent.join(".turingcheck/checklists").is_dir() && parent.join(".turingcheck/AI_INSTRUCTIONS.md").is_file());
    assert_eq!(fs::read_dir(parent.join("turingcheck")).unwrap().count(), 1);
    assert!(fs::read_to_string(parent.join("CLAUDE.md")).unwrap().contains(".turingcheck/AI_INSTRUCTIONS.md"));
}

#[test]
fn an_unrelated_turingcheck_folder_is_never_written_and_other_assistants_get_their_file() {
    let env = Env::new();
    // The project already has its own `turingcheck` folder (source code, for example).
    fs::create_dir_all(env.project.join("turingcheck")).unwrap();
    fs::write(env.project.join("turingcheck/mod.rs"), "// mine").unwrap();
    env.settings(json!({ "instruction_gemini_md": true, "instruction_copilot": true, "instruction_cursor": true }));
    env.call("open_project", json!({}));
    assert_eq!(fs::read_dir(env.project.join("turingcheck")).unwrap().count(), 1, "the user's folder is untouched");
    assert!(env.project.join(".turingcheck/checklists").is_dir());
    for file in ["CLAUDE.md", "AGENTS.md", "GEMINI.md", ".github/copilot-instructions.md", ".cursor/rules/turingcheck.mdc"] {
        assert!(fs::read_to_string(env.project.join(file)).unwrap().contains(".turingcheck/AI_INSTRUCTIONS.md"), "{file}");
    }
    assert!(fs::read_to_string(env.project.join(".cursor/rules/turingcheck.mdc")).unwrap().starts_with("---\n"));
    let shown = env.call("get_instructions", json!({}));
    assert_eq!(shown["pointers"].as_array().unwrap().iter().filter(|p| p["present"] == true).count(), 5);
    // Turned off: the blocks and the rule file disappear, an existing file keeps its own content.
    fs::write(env.project.join("GEMINI.md"), format!("# Mine\n\n{}", fs::read_to_string(env.project.join("GEMINI.md")).unwrap())).unwrap();
    env.settings(json!({}));
    env.call("open_project", json!({}));
    assert!(!env.project.join(".cursor/rules/turingcheck.mdc").exists() && !env.project.join(".github/copilot-instructions.md").exists());
    assert_eq!(fs::read_to_string(env.project.join("GEMINI.md")).unwrap().trim(), "# Mine");
}

#[test]
fn a_chat_assistant_works_by_copy_and_paste() {
    let env = Env::new();
    env.settings(json!({}));
    env.call("open_project", json!({}));
    let made = env.call("ai_add_checklist", json!({ "title": "Sound", "items": [{ "text": "The sound plays" }, { "text": "The volume moves" }] }));
    let made = &made["result"];
    let (cl, first, second) = (made["checklist"].as_str().unwrap(), made["lines"][0].as_str().unwrap(), made["lines"][1].as_str().unwrap());
    env.call("set_status", json!({ "checklist": cl, "item": first, "status": "failed" }));
    env.call("add_note", json!({ "checklist": cl, "item": first, "text": "No sound at all" }));
    env.call("set_status", json!({ "checklist": cl, "item": second, "status": "failed" }));
    // What the user copies: the rules, the format, and the waiting lines with their ids.
    let prompt = env.call("chat_export", json!({ "lang": "fr" }));
    let prompt = prompt.as_str().unwrap();
    assert!(prompt.contains("\"turingcheck\": 1") && prompt.contains(first) && prompt.contains("No sound at all") && prompt.contains("Tu ne peux pas lire"));
    assert!(env.call("chat_export", json!({})).as_str().unwrap().contains("You cannot read my files"));
    // What the assistant answers, with text around the block and one wrong id.
    let answer = format!("Voici ma réponse {{sic}}.\n```json\n{{\"turingcheck\":1,\"answers\":[{{\"checklist\":\"{cl}\",\"line\":\"{first}\",\"note\":\"Fixed the mixer\",\"close\":true}},{{\"checklist\":\"{cl}\",\"line\":\"{second}\",\"note\":\"Which slider?\"}},{{\"checklist\":\"{cl}\",\"line\":\"nope\",\"note\":\"x\",\"close\":true}}],\"new_checklists\":[{{\"title\":\"After the fix\",\"items\":[{{\"text\":\"Sound after restart\"}}]}},{{\"checklist\":\"{cl}\",\"items\":[\"Mute works\"]}}]}}\n```\nBonne journée }}");
    let out = env.call("chat_import", json!({ "text": answer }));
    assert_eq!((out["closed"].as_u64(), out["notes"].as_u64(), out["checklists"].as_u64(), out["lines"].as_u64()), (Some(1), Some(1), Some(1), Some(2)));
    assert_eq!(out["errors"].as_array().unwrap().len(), 1);
    let state = env.call("open_project", json!({}));
    let lists = state["state"]["checklists"].as_array().unwrap();
    assert_eq!(lists.len(), 2);
    let sound = lists.iter().find(|c| c["id"] == cl).unwrap();
    assert!(sound["items"].as_array().unwrap().iter().any(|i| i["text"] == "Mute works"));
    assert!(sound["items"].as_array().unwrap().iter().any(|i| i["id"] == second && i["notes"].as_array().unwrap().iter().any(|n| n["text"] == "Which slider?" && n["author"] == "ai")));
    assert!(!sound["items"].as_array().unwrap().iter().any(|i| i["id"] == first), "the closed line is archived");
    assert_eq!(env.fail("chat_import", json!({ "text": "no block here" })), "chat_no_json");
}

#[test]
fn a_workspace_lists_its_projects() {
    let env = Env::new();
    let ws = env.root.join("hub");
    fs::create_dir_all(ws.join("projects/alpha/.git")).unwrap();
    fs::create_dir_all(ws.join("projects/beta")).unwrap();
    fs::write(ws.join("projects/beta/Cargo.toml"), "").unwrap();
    fs::create_dir_all(ws.join("node_modules/x/.git")).unwrap();
    let cfg = dispatch(&env.ctx, "add_workspace", &json!({ "path": ws.to_string_lossy() })).unwrap();
    let names: Vec<&str> = cfg["workspaces"][0]["projects"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["alpha", "beta"]);
    assert_eq!(cfg["workspaces"][0]["projects"][0]["initialized"], false);

    // Opening one of them creates its files, without adding it twice to the lists.
    let alpha = ws.join("projects/alpha");
    dispatch(&env.ctx, "open_project", &json!({ "path": alpha.to_string_lossy(), "remember": true })).unwrap();
    assert!(alpha.join("turingcheck/AI_INSTRUCTIONS.md").is_file());
    let cfg = dispatch(&env.ctx, "get_config", &json!({})).unwrap();
    assert_eq!(cfg["projects"].as_array().unwrap().len(), 0);
    assert_eq!(cfg["workspaces"][0]["projects"][0]["initialized"], true);
    let cfg = dispatch(&env.ctx, "remove_workspace", &json!({ "path": ws.to_string_lossy() })).unwrap();
    assert_eq!(cfg["workspaces"].as_array().unwrap().len(), 0);
    assert!(dispatch(&env.ctx, "open_project", &json!({ "path": "Z:\\nope\\nothing" })).unwrap_err().starts_with("folder_missing"));
}

#[test]
fn a_double_validation_line_needs_the_ai_and_the_user() {
    let env = Env::new();
    env.call("open_project", json!({}));
    let cl = env.call("create_checklist", json!({ "title": "To do", "mode": "double" }))["result"].as_str().unwrap().to_string();
    let a = env.call("add_item", json!({ "checklist": cl, "text": "Dark theme" }))["result"].as_str().unwrap().to_string();
    let b = env.call("add_item", json!({ "checklist": cl, "text": "Export" }))["result"].as_str().unwrap().to_string();
    let file = env.project.join("turingcheck/checklists").join(format!("{cl}.json"));
    let inbox = env.project.join("turingcheck/AI_TODO.md");
    assert!(fs::read_to_string(&inbox).unwrap().contains(&a), "a double line to do waits for the AI");

    // The AI writes `resolved` in the file: the line waits for the user instead of being archived.
    let edit = |id: &str, status: &str| {
        let mut v: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        for it in v["items"].as_array_mut().unwrap() {
            if it["id"] == id {
                it["status"] = json!(status);
                it["notes"].as_array_mut().unwrap().push(json!({ "author": "ai", "text": "done" }));
            }
        }
        fs::write(&file, v.to_string()).unwrap();
    };
    edit(&a, "resolved");
    let state = env.call("open_project", json!({}));
    assert_eq!(state["state"]["checklists"][0]["items"][0]["status"], "review");
    assert_eq!(state["state"]["archive_count"], 0);
    assert!(!fs::read_to_string(&inbox).unwrap().contains(&a));

    // The user asks for a rework: round 2, back in the AI list with the new note only.
    env.call("set_status", json!({ "checklist": cl, "item": a, "status": "failed" }));
    env.call("add_note", json!({ "checklist": cl, "item": a, "text": "Still too bright" }));
    let text = fs::read_to_string(&inbox).unwrap();
    assert!(text.contains("round 2") && text.contains("Still too bright") && !text.contains("note: done"));

    // The AI reworks, the user confirms: archived with both validations.
    edit(&a, "review");
    env.call("open_project", json!({}));
    let out = env.call("set_status", json!({ "checklist": cl, "item": a, "status": "passed" }));
    assert_eq!(out["result"]["archived"]["reason"], "double_validated");
    assert_eq!(out["result"]["archived"]["item"]["rework"], 1);

    // In a simple checklist, a remark left on a line not tested yet reaches the AI too.
    let simple = env.call("create_checklist", json!({ "title": "Tests" }))["result"].as_str().unwrap().to_string();
    let c = env.call("add_item", json!({ "checklist": simple, "text": "Sound" }))["result"].as_str().unwrap().to_string();
    assert!(!fs::read_to_string(&inbox).unwrap().contains(&c));
    env.call("add_note", json!({ "checklist": simple, "item": c, "text": "Idea while testing" }));
    assert!(fs::read_to_string(&inbox).unwrap().contains("Idea while testing"));
    env.call("delete_checklist", json!({ "checklist": simple }));

    // The user confirms first: the line waits for the AI, then is archived.
    let out = env.call("set_status", json!({ "checklist": cl, "item": b, "status": "passed" }));
    assert!(out["result"]["archived"].is_null());
    assert!(fs::read_to_string(&inbox).unwrap().contains(&b));
    edit(&b, "review");
    let state = env.call("open_project", json!({}));
    assert_eq!(state["state"]["archive_count"], 2);
}

#[test]
fn embedded_files_follow_the_storage_setting_and_the_old_folder_is_renamed() {
    let env = Env::new();
    // A project made by version 0.1: hidden folder, files inside the project.
    let old = env.project.join(".turingcheck");
    fs::create_dir_all(old.join("checklists")).unwrap();
    fs::create_dir_all(old.join("attachments/line1")).unwrap();
    fs::write(old.join("attachments/line1/a.txt"), "hello").unwrap();
    fs::write(old.join("checklists/c.json"), r#"{"title":"Old","items":[{"id":"line1","text":"x","notes":[{"text":"n","attachments":[{"file":"attachments/line1/a.txt","name":"a.txt","kind":"file","size":5}]}]}]}"#).unwrap();
    env.settings(json!({ "files_location": "app", "pointer_mode": "ask" }));
    let out = env.call("open_project", json!({}));
    assert!(!old.exists() && env.data("checklists/c.json").is_file(), "the hidden folder becomes visible");
    let files = PathBuf::from(out["state"]["files_dir"].as_str().unwrap());
    assert!(files.starts_with(env.root.join("data").join("files")), "files are stored next to the software");
    assert!(files.join("attachments/line1/a.txt").is_file() && !env.data("attachments/line1").exists());
    assert_eq!(env.call("read_attachment", json!({ "file": "attachments/line1/a.txt" }))["text"], "hello");
    let inbox = fs::read_to_string(env.data("AI_TODO.md")).unwrap();
    assert!(inbox.contains(&format!("{}/attachments/line1/a.txt", files.to_string_lossy().replace('\\', "/"))), "the AI gets the full path");

    // The pointers wait for the answer of the user.
    assert_eq!(out["result"]["ask_pointers"], true);
    assert!(!env.project.join("CLAUDE.md").exists());
    env.call("set_pointer_choice", json!({ "allow": true }));
    assert!(fs::read_to_string(env.project.join("CLAUDE.md")).unwrap().contains("turingcheck/AI_INSTRUCTIONS.md"));
    assert_eq!(env.call("open_project", json!({}))["result"]["ask_pointers"], false);

    // Back inside the project: the files come back.
    env.settings(json!({ "files_location": "project", "pointer_mode": "ask" }));
    env.call("open_project", json!({}));
    assert!(env.data("attachments/line1/a.txt").is_file() && !files.join("attachments/line1").exists());
}

#[test]
fn severity_tags_origin_models_report_and_retest() {
    let env = Env::new();
    fs::create_dir_all(env.project.join(".git/refs/heads/feature")).unwrap();
    fs::write(env.project.join(".git/HEAD"), "ref: refs/heads/feature/login\n").unwrap();
    fs::write(env.project.join(".git/refs/heads/feature/login"), "0123456789abcdef\n").unwrap();
    fs::write(env.project.join("Cargo.toml"), "[package]\nname = \"x\"\nversion = \"1.4.0\"\n").unwrap();
    env.settings(json!({ "resolved_action": "retest" }));
    env.call("open_project", json!({}));
    let (cl, a) = env.line("Sound plays");
    let b = env.call("add_item", json!({ "checklist": cl, "text": "Icon is sharp" }))["result"].as_str().unwrap().to_string();
    let c = env.call("add_item", json!({ "checklist": cl, "text": "Not applicable here" }))["result"].as_str().unwrap().to_string();
    let state = env.call("open_project", json!({}));
    let list = &state["state"]["checklists"][0];
    assert_eq!((list["version"].as_str(), list["branch"].as_str(), list["commit"].as_str()), (Some("1.4.0"), Some("feature/login"), Some("0123456")));

    // Severity and labels; the most serious problem comes first for the AI.
    for id in [&a, &b] {
        env.call("set_status", json!({ "checklist": cl, "item": id, "status": "failed" }));
    }
    env.call("set_severity", json!({ "checklist": cl, "item": a, "severity": "cosmetic" }));
    env.call("set_severity", json!({ "checklist": cl, "item": b, "severity": "blocking" }));
    assert_eq!(env.fail("set_severity", json!({ "checklist": cl, "item": b, "severity": "huge" })), "bad_argument");
    env.call("set_tags", json!({ "checklist": cl, "item": b, "tags": [" #ui ", "UI", "", "audio"] }));
    let inbox = fs::read_to_string(env.data("AI_TODO.md")).unwrap();
    assert!(inbox.find("Icon is sharp").unwrap() < inbox.find("Sound plays").unwrap());
    assert!(inbox.contains("severity: **blocking**") && inbox.contains("tags: ui, audio") && inbox.contains("branch `feature/login`"));

    // Re-test: a line closed by the AI comes back to the user, then is archived when validated.
    let out = env.call("set_status", json!({ "checklist": cl, "item": b, "status": "resolved" }));
    assert!(out["result"]["archived"].is_null());
    let line = out["state"]["checklists"][0]["items"].as_array().unwrap().iter().find(|i| i["id"] == b.as_str()).unwrap().clone();
    assert_eq!((line["status"].as_str(), line["retest"].as_u64()), (Some("todo"), Some(1)));
    let out = env.call("set_status", json!({ "checklist": cl, "item": b, "status": "passed" }));
    assert_eq!(out["result"]["archived"]["branch"], "feature/login");
    assert_eq!(env.call("ignore_item", json!({ "checklist": cl, "item": c }))["result"]["archived"]["reason"], "ignored");

    // A model keeps the lines and can create a new checklist; the counters see the line to test.
    let saved = env.call("save_template", json!({ "checklist": cl, "title": "Before a release" }));
    assert_eq!(saved["result"]["templates"][0]["lines"], 1);
    let made = env.call("create_from_template", json!({ "template": "before-a-release", "title": "Release 1.5" }))["result"].as_str().unwrap().to_string();
    let state = env.call("open_project", json!({ "remember": true }));
    assert_eq!(state["state"]["waiting"], 1);
    let counts = dispatch(&env.ctx, "get_counts", &json!({})).unwrap();
    assert_eq!(counts["total"], 1);
    assert!(state["state"]["checklists"].as_array().unwrap().iter().any(|c| c["id"] == made.as_str() && c["items"][0]["text"] == "Sound plays"));

    // The report lists archived and open lines.
    let report = env.call("export_report", json!({}));
    let text = report["result"]["text"].as_str().unwrap();
    assert!(text.contains("| Validated | Icon is sharp | blocking | ui, audio | 2 |") && text.contains("| Ignored | Not applicable here") && text.contains("**Problem** | Sound plays"));
    assert!(PathBuf::from(report["result"]["file"].as_str().unwrap()).is_file());
    // What an AI does through the MCP tools.
    let made = env.call("ai_add_checklist", json!({ "title": "From the AI", "mode": "double", "version": "9.9", "items": ["First", { "text": "Second", "steps": "Do it" }] }));
    let (ai_cl, first) = (made["result"]["checklist"].as_str().unwrap().to_string(), made["result"]["lines"][0].as_str().unwrap().to_string());
    assert!(env.call("ai_todo", json!({})).as_str().unwrap().contains("First"));
    assert_eq!(env.call("ai_close", json!({ "checklist": ai_cl, "item": first, "text": "Done" }))["result"]["outcome"], "waiting for the user to confirm");
    let line = env.call("ai_line", json!({ "checklist": ai_cl, "item": first }));
    assert_eq!((line["status"].as_str(), line["notes"][0]["author"].as_str(), line["checklist"]["version"].as_str()), (Some("review"), Some("ai"), Some("9.9")));
    assert!(env.call("export_report", json!({ "lang": "fr" }))["result"]["text"].as_str().unwrap().contains("| Validé | Icon is sharp"));
    assert_eq!(env.settings(json!({ "shortcut_validate": "banana", "shortcut_fail": "Ctrl+Shift+F9", "shortcut_skip": "" })).shortcut_validate, "Ctrl+Alt+V");
}

#[test]
fn watch_sees_every_known_project() {
    let env = Env::new();
    let (cl, item) = env.line("Icon is sharp");
    env.call("open_project", json!({ "remember": true }));
    env.call("set_status", json!({ "checklist": cl, "item": item, "status": "resolved" }));
    let out = dispatch(&env.ctx, "watch", &json!({})).unwrap();
    assert_eq!(out["projects"][0]["name"], "my-project");
    assert_eq!(out["projects"][0]["closed"][0]["text"], "Icon is sharp");
}

#[test]
fn kept_files_leave_when_the_program_closes_and_a_pinned_checklist_stays() {
    let env = Env::new();
    env.call("open_project", json!({ "remember": true }));
    let (cl, a) = env.line("First");
    let b = env.call("add_item", json!({ "checklist": cl, "text": "Second" }))["result"].as_str().unwrap().to_string();
    env.call("set_section", json!({ "checklist": cl, "item": b, "section": "  Sound  " }));
    env.call("set_pinned", json!({ "checklist": cl, "pinned": true }));
    let p = Project::new(&env.project.to_string_lossy()).unwrap();
    p.attach(&cl, &a, None, picture(), &Settings::default()).unwrap();

    // By default the files of an archived line are kept until the program closes.
    let out = env.call("set_status", json!({ "checklist": cl, "item": a, "status": "passed" }));
    let id = out["result"]["archived"]["id"].as_str().unwrap().to_string();
    assert_eq!(out["result"]["archived"]["files_kept"], true);
    assert!(env.data(&format!("archive/files/{id}")).is_dir());
    assert_eq!(out["state"]["checklists"][0]["items"][0]["section"], "Sound");

    let cleaned = dispatch(&env.ctx, "clean_archives", &json!({})).unwrap();
    assert_eq!(cleaned["removed"], 1);
    assert!(!env.data(&format!("archive/files/{id}")).exists());
    let entry: Value = serde_json::from_str(fs::read_to_string(env.data("archive/archive.jsonl")).unwrap().lines().next().unwrap()).unwrap();
    assert_eq!(entry["files_kept"], false);

    // Archiving every line leaves a pinned checklist in place, empty.
    let out = env.call("archive_checklist", json!({ "checklist": cl }));
    assert_eq!(out["result"]["archived"], 1);
    assert!(env.data(&format!("checklists/{cl}.json")).is_file());
    assert_eq!(out["state"]["checklists"][0]["items"].as_array().unwrap().len(), 0);

    // The age rule only removes what is old enough.
    assert_eq!(p.expire_files(3_600, false).unwrap(), 0);

    // The session is stored as given and anything else than an object is refused.
    dispatch(&env.ctx, "set_session", &json!({ "session": { "view": "tests", "drafts": { "note:x": "half a sen" } } })).unwrap();
    assert_eq!(dispatch(&env.ctx, "get_session", &json!({})).unwrap()["drafts"]["note:x"], "half a sen");
    dispatch(&env.ctx, "set_session", &json!({ "session": "oops" })).unwrap();
    assert_eq!(dispatch(&env.ctx, "get_session", &json!({})).unwrap(), json!({}));

    // The list for the AI says which folder it read.
    let todo = env.call("ai_todo", json!({}));
    assert!(todo.as_str().unwrap().starts_with("Project: "));
}

#[test]
fn a_cloned_data_folder_without_checklists_is_still_ours() {
    let env = Env::new();
    // Git does not keep empty folders: a clone only brings the generated files.
    fs::create_dir_all(env.project.join("turingcheck")).unwrap();
    fs::write(env.project.join("turingcheck").join("AI_INSTRUCTIONS.md"), "old").unwrap();
    // An older version left its hidden folder with one checklist.
    fs::create_dir_all(env.project.join(".turingcheck").join("checklists")).unwrap();
    fs::write(env.project.join(".turingcheck").join("checklists").join("old.json"), r#"{"title":"Old","items":[{"text":"Kept"}]}"#).unwrap();

    let out = env.call("open_project", json!({}));
    assert!(env.data("checklists").is_dir(), "the visible folder is used");
    assert_eq!(out["state"]["checklists"][0]["title"], "Old");
    assert!(!env.project.join(".turingcheck").exists(), "the old folder is merged then removed");
    assert_eq!(Settings::from_value(&json!({ "overlay_blur": false })).widget_effect, "none");
    assert_eq!(Settings::default().hover_keys, "shift");
}

#[test]
fn a_highlight_stays_until_the_user_confirms_and_new_lines_are_flagged() {
    let env = Env::new();
    env.call("open_project", json!({}));
    let out = env.call("ai_add_checklist", json!({ "title": "H", "items": [{ "text": "one" }, { "text": "two" }] }));
    let cl = out["result"]["checklist"].as_str().unwrap().to_string();
    let lines: Vec<String> = out["result"]["lines"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    let item = |state: &serde_json::Value, id: &str| state["checklists"][0]["items"].as_array().unwrap().iter().find(|i| i["id"] == id).unwrap().clone();
    assert_eq!(item(&out["state"], &lines[0])["unseen"], true);
    let out = env.call("ai_highlight", json!({ "checklist": cl, "item": lines[0], "text": "Please answer", "important": true }));
    assert_eq!(item(&out["state"], &lines[0])["highlight"], "Please answer");
    assert_eq!(item(&out["state"], &lines[0])["highlight_important"], true);
    let out = env.call("ack_highlight", json!({ "checklist": cl, "item": lines[0] }));
    let it = item(&out["state"], &lines[0]);
    assert_eq!(it["highlight"], "Please answer");
    assert_eq!(it["highlight_read"], true);
    assert_eq!(it["unseen"], false);
    assert!(it["notes"][0]["text"].as_str().unwrap().contains("Read by the user: Please answer"));
    let out = env.call("ack_highlight", json!({ "checklist": cl, "item": lines[0], "read": false }));
    assert_eq!(item(&out["state"], &lines[0])["highlight_read"], false);
    assert_eq!(item(&out["state"], &lines[0])["notes"].as_array().unwrap().len(), 0);
    let out = env.call("mark_seen", json!({ "checklist": cl }));
    assert_eq!(item(&out["state"], &lines[1])["unseen"], false);
    let out = env.call("abandon_item", json!({ "checklist": cl, "item": lines[1] }));
    assert_eq!(out["result"]["archived"]["reason"], "abandoned");
}

#[test]
fn the_git_module_stamps_a_verdict_and_reads_nothing_when_off() {
    let env = Env::new();
    env.call("open_project", json!({}));
    let root = PathBuf::from(env.call("open_project", json!({}))["state"]["path"].as_str().unwrap());
    fs::create_dir_all(root.join(".git/refs/heads")).unwrap();
    fs::write(root.join(".git/HEAD"), "ref: refs/heads/feature\n").unwrap();
    fs::write(root.join(".git/refs/heads/feature"), "abcdef1234567890\n").unwrap();
    env.settings(json!({ "archive_on_pass": false }));
    let (cl, line) = env.line("Checked on a commit");
    let out = env.call("set_status", json!({ "checklist": cl, "item": line, "status": "passed" }));
    assert_eq!(out["state"]["git"]["branch"], "feature");
    assert_eq!(out["state"]["checklists"][0]["items"][0]["tested_commit"], "abcdef1");
    assert_eq!(out["state"]["checklists"][0]["items"][0]["tested_branch"], "feature");
    let out = env.call("set_status", json!({ "checklist": cl, "item": line, "status": "todo" }));
    assert_eq!(out["state"]["checklists"][0]["items"][0]["tested_commit"].as_str().unwrap_or(""), "");
    env.settings(json!({ "module_git": false }));
    let out = env.call("set_status", json!({ "checklist": cl, "item": line, "status": "passed" }));
    assert_eq!(out["state"]["git"]["commit"], "");
    assert_eq!(out["state"]["checklists"][0]["items"][0]["tested_commit"].as_str().unwrap_or(""), "");
    env.settings(json!({ "module_git": true }));
}

#[test]
fn a_line_moves_to_another_checklist_with_its_notes() {
    let env = Env::new();
    env.call("open_project", json!({}));
    let (cl, line) = env.line("Travelling line");
    env.call("add_note", json!({ "checklist": cl, "item": line, "text": "Keep me" }));
    let out = env.call("move_item", json!({ "checklist": cl, "item": line, "new_title": "Second" }));
    let to = out["result"]["checklist"].as_str().unwrap();
    let lists = out["state"]["checklists"].as_array().unwrap();
    let target = lists.iter().find(|c| c["id"] == to).unwrap();
    assert_eq!(target["items"][0]["id"], line.as_str());
    assert_eq!(target["items"][0]["notes"][0]["text"], "Keep me");
    assert!(lists.iter().filter(|c| c["id"] == cl.as_str()).all(|c| c["items"].as_array().unwrap().is_empty()));
    let out = env.call("move_item", json!({ "checklist": to, "item": line, "to": cl }));
    assert_eq!(out["result"]["checklist"], cl.as_str());
}

#[test]
fn the_journal_keeps_notes_and_ideas_and_lines_can_be_placed() {
    let env = Env::new();
    env.call("open_project", json!({}));
    let note = env.call("ai_journal", json!({ "title": "Blur needs Windows", "text": "Opaque without transparency effects", "relevance": "Only on Windows", "importance": "critical" }));
    let id = note["result"]["id"].as_str().unwrap().to_string();
    assert_eq!(note["state"]["journal_unread"], 1);
    env.call("journal_update", json!({ "entry": id, "unclear": true, "reply": "What is blur?" }));
    assert!(fs::read_to_string(env.data("AI_TODO.md")).unwrap().contains("did not understand"));
    env.call("ai_journal_reply", json!({ "entry": id, "reply": "A soft, out of focus background" }));
    let all = env.call("journal", json!({}));
    assert_eq!(all["result"][0]["unclear"], false);
    assert_eq!(all["result"][0]["replies"].as_array().unwrap().len(), 2);
    let out = env.call("journal_update", json!({ "entry": id, "read": true }));
    assert_eq!(out["state"]["journal_unread"], 0);
    assert!(fs::read_to_string(env.data("JOURNAL.md")).unwrap().contains("CRITICAL"));
    let idea = env.call("journal_add", json!({ "kind": "idea", "title": "Dark mode for reports" }));
    let made = env.call("idea_to_line", json!({ "entry": idea["result"]["id"], "new_title": "Ideas kept" }));
    let cl = made["result"]["checklist"].as_str().unwrap().to_string();
    let first = made["result"]["line"].as_str().unwrap().to_string();
    let second = env.call("add_item", json!({ "checklist": cl, "text": "Second" }))["result"].as_str().unwrap().to_string();
    let out = env.call("place_item", json!({ "checklist": cl, "item": second, "to": cl, "before": first, "section": "Top" }));
    let list = out["state"]["checklists"].as_array().unwrap().iter().find(|c| c["id"] == cl.as_str()).unwrap().clone();
    assert_eq!(list["items"][0]["id"], second.as_str());
    assert_eq!(list["items"][0]["section"], "Top");
    let (other, _) = env.line("Other");
    let out = env.call("reorder_checklists", json!({ "ids": [other, cl] }));
    assert_eq!(out["state"]["checklists"][0]["id"], other.as_str());
}

#[test]
fn problems_are_counted_per_zone() {
    let env = Env::new();
    env.call("open_project", json!({}));
    let made = env.call("ai_add_checklist", json!({ "title": "Zones", "items": [{ "text": "Open the settings", "zone": "Settings " }, { "text": "Take a capture", "zone": "capture" }, { "text": "No zone" }] }));
    let cl = made["result"]["checklist"].as_str().unwrap().to_string();
    let lines: Vec<String> = made["result"]["lines"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    for _ in 0..2 {
        env.call("set_status", json!({ "checklist": cl, "item": lines[1], "status": "failed" }));
        env.call("set_status", json!({ "checklist": cl, "item": lines[1], "status": "todo" }));
    }
    env.call("set_status", json!({ "checklist": cl, "item": lines[0], "status": "failed" }));
    let zones = env.call("zones", json!({}));
    assert_eq!(zones["result"][0], json!({ "zone": "capture", "lines": 1, "fails": 2, "open": 0 }));
    assert_eq!(zones["result"][1], json!({ "zone": "settings", "lines": 1, "fails": 1, "open": 1 }));
    assert!(fs::read_to_string(env.data("AI_TODO.md")).unwrap().contains("`capture`"));
    env.call("set_zone", json!({ "checklist": cl, "item": lines[2], "zone": "capture" }));
    assert_eq!(env.call("zones", json!({}))["result"][0]["lines"], 2);
}

#[test]
fn fields_of_a_newer_version_survive_a_rewrite() {
    let env = Env::new();
    env.call("open_project", json!({}));
    let (cl, line) = env.line("Line from the future");
    let file = env.data(&format!("checklists/{cl}.json"));
    let mut doc: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    doc["future_list_field"] = json!({ "a": 1 });
    doc["items"][0]["future_line_field"] = json!("keep me");
    fs::write(&file, doc.to_string()).unwrap();
    env.call("add_note", json!({ "checklist": cl, "item": line, "text": "A rewrite by this version" }));
    let after: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(after["future_list_field"]["a"], 1);
    assert_eq!(after["items"][0]["future_line_field"], "keep me");
}

#[test]
fn a_line_can_be_added_in_a_section_and_a_reply_marks_the_entry_read() {
    let env = Env::new();
    env.call("open_project", json!({}));
    let (cl, _) = env.line("First");
    let state = env.call("add_item", json!({ "checklist": cl, "text": "In a group", "section": "To do" }));
    let list = state["state"]["checklists"].as_array().unwrap().iter().find(|c| c["id"] == cl.as_str()).unwrap().clone();
    assert_eq!(list["items"][1]["section"], "To do");
    let entry = env.call("ai_journal", json!({ "title": "Note", "text": "Text" }))["result"]["id"].as_str().unwrap().to_string();
    env.call("journal_update", json!({ "entry": entry, "reply": "Seen" }));
    assert_eq!(env.call("journal", json!({}))["result"][0]["read"], true);
}

#[test]
fn data_written_under_the_former_name_is_taken_over() {
    let root = std::env::temp_dir().join(format!("turingcheck-legacy-{}", new_id()));
    fs::create_dir_all(root.join("checkdeck/checklists")).unwrap();
    fs::create_dir_all(root.join("checkdeck/journal")).unwrap();
    fs::write(root.join("checkdeck/checklists/a.json"), r#"{"title":"Old","items":[{"text":"x"}]}"#).unwrap();
    fs::write(root.join("checkdeck/journal/journal.jsonl"), "{}\n").unwrap();
    fs::write(root.join("CLAUDE.md"), "# Mine\n\n<!-- checkdeck:start -->\nold\n<!-- checkdeck:end -->\n").unwrap();
    let project = Project::new(root.to_str().unwrap()).unwrap();
    project.ensure(&Settings::default()).unwrap();
    assert!(root.join("turingcheck/checklists/a.json").is_file() && root.join("turingcheck/journal/journal.jsonl").is_file());
    assert!(!root.join("checkdeck").exists());
    let claude = fs::read_to_string(root.join("CLAUDE.md")).unwrap();
    assert!(claude.starts_with("# Mine") && claude.contains("turingcheck:start") && !claude.contains("checkdeck"));
    fs::remove_dir_all(root).unwrap();
}
