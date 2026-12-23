//! Verdicts, archive and life of the embedded files.

use super::*;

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
