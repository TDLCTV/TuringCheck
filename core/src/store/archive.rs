//! Archive of the finished lines, and the life of their files.

use super::*;

impl Project {
    /// Returns the archive file.
    pub(super) fn archive_file(&self) -> PathBuf {
        self.base().join("archive").join("archive.jsonl")
    }

    /// Loads every archived line, oldest first. An identifier that cannot name a folder is replaced by a stable safe
    /// one, and its line is said to have no files: nothing read from the archive file can then name a path of the disk.
    pub fn archive(&self) -> Vec<ArchiveEntry> {
        let mut entries: Vec<ArchiveEntry> = fs::read_to_string(self.archive_file())
            .map(|t| t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect())
            .unwrap_or_default();
        for e in entries.iter_mut().filter(|e| !is_safe_id(&e.id)) {
            e.id = format!("bad{}", crate::util::stable_hash(&e.id));
            e.files_kept = false;
            e.files_bytes = 0;
            e.item.notes.iter_mut().flat_map(|n| n.attachments.iter_mut()).for_each(|a| a.kept = false);
        }
        entries
    }

    /// Returns the folder of the kept files of an archived line, only when it is a real folder placed directly in
    /// `archive/files` and its identifier is safe; `None` for anything else, which is then never moved nor deleted.
    fn entry_dir(&self, id: &str) -> Option<PathBuf> {
        let files = self.files.join("archive").join("files");
        let dir = files.join(id);
        (is_safe_id(id) && is_child_dir(&self.files, &files, &dir)).then_some(dir)
    }

    /// Rewrites the whole archive file.
    pub(crate) fn save_archive(&self, entries: &[ArchiveEntry]) -> Res<()> {
        let mut text = String::new();
        for e in entries {
            text.push_str(&serde_json::to_string(e).map_err(|e| format!("archive_write|{e}"))?);
            text.push('\n');
        }
        io("archive_write", write_atomic(&self.archive_file(), text.as_bytes()))
    }

    /// Moves a line with its notes to the archive and applies the cleaning rule to its embedded files.
    pub(super) fn archive_item(&self, cl: &str, item: &str, reason: &str, settings: &Settings) -> Res<ArchiveEntry> {
        let mut c = self.load_checklist(cl)?;
        let Some(pos) = c.items.iter().position(|i| i.id == item) else {
            return err("item_missing", "This line no longer exists");
        };
        let mut it = c.items[pos].clone();
        let mut entry = ArchiveEntry {
            id: new_id(),
            archived_at: now_iso(),
            reason: reason.into(),
            checklist_id: c.id.clone(),
            checklist_title: c.title.clone(),
            category: groups::group_of(&c, self.aside),
            version: c.version.clone(),
            branch: c.branch.clone(),
            commit: c.commit.clone(),
            ..ArchiveEntry::default()
        };
        let src = self.item_dir(&it.id);
        if is_link(&src) {
            // A link in place of the folder of the line is removed, never followed.
            io("archive_write", unlink(&src))?;
        }
        let has_files = it.notes.iter().any(|n| !n.attachments.is_empty());
        if settings.attachment_policy == "delete" || !has_files || !src.is_dir() {
            if src.is_dir() {
                io("archive_write", self.discard(&src))?;
            }
            it.notes.iter_mut().flat_map(|n| n.attachments.iter_mut()).for_each(|a| a.kept = false);
        } else {
            let dst = self.files.join("archive").join("files").join(&entry.id);
            if link_below(&self.files, &dst) || link_below(&self.files, &src) {
                return err("archive_write", "A link stands in the folder of the embedded files: it is never followed");
            }
            io("archive_write", move_dir(&src, &dst))?;
            for a in it.notes.iter_mut().flat_map(|n| n.attachments.iter_mut()) {
                a.file = format!("archive/files/{}/{}", entry.id, a.name);
                a.kept = dst.join(&a.name).is_file();
            }
            entry.files_kept = true;
            entry.files_bytes = dir_size(&dst);
        }
        entry.item = it;
        // The archive is written first: a crash can duplicate a line, never lose it.
        io("archive_write", fs::create_dir_all(self.base().join("archive")))?;
        let line = serde_json::to_string(&entry).map_err(|e| format!("archive_write|{e}"))?;
        let mut f = io("archive_write", fs::OpenOptions::new().create(true).append(true).open(self.archive_file()))?;
        io("archive_write", writeln!(f, "{line}"))?;
        drop(f);
        c.items.remove(pos);
        if c.items.is_empty() && settings.remove_empty_checklists && !c.pinned && !c.sections.iter().any(|s| s.pinned) {
            io("checklist_write", fs::remove_file(self.checklist_path(&c.id)?))?;
        } else {
            self.save_checklist(&c)?;
        }
        if settings.attachment_policy == "keep_limited" {
            self.enforce_cap(settings.keep_limit_bytes())?;
        }
        Ok(entry)
    }

    /// Deletes the files of the oldest archived lines until the kept files fit in `limit` bytes.
    pub fn enforce_cap(&self, limit: u64) -> Res<u64> {
        let files = self.files.join("archive").join("files");
        let mut total = dir_size(&files);
        if total <= limit {
            return Ok(total);
        }
        let mut entries = self.archive();
        let mut order: Vec<usize> = (0..entries.len()).filter(|&i| entries[i].files_kept).collect();
        order.sort_by(|&a, &b| entries[a].archived_at.cmp(&entries[b].archived_at));
        for i in order {
            if total <= limit {
                break;
            }
            if let Some(dir) = self.entry_dir(&entries[i].id) {
                let size = dir_size(&dir);
                let _ = fs::remove_dir_all(&dir);
                total = total.saturating_sub(size);
            }
            let e = &mut entries[i];
            e.files_kept = false;
            e.files_bytes = 0;
            e.item.notes.iter_mut().flat_map(|n| n.attachments.iter_mut()).for_each(|a| a.kept = false);
        }
        self.save_archive(&entries)?;
        Ok(total)
    }

    /// Deletes the kept files of archived lines that are too old, or all of them when `all` is true; returns how many lines lost their files.
    pub fn expire_files(&self, max_age_secs: u64, all: bool) -> Res<usize> {
        let mut entries = self.archive();
        let now = now_secs();
        let mut removed = 0;
        for e in entries.iter_mut().filter(|e| e.files_kept) {
            let old = max_age_secs > 0 && iso_secs(&e.archived_at).map(|at| now.saturating_sub(at) >= max_age_secs).unwrap_or(false);
            if !all && !old {
                continue;
            }
            if let Some(dir) = self.entry_dir(&e.id) {
                let _ = fs::remove_dir_all(dir);
            }
            e.files_kept = false;
            e.files_bytes = 0;
            e.item.notes.iter_mut().flat_map(|n| n.attachments.iter_mut()).for_each(|a| a.kept = false);
            removed += 1;
        }
        if removed > 0 {
            self.save_archive(&entries)?;
        }
        Ok(removed)
    }

    /// Archives every line an AI marked `resolved` (or left `passed`) directly in the files.
    pub fn sweep(&self, settings: &Settings) -> Res<Vec<ArchiveEntry>> {
        let mut done = Vec::new();
        let (lists, _) = self.load_checklists();
        for mut c in lists {
            if is_double(&c.mode) {
                // The AI wrote `resolved` or `review` in the file: wait for the user, or archive if both agree.
                let mut changed = false;
                let mut both = Vec::new();
                for it in &mut c.items {
                    if it.status != Status::Resolved && it.status != Status::Review {
                        continue;
                    }
                    if it.status == Status::Resolved {
                        it.status = Status::Review;
                        changed = true;
                    }
                    if it.human_ok && settings.archive_on_resolved {
                        both.push(it.id.clone());
                    }
                }
                if changed {
                    self.save_checklist(&c)?;
                }
                for id in both {
                    done.push(self.archive_item(&c.id, &id, "double_validated", settings)?);
                }
                continue;
            }
            if is_answer(&c.mode) {
                // Ideas: an approved line (`passed`) stays for the AI; a declined one leaves, a built one too.
                for it in &c.items {
                    let reason = match it.status {
                        Status::Resolved if settings.archive_on_resolved => "ai_resolved",
                        Status::Failed => "abandoned",
                        _ => continue,
                    };
                    done.push(self.archive_item(&c.id, &it.id, reason, settings)?);
                }
                continue;
            }
            // The checks made before each release stay in place, to be used again for the next one.
            let release = c.mode == "release";
            if (settings.resolved_action == "retest" || release) && c.items.iter().any(|i| i.status == Status::Resolved) {
                for it in c.items.iter_mut().filter(|i| i.status == Status::Resolved) {
                    it.status = Status::Todo;
                    it.retest += 1;
                    it.updated = now_iso();
                }
                self.save_checklist(&c)?;
            }
            for it in &c.items {
                let reason = match it.status {
                    Status::Resolved if settings.archive_on_resolved => "ai_resolved",
                    Status::Passed if settings.archive_on_pass && !release => "user_validated",
                    _ => continue,
                };
                done.push(self.archive_item(&c.id, &it.id, reason, settings)?);
            }
        }
        if settings.attachment_policy == "keep_limited" {
            self.enforce_cap(settings.keep_limit_bytes())?;
        }
        if settings.archive_expire_secs() > 0 && settings.attachment_policy != "delete" {
            self.expire_files(settings.archive_expire_secs(), false)?;
        }
        Ok(done)
    }

    /// Puts an archived line back in its checklist, as a line to test again.
    pub fn restore(&self, entry_id: &str) -> Res<()> {
        self.restore_as(entry_id, Status::Todo)
    }

    /// Puts back in a checklist of ideas the lines the user had validated before it was one: they are approved ideas
    /// the AI never saw. Returns how many came back.
    pub(super) fn revive_approved(&self, cl: &str) -> Res<usize> {
        let ids: Vec<String> = self.archive().into_iter().filter(|e| e.checklist_id == cl && e.reason == "user_validated").map(|e| e.id).collect();
        for id in &ids {
            self.restore_as(id, Status::Passed)?;
        }
        Ok(ids.len())
    }

    /// Puts an archived line back in its checklist with the status given.
    fn restore_as(&self, entry_id: &str, status: Status) -> Res<()> {
        let mut entries = self.archive();
        let Some(pos) = entries.iter().position(|e| e.id == entry_id) else {
            return err("entry_missing", "This archived line no longer exists");
        };
        let entry = entries.remove(pos);
        let mut item = entry.item.clone();
        item.status = status;
        item.updated = now_iso();
        if !is_safe_id(&item.id) {
            item.id = new_id();
        }
        if entry.files_kept {
            if let Some(src) = self.entry_dir(&entry.id) {
                let dst = self.item_dir(&item.id);
                if link_below(&self.files, &dst) {
                    // The link is removed, never followed; a link above it stops the restore.
                    io("archive_write", unlink(&dst))?;
                } else {
                    let _ = fs::remove_dir_all(&dst);
                }
                io("archive_write", move_dir(&src, &dst))?;
                for a in item.notes.iter_mut().flat_map(|n| n.attachments.iter_mut()) {
                    a.file = format!("attachments/{}/{}", item.id, a.name);
                }
            }
        }
        let mut c = match self.load_checklist(&entry.checklist_id) {
            Ok(c) => c,
            Err(e) if e.starts_with("checklist_missing") => Checklist {
                id: entry.checklist_id.clone(),
                title: entry.checklist_title.clone(),
                created: now_iso(),
                source: "user".into(),
                category: entry.category.clone(),
                mode: if entry.reason == "discussed" { "discussion".into() } else { "simple".into() },
                ..Checklist::default()
            },
            Err(e) => return Err(e),
        };
        if c.items.iter().any(|i| i.id == item.id) {
            item.id = new_id();
        }
        c.items.push(item);
        self.save_checklist(&c)?;
        self.save_archive(&entries)
    }

    /// Deletes one archived line and its kept files for good.
    pub fn delete_entry(&self, entry_id: &str) -> Res<()> {
        let mut entries = self.archive();
        let before = entries.len();
        entries.retain(|e| e.id != entry_id);
        if entries.len() == before {
            return err("entry_missing", "This archived line no longer exists");
        }
        if let Some(dir) = self.entry_dir(entry_id) {
            let _ = self.discard(&dir);
        }
        self.save_archive(&entries)
    }

    /// Empties the archive and its kept files.
    pub fn clear_archive(&self) -> Res<()> {
        let _ = self.discard(&self.files.join("archive").join("files"));
        self.save_archive(&[])
    }
}
