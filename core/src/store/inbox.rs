//! `AI_TODO.md`, the list of what waits for the assistants, in each of its versions.
//!
//! A new version of the list is a new line of `INBOXES` and what it adds, written under `level >= N`:
//! the older versions stay available and keep writing what they wrote.

use super::*;

/// One version of the list, with where it comes from.
pub struct Inbox {
    pub id: &'static str,
    /// Version of TuringCheck, branch and commit that brought it.
    pub version: &'static str,
    pub branch: &'static str,
    pub commit: &'static str,
}

/// Every version of the list, the oldest first; the last one is used by default. Their names and descriptions are in the interface.
pub const INBOXES: [Inbox; 7] = [
    Inbox { id: "essential", version: "0.1.0", branch: "local-history", commit: "83b0e3f" },
    Inbox { id: "sorted", version: "0.2.0", branch: "local-history", commit: "23bb225" },
    Inbox { id: "sections", version: "0.4.0", branch: "local-history", commit: "069eaf8" },
    Inbox { id: "journal", version: "0.6.0", branch: "local-history", commit: "9d793f9" },
    Inbox { id: "zones", version: "0.7.0", branch: "local-history", commit: "0ca5ca8" },
    Inbox { id: "labels", version: "0.11.0", branch: "main", commit: "ee1dc8c" },
    Inbox { id: "complete", version: "0.11.2", branch: "dev", commit: "4166b83" },
];

/// Returns the level (1 for the oldest) of a version of the list; an unknown name, such as `latest`, gives the newest.
pub fn inbox_level(id: &str) -> usize {
    INBOXES.iter().position(|b| b.id == id).map(|p| p + 1).unwrap_or(INBOXES.len())
}

/// Returns true for the name of a version of the list, or `latest`.
pub fn is_inbox(id: &str) -> bool {
    id == "latest" || INBOXES.iter().any(|b| b.id == id)
}

/// Estimates the tokens a text costs to the recent Claude models: about three characters each. Only the API of Claude gives the exact number.
pub fn tokens(text: &str) -> usize {
    text.chars().count().div_ceil(3)
}

/// What a list is written from.
struct Source<'a> {
    dir: &'a str,
    files: String,
    lists: Vec<Checklist>,
    journal: Vec<JournalEntry>,
    zones: Vec<String>,
    /// Says in a few words what a `#` mention points at.
    find: &'a dyn Fn(&str) -> Option<String>,
    /// Longest text written in full.
    cut: usize,
}

/// Puts a text on one line and cuts it past `max` characters, saying so.
fn short(text: &str, max: usize) -> String {
    let line = text.trim().replace('\r', "").replace('\n', " / ");
    if line.chars().count() <= max {
        return line;
    }
    format!("{}… (cut: the rest is in the file)", line.chars().take(max).collect::<String>().trim_end())
}

/// Returns the identifiers mentioned with `#` in a text, each one once.
fn mentions(text: &str, out: &mut Vec<String>) {
    for part in text.split('#').skip(1) {
        let id: String = part.chars().take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect();
        if (6..=24).contains(&id.len()) && !out.contains(&id) {
            out.push(id);
        }
    }
}

/// Returns why a line waits for the AI and the place of the first note it has not answered, or nothing when it does not wait.
fn waiting(it: &Item, double: bool) -> Option<(&'static str, usize)> {
    // Only what the user said since the last answer of the AI.
    let from = it.notes.iter().rposition(|n| n.author == "ai").map(|p| p + 1).unwrap_or(0);
    let why = match it.status {
        Status::Failed if double && it.rework > 0 => "rework asked by the user",
        Status::Failed => "problem reported by the user",
        Status::Todo if double => "to do, then set `review`",
        Status::Todo if from < it.notes.len() => "not tested yet, but the user left a remark",
        Status::Passed if double => "confirmed by the user, waiting for your `review`",
        _ => return None,
    };
    Some((why, from))
}

/// Returns the place of a line in its checklist: the severity decides; without one, the quick labels do (since the list `labels`).
fn rank(it: &Item, level: usize) -> u8 {
    let tag = |name: &str| level >= 6 && it.tags.iter().any(|t| t.eq_ignore_ascii_case(name));
    match it.severity.as_str() {
        _ if level < 2 => 0,
        "blocking" => 0,
        "annoying" => 1,
        "cosmetic" => 3,
        _ if tag("critical") => 0,
        _ if tag("cosmetic") => 3,
        _ => 2,
    }
}

/// Writes one line that waits for the AI.
fn line_text(src: &Source, it: &Item, double: bool, why: &str, from: usize, level: usize) -> String {
    let mut block = format!("\n- `{}` — {} — **{}**", it.id, it.text.replace('\n', " "), why);
    if level >= 2 && !it.severity.is_empty() {
        block.push_str(&format!(" — severity: **{}**", it.severity));
    }
    if level >= 2 && !it.tags.is_empty() {
        block.push_str(&format!(" — tags: {}", it.tags.join(", ")));
    }
    if level >= 3 && !it.section.is_empty() {
        block.push_str(&format!(" — section: {}", it.section));
    }
    if double {
        block.push_str(&format!(" (round {})", it.rework + 1));
    }
    block.push('\n');
    let mut seen = Vec::new();
    if level >= 7 {
        let answer = from.checked_sub(1).map(|p| it.notes[p].text.as_str()).unwrap_or("");
        for (name, text) in [("steps", it.steps.as_str()), ("expected", it.expected.as_str()), ("your last answer", answer)] {
            if !text.trim().is_empty() {
                block.push_str(&format!("  - {name}: {}\n", short(text, src.cut)));
            }
        }
        mentions(&it.text, &mut seen);
    }
    for n in &it.notes[from..] {
        let tags = if level < 6 || n.tags.is_empty() { String::new() } else { format!(" (tags: {})", n.tags.join(", ")) };
        if !n.text.is_empty() {
            block.push_str(&format!("  - note{}: {}\n", tags, n.text.replace('\n', " / ")));
        }
        for a in n.attachments.iter().filter(|a| a.kept) {
            block.push_str(&format!("  - {}: `{}/{}`\n", a.kind, src.files, a.file));
        }
        mentions(&n.text, &mut seen);
    }
    if level >= 7 {
        seen.iter().filter_map(|id| Some((id, (src.find)(id)?))).for_each(|(id, text)| block.push_str(&format!("  - `#{id}` is: {text}\n")));
    }
    block
}

/// Writes the part of the journal: what the user did not understand, and the ideas he wrote that nobody answered yet.
fn journal_text(src: &Source, level: usize) -> String {
    let unclear: Vec<&JournalEntry> = src.journal.iter().filter(|e| e.unclear).collect();
    let ideas: Vec<&JournalEntry> = src.journal.iter().filter(|e| e.kind == "idea" && e.author == "user" && e.state == "open" && !e.replies.iter().any(|r| r.author == "ai")).collect();
    if unclear.is_empty() && ideas.is_empty() {
        return String::new();
    }
    let mut out = format!("\n## Journal\n\nFile: `{}/journal/journal.jsonl` (use the journal tool or command to answer, never edit by hand).\n", src.dir);
    // The text itself, when the title alone was shown.
    let full = |e: &JournalEntry| if level >= 7 && !e.title.is_empty() && !e.text.trim().is_empty() { format!("  - text: {}\n", short(&e.text, src.cut)) } else { String::new() };
    for e in &unclear {
        let last = e.replies.iter().rev().find(|r| r.author == "user").map(|r| format!(" — user: {}", r.text.replace('\n', " "))).unwrap_or_default();
        out.push_str(&format!("\n- `{}` — note \"{}\" — **the user did not understand it: explain it again in simpler words (reply)**{}\n{}", e.id, e.title, last, full(e)));
    }
    for e in &ideas {
        let name = if e.title.is_empty() { &e.text } else { &e.title };
        out.push_str(&format!("\n- `{}` — idea of the user: {} — **give your opinion in a reply**\n{}", e.id, name, full(e)));
    }
    out
}

/// Writes the whole list as the version `level` does.
fn list_text(src: &Source, level: usize) -> String {
    let mut out = String::from("# TuringCheck — lines waiting for the AI\n\nGenerated by TuringCheck: do not edit. Read this file first; open a checklist file only to change a line.\n");
    if level >= 2 {
        out.push_str("In each checklist the most serious problems come first.\n");
    }
    let mut empty = true;
    for c in &src.lists {
        let double = c.mode == "double";
        let mut rows: Vec<(u8, String)> = c.items.iter().filter_map(|it| waiting(it, double).map(|(why, from)| (rank(it, level), line_text(src, it, double, why, from, level)))).collect();
        if rows.is_empty() {
            continue;
        }
        empty = false;
        rows.sort_by_key(|r| r.0);
        let kind = if double { "double validation" } else { "simple" };
        let origin = if level >= 2 { origin_text(&c.version, &c.branch, &c.commit) } else { String::new() };
        out.push_str(&format!("\n## {} ({})\n\nFile: `{}/checklists/{}.json`{}\n", c.title, kind, src.dir, c.id, origin));
        if level >= 6 && !c.tags.is_empty() {
            out.push_str(&format!("Tags: {}\n", c.tags.join(", ")));
        }
        if level >= 7 && !c.context.trim().is_empty() {
            out.push_str(&format!("Context: {}\n", short(&c.context, src.cut)));
        }
        rows.iter().for_each(|r| out.push_str(&r.1));
    }
    if level >= 4 {
        let journal = journal_text(src, level);
        empty &= journal.is_empty();
        out.push_str(&journal);
    }
    if empty {
        out.push_str("\nNothing is waiting for you.\n");
    }
    if level >= 5 && !src.zones.is_empty() {
        out.push_str(&format!("\n## Zones already used\n\nReuse one of these for the `zone` of a new line when it fits: {}.\n", src.zones.join(", ")));
    }
    out
}

/// An invented project with five lines and two journal entries, to compare the versions when nothing waits in the real one.
fn example() -> (Vec<Checklist>, Vec<JournalEntry>) {
    let line = |n: usize, more: Value| {
        let mut v = json!({
            "id": format!("example{n:05}"), "text": "The export keeps the accents of the names", "status": "failed", "section": "Export", "tags": ["bug"],
            "steps": "1. Open the list of clients. 2. Click Export and choose CSV. 3. Open the file with a spreadsheet and look at the names that carry an accent.",
            "expected": "Every accent is readable, and the file has one row for each client.",
            "notes": [
                { "id": "a", "author": "ai", "text": "The file is now written in UTF-8 with its mark, so that a spreadsheet recognises it. Checked with 40 names." },
                { "id": "b", "author": "user", "text": "Still wrong with the first column, the other ones are fine. See the picture.", "attachments": [{ "kind": "image", "file": "attachments/example.png", "kept": true }] }
            ]
        });
        more.as_object().into_iter().flatten().for_each(|(k, x)| v[k.as_str()] = x.clone());
        v
    };
    let lists = json!([{
        "id": "example", "title": "Version 1.0: export", "mode": "simple", "version": "1.0.0", "branch": "main", "commit": "abc1234", "tags": ["to-test"],
        "context": "The export of the clients was written again: new format, choice of the columns, and a message when it ends.",
        "items": [line(1, json!({ "severity": "blocking" })), line(2, json!({})), line(3, json!({ "severity": "cosmetic" })), line(4, json!({ "tags": [] })), line(5, json!({ "severity": "annoying" }))]
    }]);
    let journal = json!([
        { "id": "examplej1", "kind": "idea", "author": "user", "state": "open", "title": "Export by e-mail", "text": "The file could be sent by e-mail at the end of the month, to the people chosen in the settings, with a short summary of what changed." },
        { "id": "examplej2", "kind": "note", "author": "ai", "unclear": true, "title": "Limit of the export", "text": "Above 50 000 rows the export is split in several files, because the spreadsheet refuses larger ones." }
    ]);
    (serde_json::from_value(lists).unwrap_or_default(), serde_json::from_value(journal).unwrap_or_default())
}

impl Project {
    /// Says in a few words what a `#` mention points at: a line, an archived line or a journal entry.
    fn mention_text(&self, id: &str, lists: &[Checklist], journal: &[JournalEntry]) -> Option<String> {
        let max = 200;
        if let Some((c, it)) = lists.iter().find_map(|c| c.items.iter().find(|i| i.id == id).map(|i| (c, i))) {
            return Some(format!("line \"{}\" of the checklist \"{}\"", short(&it.text, max), c.title));
        }
        if let Some(e) = journal.iter().find(|e| e.id == id) {
            let title = if e.title.is_empty() { String::new() } else { format!("\"{}\": ", e.title) };
            return Some(format!("journal entry {title}{}", short(&e.text, max)));
        }
        self.archive().into_iter().find(|e| e.item.id == id).map(|e| format!("archived line \"{}\"", short(&e.item.text, max)))
    }

    /// Gives what the list of this project is written from to `use_it`.
    fn with_source<T>(&self, use_it: impl FnOnce(&Source) -> T) -> T {
        let (lists, journal) = (self.load_checklists().0, self.journal());
        let find = |id: &str| self.mention_text(id, &lists, &journal);
        let zones = self.zones().iter().filter_map(|z| z["zone"].as_str().filter(|s| !s.is_empty()).map(|s| format!("`{s}`"))).collect();
        use_it(&Source { dir: self.dir, files: self.files_label(), lists: lists.clone(), journal: journal.clone(), zones, find: &find, cut: self.inbox_cut })
    }

    /// Writes `AI_TODO.md`: the short list of what waits for the AI, so it never has to read every checklist.
    pub fn write_inbox(&self) -> Res<()> {
        let out = self.with_source(|src| list_text(src, self.inbox));
        let path = self.base().join("AI_TODO.md");
        if fs::read_to_string(&path).map(|old| old == out).unwrap_or(false) {
            return Ok(());
        }
        io("init", write_atomic(&path, out.as_bytes()))
    }

    /// Describes every version of the list, the newest first, with the estimated tokens of each: now, and for the invented example.
    pub fn inbox_versions(&self) -> Value {
        let (lists, journal) = example();
        let sample = Source { dir: self.dir, files: self.files_label(), lists, journal, zones: vec!["`export`".into(), "`settings`".into()], find: &|_| None, cut: self.inbox_cut };
        self.with_source(|src| {
            // What the AI pays on top when it must open the checklists of the waiting lines.
            let open: usize = src.lists.iter().filter(|c| c.items.iter().any(|it| waiting(it, c.mode == "double").is_some())).map(|c| tokens(&serde_json::to_string_pretty(c).unwrap_or_default())).sum();
            let all: Vec<Value> = INBOXES.iter().enumerate().rev().map(|(i, b)| json!({
                "id": b.id, "version": b.version, "branch": b.branch, "commit": b.commit,
                "now": tokens(&list_text(src, i + 1)), "example": tokens(&list_text(&sample, i + 1)),
            })).collect();
            json!({ "all": all, "used": INBOXES[self.inbox - 1].id, "open": open })
        })
    }
}
