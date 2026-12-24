//! Reads and writes the `.turingcheck` folder of a project.
//! Every change reloads the file from disk first, so edits made by an AI in the meantime are never overwritten.

mod archive;
mod checklists;
mod folders;
mod inbox;
mod items;
mod journal;
mod notes;
mod reports;

pub use inbox::{is_inbox, tokens, InboxOptions};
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

/// Trims labels, removes empty and repeated ones, and keeps at most 12 labels of 300 characters.
pub fn clean_tags(tags: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in tags {
        let t: String = t.trim().trim_start_matches('#').chars().filter(|c| !c.is_control()).take(300).collect();
        if !t.is_empty() && !out.iter().any(|o| o.eq_ignore_ascii_case(&t)) && out.len() < 12 {
            out.push(t);
        }
    }
    out
}

/// The kinds of checklist: one validation, validation by the AI and the user, or ideas the user approves or declines.
pub const MODES: [&str; 3] = ["simple", "double", "ideas"];

/// Counts the lines waiting for the user: to test, to test again, to confirm, or to decide (ideas).
pub fn waiting(lists: &[Checklist]) -> usize {
    lists
        .iter()
        .map(|c| {
            let double = c.mode == "double";
            c.items.iter().filter(|i| (i.status == Status::Todo && !double) || (i.status == Status::Review && !i.human_ok)).count()
        })
        .sum()
}

/// Counts the lines waiting for the AI in the eyes of the user: the problems reported, and the ideas approved.
pub fn for_ai(lists: &[Checklist]) -> usize {
    lists.iter().map(|c| c.items.iter().filter(|i| i.status == Status::Failed || (c.mode == "ideas" && i.status == Status::Passed)).count()).sum()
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
    /// The guide written for the AI is the light one (two files, read only when needed).
    pub light_guide: bool,
    /// Version of `AI_TODO.md` written for this project, the choices of its custom list, and the longest text the other lists copy in full.
    pub inbox: String,
    pub inbox_custom: InboxOptions,
    pub inbox_cut: usize,
    /// The labels whose rule the assistants must follow.
    pub rules: Vec<crate::settings::TagDef>,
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
    if !MODES.contains(&c.mode.as_str()) {
        c.mode = "simple".into();
        changed = true;
    }
    let double = c.mode == "double";
    let mut tidy = |tags: &mut Vec<String>| {
        let clean = clean_tags(tags);
        changed |= clean != *tags;
        *tags = clean;
    };
    tidy(&mut c.tags);
    c.sections.iter_mut().for_each(|s| tidy(&mut s.tags));
    for note in c.items.iter_mut().flat_map(|i| i.notes.iter_mut()) {
        tidy(&mut note.tags);
        note.attachments.iter_mut().for_each(|a| tidy(&mut a.tags));
    }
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

/// Resolves a path relative to the data folder and refuses anything that leaves it.
pub(crate) fn resolve_inside(base: &Path, relative: &str) -> Res<PathBuf> {
    let rel = Path::new(relative);
    let plain = rel.components().all(|c| matches!(c, std::path::Component::Normal(_)));
    if relative.is_empty() || !plain || relative.contains(':') {
        return err("bad_path", "Invalid file path");
    }
    Ok(base.join(rel))
}
