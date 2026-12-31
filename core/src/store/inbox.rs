//! `AI_TODO.md`, the list of what waits for the assistants, in each of its versions.
//!
//! What a list can hold is cut into parts (`PARTS`), each with the version of the list that brought it. A version of the list
//! turns on every part known at its time; the custom list turns on what the user chose. A new version is a new line of
//! `INBOXES` and its new parts: the older versions stay available and keep writing what they wrote.

use super::*;
use crate::settings::TagDef;
use serde::Serialize;

/// One version of the list, with where it comes from.
pub struct Inbox {
    pub id: &'static str,
    /// Version of TuringCheck, branch and commit that brought it.
    pub version: &'static str,
    pub branch: &'static str,
    pub commit: &'static str,
}

/// Every version of the list, the oldest first; the last one is used by default. Their names and descriptions are in the interface.
pub const INBOXES: [Inbox; 8] = [
    Inbox { id: "essential", version: "0.1.0", branch: "local-history", commit: "83b0e3f" },
    Inbox { id: "sorted", version: "0.2.0", branch: "local-history", commit: "23bb225" },
    Inbox { id: "sections", version: "0.4.0", branch: "local-history", commit: "069eaf8" },
    Inbox { id: "journal", version: "0.6.0", branch: "local-history", commit: "9d793f9" },
    Inbox { id: "zones", version: "0.7.0", branch: "local-history", commit: "0ca5ca8" },
    Inbox { id: "labels", version: "0.11.0", branch: "main", commit: "ee1dc8c" },
    Inbox { id: "complete", version: "0.11.2", branch: "dev", commit: "4166b83" },
    Inbox { id: "rules", version: "0.11.4", branch: "dev", commit: "28e6b30" },
];

/// The list whose parts are chosen by the user.
pub const CUSTOM: Inbox = Inbox { id: "custom", version: "0.11.2", branch: "dev", commit: "02fcad5" };

/// Every part of a list: its name, its group in the interface, and the level of the first list that holds it (99: the custom one only).
pub const PARTS: [(&str, &str, usize); 37] = [
    ("generated", "guide", 1),
    ("read_first", "guide", 1),
    ("order_note", "guide", 2),
    ("why", "guide", 1),
    ("hidden", "guide", 99),
    ("problems", "lines", 1),
    ("reworks", "lines", 1),
    ("tasks", "lines", 1),
    ("remarks", "lines", 1),
    ("confirmed", "lines", 1),
    ("approved", "lines", 1),
    ("rules", "lines", 8),
    ("answers", "lines", 8),
    ("sort", "lines", 2),
    ("quick_rank", "lines", 6),
    ("severity", "details", 2),
    ("tags", "details", 2),
    ("section", "details", 3),
    ("round", "details", 1),
    ("steps", "details", 7),
    ("expected", "details", 7),
    ("answer", "details", 7),
    ("notes", "details", 1),
    ("note_tags", "details", 6),
    ("files", "details", 1),
    ("mentions", "details", 7),
    ("mode", "checklist", 1),
    ("list_file", "checklist", 1),
    ("origin", "checklist", 2),
    ("list_tags", "checklist", 6),
    ("context", "checklist", 7),
    ("unclear", "journal", 4),
    ("ideas", "journal", 4),
    ("journal_text", "journal", 7),
    ("journal_file", "journal", 4),
    ("zones", "journal", 5),
    ("journal_how", "journal", 4),
];

/// What a list holds: the parts turned off, and its limits in characters or lines.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct InboxOptions {
    /// Names of the parts turned off; a part unknown here is on.
    pub off: Vec<String>,
    /// Longest step, answer or context.
    pub cut: usize,
    /// Longest note of the user (0: never cut).
    pub note_cut: usize,
    /// Longest text shown for a `#` mention.
    pub mention_cut: usize,
    /// How many lines the list shows (0: all).
    pub max_lines: usize,
}

impl Default for InboxOptions {
    /// Gives a list that holds everything.
    fn default() -> Self {
        InboxOptions { off: Vec::new(), cut: 1200, note_cut: 0, mention_cut: 200, max_lines: 0 }
    }
}

impl InboxOptions {
    /// Reads the choices of the user; what is missing or wrong takes its default value.
    pub fn from_value(v: &Value) -> InboxOptions {
        let d = InboxOptions::default();
        let num = |key: &str, default: usize, min: f64| v.get(key).and_then(Value::as_f64).filter(|n| n.is_finite()).map(|n| n.round().clamp(min, 100_000.0) as usize).unwrap_or(default);
        let wanted: Vec<&str> = v.get("off").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        InboxOptions {
            off: PARTS.iter().filter(|p| wanted.contains(&p.0)).map(|p| p.0.to_string()).collect(),
            cut: num("cut", d.cut, 20.0),
            note_cut: num("note_cut", d.note_cut, 0.0),
            mention_cut: num("mention_cut", d.mention_cut, 20.0),
            max_lines: num("max_lines", d.max_lines, 0.0),
        }
    }

    /// Gives what a version of the list holds.
    fn of_level(level: usize, cut: usize) -> InboxOptions {
        let off = PARTS.iter().filter(|p| p.2 > level && p.2 <= INBOXES.len()).map(|p| p.0.to_string()).collect();
        InboxOptions { off, cut, ..InboxOptions::default() }
    }

    /// Returns true when a part is on.
    fn on(&self, part: &str) -> bool {
        !self.off.iter().any(|p| p == part)
    }

    /// Returns the same choices with one part on or off.
    fn with(&self, part: &str, on: bool) -> InboxOptions {
        let mut out = self.clone();
        out.off.retain(|p| p != part);
        if !on {
            out.off.push(part.to_string());
        }
        out
    }
}

/// Returns the level (1 for the oldest) of a version of the list; an unknown name, such as `latest`, gives the newest.
pub fn inbox_level(id: &str) -> usize {
    INBOXES.iter().position(|b| b.id == id).map(|p| p + 1).unwrap_or(INBOXES.len())
}

/// Returns true for the name of a version of the list, `custom` or `latest`.
pub fn is_inbox(id: &str) -> bool {
    id == "latest" || id == CUSTOM.id || INBOXES.iter().any(|b| b.id == id)
}

/// Estimates the tokens a text costs to the recent Claude models: about three characters each. Only the API of Claude gives the exact number.
pub fn tokens(text: &str) -> usize {
    text.chars().count().div_ceil(3)
}

/// What a list is written from.
struct Source<'a> {
    dir: &'a str,
    files: String,
    /// Folder of the embedded files, to check the paths read from the checklists.
    root: &'a Path,
    lists: Vec<Checklist>,
    journal: Vec<JournalEntry>,
    zones: Vec<String>,
    rules: &'a [TagDef],
    /// Says in a few words what a `#` mention points at.
    find: &'a dyn Fn(&str, usize) -> Option<String>,
}

/// Puts a text on one line, its line breaks shown as ` / `.
fn flat(text: &str) -> String {
    text.trim().replace('\r', "").replace('\n', " / ")
}

/// Puts a text on one line and cuts it past `max` characters, saying so.
fn short(text: &str, max: usize) -> String {
    let line = flat(text);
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

/// Returns the part that shows a line, why it waits for the AI and the place of the first note not answered; nothing when it does not wait.
fn waiting(it: &Item, mode: &str) -> Option<(&'static str, &'static str, usize)> {
    let double = is_double(mode);
    // Only what the user said since the last answer of the AI.
    let from = it.notes.iter().rposition(|n| n.author == "ai").map(|p| p + 1).unwrap_or(0);
    if mode == "discussion" {
        return groups::talk_waits(it).then_some(("remarks", "discussion, the user spoke last: give your opinion or your answer in a note; nothing to build, never close it", from));
    }
    let (part, why) = match it.status {
        Status::Passed if mode == "ideas" => ("approved", "idea approved by the user: build it, add the lines that test it (`follows`), then close this line"),
        Status::Passed if mode == "questions" => ("approved", "question answered by the user: read the answer in the notes, use it, then close this line"),
        Status::Failed if double && it.rework > 0 => ("reworks", "rework asked by the user"),
        Status::Failed if mode == "personal" => ("problems", "task only the user can do, and they are blocked: help them in a note, then close this line only if nothing is left to do"),
        Status::Failed => ("problems", "problem reported by the user"),
        Status::Todo if mode == "bugs" => ("tasks", "bug to fix: reproduce it, find the cause, fix it, then set `review`"),
        Status::Todo if double => ("tasks", "to do, then set `review`"),
        // A task of the user does not wait for the AI, even with a remark.
        Status::Todo if mode == "personal" => return None,
        Status::Todo if from < it.notes.len() => ("remarks", "not tested yet, but the user left a remark"),
        Status::Passed if double => ("confirmed", "confirmed by the user, waiting for your `review`"),
        // The mark "read by the user" is written by the program: it asks for nothing.
        Status::Review if double && it.notes[from..].iter().any(|n| !n.text.starts_with('\u{2714}')) => ("answers", "waiting for the confirmation of the user, who wrote since: answer in a note, and leave the status as it is"),
        _ => return None,
    };
    Some((part, why, from))
}

/// Returns the rules that apply to something, from its labels. The first one wins when two disagree: the labels come from the outside in.
fn rules_for<'a>(rules: &'a [TagDef], tags: &[&[String]]) -> Vec<&'a TagDef> {
    let mut out: Vec<&TagDef> = Vec::new();
    for tag in tags.iter().flat_map(|t| t.iter()) {
        if let Some(rule) = rules.iter().find(|r| r.name.to_lowercase() == tag.to_lowercase()) {
            if !out.iter().any(|r| r.name == rule.name) {
                out.push(rule);
            }
        }
    }
    out
}

/// Returns the rules of a line: the labels of its checklist come first and count for every line, then its section, itself, its notes and their files.
fn line_rules<'a>(rules: &'a [TagDef], c: &Checklist, it: &Item) -> Vec<&'a TagDef> {
    let mut tags: Vec<&[String]> = vec![&c.tags];
    tags.extend(c.sections.iter().filter(|s| !it.section.is_empty() && s.name == it.section).map(|s| s.tags.as_slice()));
    tags.push(&it.tags);
    for n in &it.notes {
        tags.push(&n.tags);
        tags.extend(n.attachments.iter().map(|a| a.tags.as_slice()));
    }
    rules_for(rules, &tags)
}

/// Writes the names of the rules that apply to something.
fn rule_names(rules: &[&TagDef]) -> String {
    rules.iter().map(|r| format!("`{}`", r.name)).collect::<Vec<_>>().join(", ")
}

/// Returns the place of a line in its checklist: the severity decides; without one, the quick labels do when that part is on.
fn rank(it: &Item, opt: &InboxOptions) -> u8 {
    let tag = |name: &str| opt.on("quick_rank") && it.tags.iter().any(|t| t.eq_ignore_ascii_case(name));
    match it.severity.as_str() {
        _ if !opt.on("sort") => 0,
        "blocking" => 0,
        "annoying" => 1,
        "cosmetic" => 3,
        _ if tag("critical") => 0,
        _ if tag("cosmetic") => 3,
        _ => 2,
    }
}

/// Writes one line that waits for the AI. Its identifier and its text are always there.
fn line_text(src: &Source, it: &Item, double: bool, why: &str, from: usize, opt: &InboxOptions) -> String {
    let mut block = format!("\n- `{}` — {}", it.id, it.text.replace(['\n', '\r'], " "));
    if opt.on("why") {
        block.push_str(&format!(" — **{why}**"));
    }
    if opt.on("severity") && !it.severity.is_empty() {
        block.push_str(&format!(" — severity: **{}**", it.severity));
    }
    if opt.on("tags") && !it.tags.is_empty() {
        block.push_str(&format!(" — tags: {}", it.tags.join(", ")));
    }
    if opt.on("section") && !it.section.is_empty() {
        block.push_str(&format!(" — section: {}", one_line(&it.section, 80)));
    }
    if double && opt.on("round") {
        block.push_str(&format!(" (round {})", it.rework + 1));
    }
    block.push('\n');
    let answer = from.checked_sub(1).map(|p| it.notes[p].text.as_str()).unwrap_or("");
    for (part, name, text) in [("steps", "steps", it.steps.as_str()), ("expected", "expected", it.expected.as_str()), ("answer", "your last answer", answer)] {
        if opt.on(part) && !text.trim().is_empty() {
            block.push_str(&format!("  - {name}: {}\n", short(text, opt.cut)));
        }
    }
    let mut seen = Vec::new();
    mentions(&it.text, &mut seen);
    for n in &it.notes[from..] {
        if opt.on("notes") && !n.text.is_empty() {
            let tags = if !opt.on("note_tags") || n.tags.is_empty() { String::new() } else { format!(" (tags: {})", n.tags.join(", ")) };
            let text = if opt.note_cut == 0 { flat(&n.text) } else { short(&n.text, opt.note_cut) };
            block.push_str(&format!("  - note{tags}: {text}\n"));
            mentions(&n.text, &mut seen);
        }
        if opt.on("files") {
            // A path that leaves the folders of the embedded files, or goes through a link, is never given to the AI.
            for a in n.attachments.iter().filter(|a| a.kept && resolve_file(src.root, &a.file).is_ok()) {
                let kind = if ["image", "quote"].contains(&a.kind.as_str()) { a.kind.as_str() } else { "file" };
                block.push_str(&format!("  - {kind}: `{}/{}`\n", src.files, one_line(&a.file, 400).replace('`', "'")));
            }
        }
    }
    if opt.on("mentions") {
        seen.iter().filter_map(|id| Some((id, (src.find)(id, opt.mention_cut)?))).for_each(|(id, text)| block.push_str(&format!("  - `#{id}` is: {text}\n")));
    }
    block
}

/// Returns the identifier of a journal entry as one word that cannot close the quotes it is written in.
fn entry_id(e: &JournalEntry) -> String {
    one_line(&e.id, 60).replace('`', "'")
}

/// Writes the part of the journal: what the user did not understand, the ideas he wrote that nobody answered yet, and the
/// entries whose label has a rule that asks for an answer. Counts in `hidden` what waits but is turned off.
fn journal_text(src: &Source, opt: &InboxOptions, hidden: &mut usize, used: &mut Vec<String>) -> String {
    let mut unclear: Vec<&JournalEntry> = src.journal.iter().filter(|e| e.unclear).collect();
    let mut ideas: Vec<&JournalEntry> = src.journal.iter().filter(|e| e.kind == "idea" && e.author == "user" && e.state == "open" && !e.replies.iter().any(|r| r.author == "ai")).collect();
    for (part, list) in [("unclear", &mut unclear), ("ideas", &mut ideas)] {
        if !opt.on(part) {
            *hidden += list.len();
            list.clear();
        }
    }
    let mut asked: Vec<(&JournalEntry, Vec<&TagDef>)> = Vec::new();
    for e in src.journal.iter().filter(|e| e.state != "obsolete" && e.replies.last().map_or(true, |r| r.author != "ai")) {
        let rules = rules_for(src.rules, &[&e.tags]);
        if rules.iter().any(|r| r.rule_ask) && !unclear.iter().chain(&ideas).any(|x| x.id == e.id) {
            asked.push((e, rules));
        }
    }
    if !opt.on("rules") {
        // An older list keeps writing what it wrote; the custom one says that something is hidden.
        *hidden += asked.len();
        asked.clear();
    }
    if unclear.is_empty() && ideas.is_empty() && asked.is_empty() {
        return String::new();
    }
    let mut out = String::from("\n## Journal\n");
    let how = "use the journal tool or command to answer, never edit by hand";
    match (opt.on("journal_file"), opt.on("journal_how")) {
        (true, true) => out.push_str(&format!("\nFile: `{}/journal/journal.jsonl` ({how}).\n", src.dir)),
        (true, false) => out.push_str(&format!("\nFile: `{}/journal/journal.jsonl`\n", src.dir)),
        (false, true) => out.push_str(&format!("\nTo answer: {how}.\n")),
        (false, false) => {}
    }
    // The text itself, when the title alone was shown.
    let full = |e: &JournalEntry| if opt.on("journal_text") && !e.title.is_empty() && !e.text.trim().is_empty() { format!("  - text: {}\n", short(&e.text, opt.cut)) } else { String::new() };
    for e in &unclear {
        let last = e.replies.iter().rev().find(|r| r.author == "user").map(|r| format!(" — user: {}", r.text.replace(['\n', '\r'], " "))).unwrap_or_default();
        out.push_str(&format!("\n- `{}` — note \"{}\" — **the user did not understand it: explain it again in simpler words (reply)**{}\n{}", entry_id(e), one_line(&e.title, 200), last, full(e)));
    }
    for e in &ideas {
        let name = if e.title.is_empty() { flat(&e.text) } else { one_line(&e.title, 200) };
        out.push_str(&format!("\n- `{}` — idea of the user: {} — **give your opinion in a reply**\n{}", entry_id(e), name, full(e)));
    }
    for (e, rules) in &asked {
        used.extend(rules.iter().map(|r| r.name.clone()));
        let name = short(if e.title.is_empty() { &e.text } else { &e.title }, opt.cut);
        let last = e.replies.last().map(|r| format!(" — user: {}", r.text.replace(['\n', '\r'], " "))).unwrap_or_default();
        out.push_str(&format!("\n- `{}` — journal entry \"{}\" — **follow the rule of its label in a reply**: {}{}\n{}", entry_id(e), name, rule_names(rules), last, full(e)));
    }
    out
}

/// Writes the whole list with the parts chosen. `notice` says at the end how much waits without being shown (custom list).
fn list_text(src: &Source, opt: &InboxOptions, notice: bool) -> String {
    let mut out = String::from("# TuringCheck — lines waiting for the AI\n");
    let intro: Vec<&str> = [("generated", "Generated by TuringCheck: do not edit."), ("read_first", "Read this file first; open a checklist file only to change a line.")].iter().filter(|p| opt.on(p.0)).map(|p| p.1).collect();
    if !intro.is_empty() {
        out.push_str(&format!("\n{}\n", intro.join(" ")));
    }
    if opt.on("order_note") {
        out.push_str(&format!("{}In each checklist the most serious problems come first.\n", if intro.is_empty() { "\n" } else { "" }));
    }
    let (mut shown, mut hidden) = (0, 0);
    // The rules are written above the lines that need them, once each.
    let head = std::mem::take(&mut out);
    let mut used: Vec<String> = Vec::new();
    for c in &src.lists {
        let double = is_double(&c.mode);
        let mut rows: Vec<(u8, String, Vec<&TagDef>)> = Vec::new();
        for it in &c.items {
            let rules = line_rules(src.rules, c, it);
            // A line that only waits because of a rule leaves the list as soon as an assistant wrote the last note.
            let asked = rules.iter().any(|r| r.rule_ask) && it.notes.last().map_or(true, |n| n.author != "ai");
            let by_rule = || asked.then(|| ("rules", "its label has a rule that asks for an answer: follow it in a note, and leave the status as it is", it.notes.iter().rposition(|n| n.author == "ai").map_or(0, |p| p + 1)));
            let Some((part, why, from)) = waiting(it, &c.mode).or_else(by_rule) else { continue };
            if !opt.on(part) {
                hidden += 1;
                continue;
            }
            let mut text = line_text(src, it, double, why, from, opt);
            let rules = if opt.on("rules") { rules } else { Vec::new() };
            if !rules.is_empty() {
                text.push_str(&format!("  - rules to follow: {}\n", rule_names(&rules)));
            }
            rows.push((rank(it, opt), text, rules));
        }
        rows.sort_by_key(|r| r.0);
        if opt.max_lines > 0 && shown + rows.len() > opt.max_lines {
            let kept = opt.max_lines - shown;
            hidden += rows.len() - kept;
            rows.truncate(kept);
        }
        if rows.is_empty() {
            continue;
        }
        shown += rows.len();
        out.push_str(&format!("\n## {}", clean_title(&c.title)));
        if opt.on("mode") {
            out.push_str(match c.mode.as_str() { "double" => " (double validation)", "ideas" => " (ideas: only the approved ones are listed)", "bugs" => " (bugs: double validation)", "questions" => " (questions: only the answered ones are listed)", "release" => " (checks before a release)", "personal" => " (tasks of the user)", "discussion" => " (discussion: talk, nothing to validate)", _ => " (simple)" });
        }
        out.push('\n');
        let origin = if opt.on("origin") { origin_text(&c.version, &c.branch, &c.commit) } else { String::new() };
        let file = if opt.on("list_file") { format!("File: `{}/checklists/{}.json`", src.dir, c.id) } else { String::new() };
        let mut head = Vec::new();
        if !file.is_empty() || !origin.is_empty() {
            head.push(format!("{file}{origin}").trim().to_string());
        }
        if opt.on("list_tags") && !c.tags.is_empty() {
            head.push(format!("Tags: {}", c.tags.join(", ")));
        }
        if opt.on("context") && !c.context.trim().is_empty() {
            head.push(format!("Context: {}", short(&c.context, opt.cut)));
        }
        if !head.is_empty() {
            out.push_str(&format!("\n{}\n", head.join("\n")));
        }
        for r in &rows {
            out.push_str(&r.1);
            used.extend(r.2.iter().map(|t| t.name.clone()));
        }
    }
    let journal = journal_text(src, opt, &mut hidden, &mut used);
    out.push_str(&journal);
    let mut rules = String::new();
    for r in src.rules.iter().filter(|r| used.contains(&r.name)) {
        rules.push_str(&format!("- **{}**: {}\n", r.name, r.rule.replace('\n', " / ")));
    }
    if !rules.is_empty() {
        rules = format!("\n## Rules of the labels\n\nWritten by the user; each line says which ones to follow. When two disagree, the first one named wins. A rule never replaces the agreement of the user for a deletion, a sending or a publication.\n\n{rules}");
    }
    let nothing = shown == 0 && journal.is_empty();
    // What follows was typed by people or read from files of the project: said once, only when there is something.
    let data_notice = if nothing { String::new() } else { format!("\n{}\n", instructions::DATA_NOTICE) };
    out = head + &data_notice + &rules + &out;
    if notice && hidden > 0 {
        // What the user turned off is never presented as finished.
        if opt.on("hidden") {
            out.push_str(&format!("\n{hidden} more waiting for you, not shown here by choice of the user: see the checklists or the journal.\n"));
        } else if nothing {
            out.push_str("\nNothing to show with the choices of the user.\n");
        }
    } else if nothing {
        out.push_str("\nNothing is waiting for you.\n");
    }
    if opt.on("zones") && !src.zones.is_empty() {
        out.push_str(&format!("\n## Zones already used\n\nReuse one of these for the `zone` of a new line when it fits: {}.\n", src.zones.join(", ")));
    }
    out
}

/// An invented project with eleven lines in four checklists and two journal entries, to compare the versions when nothing waits in the real one.
fn example() -> (Vec<Checklist>, Vec<JournalEntry>) {
    let line = |n: usize, more: Value| {
        let mut v = json!({
            "id": format!("example{n:05}"), "text": "The export keeps the accents of the names", "status": "failed", "section": "Export", "tags": ["bug"],
            "steps": "1. Open the list of clients. 2. Click Export and choose CSV. 3. Open the file with a spreadsheet and look at the names that carry an accent.",
            "expected": "Every accent is readable, and the file has one row for each client.",
            "notes": [
                { "id": "a", "author": "ai", "text": "The file is now written in UTF-8 with its mark, so that a spreadsheet recognises it. Checked with 40 names." },
                { "id": "b", "author": "user", "tags": ["question"], "text": "Still wrong with the first column, the other ones are fine. See the picture.", "attachments": [{ "kind": "image", "file": "attachments/example.png", "kept": true }] }
            ]
        });
        more.as_object().into_iter().flatten().for_each(|(k, x)| v[k.as_str()] = x.clone());
        v
    };
    let lists = json!([{
        "id": "example", "title": "Version 1.0: export", "mode": "simple", "version": "1.0.0", "branch": "main", "commit": "abc1234", "tags": ["to-test"],
        "context": "The export of the clients was written again: new format, choice of the columns, and a message when it ends.",
        "items": [line(1, json!({ "severity": "blocking" })), line(2, json!({})), line(3, json!({ "severity": "cosmetic" })), line(4, json!({ "tags": [] })), line(5, json!({ "severity": "annoying" }))]
    }, {
        "id": "example2", "title": "Version 1.0: to do", "mode": "double", "version": "1.0.0", "branch": "main", "commit": "abc1234", "context": "Asked by the user.",
        "items": [
            line(6, json!({ "status": "failed", "rework": 1 })),
            line(7, json!({ "status": "todo", "notes": [], "text": "Add a button that prints the list" })),
            line(8, json!({ "status": "passed", "notes": [], "text": "The search ignores the accents" })),
            line(11, json!({ "status": "review", "text": "The list is sorted by name" }))
        ]
    }, {
        "id": "example3", "title": "Version 1.0: settings", "mode": "simple", "version": "1.0.0", "branch": "main", "commit": "abc1234",
        "items": [line(9, json!({ "status": "todo", "text": "The settings are kept after a restart, see #example00001" }))]
    }, {
        "id": "example4", "title": "Version 1.1: ideas", "mode": "ideas", "version": "1.0.0", "branch": "main", "commit": "abc1234",
        "items": [line(10, json!({ "status": "passed", "notes": [], "text": "A dark theme for the export window" }))]
    }]);
    let journal = json!([
        { "id": "examplej1", "kind": "idea", "author": "user", "state": "open", "title": "Export by e-mail", "text": "The file could be sent by e-mail at the end of the month, to the people chosen in the settings, with a short summary of what changed." },
        { "id": "examplej2", "kind": "note", "author": "ai", "unclear": true, "title": "Limit of the export", "text": "Above 50 000 rows the export is split in several files, because the spreadsheet refuses larger ones." }
    ]);
    (serde_json::from_value(lists).unwrap_or_default(), serde_json::from_value(journal).unwrap_or_default())
}

impl Project {
    /// Says in a few words what a `#` mention points at: a line, an archived line or a journal entry.
    fn mention_text(id: &str, max: usize, lists: &[Checklist], journal: &[JournalEntry], archive: &[ArchiveEntry]) -> Option<String> {
        if let Some((c, it)) = lists.iter().find_map(|c| c.items.iter().find(|i| i.id == id).map(|i| (c, i))) {
            return Some(format!("line \"{}\" of the checklist \"{}\"", short(&it.text, max), clean_title(&c.title)));
        }
        if let Some(e) = journal.iter().find(|e| e.id == id) {
            let title = if e.title.is_empty() { String::new() } else { format!("\"{}\": ", one_line(&e.title, 200)) };
            return Some(format!("journal entry {title}{}", short(&e.text, max)));
        }
        archive.iter().find(|e| e.item.id == id).map(|e| format!("archived line \"{}\"", short(&e.item.text, max)))
    }

    /// Gives what the list of this project is written from to `use_it`.
    fn with_source<T>(&self, use_it: impl FnOnce(&Source) -> T) -> T {
        let (lists, journal) = (self.read_checklists().0, self.journal());
        // The archive is read once, and only when a mention needs it.
        let archive = std::cell::OnceCell::new();
        let find = |id: &str, max: usize| Self::mention_text(id, max, &lists, &journal, &[]).or_else(|| Self::mention_text(id, max, &[], &[], archive.get_or_init(|| self.archive())));
        let zones = self.zones().iter().filter_map(|z| z["zone"].as_str().map(|s| one_line(s, 40)).filter(|s| !s.is_empty()).map(|s| format!("`{}`", s.replace('`', "'")))).collect();
        use_it(&Source { dir: self.dir, files: self.files_label(), root: &self.files, lists: lists.clone(), journal: journal.clone(), zones, rules: &self.rules, find: &find })
    }

    /// Gives the invented example to `use_it`.
    fn with_example<T>(&self, use_it: impl FnOnce(&Source) -> T) -> T {
        let (lists, journal) = example();
        let find = |id: &str, max: usize| Self::mention_text(id, max, &lists, &journal, &[]);
        use_it(&Source { dir: self.dir, files: self.files_label(), root: &self.files, lists: lists.clone(), journal: journal.clone(), zones: vec!["`export`".into(), "`settings`".into()], rules: &[], find: &find })
    }

    /// Writes `AI_TODO.md`: the short list of what waits for the AI, so it never has to read every checklist.
    pub fn write_inbox(&self) -> Res<()> {
        let custom = self.inbox == CUSTOM.id;
        let opt = if custom { self.inbox_custom.clone() } else { InboxOptions::of_level(inbox_level(&self.inbox), self.inbox_cut) };
        let out = self.with_source(|src| list_text(src, &opt, custom));
        let path = self.base().join("AI_TODO.md");
        if fs::read_to_string(&path).map(|old| old == out).unwrap_or(false) {
            return Ok(());
        }
        io("init", write_atomic(&path, out.as_bytes()))
    }

    /// Describes every version of the list, the newest first and the custom one last, with the estimated tokens of each: now, and for the invented example.
    pub fn inbox_versions(&self) -> Value {
        let cost = |src: &Source| -> Vec<usize> {
            (1..=INBOXES.len()).rev().map(|n| tokens(&list_text(src, &InboxOptions::of_level(n, self.inbox_cut), false))).chain([tokens(&list_text(src, &self.inbox_custom, true))]).collect()
        };
        let example = self.with_example(cost);
        self.with_source(|src| {
            // What the AI pays on top when it must open the checklists of the waiting lines.
            let open: usize = src.lists.iter().filter(|c| c.items.iter().any(|it| waiting(it, &c.mode).is_some())).map(|c| tokens(&serde_json::to_string_pretty(c).unwrap_or_default())).sum();
            let all: Vec<Value> = INBOXES.iter().rev().chain([&CUSTOM]).zip(cost(src)).zip(example).map(|((b, now), example)| json!({
                "id": b.id, "version": b.version, "branch": b.branch, "commit": b.commit, "now": now, "example": example,
            })).collect();
            let used = if self.inbox == CUSTOM.id { CUSTOM.id } else { INBOXES[inbox_level(&self.inbox) - 1].id };
            json!({ "all": all, "used": used, "open": open, "custom": self.inbox_custom })
        })
    }

    /// Shows what a custom list would write, with its estimated tokens and those that each part adds to it.
    pub fn inbox_preview(&self, opt: &InboxOptions) -> Value {
        // The cost of a part is the difference it makes with the other choices as they are.
        let cost = |src: &Source| -> (String, usize, Vec<i64>) {
            let size = |o: &InboxOptions| tokens(&list_text(src, o, true)) as i64;
            let text = list_text(src, opt, true);
            (text.clone(), tokens(&text), PARTS.iter().map(|p| size(&opt.with(p.0, true)) - size(&opt.with(p.0, false))).collect())
        };
        let (example, now) = (self.with_example(cost), self.with_source(cost));
        let parts: Vec<Value> = PARTS.iter().enumerate().map(|(i, p)| json!({ "id": p.0, "group": p.1, "since": p.2, "on": opt.on(p.0), "now": now.2[i], "example": example.2[i] })).collect();
        json!({ "options": opt, "parts": parts, "text": now.0, "now": now.1, "example": example.1, "example_text": example.0 })
    }
}
