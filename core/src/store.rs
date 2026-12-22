//! Reads and writes the `.turingcheck` folder of a project.
//! Every change reloads the file from disk first, so edits made by an AI in the meantime are never overwritten.

use crate::clip::encode_png;
use crate::instructions;
use crate::model::{ArchiveEntry, Attachment, Checklist, ClipContent, Item, Note, Status, JournalEntry};
use crate::settings::Settings;
use crate::util::{detect_version, git_head, dir_size, is_safe_id, iso_secs, new_id, now_iso, now_secs, now_stamp, safe_file_name, slugify, today, write_atomic};
use crate::{err, Res};
use base64::Engine;
use serde_json::{json, Value};
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Name of the folder TuringCheck creates inside each project.
pub const DIR: &str = "turingcheck";
/// Hidden folder used when the name `turingcheck` is already taken in a project.
pub const HIDDEN_DIR: &str = ".turingcheck";
/// Folders written under the former name of the program (Checkdeck); they are renamed when the project is opened.
pub const LEGACY_DIRS: [&str; 2] = ["checkdeck", ".checkdeck"];
/// Files and folders that show a folder is the root of a project.
pub const MARKERS: [&str; 6] = [".git", "Cargo.toml", "package.json", "pyproject.toml", "go.mod", "CMakeLists.txt"];

/// Returns true when `turingcheck` in a project is not TuringCheck's own folder: a file, a project of that
/// name, or a folder with other content. TuringCheck then uses the hidden `.turingcheck` folder instead.
pub fn name_taken(candidate: &Path) -> bool {
    if !candidate.exists() {
        return false;
    }
    if candidate.is_file() || MARKERS.iter().any(|m| candidate.join(m).exists()) {
        return true;
    }
    // A clone from git has no empty `checklists` folder: the instruction file is enough to know the folder is ours.
    let ours = candidate.join("checklists").is_dir() || candidate.join("AI_INSTRUCTIONS.md").is_file();
    !ours && fs::read_dir(candidate).map(|mut d| d.next().is_some()).unwrap_or(true)
}

/// Folder, inside the embedded files, of the files deleted by an action that can still be undone.
pub const TRASH: &str = "attachments/.trash";

/// Longest accepted text for a line, a note or a title.
const MAX_TEXT: usize = 20_000;

/// Accepted values of the severity of a line (empty: not set).
pub const SEVERITIES: [&str; 4] = ["", "blocking", "annoying", "cosmetic"];

/// Trims labels, removes empty and repeated ones, and keeps at most 12 labels of 30 characters.
pub fn clean_tags(tags: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in tags {
        let t: String = t.trim().trim_start_matches('#').chars().filter(|c| !c.is_control() && *c != ',').take(30).collect();
        if !t.is_empty() && !out.iter().any(|o| o.eq_ignore_ascii_case(&t)) && out.len() < 12 {
            out.push(t);
        }
    }
    out
}

/// Counts the lines waiting for the user: to test, to test again, or to confirm.
pub fn waiting(lists: &[Checklist]) -> usize {
    lists
        .iter()
        .map(|c| {
            let double = c.mode == "double";
            c.items.iter().filter(|i| (i.status == Status::Todo && !double) || (i.status == Status::Review && !i.human_ok)).count()
        })
        .sum()
}

/// Returns " Version x · branch y · commit z" for the parts that are known, or an empty text.
fn origin_text(version: &str, branch: &str, commit: &str) -> String {
    let parts: Vec<String> = [("version", version), ("branch", branch), ("commit", commit)]
        .iter()
        .filter(|p| !p.1.is_empty())
        .map(|p| format!("{} `{}`", p.0, p.1))
        .collect();
    if parts.is_empty() { String::new() } else { format!(" Origin: {}.", parts.join(" · ")) }
}

/// A project folder opened in TuringCheck.
pub struct Project {
    root: PathBuf,
    /// Name of the data folder in this project: `turingcheck`, or `.turingcheck` when that name is taken.
    dir: &'static str,
    /// Folder holding the embedded files (`attachments/` and `archive/files/`).
    pub files: PathBuf,
    /// Other folders where embedded files may still be after a change of setting.
    pub other_files: Vec<PathBuf>,
    /// Pointers in `CLAUDE.md` / `AGENTS.md`: write them, remove them, or leave the files untouched.
    pub pointers: Option<bool>,
    /// True while a command that can be undone runs: deleted files are put aside instead of being erased.
    pub undoable: bool,
}

/// Returns a zone name made regular: lower case, one line, 40 characters at most.
pub fn clean_zone(zone: &str) -> String {
    clean(zone).replace('\n', " ").split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase().chars().take(40).collect()
}

/// Trims a text and cuts it to the accepted length.
fn clean(text: &str) -> String {
    text.trim().chars().take(MAX_TEXT).collect()
}

/// Maps an I/O error to an engine error with the given code.
fn io<T>(code: &str, r: std::io::Result<T>) -> Res<T> {
    r.map_err(|e| format!("{code}|{e}"))
}

/// Gives missing identifiers, dates and a valid status to every line and note; returns true if something changed.
fn normalize(c: &mut Checklist) -> bool {
    let mut changed = false;
    let now = now_iso();
    if c.created.is_empty() {
        c.created = now.clone();
        changed = true;
    }
    if c.title.trim().is_empty() {
        c.title = c.id.clone();
        changed = true;
    }
    if c.mode != "simple" && c.mode != "double" {
        c.mode = "simple".into();
        changed = true;
    }
    let double = c.mode == "double";
    let mut seen: Vec<String> = Vec::new();
    for item in &mut c.items {
        if !double && item.status == Status::Review {
            item.status = Status::Resolved;
            changed = true;
        }
        if !is_safe_id(&item.id) || seen.contains(&item.id) {
            // A line without identifier was just written by hand in the file, by an AI: it is new for the user.
            item.unseen = item.unseen || item.id.is_empty();
            item.id = new_id();
            changed = true;
        }
        seen.push(item.id.clone());
        if item.status == Status::Unknown {
            item.status = Status::Todo;
            changed = true;
        }
        if item.created.is_empty() {
            item.created = now.clone();
            changed = true;
        }
        if !SEVERITIES.contains(&item.severity.as_str()) {
            item.severity = String::new();
            changed = true;
        }
        let tags = clean_tags(&item.tags);
        if tags != item.tags {
            item.tags = tags;
            changed = true;
        }
        for note in &mut item.notes {
            if note.id.is_empty() || seen.contains(&note.id) {
                note.id = new_id();
                changed = true;
            }
            seen.push(note.id.clone());
            if note.created.is_empty() {
                note.created = now.clone();
                changed = true;
            }
            if note.author != "ai" && note.author != "user" {
                note.author = "user".into();
                changed = true;
            }
        }
    }
    changed
}

/// Moves a folder, copying it when a simple rename is not possible.
fn move_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)?.flatten() {
        if entry.path().is_file() {
            fs::copy(entry.path(), to.join(entry.file_name()))?;
        }
    }
    fs::remove_dir_all(from)
}

/// Returns a section name made regular: one line, 80 characters at most.
fn clean_section(name: &str) -> String {
    clean(name).replace('\n', " ").trim().chars().take(80).collect()
}

/// Moves a file, or everything below a folder, to another place, replacing the files already there.
pub(crate) fn move_into(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        for entry in fs::read_dir(from)?.flatten() {
            move_into(&entry.path(), &to.join(entry.file_name()))?;
        }
        return fs::remove_dir(from);
    }
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    if fs::rename(from, to).is_err() {
        fs::copy(from, to)?;
        fs::remove_file(from)?;
    }
    Ok(())
}

/// Returns a file path in `dir` that does not exist yet, adding `-2`, `-3`… to the name if needed.
fn unique_path(dir: &Path, name: &str) -> PathBuf {
    let candidate = dir.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    (2..).map(|n| dir.join(format!("{stem}-{n}{ext}"))).find(|p| !p.exists()).unwrap_or(candidate)
}

/// Guesses the kind of an embedded file from its extension.
fn kind_of(name: &str) -> &'static str {
    let lower = name.to_lowercase();
    if [".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp"].iter().any(|e| lower.ends_with(e)) {
        "image"
    } else {
        "file"
    }
}

impl Project {
    /// Opens an existing folder as a project.
    pub fn new(root: &str) -> Res<Project> {
        let path = PathBuf::from(root.trim());
        if root.trim().is_empty() || !path.is_dir() {
            return err("folder_missing", format!("Folder not found: {root}"));
        }
        let dir = if name_taken(&path.join(DIR)) { HIDDEN_DIR } else { DIR };
        let files = path.join(dir);
        let project = Project { root: path, dir, files, other_files: Vec::new(), pointers: Some(true), undoable: false };
        project.adopt_old_folders();
        Ok(project)
    }

    /// Returns the project folder.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Returns the `turingcheck` folder of the project.
    pub fn base(&self) -> PathBuf {
        self.root.join(self.dir)
    }

    /// Returns the name of the data folder of this project.
    pub fn dir_name(&self) -> &'static str {
        self.dir
    }

    /// Returns the path of a checklist file after checking its identifier.
    fn checklist_path(&self, id: &str) -> Res<PathBuf> {
        if !is_safe_id(id) {
            return err("bad_id", "Invalid checklist identifier");
        }
        Ok(self.base().join("checklists").join(format!("{id}.json")))
    }

    /// Returns the folder holding the embedded files of a line.
    fn item_dir(&self, item_id: &str) -> PathBuf {
        self.files.join("attachments").join(item_id)
    }

    /// Deletes an embedded file or a folder of them; it is only put aside while the action can still be undone.
    fn discard(&self, path: &Path) -> std::io::Result<()> {
        if !path.exists() {
            return Ok(());
        }
        if let (true, Ok(relative)) = (self.undoable, path.strip_prefix(&self.files)) {
            return move_into(path, &self.files.join(TRASH).join(relative));
        }
        if path.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) }
    }

    /// Erases the files put aside for "undo", in every storage place.
    pub fn purge_trash(&self) {
        for place in self.other_files.iter().chain([&self.files]) {
            let _ = fs::remove_dir_all(place.join(TRASH));
        }
    }

    /// Renames, or merges into the data folder, the folders left by the former name of the program or by the hidden
    /// name. A folder of the project that only happens to have one of these names is left alone.
    fn adopt_old_folders(&self) {
        let base = self.base();
        for name in LEGACY_DIRS.iter().copied().chain([HIDDEN_DIR]) {
            let old = self.root.join(name);
            if name == self.dir || !old.is_dir() || name_taken(&old) {
                continue;
            }
            if base.exists() || fs::rename(&old, &base).is_err() {
                self.merge_old(&old);
            }
        }
    }

    /// Creates the folders, the ignore file and the AI instructions of the project.
    pub fn ensure(&self, settings: &Settings) -> Res<()> {
        let base = self.base();
        for sub in ["checklists", "archive"] {
            io("init", fs::create_dir_all(base.join(sub)))?;
        }
        io("init", fs::create_dir_all(self.files.join("attachments")))?;
        self.gather_files();
        let ignore = base.join(".gitignore");
        if !ignore.exists() {
            let text = "# Embedded files of notes are local evidence, not source code\nattachments/\narchive/files/\n";
            io("init", fs::write(&ignore, text))?;
        }
        instructions::apply(&self.root, self.dir, settings, self.pointers, &self.files_label())
    }

    /// Both the old hidden folder and the new one exist: moves the checklists and the archive that only the old one has,
    /// then removes the old folder when nothing of the user is left in it.
    fn merge_old(&self, old: &Path) {
        let base = self.base();
        let _ = fs::create_dir_all(base.join("checklists"));
        for entry in fs::read_dir(old.join("checklists")).map(|d| d.flatten().collect::<Vec<_>>()).unwrap_or_default() {
            let target = base.join("checklists").join(entry.file_name());
            if !target.exists() {
                let _ = fs::rename(entry.path(), target);
            }
        }
        for sub in ["archive", "attachments", "reports", "journal", "JOURNAL.md"] {
            if old.join(sub).exists() && !base.join(sub).exists() {
                let _ = fs::rename(old.join(sub), base.join(sub));
            }
        }
        let empty = |dir: &Path| fs::read_dir(dir).map(|mut d| d.next().is_none()).unwrap_or(true);
        let left = ["checklists", "attachments", "reports", "journal"].iter().any(|s| !empty(&old.join(s)))
            || fs::metadata(old.join("archive").join("archive.jsonl")).map(|m| m.len() > 0).unwrap_or(false)
            || !empty(&old.join("archive").join("files"));
        if !left {
            let _ = fs::remove_dir_all(old);
        }
    }

    /// Brings back the embedded files left in another storage place (the setting changed).
    fn gather_files(&self) {
        for other in self.other_files.iter().filter(|o| **o != self.files) {
            for sub in [&["attachments"][..], &["archive", "files"][..]] {
                let from = sub.iter().fold(other.clone(), |p, s| p.join(s));
                let to = sub.iter().fold(self.files.clone(), |p, s| p.join(s));
                let Ok(found) = fs::read_dir(&from) else { continue };
                for entry in found.flatten() {
                    let target = to.join(entry.file_name());
                    if entry.path().is_dir() && !target.exists() {
                        let _ = move_dir(&entry.path(), &target);
                    }
                }
                let _ = fs::remove_dir(&from);
            }
        }
    }

    /// Returns the folder of the embedded files as written for an AI: relative inside the project, full path elsewhere.
    pub fn files_label(&self) -> String {
        if self.files == self.base() { self.dir.to_string() } else { self.files.to_string_lossy().replace('\\', "/") }
    }

    /// Fills, once, the version, branch and commit a checklist comes from; returns true if it changed.
    fn fill_origin(&self, c: &mut Checklist) -> bool {
        if c.origin_done {
            return false;
        }
        c.origin_done = true;
        let (branch, commit) = git_head(&self.root);
        if c.branch.is_empty() {
            c.branch = branch;
        }
        if c.commit.is_empty() {
            c.commit = commit;
        }
        if c.version.is_empty() {
            c.version = detect_version(&self.root);
        }
        true
    }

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
        io("checklist_write", write_atomic(&self.checklist_path(&c.id)?, text.as_bytes()))
    }

    /// Loads every checklist; unreadable files are returned as errors instead of being lost.
    pub fn load_checklists(&self) -> (Vec<Checklist>, Vec<Value>) {
        let mut lists = Vec::new();
        let mut errors = Vec::new();
        let mut names: Vec<String> = fs::read_dir(self.base().join("checklists"))
            .map(|d| d.flatten().filter_map(|e| e.file_name().into_string().ok()).collect())
            .unwrap_or_default();
        names.sort();
        for name in names {
            let Some(id) = name.strip_suffix(".json") else { continue };
            match self.load_checklist(id) {
                Ok(c) => lists.push(c),
                Err(e) => errors.push(json!({ "file": name, "message": e.split('|').nth(1).unwrap_or(&e) })),
            }
        }
        // Pinned checklists stay on top; then the order chosen by the user; then the newest first.
        lists.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(a.order.cmp(&b.order)).then(b.created.cmp(&a.created)).then(a.id.cmp(&b.id)));
        (lists, errors)
    }

    /// Creates an empty checklist written by the user.
    pub fn create_checklist(&self, title: &str, context: &str, mode: &str, source: &str) -> Res<Checklist> {
        let title = clean(title);
        if title.is_empty() {
            return err("empty_text", "The title is empty");
        }
        let dir = self.base().join("checklists");
        io("init", fs::create_dir_all(&dir))?;
        let name = format!("{}-{}.json", today(), slugify(&title));
        let path = unique_path(&dir, &name);
        let id = path.file_stem().and_then(|s| s.to_str()).unwrap_or("checklist").to_string();
        let mode = if mode == "double" { "double" } else { "simple" };
        let mut c = Checklist { id, title, context: clean(context), created: now_iso(), source: if source == "ai" { "ai".into() } else { "user".into() }, mode: mode.into(), ..Checklist::default() };
        self.fill_origin(&mut c);
        self.save_checklist(&c)?;
        Ok(c)
    }

    /// Changes the title, the context and (when given) the kind of a checklist.
    pub fn update_checklist(&self, id: &str, title: &str, context: &str, mode: &str, origin: Option<(&str, &str)>) -> Res<()> {
        let mut c = self.load_checklist(id)?;
        if clean(title).is_empty() {
            return err("empty_text", "The title is empty");
        }
        c.title = clean(title);
        c.context = clean(context);
        if mode == "simple" || mode == "double" {
            c.mode = mode.into();
        }
        if let Some((version, branch)) = origin {
            c.version = clean(version).chars().take(60).collect();
            c.branch = clean(branch).chars().take(120).collect();
        }
        self.save_checklist(&c)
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

    /// Fragile zones: for each zone, its lines, the problems reported on them (archived lines included) and the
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
            if target.mode != "double" && line.status == Status::Review {
                // A simple checklist has no "to confirm" state.
                line.status = Status::Todo;
            }
            target.items.push(line);
        }
        target.place_sections(&names);
        target.sections.iter_mut().filter(|s| s.name == name).for_each(|s| s.pinned = pinned);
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
    fn with_item<T>(&self, cl: &str, item: &str, f: impl FnOnce(&mut Item) -> Res<T>) -> Res<T> {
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
    pub fn reorder_checklists(&self, ids: &[String]) -> Res<()> {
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
        if target.mode != "double" && line.status == Status::Review {
            line.status = Status::Todo;
        }
        insert(&mut target.items, line);
        // Written in the new checklist before it leaves the old one: a failure never loses the line.
        self.save_checklist(&target)?;
        source.items.remove(pos);
        self.save_checklist(&source)
    }

    /// Path of the journal file.
    fn journal_file(&self) -> PathBuf {
        self.base().join("journal").join("journal.jsonl")
    }

    /// Reads the journal: notes of the AI and ideas, oldest first.
    pub fn journal(&self) -> Vec<JournalEntry> {
        fs::read_to_string(self.journal_file()).map(|t| t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()).unwrap_or_default()
    }

    /// Rewrites the journal, and `JOURNAL.md`, the same content made to be read by a person (newest first).
    pub(crate) fn save_journal(&self, entries: &[JournalEntry]) -> Res<()> {
        let mut text = String::new();
        for e in entries {
            text.push_str(&serde_json::to_string(e).map_err(|e| format!("journal_write|{e}"))?);
            text.push('\n');
        }
        io("journal_write", fs::create_dir_all(self.base().join("journal")))?;
        io("journal_write", write_atomic(&self.journal_file(), text.as_bytes()))?;
        let mut md = String::from("# Journal\n\nGenerated by TuringCheck from `journal/journal.jsonl`: do not edit. Notes of the AI (advice, warnings, limits, things not verified) and ideas, newest first.\n");
        for e in entries.iter().rev() {
            let mark = match e.importance.as_str() {
                "critical" => " — **CRITICAL**",
                "important" => " — **important**",
                _ => "",
            };
            md.push_str(&format!("\n## {}{}\n\n- {} by {} · {}{}\n- State: {}{}{}\n", if e.title.is_empty() { &e.id } else { &e.title }, mark,
                if e.kind == "idea" { "Idea" } else { "Note" }, e.author, e.created, origin_text(&e.version, &e.branch, &e.commit),
                if e.state.is_empty() { "open" } else { &e.state }, if e.read { " · read by the user" } else { "" }, if e.unclear { " · **the user did not understand**" } else { "" }));
            if !e.text.is_empty() {
                md.push_str(&format!("\n{}\n", e.text));
            }
            if !e.relevance.is_empty() {
                md.push_str(&format!("\n**When this matters:** {}\n", e.relevance));
            }
            for r in &e.replies {
                md.push_str(&format!("\n> {} ({}): {}\n", r.author, r.created, r.text.replace('\n', " ")));
            }
        }
        io("journal_write", write_atomic(&self.base().join("JOURNAL.md"), md.as_bytes()))
    }

    /// Adds an entry to the journal, stamped with the version, the branch and the commit of the moment.
    pub fn journal_add(&self, kind: &str, author: &str, fields: &Value) -> Res<JournalEntry> {
        let get = |k: &str, max: usize| clean(fields.get(k).and_then(Value::as_str).unwrap_or("")).chars().take(max).collect::<String>();
        let (title, text) = (get("title", 200).replace('\n', " "), get("text", 8000));
        if title.is_empty() && text.is_empty() {
            return err("empty_text", "The entry is empty");
        }
        let (branch, commit) = git_head(&self.root);
        let importance = get("importance", 20);
        let entry = JournalEntry {
            id: new_id(),
            kind: if kind == "idea" { "idea".into() } else { "note".into() },
            author: if author == "ai" { "ai".into() } else { "user".into() },
            created: now_iso(),
            title,
            text,
            relevance: get("relevance", 2000),
            importance: if ["important", "critical"].contains(&importance.as_str()) { importance } else { "info".into() },
            version: detect_version(&self.root),
            branch,
            commit,
            checklist: get("checklist", 200),
            item: get("item", 60),
            state: "open".into(),
            // What the user wrote himself needs no reading confirmation.
            read: author != "ai",
            ..Default::default()
        };
        let mut all = self.journal();
        all.push(entry.clone());
        self.save_journal(&all)?;
        Ok(entry)
    }

    /// Changes an entry of the journal: reading confirmation, "not clear" flag, state, texts, or a reply added to it.
    pub fn journal_update(&self, id: &str, patch: &Value, author: &str) -> Res<()> {
        let mut all = self.journal();
        let Some(e) = all.iter_mut().find(|e| e.id == id) else {
            return err("entry_missing", "This journal entry no longer exists");
        };
        let text = |k: &str, max: usize| patch.get(k).and_then(Value::as_str).map(|t| clean(t).chars().take(max).collect::<String>());
        if let Some(v) = patch.get("read").and_then(Value::as_bool) {
            e.read = v;
        }
        if let Some(v) = patch.get("unclear").and_then(Value::as_bool) {
            e.unclear = v;
        }
        if let Some(v) = text("state", 20).filter(|v| ["open", "kept", "dropped", "obsolete"].contains(&v.as_str())) {
            e.state = v;
        }
        if let Some(v) = text("importance", 20).filter(|v| ["info", "important", "critical"].contains(&v.as_str())) {
            e.importance = v;
        }
        if let Some(v) = text("title", 200) {
            e.title = v.replace('\n', " ");
        }
        if let Some(v) = text("text", 8000) {
            e.text = v;
        }
        if let Some(v) = text("relevance", 2000) {
            e.relevance = v;
        }
        if let Some(v) = text("reply", 4000).filter(|v| !v.is_empty()) {
            e.replies.push(Note { id: new_id(), author: author.to_string(), created: now_iso(), text: v, attachments: Vec::new(), ..Default::default() });
            if author == "ai" {
                // The AI explained again: the user reads it anew.
                e.unclear = false;
                e.read = false;
            } else if patch.get("unclear").and_then(Value::as_bool) != Some(true) {
                // The user answered an entry: they have read it.
                e.read = true;
            }
        }
        e.updated = now_iso();
        self.save_journal(&all)
    }

    /// Deletes an entry of the journal.
    pub fn journal_delete(&self, id: &str) -> Res<()> {
        let mut all = self.journal();
        all.retain(|e| e.id != id);
        self.save_journal(&all)
    }

    /// Turns an idea into a line of a checklist and marks the idea as kept; returns the id of the line.
    pub fn idea_to_line(&self, id: &str, cl: &str) -> Res<String> {
        let all = self.journal();
        let Some(e) = all.iter().find(|e| e.id == id) else {
            return err("entry_missing", "This journal entry no longer exists");
        };
        let line = self.add_item(cl, if e.title.is_empty() { &e.text } else { &e.title }, if e.title.is_empty() { "" } else { &e.text }, "")?;
        self.journal_update(id, &json!({ "state": "kept", "reply": format!("Became a line of the checklist `{cl}`") }), "user")?;
        Ok(line.id)
    }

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
        if target.mode != "double" && line.status == Status::Review {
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
    pub fn set_status(&self, cl: &str, item: &str, status: Status, settings: &Settings) -> Res<Option<ArchiveEntry>> {
        if status == Status::Unknown {
            return err("bad_status", "Unknown status");
        }
        let mut c = self.load_checklist(cl)?;
        let double = c.mode == "double";
        let Some(it) = c.items.iter_mut().find(|i| i.id == item) else {
            return err("item_missing", "This line no longer exists");
        };
        let before = it.status;
        if status == Status::Failed && before != Status::Failed {
            // Fragile zones: one more problem reported on this line.
            it.fails = it.fails.saturating_add(1);
        }
        let retest = settings.resolved_action == "retest";
        let mut reason = match status {
            Status::Passed if !double && settings.archive_on_pass => Some("user_validated"),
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

    /// Replaces the labels of a line.
    pub fn set_tags(&self, cl: &str, item: &str, tags: &[String]) -> Res<()> {
        self.with_item(cl, item, |it| {
            it.tags = clean_tags(tags);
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
        c.items.iter_mut().filter(|i| items.contains(&i.id)).for_each(|i| i.unseen = true);
        self.save_checklist(&c)
    }

    /// Archives a line the user decided not to test (not applicable).
    pub fn ignore_item(&self, cl: &str, item: &str, settings: &Settings) -> Res<ArchiveEntry> {
        self.archive_item(cl, item, "ignored", settings)
    }

    /// Adds a note to a line.
    pub fn add_note(&self, cl: &str, item: &str, text: &str, author: &str) -> Res<Note> {
        if clean(text).is_empty() {
            return err("empty_text", "The note is empty");
        }
        let note = Note {
            id: new_id(),
            author: if author == "ai" { "ai".into() } else { "user".into() },
            created: now_iso(),
            text: clean(text),
            attachments: vec![],
            ..Default::default()
        };
        let copy = note.clone();
        self.with_item(cl, item, move |it| {
            it.notes.push(note);
            Ok(())
        })?;
        Ok(copy)
    }

    /// Changes the text of a note.
    pub fn update_note(&self, cl: &str, item: &str, note: &str, text: &str) -> Res<()> {
        self.with_item(cl, item, |it| match it.notes.iter_mut().find(|n| n.id == note) {
            Some(n) => {
                n.text = clean(text);
                Ok(())
            }
            None => err("note_missing", "This note no longer exists"),
        })
    }

    /// Deletes a note and its embedded files.
    pub fn delete_note(&self, cl: &str, item: &str, note: &str) -> Res<()> {
        let base = self.files.clone();
        self.with_item(cl, item, |it| {
            let Some(pos) = it.notes.iter().position(|n| n.id == note) else {
                return err("note_missing", "This note no longer exists");
            };
            for a in it.notes.remove(pos).attachments {
                if let Ok(p) = resolve_inside(&base, &a.file) {
                    let _ = self.discard(&p);
                }
            }
            Ok(())
        })
    }

    /// Embeds a picture, a quotation or files in a note of a line; without a note, a new one is created.
    pub fn attach(&self, cl: &str, item: &str, note: Option<&str>, content: ClipContent, settings: &Settings) -> Res<Note> {
        if !is_safe_id(item) {
            return err("bad_id", "Invalid line identifier");
        }
        // Fail early, before any file is written, if the line or the note is gone.
        let c = self.load_checklist(cl)?;
        let Some(existing) = c.items.iter().find(|i| i.id == item) else {
            return err("item_missing", "This line no longer exists");
        };
        if let Some(n) = note {
            if !existing.notes.iter().any(|x| x.id == n) {
                return err("note_missing", "This note no longer exists");
            }
        }
        let dir = self.item_dir(item);
        io("attach", fs::create_dir_all(&dir))?;
        let max = settings.max_attachment_bytes();
        let mut added: Vec<Attachment> = Vec::new();
        let store = |name: String, kind: &str, bytes: &[u8]| -> Res<Attachment> {
            if bytes.len() as u64 > max {
                return err("too_large", format!("{name} is larger than {} MB", settings.max_attachment_mb));
            }
            let path = unique_path(&dir, &name);
            io("attach", fs::write(&path, bytes))?;
            let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("file").to_string();
            Ok(Attachment { file: format!("attachments/{item}/{name}"), name, kind: kind.into(), size: bytes.len() as u64, kept: true })
        };
        match content {
            ClipContent::Image { width, height, rgba } => {
                let png = encode_png(width, height, &rgba)?;
                added.push(store(format!("screenshot-{}.png", now_stamp()), "image", &png)?);
            }
            ClipContent::Png(bytes) => added.push(store(format!("screenshot-{}.png", now_stamp()), "image", &bytes)?),
            ClipContent::Text(text) => {
                if text.trim().is_empty() {
                    return err("clipboard_empty", "Nothing to paste");
                }
                let name = format!("quote-{}.{}", now_stamp(), settings.quote_extension);
                added.push(store(name, "quote", text.as_bytes())?);
            }
            ClipContent::Files(paths) => {
                for path in paths {
                    if !path.is_file() {
                        continue;
                    }
                    let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                    let name = safe_file_name(path.file_name().and_then(|s| s.to_str()).unwrap_or("file"));
                    if size > max {
                        return err("too_large", format!("{name} is larger than {} MB", settings.max_attachment_mb));
                    }
                    let target = unique_path(&dir, &name);
                    io("attach", fs::copy(&path, &target))?;
                    let name = target.file_name().and_then(|s| s.to_str()).unwrap_or("file").to_string();
                    added.push(Attachment { file: format!("attachments/{item}/{name}"), kind: kind_of(&name).into(), name, size, kept: true });
                }
                if added.is_empty() {
                    return err("clipboard_empty", "No file to embed (folders are not accepted)");
                }
            }
        }
        let note_id = note.map(String::from);
        self.with_item(cl, item, move |it| {
            let target = match note_id {
                Some(id) => it.notes.iter_mut().find(|n| n.id == id),
                None => None,
            };
            match target {
                Some(n) => {
                    n.attachments.extend(added);
                    Ok(n.clone())
                }
                None => {
                    let n = Note { id: new_id(), author: "user".into(), created: now_iso(), text: String::new(), attachments: added, ..Default::default() };
                    it.notes.push(n.clone());
                    Ok(n)
                }
            }
        })
    }

    /// Removes one embedded file from a note; a note left empty is removed too.
    pub fn delete_attachment(&self, cl: &str, item: &str, note: &str, file: &str) -> Res<()> {
        let base = self.files.clone();
        self.with_item(cl, item, |it| {
            let Some(pos) = it.notes.iter().position(|n| n.id == note) else {
                return err("note_missing", "This note no longer exists");
            };
            let n = &mut it.notes[pos];
            let before = n.attachments.len();
            n.attachments.retain(|a| a.file != file);
            if n.attachments.len() == before {
                return err("file_missing", "This file no longer exists");
            }
            if let Ok(p) = resolve_inside(&base, file) {
                let _ = self.discard(&p);
            }
            if n.attachments.is_empty() && n.text.trim().is_empty() {
                it.notes.remove(pos);
            }
            Ok(())
        })
    }

    /// Returns an embedded file for display: a data URL for pictures, the text for quotations.
    pub fn read_attachment(&self, file: &str) -> Res<Value> {
        let path = resolve_inside(&self.files, file)?;
        let size = fs::metadata(&path).map(|m| m.len()).map_err(|_| "file_missing|This file no longer exists".to_string())?;
        let lower = file.to_lowercase();
        let mime = [(".png", "image/png"), (".jpg", "image/jpeg"), (".jpeg", "image/jpeg"), (".gif", "image/gif"), (".webp", "image/webp"), (".bmp", "image/bmp")]
            .iter()
            .find(|(ext, _)| lower.ends_with(ext))
            .map(|(_, m)| *m);
        if let Some(mime) = mime {
            if size > 40 * 1_048_576 {
                return Ok(json!({ "kind": "too_large", "size": size }));
            }
            let bytes = io("file_read", fs::read(&path))?;
            let data = base64::engine::general_purpose::STANDARD.encode(bytes);
            return Ok(json!({ "kind": "image", "data_url": format!("data:{mime};base64,{data}"), "size": size }));
        }
        let bytes = io("file_read", fs::read(&path))?;
        let head = &bytes[..bytes.len().min(64 * 1024)];
        if head.contains(&0) {
            return Ok(json!({ "kind": "binary", "size": size }));
        }
        Ok(json!({ "kind": "text", "text": String::from_utf8_lossy(head).trim_start_matches('\u{feff}'), "truncated": bytes.len() > head.len(), "size": size }))
    }

    /// Returns the absolute path of an embedded file, checked to be inside the project data.
    pub fn attachment_path(&self, file: &str) -> Res<PathBuf> {
        resolve_inside(&self.files, file)
    }

    /// Returns the archive file.
    fn archive_file(&self) -> PathBuf {
        self.base().join("archive").join("archive.jsonl")
    }

    /// Loads every archived line, oldest first.
    pub fn archive(&self) -> Vec<ArchiveEntry> {
        fs::read_to_string(self.archive_file())
            .map(|t| t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect())
            .unwrap_or_default()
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
    fn archive_item(&self, cl: &str, item: &str, reason: &str, settings: &Settings) -> Res<ArchiveEntry> {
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
            version: c.version.clone(),
            branch: c.branch.clone(),
            commit: c.commit.clone(),
            ..ArchiveEntry::default()
        };
        let src = self.item_dir(&it.id);
        let has_files = it.notes.iter().any(|n| !n.attachments.is_empty());
        if settings.attachment_policy == "delete" || !has_files || !src.is_dir() {
            if src.is_dir() {
                io("archive_write", self.discard(&src))?;
            }
            it.notes.iter_mut().flat_map(|n| n.attachments.iter_mut()).for_each(|a| a.kept = false);
        } else {
            let dst = self.files.join("archive").join("files").join(&entry.id);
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
            let dir = files.join(&entries[i].id);
            let size = dir_size(&dir);
            let _ = fs::remove_dir_all(&dir);
            total = total.saturating_sub(size);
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
            if is_safe_id(&e.id) {
                let _ = fs::remove_dir_all(self.files.join("archive").join("files").join(&e.id));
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
            if c.mode == "double" {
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
            if settings.resolved_action == "retest" && c.items.iter().any(|i| i.status == Status::Resolved) {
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
                    Status::Passed if settings.archive_on_pass => "user_validated",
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
        let mut entries = self.archive();
        let Some(pos) = entries.iter().position(|e| e.id == entry_id) else {
            return err("entry_missing", "This archived line no longer exists");
        };
        let entry = entries.remove(pos);
        let mut item = entry.item.clone();
        item.status = Status::Todo;
        item.updated = now_iso();
        if !is_safe_id(&item.id) {
            item.id = new_id();
        }
        if entry.files_kept && is_safe_id(&entry.id) {
            let src = self.files.join("archive").join("files").join(&entry.id);
            if src.is_dir() {
                let dst = self.item_dir(&item.id);
                let _ = fs::remove_dir_all(&dst);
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
        if is_safe_id(entry_id) {
            let _ = self.discard(&self.files.join("archive").join("files").join(entry_id));
        }
        self.save_archive(&entries)
    }

    /// Empties the archive and its kept files.
    pub fn clear_archive(&self) -> Res<()> {
        let _ = self.discard(&self.files.join("archive").join("files"));
        self.save_archive(&[])
    }

    /// Writes `AI_TODO.md`: the short list of lines waiting for the AI, so it never has to read every checklist.
    pub fn write_inbox(&self) -> Res<()> {
        let (lists, _) = self.load_checklists();
        let mut out = String::from("# TuringCheck — lines waiting for the AI\n\nGenerated by TuringCheck: do not edit. Read this file first; open a checklist file only to change a line.\nIn each checklist the most serious problems come first.\n");
        let rank = |s: &str| match s {
            "blocking" => 0,
            "annoying" => 1,
            "cosmetic" => 3,
            _ => 2,
        };
        let files = self.files_label();
        let mut total = 0;
        for c in &lists {
            let double = c.mode == "double";
            let mut rows: Vec<(u8, String)> = Vec::new();
            for it in &c.items {
                // Only what the user said since the last answer of the AI.
                let from = it.notes.iter().rposition(|n| n.author == "ai").map(|p| p + 1).unwrap_or(0);
                let why = match it.status {
                    Status::Failed if double && it.rework > 0 => "rework asked by the user",
                    Status::Failed => "problem reported by the user",
                    Status::Todo if double => "to do, then set `review`",
                    Status::Todo if from < it.notes.len() => "not tested yet, but the user left a remark",
                    Status::Passed if double => "confirmed by the user, waiting for your `review`",
                    _ => continue,
                };
                let mut block = format!("\n- `{}` — {} — **{}**", it.id, it.text.replace('\n', " "), why);
                if !it.severity.is_empty() {
                    block.push_str(&format!(" — severity: **{}**", it.severity));
                }
                if !it.tags.is_empty() {
                    block.push_str(&format!(" — tags: {}", it.tags.join(", ")));
                }
                if !it.section.is_empty() {
                    block.push_str(&format!(" — section: {}", it.section));
                }
                if double {
                    block.push_str(&format!(" (round {})", it.rework + 1));
                }
                block.push('\n');
                for n in &it.notes[from..] {
                    if !n.text.is_empty() {
                        block.push_str(&format!("  - note: {}\n", n.text.replace('\n', " / ")));
                    }
                    for a in n.attachments.iter().filter(|a| a.kept) {
                        block.push_str(&format!("  - {}: `{}/{}`\n", a.kind, files, a.file));
                    }
                }
                rows.push((rank(&it.severity), block));
            }
            if rows.is_empty() {
                continue;
            }
            rows.sort_by_key(|r| r.0);
            total += rows.len();
            let kind = if double { "double validation" } else { "simple" };
            out.push_str(&format!("\n## {} ({})\n\nFile: `{}/checklists/{}.json`{}\n", c.title, kind, self.dir, c.id, origin_text(&c.version, &c.branch, &c.commit)));
            rows.iter().for_each(|r| out.push_str(&r.1));
        }
        // Journal: what the user did not understand, and the ideas he wrote that nobody answered yet.
        let journal = self.journal();
        let unclear: Vec<&JournalEntry> = journal.iter().filter(|e| e.unclear).collect();
        let ideas: Vec<&JournalEntry> = journal.iter().filter(|e| e.kind == "idea" && e.author == "user" && e.state == "open" && !e.replies.iter().any(|r| r.author == "ai")).collect();
        if !unclear.is_empty() || !ideas.is_empty() {
            out.push_str(&format!("\n## Journal\n\nFile: `{}/journal/journal.jsonl` (use the journal tool or command to answer, never edit by hand).\n", self.dir));
            for e in &unclear {
                let last = e.replies.iter().rev().find(|r| r.author == "user").map(|r| format!(" — user: {}", r.text.replace('\n', " "))).unwrap_or_default();
                out.push_str(&format!("\n- `{}` — note \"{}\" — **the user did not understand it: explain it again in simpler words (reply)**{}\n", e.id, e.title, last));
            }
            for e in &ideas {
                out.push_str(&format!("\n- `{}` — idea of the user: {} — **give your opinion in a reply**\n", e.id, if e.title.is_empty() { &e.text } else { &e.title }));
            }
            total += unclear.len() + ideas.len();
        }
        if total == 0 {
            out.push_str("\nNothing is waiting for you.\n");
        }
        let zones: Vec<String> = self.zones().iter().filter_map(|z| z["zone"].as_str().filter(|s| !s.is_empty()).map(|s| format!("`{s}`"))).collect();
        if !zones.is_empty() {
            out.push_str(&format!("\n## Zones already used\n\nReuse one of these for the `zone` of a new line when it fits: {}.\n", zones.join(", ")));
        }
        let path = self.base().join("AI_TODO.md");
        if fs::read_to_string(&path).map(|old| old == out).unwrap_or(false) {
            return Ok(());
        }
        io("init", write_atomic(&path, out.as_bytes()))
    }

    /// Writes a Markdown test report (open and archived lines) in `turingcheck/reports/`; `version` filters when not empty.
    pub fn report(&self, version: &str, french: bool) -> Res<(PathBuf, String)> {
        let w = |en: &'static str, fr: &'static str| if french { fr } else { en };
        let (lists, _) = self.load_checklists();
        let cell = |s: &str| s.replace('|', "\\|").replace(['\n', '\r'], " ");
        let day = |s: &str| s.chars().take(10).collect::<String>();
        // One section per checklist; archived lines are grouped with the title they had.
        let mut sections: Vec<(String, String, Vec<String>)> = Vec::new();
        let mut counts = [0usize; 5]; // validated, closed by AI, ignored, problems, to test
        let mut push = |title: &str, origin: String, row: String| match sections.iter_mut().find(|s| s.0 == title && s.1 == origin) {
            Some(s) => s.2.push(row),
            None => sections.push((title.to_string(), origin, vec![row])),
        };
        let row = |result: &str, it: &Item, date: &str| {
            let files = it.notes.iter().map(|n| n.attachments.len()).sum::<usize>();
            let rounds = it.rework + it.retest + 1;
            format!("| {} | {} | {} | {} | {} | {} | {} |", result, cell(&it.text), it.severity, cell(&it.tags.join(", ")), rounds, it.notes.len() + files, day(date))
        };
        for e in self.archive().iter().filter(|e| version.is_empty() || e.version == version) {
            let result = match e.reason.as_str() {
                "ai_resolved" => {
                    counts[1] += 1;
                    w("Closed by the AI", "Clos par l'IA")
                }
                "ignored" => {
                    counts[2] += 1;
                    w("Ignored", "Ignoré")
                }
                "abandoned" => {
                    counts[2] += 1;
                    w("Abandoned", "Abandonné")
                }
                "double_validated" => {
                    counts[0] += 1;
                    w("Validated (AI + user)", "Validé (IA + utilisateur)")
                }
                _ => {
                    counts[0] += 1;
                    w("Validated", "Validé")
                }
            };
            push(&e.checklist_title, origin_text(&e.version, &e.branch, &e.commit), row(result, &e.item, &e.archived_at));
        }
        for c in lists.iter().filter(|c| version.is_empty() || c.version == version) {
            for it in &c.items {
                let result = match it.status {
                    Status::Failed => {
                        counts[3] += 1;
                        w("**Problem**", "**Problème**")
                    }
                    Status::Review => w("To confirm", "À confirmer"),
                    Status::Passed => w("Confirmed, waiting for the AI", "Confirmé, en attente de l'IA"),
                    _ => w("To test", "À tester"),
                };
                if it.status != Status::Failed {
                    counts[4] += 1;
                }
                push(&c.title, origin_text(&c.version, &c.branch, &c.commit), row(result, it, &it.updated));
            }
        }
        let name = self.root.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let (branch, commit) = git_head(&self.root);
        let mut out = format!("# {} — {name}\n\n{} {}.{}\n", w("Test report", "Rapport de recette"), w("Generated by TuringCheck on", "Généré par TuringCheck le"), now_iso(), origin_text(version, &branch, &commit));
        out.push_str(&format!(
            "\n{}\n|---|---|---|---|---|\n| {} | {} | {} | {} | {} |\n",
            w("| Validated | Closed by the AI | Ignored | Problems open | Still to test |", "| Validés | Clos par l'IA | Ignorés | Problèmes ouverts | Restent à tester |"),
            counts[0], counts[1], counts[2], counts[3], counts[4]
        ));
        for (title, origin, rows) in &sections {
            out.push_str(&format!("\n## {title}\n{origin}\n\n{}\n|---|---|---|---|---|---|---|\n", w("| Result | Line | Severity | Tags | Rounds | Notes and files | Date |", "| Résultat | Ligne | Gravité | Étiquettes | Tours | Notes et fichiers | Date |")));
            out.push_str(&rows.join("\n"));
            out.push('\n');
        }
        let path = self.base().join("reports").join(format!("report-{}.md", now_stamp()));
        io("report", write_atomic(&path, out.as_bytes()))?;
        Ok((path, out))
    }

    /// Returns everything the interface shows for this project, with a fingerprint that changes with the content.
    pub fn state(&self) -> Value {
        let (lists, errors) = self.load_checklists();
        let archive = self.archive();
        let count = |s: Status| lists.iter().flat_map(|c| &c.items).filter(|i| i.status == s).count();
        let mut v = json!({
            "path": self.root.to_string_lossy(),
            "name": self.root.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| self.root.to_string_lossy().to_string()),
            "data_dir": self.base().to_string_lossy(),
            "files_dir": self.files.to_string_lossy(),
            "waiting": waiting(&lists),
            "git": { "branch": git_head(&self.root).0, "commit": git_head(&self.root).1 },
            "checklists": lists,
            "errors": errors,
            "counts": { "todo": count(Status::Todo), "failed": count(Status::Failed), "passed": count(Status::Passed), "resolved": count(Status::Resolved), "review": count(Status::Review) },
            "archive_count": archive.len(),
            "journal_unread": self.journal().iter().filter(|e| !e.read && e.state != "obsolete").count(),
            "archive_bytes": dir_size(&self.files.join("archive").join("files")),
            "attachments_bytes": dir_size(&self.files.join("attachments")),
        });
        let mut h = DefaultHasher::new();
        v.to_string().hash(&mut h);
        v["fingerprint"] = json!(format!("{:x}", h.finish()));
        v
    }
}

/// Resolves a path relative to the data folder and refuses anything that leaves it.
pub(crate) fn resolve_inside(base: &Path, relative: &str) -> Res<PathBuf> {
    let rel = Path::new(relative);
    let plain = rel.components().all(|c| matches!(c, std::path::Component::Normal(_)));
    if relative.is_empty() || !plain || relative.contains(':') {
        return err("bad_path", "Invalid file path");
    }
    Ok(base.join(rel))
}
