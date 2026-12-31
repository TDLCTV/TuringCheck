//! Categories of the checklists: the ones of the user, and the two of git, shown aside.

use super::*;

/// Category of the validations of the work of one git branch, shown in the side panel.
pub const BRANCHES: &str = "@branch";
/// Category of the validations of a commit on a shared branch, shown in the side panel.
pub const COMMITS: &str = "@commit";

/// Longest name of a category.
const MAX_CATEGORY: usize = 60;

/// Branches everybody works on: a checklist made there belongs to a commit, not to the work of one branch.
const TRUNKS: [&str; 7] = ["main", "master", "trunk", "dev", "develop", "development", "nightly"];

/// Returns a category as it is stored: empty (TuringCheck decides), `none`, `@branch`, `@commit`, or a name on one line.
pub fn clean_category(text: &str) -> String {
    let name = one_line(text, MAX_CATEGORY).trim().to_string();
    match name.to_lowercase().as_str() {
        "none" | "main" => "none".into(),
        "branch" | BRANCHES => BRANCHES.into(),
        "commit" | COMMITS => COMMITS.into(),
        "auto" => String::new(),
        _ => name.trim_start_matches('@').trim().to_string(),
    }
}

/// Returns the category a checklist is shown in, empty for none. Without a choice, the simple tests an AI made in a git
/// project go with the validations of their branch or of their commit, when `aside` allows it.
pub fn group_of(c: &Checklist, aside: bool) -> String {
    match c.category.as_str() {
        "none" => String::new(),
        "" if aside && c.source == "ai" && c.mode == "simple" && !(c.branch.is_empty() && c.commit.is_empty()) => {
            let trunk = c.branch.is_empty() || TRUNKS.contains(&c.branch.to_lowercase().as_str());
            (if trunk { COMMITS } else { BRANCHES }).into()
        }
        other => other.into(),
    }
}

/// Returns true for a category shown aside.
pub fn is_aside(group: &str) -> bool {
    group == BRANCHES || group == COMMITS
}

/// Counts the lines waiting for the user; the checklists shown aside only count when the settings ask for it.
pub fn waiting_counted(lists: &[Checklist], aside: bool, count_aside: bool) -> usize {
    waiting(lists.iter().filter(|c| !aside || count_aside || !is_aside(&group_of(c, aside))))
}

/// Returns the category of each checklist, by identifier, for the interface.
pub fn groups(lists: &[Checklist], aside: bool) -> Value {
    lists.iter().map(|c| (c.id.clone(), json!(group_of(c, aside)))).collect::<serde_json::Map<_, _>>().into()
}

/// Returns true when a subject of a discussion waits for the AI: the user spoke last, or opened it without a message.
pub fn talk_waits(it: &Item) -> bool {
    // The mark "read by the user" is written by the program: it is not a message.
    match it.notes.iter().rev().find(|n| !n.text.starts_with('\u{2714}')) {
        Some(last) => last.author != "ai",
        None => it.author != "ai",
    }
}

impl Project {
    /// Puts a checklist in a category; an empty text lets TuringCheck decide.
    pub fn set_category(&self, id: &str, category: &str) -> Res<()> {
        let mut c = self.load_checklist(id)?;
        c.category = clean_category(category);
        self.save_checklist(&c)
    }

    /// Closes a subject of a discussion: it goes to the archive with its messages.
    pub fn close_talk(&self, cl: &str, item: &str, settings: &Settings) -> Res<ArchiveEntry> {
        if self.load_checklist(cl)?.mode != "discussion" {
            return err("bad_argument", "This line is not a subject of a discussion");
        }
        self.archive_item(cl, item, "discussed", settings)
    }
}
