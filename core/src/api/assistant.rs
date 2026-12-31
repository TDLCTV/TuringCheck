//! Commands of the AI assistants, used by the MCP server: same effect as editing the files by hand.

use super::*;

/// Runs a command of this group; returns nothing when the command belongs to another group.
pub(super) fn run(job: &mut Job) -> Res<Option<Out>> {
    let Job { cfg, settings, project, path, cmd, args, .. } = job;
    let (settings, path, cmd, args): (&Settings, &str, &str, &Value) = (settings, path, cmd, args);
    let (cl, item, note) = (opt(args, "checklist"), opt(args, "item"), opt(args, "note"));
    let mut result;
    match cmd {
        "ai_highlight" => {
            project.set_highlight(cl, item, arg(args, "text")?, args.get("important").and_then(Value::as_bool).unwrap_or(false))?;
            result = json!({ "outcome": "highlighted until the user confirms reading; the confirmation comes back as a note of the user" });
        }
        // Commands for AI assistants (used by the MCP server): same effect as editing the files by hand.
        "chat_export" => {
            project.ensure(&settings)?;
            project.sweep(&settings)?;
            project.write_inbox()?;
            let waiting = fs::read_to_string(project.base().join("AI_TODO.md")).unwrap_or_default();
            return Ok(Some(Out::Plain(json!(chat_prompt(&waiting, opt(args, "lang") == "fr")))));
        }
        "ai_todo" => {
            project.ensure(&settings)?;
            project.sweep(&settings)?;
            project.write_inbox()?;
            let mut text = format!("Project: {path}\n\n{}", fs::read_to_string(project.base().join("AI_TODO.md")).unwrap_or_default());
            // The assistant may have been started in another folder: say where else lines are waiting.
            let others: Vec<String> = known_projects(&cfg)
                .iter()
                .filter(|p| !same_path(p, &path))
                .filter_map(|p| {
                    let other = Project::new(p).ok()?;
                    let inbox = fs::read_to_string(other.base().join("AI_TODO.md")).ok()?;
                    let lines = inbox.lines().filter(|l| l.starts_with("- `")).count();
                    (lines > 0).then(|| format!("- `{p}` — {lines} line(s)"))
                })
                .collect();
            if !others.is_empty() {
                text.push_str("\n## Other projects with lines waiting\n\nCall this tool again with `project` set to one of these folders:\n\n");
                text.push_str(&others.join("\n"));
                text.push('\n');
            }
            if let Some(reminder) = project.zones_reminder() {
                text.push_str(&format!("\n## Fragile zones\n\n{reminder}\n"));
            }
            return Ok(Some(Out::Plain(json!(text))));
        }
        "ai_zones" => match args.get("zones") {
            // Without a list, the facts; with one, even empty, the new assessment.
            None | Some(Value::Null) => return Ok(Some(Out::Plain(project.zones_facts()))),
            Some(Value::Array(zones)) => {
                project.ensure(&settings)?;
                project.assess_zones(zones)?;
                result = json!({ "outcome": "assessment saved and shown to the user", "zones": zones.len() });
            }
            Some(_) => return err("bad_argument", "`zones` must be a list"),
        },
        "ai_add_checklist" | "ai_add_lines" => {
            project.ensure(&settings)?;
            let id = if cmd == "ai_add_checklist" {
                let c = project.create_checklist(arg(args, "title")?, opt(args, "context"), opt(args, "mode"), "ai")?;
                if !opt(args, "version").is_empty() {
                    project.update_checklist(&c.id, &c.title, &c.context, "", Some((opt(args, "version"), &c.branch)))?;
                }
                if !opt(args, "category").trim().is_empty() {
                    project.set_category(&c.id, opt(args, "category"))?;
                }
                c.id
            } else {
                project.load_checklist(cl)?.id
            };
            let mut lines = Vec::new();
            for it in args.get("items").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]) {
                let text = it.as_str().or_else(|| it["text"].as_str()).unwrap_or("");
                if !text.trim().is_empty() {
                    let text = &follow_up(text, it["follows"].as_str().unwrap_or(""));
                    let line = project.add_item(&id, text, it["steps"].as_str().unwrap_or(""), it["expected"].as_str().unwrap_or(""))?.id;
                    if let Some(section) = it["section"].as_str().filter(|s| !s.trim().is_empty()) {
                        project.set_section(&id, &line, section)?;
                    }
                    if let Some(zone) = it["zone"].as_str().filter(|s| !s.trim().is_empty()) {
                        project.set_zone(&id, &line, zone)?;
                    }
                    if !bulk::texts(it, "tags").is_empty() {
                        bulk::set_tags(&project, &json!({ "checklist": id, "item": line }), it)?;
                    }
                    lines.push(line);
                }
            }
            project.mark_unseen(&id, &lines)?;
            if cmd == "ai_add_checklist" && !bulk::texts(args, "tags").is_empty() {
                bulk::set_tags(&project, &json!({ "kind": "checklist", "checklist": id }), args)?;
            }
            result = json!({ "checklist": id, "lines": lines });
        }
        "ai_tags" => {
            // Changes the labels of one element, or lists the catalogue and what carries a label.
            if !bulk::texts(args, "add").is_empty() || !bulk::texts(args, "remove").is_empty() {
                let mut target = args.clone();
                let kind = if !note.is_empty() { "note" } else if !item.is_empty() { "item" } else if !opt(args, "section").is_empty() { "section" } else if !cl.is_empty() { "checklist" } else { "journal" };
                target["kind"] = json!(kind);
                bulk::set_tags(&project, &target, &json!({ "add": args["add"], "remove": args["remove"] }))?;
                result = json!({ "outcome": "labels changed" });
            } else {
                return Ok(Some(Out::Plain(json!({ "catalogue": settings.tag_catalog.iter().map(|t| &t.name).collect::<Vec<_>>(), "rules": settings.tag_catalog.iter().filter(|t| t.has_rule()).map(|t| json!({ "label": t.name, "rule": t.rule, "answer_wanted": t.rule_ask })).collect::<Vec<_>>(), "tagged": tagged_lines(&project, opt(args, "tag")) }))));
            }
        }
        "ai_organize" => {
            let mut group = args.clone();
            group["action"] = json!(if opt(args, "to").is_empty() && opt(args, "new_title").trim().is_empty() { "section" } else { "move" });
            result = bulk::run(&project, &group, &settings, "ai")?;
        }
        "ai_convert" => {
            // Changes the kind of a checklist; one that becomes a list of ideas gets its validated lines back.
            let mode = arg(args, "mode")?;
            if !crate::store::MODES.contains(&mode) {
                return err("bad_argument", "Unknown kind: use simple, double, ideas, bugs, questions, release, personal or discussion");
            }
            let c = project.load_checklist(cl)?;
            let revived = project.update_checklist(cl, &c.title, &c.context, mode, None)?;
            result = json!({ "checklist": c.id, "mode": mode, "approved_ideas_back_from_archive": revived });
        }
        "ai_note" => result = json!(project.add_note(cl, item, arg(args, "text")?, "ai")?.id),
        "ai_close" => {
            let list = project.load_checklist(cl)?;
            if list.mode == "discussion" {
                if args["asked_by_user"] != json!(true) {
                    return err("discussion_open", "A discussion is not closed by you: answer with turingcheck_note. Pass asked_by_user only when the user told you in the conversation to close this very subject");
                }
                if !opt(args, "text").trim().is_empty() {
                    project.add_note(cl, item, opt(args, "text"), "ai")?;
                }
                project.close_talk(cl, item, &settings)?;
                return Ok(Some(Out::State(json!({ "outcome": "archived", "mention": format!("#{item}") }))));
            }
            let double = crate::store::is_double(&list.mode);
            let answer = crate::store::is_answer(&list.mode);
            // The user may ask in the conversation to close a line they did not answer in TuringCheck.
            let asked = args["asked_by_user"] == json!(true);
            if answer && !asked && list.items.iter().any(|i| i.id == item && i.status != Status::Passed) {
                // The decision belongs to the user: an idea is closed only once approved, then built.
                return err("idea_not_approved", "The user has not answered this line: leave it. Only an approved idea or an answered question, listed by turingcheck_todo, is closed; or pass asked_by_user when the user told you in the conversation to close this very line");
            }
            if !opt(args, "text").trim().is_empty() {
                project.add_note(cl, item, opt(args, "text"), "ai")?;
            }
            let archived = project.set_status(cl, item, if double { Status::Review } else { Status::Resolved }, &settings)?;
            let outcome = match (&archived, double) {
                (Some(_), _) => "archived",
                (None, _) if answer => "closed",
                (None, true) => "waiting for the user to confirm",
                (None, false) => "sent back to the user to test again",
            };
            result = json!({ "outcome": outcome, "mention": format!("#{item}") });
            if let Some(reminder) = project.zones_reminder() {
                result["fragile_zones"] = json!(reminder);
            }
        }
        "ai_line" if cl.is_empty() => return Ok(Some(Out::Plain(mentioned(&project, item)?))),
        "ai_line" => {
            let c = project.load_checklist(cl)?;
            let Some(it) = c.items.iter().find(|i| i.id == item) else { return err("item_missing", "This line no longer exists") };
            let mut v = json!(it);
            v["files_folder"] = json!(project.files_label());
            v["checklist"] = json!({ "id": c.id, "title": c.title, "mode": c.mode, "version": c.version, "branch": c.branch });
            return Ok(Some(Out::Plain(v)));
        }
        _ => return Ok(None),
    }
    Ok(Some(Out::State(result)))
}

/// Returns what a `#` mention points at, wherever it is: a line of any checklist, an archived line or a journal entry.
fn mentioned(project: &Project, mention: &str) -> Res<Value> {
    let id = mention.trim().trim_start_matches('#').split('.').next().unwrap_or("");
    for c in project.load_checklists().0 {
        if let Some(it) = c.items.iter().find(|i| i.id == id) {
            let mut v = json!(it);
            v["files_folder"] = json!(project.files_label());
            v["checklist"] = json!({ "id": c.id, "title": c.title, "mode": c.mode, "version": c.version, "branch": c.branch });
            return Ok(v);
        }
    }
    if let Some(e) = project.archive().into_iter().find(|e| e.item.id == id) {
        return Ok(json!({ "archived": e }));
    }
    if let Some(e) = project.journal().into_iter().find(|e| e.id == id) {
        return Ok(json!({ "journal": e }));
    }
    err("item_missing", "Nothing carries this number in the project")
}

/// Adds to the text of a new line the `#` mention of the line it follows, unless it is already there or is not an identifier.
fn follow_up(text: &str, follows: &str) -> String {
    let id = follows.trim().trim_start_matches('#');
    let valid = (6..=24).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
    if !valid || text.contains(&format!("#{id}")) { text.to_string() } else { format!("{} (#{id})", text.trim_end()) }
}
