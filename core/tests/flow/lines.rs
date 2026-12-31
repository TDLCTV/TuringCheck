//! Lines, notes, journal, sections, reports and assistants.

use super::*;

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
fn the_ai_judges_the_fragile_zones() {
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
    // Problems alone make nothing fragile: they are facts given to the AI, which is asked for its opinion.
    let view = env.call("zones", json!({}))["result"].clone();
    assert_eq!((&view["assessed"], &view["zones"], &view["since"]), (&json!(false), &json!([]), &json!(3)));
    assert!(env.call("ai_todo", json!({})).as_str().unwrap().contains("turingcheck_zones"));
    let facts = env.call("ai_zones", json!({}));
    assert_eq!(facts["problems"].as_array().unwrap().len(), 2);
    let state = env.call("open_project", json!({}))["state"].clone();
    let list = json!([{ "zone": "Old one", "level": "stable", "reason": "Solid now" }, { "zone": "Capture", "level": "fragile", "reason": "Two screens", "watch": "Scaling" }]);
    let after = env.call("ai_zones", json!({ "zones": list }))["state"].clone();
    assert_ne!(state["fingerprint"], after["fingerprint"]);
    let view = env.call("zones", json!({}))["result"].clone();
    assert_eq!((&view["zones"][0]["zone"], &view["zones"][1]["level"], &view["since"]), (&json!("capture"), &json!("stable"), &json!(0)));
    assert!(!env.call("ai_todo", json!({})).as_str().unwrap().contains("turingcheck_zones"));
    // A new problem asks for a new look; a wrong assessment is refused and leaves the one before.
    env.call("set_status", json!({ "checklist": cl, "item": lines[1], "status": "failed" }));
    assert_eq!(env.call("zones", json!({}))["result"]["since"], 1);
    for bad in [json!([{ "zone": "x", "level": "bad", "reason": "r" }]), json!([{ "zone": "x", "level": "watch" }]), json!("x")] {
        assert!(dispatch(&env.ctx, "ai_zones", &json!({ "path": env.project, "zones": bad })).is_err());
    }
    assert_eq!(env.call("zones", json!({}))["result"]["zones"].as_array().unwrap().len(), 2);
    assert!(fs::read_to_string(env.data("AI_TODO.md")).unwrap().contains("`capture`"));
    env.call("set_zone", json!({ "checklist": cl, "item": lines[2], "zone": "capture" }));
    assert_eq!(env.call("zones", json!({}))["result"]["used"], json!(["capture", "settings"]));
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

/// A line of the AI that follows another one shows the `#` of that line, once, and a wrong identifier is ignored.
#[test]
fn follow_up_line_shows_the_mention() {
    let env = Env::new();
    let items = json!([{ "text": "Old" }]);
    let cl = env.call("ai_add_checklist", json!({ "title": "A", "items": items }))["result"].clone();
    let old = cl["lines"][0].as_str().unwrap().to_string();
    let items = json!([{ "text": "New", "follows": old }, { "text": format!("Again #{old}"), "follows": format!("#{old}") }, { "text": "Bad", "follows": "no such/id" }]);
    let state = env.call("ai_add_lines", json!({ "checklist": cl["checklist"], "items": items }))["state"].clone();
    let texts: Vec<&str> = state["checklists"][0]["items"].as_array().unwrap().iter().filter_map(|i| i["text"].as_str()).collect();
    assert_eq!(texts, ["Old", &format!("New (#{old})"), &format!("Again #{old}"), "Bad"]);
    assert_eq!(env.call("ai_close", json!({ "checklist": cl["checklist"], "item": old }))["result"]["mention"], format!("#{old}"));
}

#[test]
fn a_mention_leads_to_a_line_an_archived_line_or_a_journal_entry() {
    let env = Env::new();
    env.settings(json!({ "archive_on_resolved": true, "resolved_action": "archive" }));
    let made = env.call("ai_add_checklist", json!({ "title": "Mentions", "items": [{ "text": "Stays" }, { "text": "Leaves" }] }));
    let made = &made["result"];
    let (cl, stays, leaves) = (made["checklist"].as_str().unwrap(), made["lines"][0].as_str().unwrap(), made["lines"][1].as_str().unwrap());
    let entry = env.call("ai_journal", json!({ "title": "Limit", "text": "Text" }))["result"]["id"].as_str().unwrap().to_string();
    env.call("ai_close", json!({ "checklist": cl, "item": leaves, "note": "Done" }));
    env.call("open_project", json!({}));
    assert_eq!(env.call("ai_line", json!({ "item": format!("#{stays}") }))["text"], "Stays");
    assert_eq!(env.call("ai_line", json!({ "item": format!("#{leaves}.abc123") }))["archived"]["item"]["text"], "Leaves");
    assert_eq!(env.call("ai_line", json!({ "item": entry }))["journal"]["title"], "Limit");
}

#[test]
fn an_approved_idea_waits_for_the_ai_and_a_declined_one_is_archived() {
    let env = Env::new();
    // The AI proposes three ideas: none waits for it before the user answers.
    let made = env.call("ai_add_checklist", json!({ "title": "Ideas to decide", "mode": "ideas", "items": ["Dark theme", "Export to PDF", "Sound on error"] }));
    let cl = made["result"]["checklist"].as_str().unwrap().to_string();
    let id = |n: usize| made["result"]["lines"][n].as_str().unwrap().to_string();
    let (yes, no, later) = (id(0), id(1), id(2));
    assert!(!env.call("ai_todo", json!({})).as_str().unwrap().contains("Dark theme"));
    assert_eq!(env.call("open_project", json!({}))["state"]["waiting"], 3);
    assert!(env.fail("ai_close", json!({ "checklist": cl, "item": later, "text": "Done" })).starts_with("idea_not_approved"));
    assert_eq!(env.call("ai_line", json!({ "checklist": cl, "item": later }))["notes"].as_array().unwrap().len(), 0);

    // "To do": the line stays, even though validated lines are archived, and the AI is told to build it.
    let out = env.call("set_status", json!({ "checklist": cl, "item": yes, "status": "passed" }));
    assert!(out["result"]["archived"].is_null());
    // Opening the project archives what was left validated in the files: not an approved idea.
    let state = env.call("open_project", json!({}));
    assert_eq!((state["result"]["archived"].as_array().unwrap().len(), state["state"]["waiting"].as_i64(), state["state"]["counts"]["failed"].as_i64()), (0, Some(2), Some(1)));
    let todo = env.call("ai_todo", json!({})).as_str().unwrap().to_string();
    assert!(todo.contains("Dark theme") && todo.contains("idea approved by the user") && todo.contains("(ideas"));
    assert!(!todo.contains("Export to PDF") && !todo.contains("Sound on error"));
    assert!(fs::read_to_string(env.project.join("turingcheck/AI_TODO.md")).unwrap().contains("idea approved by the user"));

    // "No thanks": archived as abandoned, nothing asked from the AI.
    let out = env.call("set_status", json!({ "checklist": cl, "item": no, "status": "failed" }));
    assert_eq!(out["result"]["archived"]["reason"], "abandoned");
    assert!(!env.call("ai_todo", json!({})).as_str().unwrap().contains("Export to PDF"));

    // The AI builds the idea, adds the line that tests it, then closes the idea: archived even when closed lines go back to the user.
    env.settings(json!({ "resolved_action": "retest" }));
    let test = env.call("ai_add_checklist", json!({ "title": "Dark theme", "items": [{ "text": "The dark theme applies", "follows": yes }] }));
    let test_cl = test["result"]["checklist"].as_str().unwrap().to_string();
    let line = env.call("ai_line", json!({ "checklist": test_cl, "item": test["result"]["lines"][0] }));
    assert!(line["text"].as_str().unwrap().contains(&format!("#{yes}")));
    assert_eq!(env.call("ai_close", json!({ "checklist": cl, "item": yes, "text": "Built" }))["result"]["outcome"], "archived");
    assert!(!env.call("ai_todo", json!({})).as_str().unwrap().contains("idea approved"));
    let state = env.call("open_project", json!({}));
    let list = state["state"]["checklists"].as_array().unwrap().iter().find(|c| c["id"] == cl.as_str()).unwrap().clone();
    assert_eq!((list["mode"].as_str(), list["items"].as_array().unwrap().len(), list["items"][0]["status"].as_str()), (Some("ideas"), 1, Some("todo")));
}

#[test]
fn a_test_checklist_turned_into_ideas_gives_back_what_the_user_validated() {
    let env = Env::new();
    // Ideas written in a simple checklist: the validated one is archived and the AI never sees it.
    let made = env.call("ai_add_checklist", json!({ "title": "Ideas not built", "items": ["Tabs", "Search", "Themes"] }));
    let cl = made["result"]["checklist"].as_str().unwrap().to_string();
    let id = |n: usize| made["result"]["lines"][n].as_str().unwrap().to_string();
    assert_eq!(env.call("set_status", json!({ "checklist": cl, "item": id(0), "status": "passed" }))["result"]["archived"]["reason"], "user_validated");
    env.call("ignore_item", json!({ "checklist": cl, "item": id(1) }));
    assert!(!env.call("ai_todo", json!({})).as_str().unwrap().contains("Tabs"));

    // Converted: the validated line comes back as an approved idea; the ignored one stays archived.
    let out = env.call("ai_convert", json!({ "checklist": cl, "mode": "ideas" }));
    assert_eq!(out["result"]["approved_ideas_back_from_archive"], 1);
    let todo = env.call("ai_todo", json!({})).as_str().unwrap().to_string();
    assert!(todo.contains("Tabs") && todo.contains("idea approved by the user") && !todo.contains("Search") && !todo.contains("Themes"));
    assert!(env.fail("ai_convert", json!({ "checklist": cl, "mode": "banana" })).starts_with("bad_argument"));
    // Converting again brings nothing more, and the interface gets the same count.
    assert_eq!(env.call("update_checklist", json!({ "checklist": cl, "title": "Ideas not built", "mode": "ideas" }))["result"]["revived"], 0);
}

#[test]
fn an_idea_without_answer_is_closed_only_when_the_user_asked_for_it() {
    let env = Env::new();
    let made = env.call("ai_add_checklist", json!({ "title": "Ideas", "mode": "ideas", "items": ["Dark theme"] }));
    let (cl, item) = (made["result"]["checklist"].clone(), made["result"]["lines"][0].clone());
    for asked in [json!(false), json!("true"), json!(null)] {
        assert!(env.fail("ai_close", json!({ "checklist": cl, "item": item, "text": "Done", "asked_by_user": asked })).starts_with("idea_not_approved"));
    }
    let out = env.call("ai_close", json!({ "checklist": cl, "item": item, "text": "Closed at the request of the user", "asked_by_user": true }));
    assert_eq!(out["result"]["outcome"], "archived");
    assert_eq!(env.call("open_project", json!({}))["state"]["waiting"], 0);
}

#[test]
fn each_kind_of_checklist_moves_its_lines_its_own_way() {
    let env = Env::new();
    let make = |mode: &str| {
        let made = env.call("ai_add_checklist", json!({ "title": format!("List {mode}"), "mode": mode, "items": [format!("Line {mode}")] }));
        (made["result"]["checklist"].as_str().unwrap().to_string(), made["result"]["lines"][0].as_str().unwrap().to_string())
    };
    let set = |line: &(String, String), status: &str| env.call("set_status", json!({ "checklist": line.0, "item": line.1, "status": status }))["result"]["archived"]["reason"].clone();
    let close = |line: &(String, String)| env.call("ai_close", json!({ "checklist": line.0, "item": line.1, "text": "Done" }))["result"]["outcome"].clone();
    let status = |line: &(String, String)| env.call("ai_line", json!({ "checklist": line.0, "item": line.1 }))["status"].clone();
    let todo = || env.call("ai_todo", json!({})).as_str().unwrap().to_string();
    let (bug, question, release, personal) = (make("bugs"), make("questions"), make("release"), make("personal"));

    // Only the bug waits for the AI at first; the user has the three others.
    let text = todo();
    assert!(text.contains("Line bugs") && text.contains("bug to fix") && text.contains("(bugs: double validation)"));
    assert!(!text.contains("Line questions") && !text.contains("Line release") && !text.contains("Line personal"));
    assert_eq!(env.call("open_project", json!({}))["state"]["waiting"], 3);

    // A bug: fixed by the AI, then confirmed by the user.
    assert_eq!((close(&bug), status(&bug)), (json!("waiting for the user to confirm"), json!("review")));
    assert_eq!(set(&bug, "passed"), "double_validated");

    // A question: answered by the user, read then closed by the AI.
    assert!(env.fail("ai_close", json!({ "checklist": question.0, "item": question.1, "text": "x" })).starts_with("idea_not_approved"));
    env.call("add_note", json!({ "checklist": question.0, "item": question.1, "text": "Forty-two" }));
    assert!(set(&question, "passed").is_null());
    let text = todo();
    assert!(text.contains("question answered by the user") && text.contains("Forty-two"));
    assert_eq!(close(&question), "archived");

    // A check before a release: it stays once validated, and comes back to the user once its problem is fixed.
    assert!(set(&release, "passed").is_null());
    assert!(env.call("open_project", json!({}))["result"]["archived"].as_array().unwrap().is_empty());
    assert_eq!(status(&release), "passed");
    set(&release, "failed");
    assert_eq!((close(&release), status(&release)), (json!("sent back to the user to test again"), json!("todo")));

    // A task of the user: a remark does not give it to the AI, a blocked one does.
    env.call("add_note", json!({ "checklist": personal.0, "item": personal.1, "text": "Tomorrow" }));
    assert!(!todo().contains("Line personal"));
    set(&personal, "failed");
    assert!(todo().contains("they are blocked"));
    assert_eq!(set(&personal, "passed"), "user_validated");
}

#[test]
fn a_discussion_is_answered_but_never_validated() {
    let env = Env::new();
    let cl = env.call("create_checklist", json!({ "title": "Colours", "mode": "discussion", "category": "Ideas" }))["result"].as_str().unwrap().to_string();
    let item = env.call("add_item", json!({ "checklist": cl, "text": "Blue or green?" }))["result"].as_str().unwrap().to_string();
    let todo = || env.call("ai_todo", json!({})).as_str().unwrap().to_string();
    let state = || env.call("open_project", json!({}))["state"].clone();

    // A subject opened by the user waits for the AI, and never counts as a line to test.
    assert!(todo().contains("Blue or green?") && todo().contains("the user spoke last"));
    assert_eq!((state()["waiting"].clone(), state()["counts"]["failed"].clone(), state()["groups"][&cl].clone()), (json!(0), json!(1), json!("Ideas")));
    for status in ["passed", "failed", "review", "resolved"] {
        assert!(env.fail("set_status", json!({ "checklist": cl, "item": item, "status": status })).starts_with("discussion_open"));
    }

    // Each one answers in turn.
    env.call("ai_note", json!({ "checklist": cl, "item": item, "text": "Green" }));
    assert!(!todo().contains("Blue or green?"));
    env.call("add_note", json!({ "checklist": cl, "item": item, "text": "Why?" }));
    assert!(todo().contains("Why?"));

    // Only the user closes it, or the AI when asked to; it comes back as a discussion.
    assert!(env.fail("ai_close", json!({ "checklist": cl, "item": item, "text": "x" })).starts_with("discussion_open"));
    let out = env.call("close_talk", json!({ "checklist": cl, "item": item }));
    assert_eq!(out["result"]["archived"]["reason"], "discussed");
    env.call("restore_entry", json!({ "entry": out["result"]["archived"]["id"] }));
    let back = &state()["checklists"][0];
    assert_eq!((back["mode"].clone(), back["category"].clone(), back["items"][0]["status"].clone()), (json!("discussion"), json!("Ideas"), json!("todo")));
    assert_eq!(env.call("ai_close", json!({ "checklist": cl, "item": item, "text": "Bye", "asked_by_user": true }))["result"]["outcome"], "archived");

    // A subject opened by the AI waits for the user.
    env.call("ai_add_checklist", json!({ "title": "Mine", "mode": "discussion", "items": ["What about red?"] }));
    assert!(!todo().contains("What about red?"));
}

#[test]
fn the_validations_of_finished_work_stay_aside() {
    use turingcheck_core::model::Checklist;
    use turingcheck_core::store::groups::{group_of, waiting_counted};
    let list = |source: &str, mode: &str, branch: &str, commit: &str, category: &str| Checklist { source: source.into(), mode: mode.into(), branch: branch.into(), commit: commit.into(), category: category.into(), items: vec![Default::default()], ..Default::default() };
    let cases = [
        (list("ai", "simple", "dev", "abc", ""), "@commit"),
        (list("ai", "simple", "", "abc", ""), "@commit"),
        (list("ai", "simple", "feature/x", "abc", ""), "@branch"),
        // Outside git, made by the user, to be confirmed, or chosen: the main list.
        (list("ai", "simple", "", "", ""), ""),
        (list("user", "simple", "dev", "abc", ""), ""),
        (list("ai", "double", "dev", "abc", ""), ""),
        (list("ai", "simple", "dev", "abc", "none"), ""),
        (list("ai", "simple", "dev", "abc", "Sound"), "Sound"),
    ];
    for (c, want) in &cases {
        assert_eq!(group_of(c, true), *want, "{} {} {}", c.source, c.mode, c.branch);
    }
    assert_eq!(group_of(&cases[0].0, false), "");
    let lists = [cases[0].0.clone(), cases[4].0.clone()];
    assert_eq!((waiting_counted(&lists, true, false), waiting_counted(&lists, true, true), waiting_counted(&lists, false, false)), (1, 2, 2));

    // The names reserved for git cannot be imitated, and one undo gives the category back.
    let env = Env::new();
    let cl = env.call("create_checklist", json!({ "title": "A" }))["result"].as_str().unwrap().to_string();
    let set = |name: &str| env.call("set_category", json!({ "checklist": cl, "category": name }))["state"]["groups"][&cl].clone();
    assert_eq!((set("commit"), set("@other\nname"), set("main"), set("auto")), (json!("@commit"), json!("other name"), json!(""), json!("")));
}
