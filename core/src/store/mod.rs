//! Reads and writes the `.turingcheck` folder of a project.
//! Every change reloads the file from disk first, so edits made by an AI in the meantime are never overwritten.

mod archive;
mod checklists;
mod folders;
pub mod groups;
mod inbox;
mod items;
mod journal;
mod notes;
mod reports;
mod transfer;
mod zones;

pub use inbox::{is_inbox, tokens, InboxOptions};
pub use transfer::{Route, Sent};
use crate::clip::encode_png;
use crate::instructions;
use crate::model::{ArchiveEntry, Attachment, Checklist, ClipContent, Item, Note, Status, JournalEntry};
use crate::settings::Settings;
use crate::links::{dir_size, is_child_dir, is_link, is_real_dir, is_real_file, link_below, unlink};
use crate::util::{detect_version, git_head, is_safe_id, iso_secs, new_id, now_iso, now_secs, now_stamp, one_line, safe_file_name, slugify, today, write_atomic};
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

/// The kinds of checklist: one validation, validation by the AI and the user, ideas the user approves or declines, bugs
/// to fix, questions of the AI, checks made again before each release, tasks only the user can do, and discussions.
pub const MODES: [&str; 8] = ["simple", "double", "ideas", "bugs", "questions", "release", "personal", "discussion"];

/// Returns true for a kind whose lines are validated by the AI, then by the user.
pub fn is_double(mode: &str) -> bool {
    matches!(mode, "double" | "bugs")
}

/// Returns true for a kind whose lines are answered by the user (idea approved, question answered), then handled and closed by the AI.
pub fn is_answer(mode: &str) -> bool {
    matches!(mode, "ideas" | "questions")
}

/// Counts the lines waiting for the user: to test, to test again, to confirm, or to decide (ideas). A discussion waits for nothing.
pub fn waiting<'a>(lists: impl IntoIterator<Item = &'a Checklist>) -> usize {
    lists
        .into_iter()
        .filter(|c| c.mode != "discussion")
        .map(|c| {
            let double = is_double(&c.mode);
            c.items.iter().filter(|i| (i.status == Status::Todo && !double) || (i.status == Status::Review && !i.human_ok)).count()
        })
        .sum()
}

/// Counts the lines waiting for the AI in the eyes of the user: the problems reported, the ideas approved, the questions answered and the messages of a discussion.
pub fn for_ai(lists: &[Checklist]) -> usize {
    lists.iter().map(|c| c.items.iter().filter(|i| if c.mode == "discussion" { groups::talk_waits(i) } else { i.status == Status::Failed || (is_answer(&c.mode) && i.status == Status::Passed) }).count()).sum()
}

/// Longest title of a checklist, and longest name of a version, a branch or a commit.
const MAX_TITLE: usize = 300;
const MAX_ORIGIN: usize = 120;

/// Returns a title made regular: one line, 300 characters at most.
fn clean_title(title: &str) -> String {
    one_line(title, MAX_TITLE)
}

/// Returns a version, a branch or a commit as one short word that cannot close the quotes it is written in.
fn origin_word(text: &str) -> String {
    one_line(text, MAX_ORIGIN).replace('`', "'")
}

/// Returns " Version x · branch y · commit z" for the parts that are known, or an empty text.
fn origin_text(version: &str, branch: &str, commit: &str) -> String {
    let parts: Vec<String> = [("version", version), ("branch", branch), ("commit", commit)]
        .iter()
        .map(|p| (p.0, origin_word(p.1)))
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
    /// The validations of finished work are shown aside, and count with the lines waiting for the user.
    pub aside: bool,
    pub count_aside: bool,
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
    let double = is_double(&c.mode);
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
            if item.id.is_empty() {
                item.author = "ai".into();
            }
            item.id = new_id();
            changed = true;
        }
        seen.push(item.id.clone());
        if item.status == Status::Unknown || (c.mode == "discussion" && item.status != Status::Todo) {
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

/// Moves a real folder, copying its real files when a simple rename is not possible; a link is refused, never followed.
fn move_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    if !is_real_dir(from) || is_link(to) {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "not a real folder"));
    }
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)?.flatten() {
        if is_real_file(&entry.path()) {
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
/// A link met on the way is removed as a link: what it points at is never moved, read or deleted.
pub(crate) fn move_into(from: &Path, to: &Path) -> std::io::Result<()> {
    if is_link(from) {
        return unlink(from);
    }
    if is_link(to) {
        unlink(to)?;
    }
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

/// Resolves a path relative to the data folder and refuses anything that leaves it: by its text (`..`, a full path),
/// or through a link placed below the data folder.
pub(crate) fn resolve_inside(base: &Path, relative: &str) -> Res<PathBuf> {
    let rel = Path::new(relative);
    let plain = rel.components().all(|c| matches!(c, std::path::Component::Normal(_)));
    if relative.is_empty() || !plain || relative.contains(':') || relative.chars().any(char::is_control) || relative.split(['/', '\\']).any(|p| !crate::util::is_plain_name(p)) {
        return err("bad_path", "Invalid file path");
    }
    let path = base.join(rel);
    if link_below(base, &path) {
        return err("bad_path", "Invalid file path: a link is never followed");
    }
    Ok(path)
}

/// Resolves the path of an embedded file: inside `attachments/` or `archive/files/` only, and never through a link.
pub(crate) fn resolve_file(base: &Path, relative: &str) -> Res<PathBuf> {
    let parts: Vec<&str> = relative.split('/').collect();
    let ours = (parts.len() >= 2 && parts[0] == "attachments") || (parts.len() >= 3 && parts[0] == "archive" && parts[1] == "files");
    if !ours {
        return err("bad_path", "Invalid file path");
    }
    resolve_inside(base, relative)
}
