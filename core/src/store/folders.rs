//! Folders of a project: where its data is, how it is created and taken over from older versions.

use super::*;

impl Project {
    /// Opens an existing folder as a project.
    pub fn new(root: &str) -> Res<Project> {
        let path = PathBuf::from(root.trim());
        if root.trim().is_empty() || !path.is_dir() {
            return err("folder_missing", format!("Folder not found: {root}"));
        }
        let dir = if name_taken(&path.join(DIR)) { HIDDEN_DIR } else { DIR };
        let files = path.join(dir);
        let project = Project { root: path, dir, files, other_files: Vec::new(), pointers: Some(true), light_guide: false, inbox: "latest".into(), inbox_custom: InboxOptions::default(), inbox_cut: 1200, rules: Vec::new(), aside: true, count_aside: false, undoable: false };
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
    pub(super) fn checklist_path(&self, id: &str) -> Res<PathBuf> {
        if !is_safe_id(id) {
            return err("bad_id", "Invalid checklist identifier");
        }
        Ok(self.base().join("checklists").join(format!("{id}.json")))
    }

    /// Returns the folder holding the embedded files of a line.
    pub(super) fn item_dir(&self, item_id: &str) -> PathBuf {
        self.files.join("attachments").join(item_id)
    }

    /// Deletes an embedded file or a folder of them; it is only put aside while the action can still be undone.
    /// Only what is inside the folder of the embedded files is touched, and a link is removed without being followed.
    pub(super) fn discard(&self, path: &Path) -> std::io::Result<()> {
        let inside = path.strip_prefix(&self.files).map(|rest| rest.components().next().is_some()).unwrap_or(false);
        if !inside || path.parent().is_some_and(|parent| link_below(&self.files, parent)) {
            return Ok(());
        }
        if is_link(path) {
            return unlink(path);
        }
        if !path.exists() {
            return Ok(());
        }
        if let (true, Ok(relative)) = (self.undoable, path.strip_prefix(&self.files)) {
            let aside = self.files.join(TRASH).join(relative);
            if !link_below(&self.files, &aside) {
                return move_into(path, &aside);
            }
        }
        if path.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) }
    }

    /// Erases the files put aside for "undo", in every storage place; a link in their place is left alone.
    pub fn purge_trash(&self) {
        for place in self.other_files.iter().chain([&self.files]) {
            let trash = place.join(TRASH);
            if !link_below(place, &trash) {
                let _ = fs::remove_dir_all(trash);
            }
        }
    }

    /// Renames, or merges into the data folder, the folders left by the former name of the program or by the hidden
    /// name. A folder of the project that only happens to have one of these names is left alone, and so is a link.
    pub(super) fn adopt_old_folders(&self) {
        let base = self.base();
        for name in LEGACY_DIRS.iter().copied().chain([HIDDEN_DIR]) {
            let old = self.root.join(name);
            if name == self.dir || !is_real_dir(&old) || name_taken(&old) {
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
        instructions::apply(&self.root, self.dir, settings, self.pointers, &self.guide_files_label(), self.light_guide)
    }

    /// Both the old hidden folder and the new one exist: moves the checklists and the archive that only the old one has,
    /// then removes the old folder when nothing of the user is left in it.
    pub(super) fn merge_old(&self, old: &Path) {
        let base = self.base();
        let _ = fs::create_dir_all(base.join("checklists"));
        for entry in fs::read_dir(old.join("checklists")).map(|d| d.flatten().collect::<Vec<_>>()).unwrap_or_default() {
            let target = base.join("checklists").join(entry.file_name());
            if !target.exists() {
                let _ = fs::rename(entry.path(), target);
            }
        }
        for sub in ["archive", "attachments", "reports", "journal", "JOURNAL.md", "zones.json"] {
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
    pub(super) fn gather_files(&self) {
        for other in self.other_files.iter().filter(|o| **o != self.files) {
            for sub in [&["attachments"][..], &["archive", "files"][..]] {
                let from = sub.iter().fold(other.clone(), |p, s| p.join(s));
                let to = sub.iter().fold(self.files.clone(), |p, s| p.join(s));
                // A link is never followed: only real folders of this storage place are brought back.
                if link_below(other, &from) || !is_real_dir(&from) {
                    continue;
                }
                let Ok(found) = fs::read_dir(&from) else { continue };
                for entry in found.flatten() {
                    let target = to.join(entry.file_name());
                    if is_real_dir(&entry.path()) && !target.exists() && fs::symlink_metadata(&target).is_err() {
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

    /// Returns the folder of the embedded files as written in the guide, which is shared between PCs: never a path of this PC.
    pub fn guide_files_label(&self) -> String {
        if self.files == self.base() { self.dir.to_string() } else { instructions::FILES_FOLDER.to_string() }
    }

    /// Fills, once, the version, branch and commit a checklist comes from; returns true if it changed.
    pub(super) fn fill_origin(&self, c: &mut Checklist) -> bool {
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
}
