//! Checklists and their sections: reading, writing, order, zones.

use super::*;

/// A checklist already read, with the date and the size its file had just before.
type Known = (std::time::SystemTime, u64, Checklist);

/// The checklists already read by this program: a network drive takes long to give the same files again and again.
static KNOWN: std::sync::Mutex<std::collections::BTreeMap<PathBuf, Known>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

/// Runs something on the checklists already read; more than a thousand of them are forgotten together.
fn known<T>(use_it: impl FnOnce(&mut std::collections::BTreeMap<PathBuf, Known>) -> T) -> T {
    let mut map = KNOWN.lock().unwrap_or_else(|p| p.into_inner());
    if map.len() > 1_000 {
        map.clear();
    }
    use_it(&mut map)
}

impl Project {
    /// Loads one checklist, completing missing fields and saving the result if needed.
    pub fn load_checklist(&self, id: &str) -> Res<Checklist> {
        let path = self.checklist_path(id)?;
        let text = fs::read_to_string(&path).map_err(|_| "checklist_missing|Checklist not found".to_string())?;
        let mut c: Checklist = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|e| format!("checklist_invalid|{id}.json: {e}"))?;
        let renamed = c.id != id;
        c.id = id.to_string();
        if normalize(&mut c) | self.fill_origin(&mut c) || renamed {
            self.save_checklist(&c)?;
        }
        Ok(c)
    }

    /// Saves a checklist to its file.
    pub(crate) fn save_checklist(&self, c: &Checklist) -> Res<()> {
        let text = serde_json::to_string_pretty(c).map_err(|e| format!("checklist_write|{e}"))?;
        let path = self.checklist_path(&c.id)?;
        let out = io("checklist_write", write_atomic(&path, text.as_bytes()));
        known(|map| map.remove(&path));
        out
    }

    /// Loads every checklist from the disk; unreadable files are returned as errors instead of being lost.
    pub fn load_checklists(&self) -> (Vec<Checklist>, Vec<Value>) {
        self.all_checklists(false)
    }

    /// Gives every checklist to show or count them: a file whose date and size did not change is not read again.
    /// Never used before a change is saved: that always starts from `load_checklists`.
    pub fn read_checklists(&self) -> (Vec<Checklist>, Vec<Value>) {
        self.all_checklists(true)
    }

    /// Lists the checklists, in the order they are shown.
    fn all_checklists(&self, reuse: bool) -> (Vec<Checklist>, Vec<Value>) {
        let mut lists = Vec::new();
        let mut errors = Vec::new();
        let mut files: Vec<(String, Option<(std::time::SystemTime, u64)>)> = fs::read_dir(self.base().join("checklists"))
            .map(|d| d.flatten().filter_map(|e| Some((e.file_name().into_string().ok()?, e.metadata().ok().and_then(|m| Some((m.modified().ok()?, m.len())))))).collect())
            .unwrap_or_default();
        files.sort();
        for (name, stamp) in files {
            let Some(id) = name.strip_suffix(".json") else { continue };
            let path = self.base().join("checklists").join(&name);
            if reuse {
                let kept = known(|map| map.get(&path).filter(|k| Some((k.0, k.1)) == stamp).map(|k| k.2.clone()));
                if let Some(c) = kept {
                    lists.push(c);
                    continue;
                }
            }
            match self.load_checklist(id) {
                Ok(c) => {
                    // A file changed a moment ago may change again within the same date: it is not kept yet.
                    if let Some((date, size)) = stamp.filter(|s| s.0.elapsed().map(|t| t.as_secs() >= 2).unwrap_or(false)) {
                        known(|map| map.insert(path, (date, size, c.clone())));
                    }
                    lists.push(c)
                }
                Err(e) => errors.push(json!({ "file": name, "message": e.split('|').nth(1).unwrap_or(&e) })),
            }
        }
        // Pinned checklists stay on top; then the order chosen by the user; then the newest first.
        lists.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(a.order.cmp(&b.order)).then(b.created.cmp(&a.created)).then(a.id.cmp(&b.id)));
        (lists, errors)
    }

    /// Creates an empty checklist; its title is kept on one line of 300 characters at most.
    pub fn create_checklist(&self, title: &str, context: &str, mode: &str, source: &str) -> Res<Checklist> {
        let title = clean_title(title);
        if title.is_empty() {
            return err("empty_text", "The title is empty");
        }
        let dir = self.base().join("checklists");
        io("init", fs::create_dir_all(&dir))?;
        let name = format!("{}-{}.json", today(), slugify(&title));
        let path = unique_path(&dir, &name);
        let id = path.file_stem().and_then(|s| s.to_str()).unwrap_or("checklist").to_string();
        let mode = if MODES.contains(&mode) { mode } else { "simple" };
        let mut c = Checklist { id, title, context: clean(context), created: now_iso(), source: if source == "ai" { "ai".into() } else { "user".into() }, mode: mode.into(), ..Checklist::default() };
        self.fill_origin(&mut c);
        self.save_checklist(&c)?;
        Ok(c)
    }

    /// Changes the title (one line), the context and (when given) the kind of a checklist.
    /// A checklist that becomes a list of ideas gets back the lines the user had validated: they wait for the AI as
    /// approved ideas. Returns how many lines came back from the archive.
    pub fn update_checklist(&self, id: &str, title: &str, context: &str, mode: &str, origin: Option<(&str, &str)>) -> Res<usize> {
        let mut c = self.load_checklist(id)?;
        if clean_title(title).is_empty() {
            return err("empty_text", "The title is empty");
        }
        c.title = clean_title(title);
        c.context = clean(context);
        let to_ideas = mode == "ideas" && c.mode != "ideas";
        if MODES.contains(&mode) {
            c.mode = mode.into();
        }
        if let Some((version, branch)) = origin {
            c.version = one_line(version, 60);
            c.branch = one_line(branch, 120);
        }
        self.save_checklist(&c)?;
        if to_ideas { self.revive_approved(id) } else { Ok(0) }
    }

    /// Pins or unpins a checklist: a pinned one stays when it is empty.
    pub fn set_pinned(&self, id: &str, pinned: bool) -> Res<()> {
        let mut c = self.load_checklist(id)?;
        c.pinned = pinned;
        self.save_checklist(&c)
    }

    /// Archives every line of a checklist as "not applicable"; the file goes away unless it is pinned or the setting keeps empty checklists.
    pub fn archive_checklist(&self, id: &str, settings: &Settings) -> Res<Vec<ArchiveEntry>> {
        let ids: Vec<String> = self.load_checklist(id)?.items.iter().map(|i| i.id.clone()).collect();
        let mut done = Vec::new();
        for item in ids {
            done.push(self.archive_item(id, &item, "ignored", settings)?);
        }
        Ok(done)
    }

    /// Sets the zone of a line: the part of the product it tests, one or two words, in lower case (empty: none).
    pub fn set_zone(&self, cl: &str, item: &str, zone: &str) -> Res<()> {
        let name = clean_zone(zone);
        self.with_item(cl, item, |it| {
            it.zone = name;
            Ok(())
        })
    }

    /// Zones of the lines, used to offer their names again: for each zone, its lines, the problems reported on them (archived lines included) and the
    /// lines that have a problem right now; the zones that break most come first.
    pub fn zones(&self) -> Vec<Value> {
        let mut map: std::collections::BTreeMap<String, (u32, u32, u32)> = std::collections::BTreeMap::new();
        let mut add = |it: &Item| {
            let e = map.entry(it.zone.clone()).or_default();
            e.0 += 1;
            // Lines older than the counter are counted from what they still show.
            e.1 += it.fails.max(it.rework).max(u32::from(it.status == Status::Failed));
            e.2 += u32::from(it.status == Status::Failed);
        };
        let (lists, _) = self.load_checklists();
        lists.iter().flat_map(|c| &c.items).for_each(&mut add);
        self.archive().iter().map(|e| &e.item).for_each(&mut add);
        let mut out: Vec<(String, (u32, u32, u32))> = map.into_iter().collect();
        out.sort_by(|a, b| b.1 .1.cmp(&a.1 .1).then(b.1 .0.cmp(&a.1 .0)).then(a.0.cmp(&b.0)));
        out.into_iter().map(|(zone, (lines, fails, open))| json!({ "zone": zone, "lines": lines, "fails": fails, "open": open })).collect()
    }

    /// Puts a line in a named group of its checklist (an empty name removes it from its group).
    pub fn set_section(&self, cl: &str, item: &str, section: &str) -> Res<()> {
        let name = clean_section(section);
        self.with_item(cl, item, |it| {
            it.section = name;
            Ok(())
        })
    }

    /// Pins a section, so it stays when it is empty, or unpins it; pinning a name that does not exist creates the section.
    pub fn pin_section(&self, cl: &str, section: &str, pinned: bool) -> Res<()> {
        let name = clean_section(section);
        if name.is_empty() {
            return err("empty_text", "The name of the section is empty");
        }
        let mut c = self.load_checklist(cl)?;
        let mut names = c.section_names();
        if !names.contains(&name) {
            names.push(name.clone());
        }
        c.place_sections(&names);
        c.sections.iter_mut().filter(|s| s.name == name).for_each(|s| s.pinned = pinned);
        self.save_checklist(&c)
    }

    /// Moves a section with its lines: before another section (or to the end), in the same checklist or in another one.
    /// When the other checklist already has a section of that name, the lines join it.
    pub fn move_section(&self, from: &str, section: &str, to: &str, before: &str) -> Res<()> {
        let name = clean_section(section);
        let mut source = self.load_checklist(from)?;
        let mut left = source.section_names();
        let Some(at) = left.iter().position(|n| *n == name) else {
            return err("section_missing", "This section no longer exists");
        };
        left.remove(at);
        let insert = |names: &mut Vec<String>| {
            let at = names.iter().position(|n| n == before).unwrap_or(names.len());
            names.insert(at, name.clone());
        };
        if from == to {
            if before != name {
                insert(&mut left);
                source.place_sections(&left);
                self.save_checklist(&source)?;
            }
            return Ok(());
        }
        let mut target = self.load_checklist(to)?;
        let pinned = source.is_section_pinned(&name) || target.is_section_pinned(&name);
        let mut names = target.section_names();
        if !names.contains(&name) {
            insert(&mut names);
        }
        for line in source.items.iter().filter(|i| i.section == name) {
            let mut line = line.clone();
            line.updated = now_iso();
            if !is_double(&target.mode) && line.status == Status::Review {
                // A simple checklist has no "to confirm" state.
                line.status = Status::Todo;
            }
            target.items.push(line);
        }
        target.place_sections(&names);
        let tags = source.sections.iter().find(|s| s.name == name).map(|s| s.tags.clone()).unwrap_or_default();
        for s in target.sections.iter_mut().filter(|s| s.name == name) {
            s.pinned = pinned;
            if s.tags.is_empty() {
                s.tags = tags.clone();
            }
        }
        // Written in the new checklist before it leaves the old one: a failure never loses a line.
        self.save_checklist(&target)?;
        source.items.retain(|i| i.section != name);
        source.sections.retain(|s| s.name != name);
        self.save_checklist(&source)
    }

    /// Deletes a checklist and the embedded files of its lines.
    pub fn delete_checklist(&self, id: &str) -> Res<()> {
        if let Ok(c) = self.load_checklist(id) {
            for item in &c.items {
                let _ = self.discard(&self.item_dir(&item.id));
            }
        }
        io("checklist_write", fs::remove_file(self.checklist_path(id)?))
    }

    /// Loads a checklist, applies a change to one of its lines, then saves it.
    pub(crate) fn with_item<T>(&self, cl: &str, item: &str, f: impl FnOnce(&mut Item) -> Res<T>) -> Res<T> {
        let mut c = self.load_checklist(cl)?;
        let Some(it) = c.items.iter_mut().find(|i| i.id == item) else {
            return err("item_missing", "This line no longer exists");
        };
        let out = f(it)?;
        it.updated = now_iso();
        self.save_checklist(&c)?;
        Ok(out)
    }

    /// Saves the order of the checklists chosen by the user: the listed ones take the places 1, 2, 3…
    /// `category` also gives one of them its new category, when it was dropped in another one.
    pub fn reorder_checklists(&self, ids: &[String], category: Option<(&str, &str)>) -> Res<()> {
        if let Some((id, name)) = category {
            self.set_category(id, name)?;
        }
        for (n, id) in ids.iter().enumerate() {
            if let Ok(mut c) = self.load_checklist(id) {
                if c.order != n as i64 + 1 {
                    c.order = n as i64 + 1;
                    self.save_checklist(&c)?;
                }
            }
        }
        Ok(())
    }

    /// Puts a line at a chosen place: in the same or another checklist, before a given line (or at the end), and
    /// optionally in a section. The line keeps its notes and files.
    pub fn place_item(&self, from: &str, item: &str, to: &str, before: &str, section: Option<&str>) -> Res<()> {
        if item == before {
            return Ok(());
        }
        let mut source = self.load_checklist(from)?;
        let Some(pos) = source.items.iter().position(|i| i.id == item) else {
            return err("item_missing", "This line no longer exists");
        };
        let mut line = source.items[pos].clone();
        line.updated = now_iso();
        if let Some(name) = section {
            line.section = clean_section(name);
        }
        let insert = |list: &mut Vec<Item>, line: Item| {
            let at = list.iter().position(|i| i.id == before).unwrap_or(list.len());
            list.insert(at, line);
        };
        if from == to {
            source.items.remove(pos);
            insert(&mut source.items, line);
            return self.save_checklist(&source);
        }
        let mut target = self.load_checklist(to)?;
        if !is_double(&target.mode) && line.status == Status::Review {
            line.status = Status::Todo;
        }
        insert(&mut target.items, line);
        // Written in the new checklist before it leaves the old one: a failure never loses the line.
        self.save_checklist(&target)?;
        source.items.remove(pos);
        self.save_checklist(&source)
    }
}
