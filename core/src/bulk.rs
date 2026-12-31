//! Actions on several things at once: lines, checklists, archived lines and journal entries. One group is one step
//! of the history, so a single undo takes the whole group back.

use crate::model::{Note, Status};
use crate::settings::Settings;
use crate::store::{clean_tags, Project};
use crate::{err, Res};
use serde_json::{json, Value};

/// Most things one group can hold.
pub const MAX_TARGETS: usize = 5_000;

/// Reads a list of texts from the arguments of a command.
pub fn texts(args: &Value, key: &str) -> Vec<String> {
    args.get(key).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect()).unwrap_or_default()
}

/// Returns the labels once some are added and others removed (the case is ignored).
pub fn changed_tags(now: &[String], add: &[String], remove: &[String]) -> Vec<String> {
    let gone = |t: &String| remove.iter().any(|r| r.trim().trim_start_matches('#').to_lowercase() == t.to_lowercase());
    clean_tags(&now.iter().filter(|t| !gone(t)).chain(add).cloned().collect::<Vec<_>>())
}

/// Changes the labels of one thing of a project. `target.kind` is `item` (default), `checklist`, `section`, `note`,
/// `file`, `journal` or `archive`; the other fields name the thing.
pub fn retag(project: &Project, target: &Value, change: &dyn Fn(&[String]) -> Vec<String>) -> Res<()> {
    let get = |k: &str| target[k].as_str().unwrap_or("");
    let (cl, item) = (get("checklist"), get("item"));
    let missing = |code: &str| err(code, "This element no longer exists");
    let on_note = |n: &mut Note| n.tags = change(&n.tags);
    match get("kind") {
        "checklist" => {
            let mut c = project.load_checklist(cl)?;
            c.tags = change(&c.tags);
            project.save_checklist(&c)
        }
        "section" => {
            let mut c = project.load_checklist(cl)?;
            let names = c.section_names();
            if !names.iter().any(|n| n == get("section")) {
                return missing("section_missing");
            }
            c.place_sections(&names);
            c.sections.iter_mut().filter(|s| s.name == get("section")).for_each(|s| s.tags = change(&s.tags));
            project.save_checklist(&c)
        }
        "note" => project.with_item(cl, item, |it| match it.notes.iter_mut().find(|n| n.id == get("note")) {
            Some(n) => {
                on_note(n);
                Ok(())
            }
            None => missing("note_missing"),
        }),
        "file" => project.with_item(cl, item, |it| match it.notes.iter_mut().flat_map(|n| n.attachments.iter_mut()).find(|a| a.file == get("file")) {
            Some(a) => {
                a.tags = change(&a.tags);
                Ok(())
            }
            None => missing("file_missing"),
        }),
        "journal" => {
            let mut all = project.journal();
            let Some(e) = all.iter_mut().find(|e| e.id == get("entry")) else { return missing("entry_missing") };
            e.tags = change(&e.tags);
            project.save_journal(&all)
        }
        "archive" => {
            let mut all = project.archive();
            let Some(e) = all.iter_mut().find(|e| e.id == get("entry")) else { return missing("entry_missing") };
            e.item.tags = change(&e.item.tags);
            project.save_archive(&all)
        }
        "" | "item" => project.with_item(cl, item, |it| {
            it.tags = change(&it.tags);
            Ok(())
        }),
        _ => err("bad_argument", "Unknown kind of element"),
    }
}

/// Adds and removes labels on one thing (`add` and `remove` in the arguments), or replaces them all (`tags`).
pub fn set_tags(project: &Project, target: &Value, args: &Value) -> Res<()> {
    if args.get("tags").is_some_and(Value::is_array) {
        let tags = clean_tags(&texts(args, "tags"));
        return retag(project, target, &|_| tags.clone());
    }
    let (add, remove) = (texts(args, "add"), texts(args, "remove"));
    retag(project, target, &|now| changed_tags(now, &add, &remove))
}

/// Replaces a label by another one (or removes it when `to` is `None`) everywhere in a project; returns how many
/// elements carried it.
pub fn replace_tag(project: &Project, from: &str, to: Option<&str>) -> Res<usize> {
    let mut count = 0;
    let mut swap = |tags: &mut Vec<String>| {
        if tags.iter().any(|t| t.to_lowercase() == from.to_lowercase()) {
            *tags = clean_tags(&tags.iter().filter_map(|t| if t.to_lowercase() == from.to_lowercase() { to.map(String::from) } else { Some(t.clone()) }).collect::<Vec<_>>());
            count += 1;
            return true;
        }
        false
    };
    for mut c in project.load_checklists().0 {
        let mut hit = swap(&mut c.tags);
        c.sections.iter_mut().for_each(|s| hit |= swap(&mut s.tags));
        for it in &mut c.items {
            hit |= swap(&mut it.tags);
            for n in &mut it.notes {
                hit |= swap(&mut n.tags);
                n.attachments.iter_mut().for_each(|a| hit |= swap(&mut a.tags));
            }
        }
        if hit {
            project.save_checklist(&c)?;
        }
    }
    let mut archive = project.archive();
    let mut hit = false;
    for it in archive.iter_mut().map(|e| &mut e.item) {
        hit |= swap(&mut it.tags);
        for n in &mut it.notes {
            hit |= swap(&mut n.tags);
            n.attachments.iter_mut().for_each(|a| hit |= swap(&mut a.tags));
        }
    }
    if hit {
        project.save_archive(&archive)?;
    }
    let mut journal = project.journal();
    let mut hit = false;
    journal.iter_mut().for_each(|e| hit |= swap(&mut e.tags));
    if hit {
        project.save_journal(&journal)?;
    }
    Ok(count)
}

/// Lists every label used in a project with the number of elements that carry it.
pub fn count_tags(project: &Project, counts: &mut std::collections::BTreeMap<String, (String, usize)>) {
    let mut add = |tags: &[String]| {
        for t in tags {
            counts.entry(t.to_lowercase()).or_insert_with(|| (t.clone(), 0)).1 += 1;
        }
    };
    let (lists, archive, journal) = (project.load_checklists().0, project.archive(), project.journal());
    for c in &lists {
        add(&c.tags);
        c.sections.iter().for_each(|s| add(&s.tags));
    }
    for it in lists.iter().flat_map(|c| &c.items).chain(archive.iter().map(|e| &e.item)) {
        add(&it.tags);
        for n in &it.notes {
            add(&n.tags);
            n.attachments.iter().for_each(|a| add(&a.tags));
        }
    }
    journal.iter().for_each(|e| add(&e.tags));
}

/// Reads the word of a status.
pub fn status_of(word: &str) -> Res<Status> {
    Ok(match word {
        "todo" => Status::Todo,
        "passed" => Status::Passed,
        "failed" => Status::Failed,
        "resolved" => Status::Resolved,
        "review" => Status::Review,
        other => return err("bad_status", format!("Unknown status: {other}")),
    })
}

/// Marks everything a project holds at once: its lines (`seen`, `passed`, `failed`, `todo`, `ignore`, `abandon`) or its
/// journal (`read`, `unread`, `obsolete`). Returns how many elements changed.
pub fn mark_all(project: &Project, what: &str, settings: &Settings) -> Res<Value> {
    if ["read", "unread", "obsolete"].contains(&what) {
        let mut all = project.journal();
        let mut done = 0;
        for e in &mut all {
            let hit = match what {
                "obsolete" => e.kind == "note" && e.state != "obsolete",
                _ => e.read != (what == "read"),
            };
            if hit {
                if what == "obsolete" { e.state = "obsolete".into() } else { e.read = what == "read" }
                e.updated = crate::util::now_iso();
                done += 1;
            }
        }
        if done > 0 {
            project.save_journal(&all)?;
        }
        return Ok(json!({ "done": done, "skipped": 0 }));
    }
    let lists = project.load_checklists().0;
    if what == "seen" {
        let mut done = 0;
        for c in &lists {
            done += project.mark_seen(&c.id, None)?;
        }
        return Ok(json!({ "done": done, "skipped": 0 }));
    }
    let action = match what {
        "passed" | "failed" | "todo" => "status",
        "ignore" | "abandon" => what,
        _ => return err("bad_argument", format!("Unknown mark: {what}")),
    };
    // A line already in the state asked for is left alone: a new problem would be counted, a confirmation taken back.
    let there = |s: Status| status_of(what).is_ok_and(|w| w == s);
    let targets: Vec<Value> = lists.iter().filter(|c| c.mode != "discussion").filter(|c| what != "failed" || !crate::store::is_answer(&c.mode)).flat_map(|c| c.items.iter().filter(|i| action != "status" || !there(i.status)).map(|i| json!({ "checklist": c.id, "item": i.id }))).collect();
    if targets.is_empty() {
        return Ok(json!({ "done": 0, "skipped": 0 }));
    }
    run(project, &json!({ "action": action, "status": what, "targets": targets }), settings, "user")
}

/// Runs one action on every target. A target that no longer exists is skipped and counted; the group only fails when
/// nothing could be done.
pub fn run(project: &Project, args: &Value, settings: &Settings, source: &str) -> Res<Value> {
    let targets = args.get("targets").and_then(Value::as_array).cloned().unwrap_or_default();
    if targets.is_empty() || targets.len() > MAX_TARGETS {
        return err("bad_argument", "Nothing is selected, or too many elements");
    }
    let get = |k: &str| args.get(k).and_then(Value::as_str).unwrap_or("");
    let flag = |k: &str| args.get(k).and_then(Value::as_bool).unwrap_or(false);
    let action = get("action");
    let status = if action == "status" { Some(status_of(get("status"))?) } else { None };
    // Lines can go to a checklist made for them.
    let created = if ["move", "place"].contains(&action) && !get("new_title").trim().is_empty() { Some(project.create_checklist(get("new_title"), "", "simple", source)?.id) } else { None };
    if let Some(id) = created.as_ref().filter(|_| source == "ai") {
        // Lines of the user moved by an AI stay in the main list, whatever the kind of the new checklist.
        project.set_category(id, "none")?;
    }
    let to = created.clone().unwrap_or_else(|| get("to").to_string());
    let (mut done, mut skipped, mut last) = (0, 0, String::new());
    for t in &targets {
        let of = |k: &str| t[k].as_str().unwrap_or("");
        let (cl, item, entry) = (of("checklist"), of("item"), of("entry"));
        let out: Res<()> = match action {
            "status" => project.set_status(cl, item, status.unwrap_or_default(), settings).map(|_| ()),
            "ignore" => project.ignore_item(cl, item, settings).map(|_| ()),
            "abandon" => project.abandon_item(cl, item, settings).map(|_| ()),
            "delete" => project.delete_item(cl, item),
            "severity" => project.set_severity(cl, item, get("severity")),
            "section" => project.set_section(cl, item, get("section")),
            "zone" => project.set_zone(cl, item, get("zone")),
            "seen" => project.mark_seen(cl, Some(&[item.to_string()])).map(|_| ()),
            // `move` keeps the section of the line, or gives it the one asked for; `place` also chooses the position.
            "move" => project.move_item(cl, item, &to).and_then(|_| if args.get("section").is_some_and(Value::is_string) { project.set_section(&to, item, get("section")) } else { Ok(()) }),
            "place" => project.place_item(cl, item, &to, get("before"), args.get("section").and_then(Value::as_str)),
            "tags" => set_tags(project, t, args),
            "list_delete" => project.delete_checklist(cl),
            "list_archive" => project.archive_checklist(cl, settings).map(|_| ()),
            "list_pin" => project.set_pinned(cl, flag("pinned")),
            "list_category" => project.set_category(cl, get("category")),
            "talk_close" => project.close_talk(cl, item, settings).map(|_| ()),
            "list_mode" => project.load_checklist(cl).and_then(|c| project.update_checklist(cl, &c.title, &c.context, get("mode"), None).map(|_| ())),
            "restore" => project.restore(entry),
            "entry_delete" => project.delete_entry(entry),
            "journal_read" => project.journal_update(entry, &json!({ "read": flag("read") }), "user"),
            "journal_delete" => project.journal_delete(entry),
            _ => return err("bad_argument", format!("Unknown action: {action}")),
        };
        match out {
            Ok(()) => done += 1,
            Err(e) => {
                skipped += 1;
                last = e;
            }
        }
    }
    if done == 0 {
        if let Some(id) = &created {
            let _ = project.delete_checklist(id);
        }
        return Err(last);
    }
    Ok(json!({ "done": done, "skipped": skipped, "checklist": to }))
}
