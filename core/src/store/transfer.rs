//! Lines and whole checklists moved or copied, inside a project or to another one, with their notes and embedded files.

use super::*;
use std::collections::HashSet;

/// What a transfer did.
#[derive(Default)]
pub struct Sent {
    pub done: usize,
    pub skipped: usize,
    /// Checklist that received the lines, or the last checklist made.
    pub checklist: String,
}

/// Where a transfer goes and how.
pub struct Route<'a> {
    pub to: &'a Project,
    /// The other project is this one.
    pub same: bool,
    /// The originals stay.
    pub copy: bool,
}

impl Project {
    /// Returns the identifiers of every line of the project, archived ones included.
    fn line_ids(&self) -> HashSet<String> {
        let lists = self.load_checklists().0;
        lists.iter().flat_map(|c| &c.items).map(|i| i.id.clone()).chain(self.archive().into_iter().map(|e| e.item.id)).collect()
    }

    /// Prepares a line for its new place: a free identifier, a state its new kind of checklist knows, and its files copied.
    /// The files of the original are left alone.
    fn line_for(&self, route: &Route, old: &Item, modes: (&str, &str), taken: &mut HashSet<String>) -> Res<Item> {
        let mut it = old.clone();
        if route.copy || taken.contains(&it.id) {
            it.id = new_id();
            it.notes.iter_mut().for_each(|n| n.id = new_id());
        }
        taken.insert(it.id.clone());
        it.updated = now_iso();
        if modes.0 != modes.1 && !matches!(it.status, Status::Todo | Status::Failed) {
            // "Passed" or "to confirm" does not mean the same thing in another kind of checklist.
            it.status = Status::Todo;
            it.human_ok = false;
        }
        if !route.same {
            it.tested_branch.clear();
            it.tested_commit.clear();
        }
        let id = it.id.clone();
        for a in it.notes.iter_mut().flat_map(|n| n.attachments.iter_mut()).filter(|a| a.kept) {
            let name = a.file.rsplit('/').next().unwrap_or("").to_string();
            let source = resolve_file(&self.files, &a.file).ok().filter(|p| is_real_file(p));
            a.file = format!("attachments/{id}/{name}");
            let Some(source) = source else {
                a.kept = false;
                continue;
            };
            let target = resolve_inside(&route.to.files, &a.file)?;
            if let Some(parent) = target.parent() {
                io("transfer_write", fs::create_dir_all(parent))?;
            }
            io("transfer_write", fs::copy(&source, &target))?;
        }
        Ok(it)
    }

    /// Sends lines to a checklist of a project. The target is written before anything leaves its place: a failure can
    /// duplicate a line, never lose it. A line that no longer exists is skipped and counted.
    pub fn send_lines(&self, route: &Route, lines: &[(String, String)], target: &str) -> Res<Sent> {
        let mut out = Sent { checklist: target.to_string(), ..Sent::default() };
        if route.same && !route.copy {
            for (cl, item) in lines {
                if self.move_item(cl, item, target).is_ok() { out.done += 1 } else { out.skipped += 1 }
            }
            return Ok(out);
        }
        let mut goal = route.to.load_checklist(target)?;
        let mut taken = route.to.line_ids();
        let mut sources: Vec<(Checklist, Vec<String>)> = Vec::new();
        for (cl, item) in lines {
            if !sources.iter().any(|s| s.0.id == *cl) {
                match self.load_checklist(cl) {
                    Ok(c) => sources.push((c, Vec::new())),
                    Err(_) => {
                        out.skipped += 1;
                        continue;
                    }
                }
            }
            let Some((source, gone)) = sources.iter_mut().find(|s| s.0.id == *cl) else { continue };
            let Some(old) = source.items.iter().find(|i| i.id == *item) else {
                out.skipped += 1;
                continue;
            };
            goal.items.push(self.line_for(route, old, (&source.mode, &goal.mode), &mut taken)?);
            gone.push(item.clone());
            out.done += 1;
        }
        if out.done == 0 {
            return err("item_missing", "This line no longer exists");
        }
        route.to.save_checklist(&goal)?;
        if !route.copy {
            for (mut source, gone) in sources {
                source.items.retain(|i| !gone.contains(&i.id));
                self.save_checklist(&source)?;
                for id in gone.iter().filter(|id| is_safe_id(id)) {
                    let _ = self.discard(&self.item_dir(id));
                }
            }
        }
        Ok(out)
    }

    /// Sends whole checklists to a project, with their sections and labels. `suffix` ends the title of a copy.
    pub fn send_lists(&self, route: &Route, lists: &[String], suffix: &str) -> Res<Sent> {
        if route.same && !route.copy {
            return err("same_place", "These checklists are already in this project");
        }
        let mut out = Sent::default();
        let mut taken = route.to.line_ids();
        let dir = route.to.base().join("checklists");
        io("init", fs::create_dir_all(&dir))?;
        for id in lists {
            let Ok(source) = self.load_checklist(id) else {
                out.skipped += 1;
                continue;
            };
            let mut c = source.clone();
            let path = unique_path(&dir, &format!("{id}.json"));
            c.id = path.file_stem().and_then(|s| s.to_str()).unwrap_or("checklist").to_string();
            c.order = 0;
            if !suffix.trim().is_empty() {
                c.title = clean_title(&format!("{} {}", c.title, suffix.trim()));
            }
            if !route.same {
                // Version, branch and commit of the former project would be wrong here.
                c.version.clear();
                c.branch.clear();
                c.commit.clear();
                c.origin_done = false;
                route.to.fill_origin(&mut c);
            }
            c.items = source.items.iter().map(|i| self.line_for(route, i, (&source.mode, &c.mode), &mut taken)).collect::<Res<Vec<Item>>>()?;
            route.to.save_checklist(&c)?;
            if !route.copy {
                self.delete_checklist(id)?;
            }
            out.checklist = c.id;
            out.done += 1;
        }
        if out.done == 0 { err("checklist_missing", "Checklist not found") } else { Ok(out) }
    }
}
