//! Lines: creation, verdicts, severity, highlights.

use super::*;

impl Project {
    /// Moves a line, with its notes and files, to the end of another checklist of the project.
    pub fn move_item(&self, from: &str, item: &str, to: &str) -> Res<()> {
        if from == to {
            return Ok(());
        }
        let mut source = self.load_checklist(from)?;
        let mut target = self.load_checklist(to)?;
        let Some(pos) = source.items.iter().position(|i| i.id == item) else {
            return err("item_missing", "This line no longer exists");
        };
        let mut line = source.items[pos].clone();
        line.updated = now_iso();
        if !is_double(&target.mode) && line.status == Status::Review {
            // A simple checklist has no "to confirm" state.
            line.status = Status::Todo;
        }
        target.items.push(line);
        // The line is written in its new checklist before it leaves the old one: a failure never loses it.
        self.save_checklist(&target)?;
        source.items.remove(pos);
        self.save_checklist(&source)
    }

    /// Adds a line to a checklist.
    pub fn add_item(&self, cl: &str, text: &str, steps: &str, expected: &str) -> Res<Item> {
        if clean(text).is_empty() {
            return err("empty_text", "The line is empty");
        }
        let mut c = self.load_checklist(cl)?;
        let item = Item {
            id: new_id(),
            text: clean(text),
            steps: clean(steps),
            expected: clean(expected),
            created: now_iso(),
            ..Item::default()
        };
        c.items.push(item.clone());
        self.save_checklist(&c)?;
        Ok(item)
    }

    /// Changes the text, the steps and the expected result of a line.
    pub fn update_item(&self, cl: &str, item: &str, text: &str, steps: &str, expected: &str) -> Res<()> {
        if clean(text).is_empty() {
            return err("empty_text", "The line is empty");
        }
        self.with_item(cl, item, |it| {
            it.text = clean(text);
            it.steps = clean(steps);
            it.expected = clean(expected);
            Ok(())
        })
    }

    /// Deletes a line and its embedded files.
    pub fn delete_item(&self, cl: &str, item: &str) -> Res<()> {
        let mut c = self.load_checklist(cl)?;
        let before = c.items.len();
        c.items.retain(|i| i.id != item);
        if c.items.len() == before {
            return err("item_missing", "This line no longer exists");
        }
        if is_safe_id(item) {
            let _ = self.discard(&self.item_dir(item));
        }
        self.save_checklist(&c)
    }

    /// Sets the status of a line; a validated line is archived at once when the settings say so.
    /// In a double-validation checklist, a line is archived only once the AI and the user both validated it.
    /// In a checklist of ideas, a validated line is an approved idea: it stays and waits for the AI, which closes it
    /// once built; a refused one is archived as abandoned. A question answered follows the same way.
    /// In a list of checks before a release, a validated line stays, and one the AI closed is tested again.
    pub fn set_status(&self, cl: &str, item: &str, status: Status, settings: &Settings) -> Res<Option<ArchiveEntry>> {
        if status == Status::Unknown {
            return err("bad_status", "Unknown status");
        }
        let mut c = self.load_checklist(cl)?;
        if c.mode == "discussion" && status != Status::Todo {
            return err("discussion_open", "A subject of a discussion is not validated: answer it in a note");
        }
        let double = is_double(&c.mode);
        let ideas = is_answer(&c.mode);
        let release = c.mode == "release";
        let Some(it) = c.items.iter_mut().find(|i| i.id == item) else {
            return err("item_missing", "This line no longer exists");
        };
        let before = it.status;
        if status == Status::Failed && before != Status::Failed && !ideas {
            // One more problem reported on this line: a fact for the AI, which assesses the fragile zones.
            it.fails = it.fails.saturating_add(1);
        }
        // An idea the AI built is never sent back as an idea to decide: its tests are other lines.
        let retest = (settings.resolved_action == "retest" || release) && !ideas;
        let mut reason = match status {
            Status::Failed if ideas => Some("abandoned"),
            Status::Passed if !double && !ideas && !release && settings.archive_on_pass => Some("user_validated"),
            Status::Resolved if !double && !retest && settings.archive_on_resolved => Some("ai_resolved"),
            _ => None,
        };
        it.status = status;
        if matches!(status, Status::Passed | Status::Failed) && settings.module_git && settings.git_stamp {
            // Git module: remember what code this verdict was given on.
            let (branch, commit) = git_head(&self.root);
            it.tested_branch = branch;
            it.tested_commit = commit;
        } else if status == Status::Todo {
            it.tested_branch.clear();
            it.tested_commit.clear();
        }
        if matches!(status, Status::Passed | Status::Failed | Status::Todo) {
            // The user acted on the line: it is no longer new.
            it.unseen = false;
        }
        if !double && retest && status == Status::Resolved {
            // The AI closed the line: it goes back to the user for a new test.
            it.status = Status::Todo;
            it.retest += 1;
        }
        if double {
            let ai_ok = before == Status::Review || before == Status::Resolved;
            match status {
                Status::Passed => {
                    it.human_ok = true;
                    if ai_ok {
                        // Keep the AI validation visible if the line is not archived.
                        it.status = Status::Review;
                        if settings.archive_on_pass {
                            reason = Some("double_validated");
                        }
                    }
                }
                Status::Failed => {
                    it.human_ok = false;
                    if ai_ok {
                        it.rework += 1;
                    }
                }
                Status::Todo => it.human_ok = false,
                Status::Resolved | Status::Review => {
                    it.status = Status::Review;
                    if it.human_ok && settings.archive_on_resolved {
                        reason = Some("double_validated");
                    }
                }
                Status::Unknown => {}
            }
        }
        it.updated = now_iso();
        self.save_checklist(&c)?;
        match reason {
            Some(r) => self.archive_item(cl, item, r, settings).map(Some),
            None => Ok(None),
        }
    }

    /// Sets how serious the problem of a line is.
    pub fn set_severity(&self, cl: &str, item: &str, severity: &str) -> Res<()> {
        if !SEVERITIES.contains(&severity) {
            return err("bad_argument", "Unknown severity");
        }
        self.with_item(cl, item, |it| {
            it.severity = severity.to_string();
            Ok(())
        })
    }

    /// Archives a line the user gave up on (it will not be done).
    pub fn abandon_item(&self, cl: &str, item: &str, settings: &Settings) -> Res<ArchiveEntry> {
        self.archive_item(cl, item, "abandoned", settings)
    }

    /// Highlights a line for the user with a message from the AI, until the user confirms reading it.
    pub fn set_highlight(&self, cl: &str, item: &str, text: &str, important: bool) -> Res<()> {
        let text: String = clean(text).chars().take(600).collect();
        if text.is_empty() {
            return err("empty_text", "The message is empty");
        }
        self.with_item(cl, item, |it| {
            it.highlight = text;
            it.highlight_read = false;
            it.highlight_important = important;
            Ok(())
        })
    }

    /// The user confirms reading the highlight of a line (a note tells the AI), or takes that confirmation back.
    /// The message stays on the line either way.
    pub fn ack_highlight(&self, cl: &str, item: &str, read: bool) -> Res<()> {
        self.with_item(cl, item, |it| {
            if it.highlight.is_empty() || it.highlight_read == read {
                return Ok(());
            }
            let text = format!("\u{2714} Read by the user: {}", it.highlight);
            if read {
                it.notes.push(Note { id: new_id(), author: "user".into(), created: now_iso(), text, attachments: Vec::new(), ..Default::default() });
                it.unseen = false;
            } else if let Some(pos) = it.notes.iter().rposition(|n| n.author == "user" && n.text == text) {
                it.notes.remove(pos);
            }
            it.highlight_read = read;
            Ok(())
        })
    }

    /// Marks lines as seen by the user (`None`: every line of the checklist); returns how many changed.
    pub fn mark_seen(&self, cl: &str, items: Option<&[String]>) -> Res<usize> {
        let mut c = self.load_checklist(cl)?;
        let mut n = 0;
        for it in c.items.iter_mut().filter(|i| i.unseen && items.map(|l| l.contains(&i.id)).unwrap_or(true)) {
            it.unseen = false;
            n += 1;
        }
        if n > 0 {
            self.save_checklist(&c)?;
        }
        Ok(n)
    }

    /// Flags the lines an AI just added as new for the user.
    pub fn mark_unseen(&self, cl: &str, items: &[String]) -> Res<()> {
        let mut c = self.load_checklist(cl)?;
        c.items.iter_mut().filter(|i| items.contains(&i.id)).for_each(|i| {
            i.unseen = true;
            i.author = "ai".into();
        });
        self.save_checklist(&c)
    }

    /// Archives a line the user decided not to test (not applicable).
    pub fn ignore_item(&self, cl: &str, item: &str, settings: &Settings) -> Res<ArchiveEntry> {
        self.archive_item(cl, item, "ignored", settings)
    }
}
