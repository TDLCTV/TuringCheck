//! Data stored in a project: checklists, lines, notes, embedded files and archive entries.
//! Every field has a default, so a file written by hand or by an AI can stay minimal.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// State of a checklist line.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Not tested yet.
    #[default]
    Todo,
    /// Validated by the user.
    Passed,
    /// The user found a problem: the AI must read the notes.
    Failed,
    /// The AI read the notes and considers the test finished.
    #[serde(alias = "ai_done", alias = "done")]
    Resolved,
    /// Double validation only: the AI says the work is done and waits for the user to confirm.
    #[serde(alias = "to_review", alias = "ai_ok")]
    Review,
    /// Any other word found in a file; treated as `Todo`.
    #[serde(other)]
    Unknown,
}

/// A file embedded in a note (screenshot, quotation or any file).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Attachment {
    /// Path relative to the `.turingcheck` folder.
    pub file: String,
    pub name: String,
    /// `image`, `quote` or `file`.
    pub kind: String,
    pub size: u64,
    /// False once the file was removed by the cleaning rules.
    #[serde(default = "yes")]
    pub kept: bool,
    /// Labels chosen by the user or by an AI.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// Default value `true` for serde.
fn yes() -> bool {
    true
}

/// Default author of a note found in a file.
fn default_author() -> String {
    "user".into()
}

/// A note written on a line, with its embedded files.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Note {
    /// Fields written by a newer version of TuringCheck: kept as they are, so an older program never erases them.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    pub id: String,
    /// `user` or `ai`.
    #[serde(default = "default_author")]
    pub author: String,
    pub created: String,
    pub text: String,
    pub attachments: Vec<Attachment>,
    /// Labels chosen by the user or by an AI.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// One line of a checklist: a single thing to verify.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Item {
    /// Fields written by a newer version of TuringCheck: kept as they are, so an older program never erases them.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    pub id: String,
    pub text: String,
    /// `ai` when an AI wrote the line; empty for the user.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub author: String,
    /// How to run the test.
    pub steps: String,
    /// What must be observed.
    pub expected: String,
    pub status: Status,
    pub created: String,
    pub updated: String,
    /// Double validation: true once the user confirmed the line.
    pub human_ok: bool,
    /// Double validation: how many times the user asked to rework the line.
    pub rework: u32,
    /// How many times the AI sent the line back to the user for a new test.
    pub retest: u32,
    /// How serious a reported problem is: empty, `blocking`, `annoying` or `cosmetic`.
    pub severity: String,
    /// Free labels chosen by the user.
    pub tags: Vec<String>,
    /// Message the AI wants the user to read on this line; the line stays highlighted until the user confirms (empty: none).
    pub highlight: String,
    /// True once the user confirmed reading the highlight; the message stays on the line, also in the archive.
    pub highlight_read: bool,
    /// True when the highlight is important (drawn in red).
    pub highlight_important: bool,
    /// True for a line written by the AI that the user has not looked at yet.
    pub unseen: bool,
    /// Git module: short commit the project was on when the user last validated the line or reported a problem (empty: unknown).
    pub tested_commit: String,
    /// Git module: branch of that same moment.
    pub tested_branch: String,
    /// The part of the product the line tests, in one or two words (`settings`, `capture`…).
    pub zone: String,
    /// Fact given to the AI when it assesses the fragile zones: how many times the user reported a problem on this line.
    pub fails: u32,
    /// Name of the group the line is shown under in its checklist (empty: no group).
    pub section: String,
    pub notes: Vec<Note>,
}

/// Default origin of a checklist file that does not say who wrote it.
fn default_source() -> String {
    "ai".into()
}

/// Default kind of a checklist.
fn default_mode() -> String {
    "simple".into()
}

/// A section of a checklist: its place comes from its place in the list, and a pinned one is kept when it is empty.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Section {
    /// Fields written by a newer version of TuringCheck: kept as they are, so an older program never erases them.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    pub name: String,
    pub pinned: bool,
    /// Labels chosen by the user or by an AI.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// A checklist: one JSON file in `.turingcheck/checklists/`.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Checklist {
    /// Fields written by a newer version of TuringCheck: kept as they are, so an older program never erases them.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    /// Always the file name without `.json`.
    pub id: String,
    pub title: String,
    /// Free text: version, update or feature concerned.
    pub context: String,
    pub created: String,
    /// `ai` or `user`.
    #[serde(default = "default_source")]
    pub source: String,
    /// `simple` (one validation), `double` (the AI and the user must both validate a line) or `ideas` (the user approves
    /// or declines each line; an approved one waits for the AI, which builds it then closes it). `bugs` works like
    /// `double`, `questions` like `ideas`; `release` keeps its validated lines; `personal` holds the tasks of the user;
    /// `discussion` holds subjects to talk about, which are never validated.
    #[serde(default = "default_mode")]
    pub mode: String,
    /// Where the checklist comes from: version, git branch and short commit at creation.
    pub version: String,
    pub branch: String,
    pub commit: String,
    /// True once TuringCheck looked for the origin (it is only filled once).
    pub origin_done: bool,
    /// A pinned checklist is kept when its last line is archived, so the user can keep feeding it.
    pub pinned: bool,
    /// Place chosen by the user among the checklists (0: not placed, shown first by date).
    pub order: i64,
    /// Category the checklist is shown in: a name, `none`, `@branch` or `@commit`; empty when TuringCheck decides (`groups.rs`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub category: String,
    /// Labels chosen by the user or by an AI.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Sections the user placed or pinned, in display order; the other ones follow, in the order of their lines.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<Section>,
    pub items: Vec<Item>,
}

impl Checklist {
    /// Returns the names of the sections to show, in order: the placed ones that are pinned or used, then the others.
    pub fn section_names(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let used = |name: &str| self.items.iter().any(|i| i.section == name);
        let placed = self.sections.iter().filter(|s| s.pinned || used(&s.name)).map(|s| &s.name);
        for name in placed.chain(self.items.iter().map(|i| &i.section)) {
            if !name.is_empty() && !out.contains(name) {
                out.push(name.clone());
            }
        }
        out
    }

    /// Returns true when a section is kept even without any line.
    pub fn is_section_pinned(&self, name: &str) -> bool {
        self.sections.iter().any(|s| s.pinned && s.name == name)
    }

    /// Gives the sections this order, keeping their pins, and puts the lines in the same order.
    pub fn place_sections(&mut self, names: &[String]) {
        let old = std::mem::take(&mut self.sections);
        self.sections = names.iter().map(|n| old.iter().find(|s| s.name == *n).cloned().unwrap_or_else(|| Section { name: n.clone(), ..Section::default() })).collect();
        self.items.sort_by_key(|i| names.iter().position(|n| *n == i.section).map(|p| p + 1).unwrap_or(0));
    }
}

/// One entry of the project journal (`journal/journal.jsonl`): a note of the AI (advice, warning, limit, thing not
/// verified) or an idea, tied to the version and the commit of the moment so it can be found again later.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct JournalEntry {
    /// Fields written by a newer version of TuringCheck: kept as they are, so an older program never erases them.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    pub id: String,
    /// `note` or `idea`.
    pub kind: String,
    /// `ai` or `user`.
    pub author: String,
    pub created: String,
    pub updated: String,
    pub title: String,
    pub text: String,
    /// When and how the entry matters: what must be true for it to apply, what would make it obsolete.
    pub relevance: String,
    /// `info`, `important` or `critical`.
    pub importance: String,
    pub version: String,
    pub branch: String,
    pub commit: String,
    /// Checklist and line the entry is about, when there is one.
    pub checklist: String,
    pub item: String,
    /// True once the user confirmed reading it.
    pub read: bool,
    /// True when the user said the entry is not clear: the AI must explain it again.
    pub unclear: bool,
    /// Idea: `open`, `kept` (became a checklist line) or `dropped`. Note: `open` or `obsolete`.
    pub state: String,
    /// Labels chosen by the user or by an AI.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Later exchanges about the entry.
    pub replies: Vec<Note>,
}

/// A line moved out of its checklist, kept in `archive/archive.jsonl`.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct ArchiveEntry {
    /// Fields written by a newer version of TuringCheck: kept as they are, so an older program never erases them.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    pub id: String,
    pub archived_at: String,
    /// `user_validated`, `ai_resolved`, `double_validated`, `ignored`, `abandoned` or `discussed`.
    pub reason: String,
    pub checklist_id: String,
    pub checklist_title: String,
    /// Category its checklist was shown in, as chosen by `groups.rs`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub category: String,
    pub version: String,
    pub branch: String,
    pub commit: String,
    pub item: Item,
    /// True while the embedded files still exist in `archive/files/<id>/`.
    pub files_kept: bool,
    pub files_bytes: u64,
}

/// Something to embed in a note.
#[derive(Clone, Debug)]
pub enum ClipContent {
    /// Raw picture (screenshot), 8-bit RGBA.
    Image { width: usize, height: usize, rgba: Vec<u8> },
    /// A picture already encoded as PNG (capture or annotated picture).
    Png(Vec<u8>),
    /// Copied text, stored as a quotation file.
    Text(String),
    /// Files copied in the file explorer or dropped on the window.
    Files(Vec<PathBuf>),
}
