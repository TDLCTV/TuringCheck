//! Projects, workspaces, folders and settings.

use super::*;

/// Each project chooses the full or the light guide; without a choice it follows the general setting.
#[test]
fn the_guide_is_chosen_for_each_project() {
    let env = Env::new();
    env.settings(json!({ "pointer_mode": "auto", "custom_instructions": "Two screens." }));
    env.call("open_project", json!({}));
    let read = |name: &str| fs::read_to_string(env.data(name)).unwrap_or_default();
    let claude = || fs::read_to_string(env.project.join("CLAUDE.md")).unwrap();
    let full = read("AI_INSTRUCTIONS.md");
    assert!(full.contains("## 6. Rules added by the user") && !env.data("AI_DETAILS.md").exists() && claude().contains("Read and follow") && claude().contains("REQUIRES a checklist"));

    env.call("set_guide", json!({ "style": "light" }));
    let (short, more) = (read("AI_INSTRUCTIONS.md"), read("AI_DETAILS.md"));
    assert!(short.len() * 2 < full.len(), "the light guide is less than half of the full one: {} / {}", short.len(), full.len());
    assert!(short.contains("MUST create") && short.contains("AI_DETAILS.md") && short.contains("Two screens."));
    for rule in ["\"status\": \"failed\"", "attachments", "turingcheck_organize", "rework", "highlight_important", "relevance"] {
        assert!(more.contains(rule), "{rule}");
    }
    assert!(!more.contains("## 1.") && !more.contains("Two screens."));
    assert!(claude().contains("only then") && !claude().contains("Read and follow") && claude().matches("turingcheck:start").count() == 1);
    // The short block defines the rule by itself: an assistant may never open the guide.
    assert!(claude().contains("even small or temporary, REQUIRES a checklist"));
    let shown = env.call("get_instructions", json!({}));
    assert_eq!((&shown["guide"], &shown["light"]), (&json!("light"), &json!(true)));

    // The choice of the project wins over the general setting, and is kept by a refresh.
    env.settings(json!({ "pointer_mode": "auto", "guide_style": "full" }));
    env.call("open_project", json!({}));
    assert!(env.data("AI_DETAILS.md").exists());
    env.call("set_guide", json!({ "style": "" }));
    assert!(!env.data("AI_DETAILS.md").exists() && claude().contains("Read and follow") && claude().contains("REQUIRES a checklist"));
    env.settings(json!({ "pointer_mode": "auto", "guide_style": "light" }));
    env.call("open_project", json!({}));
    assert!(env.data("AI_DETAILS.md").exists());
    let path = json!({ "path": env.project.to_string_lossy(), "style": "x" });
    assert!(dispatch(&env.ctx, "set_guide", &path).unwrap_err().starts_with("bad_argument"));

    // A file of the user with that name is left alone.
    fs::write(env.data("AI_DETAILS.md"), "mine").unwrap();
    env.call("open_project", json!({}));
    env.call("set_guide", json!({ "style": "full" }));
    assert_eq!(read("AI_DETAILS.md"), "mine");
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
    let guide = fs::read_to_string(env.data("AI_INSTRUCTIONS.md")).unwrap();
    let place = files.to_string_lossy().replace('\\', "/");
    assert!(!guide.contains(&place) && guide.contains("<files_folder>/attachments/"), "the shared guide holds no path of this PC");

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

/// The custom list turns each part on or off, tells its cost, and never presents as finished what it does not show.
#[test]
fn the_custom_list_holds_what_the_user_chose() {
    let env = Env::new();
    let read = || fs::read_to_string(env.data("AI_TODO.md")).unwrap();
    let (cl, item) = env.line("Export");
    env.call("update_item", json!({ "checklist": cl, "item": item, "text": "Export", "steps": "Click Export." }));
    env.call("add_note", json!({ "checklist": cl, "item": item, "text": "Still wrong with the accents" }));
    env.call("set_status", json!({ "checklist": cl, "item": item, "status": "failed" }));
    env.call("journal_add", json!({ "kind": "idea", "title": "Mail", "text": "Every month." }));
    let complete = read();

    // Everything on: the same text as the complete list, and each part tells what it costs.
    let all = env.call("inbox_preview", json!({ "options": {} }));
    assert_eq!(all["text"].as_str().unwrap(), complete);
    let parts = all["parts"].as_array().unwrap();
    let cost = |id: &str| parts.iter().find(|p| p["id"] == id).unwrap()["now"].as_i64().unwrap();
    assert!(cost("steps") > 3 && cost("notes") > 5 && cost("ideas") > 5 && cost("severity") == 0);
    assert!(parts.iter().all(|p| p["on"] == true && (p["example"].as_i64() > Some(0) || ["sort", "quick_rank", "hidden", "rules"].contains(&p["id"].as_str().unwrap()))), "{parts:?}");

    // The choice is saved for the project, wrong values are replaced, and what is hidden is said.
    env.call("set_inbox_custom", json!({ "options": { "off": ["steps", "ideas", "generated", "nothing"], "note_cut": 5, "cut": -4, "max_lines": "x" } }));
    let text = read();
    assert!(!text.contains("Click Export.") && !text.contains("Mail") && !text.contains("do not edit") && text.contains("note: Still…") && text.contains("1 more waiting"), "{text}");
    let shown = env.call("get_instructions", json!({}));
    assert_eq!((&shown["inboxes"]["used"], &shown["inboxes"]["custom"]), (&json!("custom"), &json!({ "off": ["generated", "steps", "ideas"], "cut": 20, "note_cut": 5, "mention_cut": 200, "max_lines": 0 })));
    env.call("set_inbox_custom", json!({ "options": { "off": ["problems", "ideas", "hidden"] } }));
    assert!(!read().contains("Nothing is waiting for you") && read().contains("choices of the user"));

    // Kept while another list is used; as the general list, it serves the projects without a choice.
    env.call("set_inbox", json!({ "style": "complete" }));
    assert_eq!(read(), complete);
    env.call("set_inbox", json!({ "style": "custom" }));
    assert!(read().contains("choices of the user"));
    env.call("set_inbox_custom", json!({ "options": { "off": ["notes"] }, "general": true }));
    let config = env.call("get_config", json!({}));
    assert_eq!((&config["settings"]["inbox_style"], &config["settings"]["inbox_custom"]["off"]), (&json!("custom"), &json!(["notes"])));
    assert!(!read().contains("Still wrong") && read().contains("Click Export."));
}

/// Each project chooses the version of `AI_TODO.md`; the newest is the default, and the older ones keep writing what they wrote.
#[test]
fn the_list_for_the_ai_is_chosen_for_each_project() {
    let env = Env::new();
    let read = || fs::read_to_string(env.data("AI_TODO.md")).unwrap();
    env.call("open_project", json!({}));
    let entry = env.call("ai_journal", json!({ "title": "Limit", "text": "Two columns at most." }))["result"]["id"].as_str().unwrap().to_string();
    env.call("journal_add", json!({ "kind": "idea", "title": "Mail", "text": "Send the file every month." }));
    let cl = env.call("create_checklist", json!({ "title": "Release", "context": "New export." }))["result"].as_str().unwrap().to_string();
    let long = "x".repeat(1500);
    let item = env.call("add_item", json!({ "checklist": cl, "text": "Export", "steps": "Click Export.", "expected": long }))["result"].as_str().unwrap().to_string();
    env.call("ai_note", json!({ "checklist": cl, "item": item, "text": "Fixed the accents." }));
    env.call("add_note", json!({ "checklist": cl, "item": item, "text": format!("Still wrong, see #{entry}") }));
    env.call("set_status", json!({ "checklist": cl, "item": item, "status": "failed" }));
    env.call("set_severity", json!({ "checklist": cl, "item": item, "severity": "blocking" }));

    let complete = read();
    for part in ["Context: New export.", "steps: Click Export.", "your last answer: Fixed the accents.", "is: journal entry \"Limit\": Two columns", "text: Send the file every month.", "(cut: the rest is in the file)", "Still wrong"] {
        assert!(complete.contains(part), "{part}\n{complete}");
    }

    env.call("set_inbox", json!({ "style": "labels" }));
    let labels = read();
    assert!(labels.contains("Mail") && labels.contains("severity: **blocking**") && !labels.contains("Click Export.") && !labels.contains("Fixed the accents."));
    env.call("set_inbox", json!({ "style": "essential" }));
    let old = read();
    assert!(old.contains("Still wrong") && !old.contains("severity") && !old.contains("Mail"));

    // The choice is kept, and each version tells where it comes from and what it costs.
    env.call("open_project", json!({}));
    assert_eq!(read(), old);
    let shown = env.call("get_instructions", json!({}));
    let all = shown["inboxes"]["all"].as_array().unwrap();
    assert_eq!((&shown["inbox"], &shown["inboxes"]["used"], all.len()), (&json!("essential"), &json!("essential"), 9));
    assert_eq!((&all[0]["id"], &all[1]["id"], &all[7]["commit"]), (&json!("rules"), &json!("complete"), &json!("83b0e3f")));
    for key in ["now", "example"] {
        assert!(all[1][key].as_u64() > all[2][key].as_u64() && all[2][key].as_u64() > all[7][key].as_u64() && all[7][key].as_u64() > Some(0), "{key}");
    }
    assert!(shown["inboxes"]["open"].as_u64() > Some(100));

    // Without a choice the general setting decides; a wrong value changes nothing.
    env.settings(json!({ "inbox_style": "labels" }));
    env.call("set_inbox", json!({ "style": "" }));
    assert_eq!(read(), labels);
    assert_eq!(env.settings(json!({ "inbox_style": "nothing", "inbox_cut": "NaN" })).inbox_style, "latest");
    env.call("open_project", json!({}));
    assert_eq!(read(), complete);
    assert_eq!(env.fail("set_inbox", json!({ "style": "nothing" })), "bad_argument");
}

/// A renamed project keeps its place and its notes; a copy of it gets an identity of its own.
#[test]
fn renamed_and_copied_projects_are_followed() {
    let env = Env::new();
    env.settings(json!({ "files_location": "app", "auto_instructions": true }));
    let space = env.root.join("space");
    let first = space.join("alpha");
    fs::create_dir_all(&first).unwrap();
    fs::write(first.join("Cargo.toml"), "x").unwrap();
    let run = |cmd: &str, args: Value| dispatch(&env.ctx, cmd, &args).unwrap();
    run("add_workspace", json!({ "path": space.to_string_lossy() }));
    assert_eq!(run("refresh_places", json!({}))["created"], 1);
    assert!(first.join("turingcheck/AI_INSTRUCTIONS.md").is_file());
    assert!(first.join("CLAUDE.md").is_file());
    run("set_place_tags", json!({ "path": first.to_string_lossy(), "tags": ["mine"] }));
    run("refresh_places", json!({}));
    let id = fs::read_to_string(first.join("turingcheck/project.id")).unwrap();

    let second = space.join("beta");
    fs::rename(&first, &second).unwrap();
    let out = run("refresh_places", json!({}));
    assert_eq!(out["moved"].as_array().unwrap().len(), 1);
    assert_eq!(out["workspaces"][0]["projects"][0]["tags"][0], "mine");

    let copy = space.join("copy");
    fs::create_dir_all(copy.join("turingcheck/checklists")).unwrap();
    fs::copy(second.join("turingcheck/project.id"), copy.join("turingcheck/project.id")).unwrap();
    assert_eq!(run("refresh_places", json!({}))["moved"].as_array().unwrap().len(), 0);
    assert_eq!(fs::read_to_string(second.join("turingcheck/project.id")).unwrap(), id);
    assert_ne!(fs::read_to_string(copy.join("turingcheck/project.id")).unwrap(), id);
}
