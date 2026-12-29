//! Fragile zones: the opinion of the AI on the parts of the product that break, kept in `zones.json`.
//! The program never decides that a part is fragile: it only gives the AI the facts, and shows what it concluded.

use super::*;
use serde::{Deserialize, Serialize};

/// Most zones an assessment can hold: beyond, it no longer says what matters.
const MAX_ZONES: usize = 30;
/// Most problems given to the AI as facts, newest first.
const MAX_FACTS: usize = 40;
/// Accepted levels, most serious first.
pub const LEVELS: [&str; 3] = ["fragile", "watch", "stable"];

/// What the AI thinks of one part of the product.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct ZoneOpinion {
    pub zone: String,
    /// One of `LEVELS`.
    pub level: String,
    /// Why, in simple words.
    pub reason: String,
    /// What to check when this part changes.
    pub watch: String,
}

/// The whole assessment, replaced each time the AI looks again.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Assessment {
    pub reviewed: String,
    pub version: String,
    pub commit: String,
    /// Problems known at that moment, to tell later that new ones came (absent in a file written by hand).
    pub problems: Option<u32>,
    pub zones: Vec<ZoneOpinion>,
}

/// Returns how many times a problem was reported on a line; older lines are counted from what they still show.
fn problems_of(it: &Item) -> u32 {
    it.fails.max(it.rework).max(u32::from(it.status == Status::Failed))
}

impl Project {
    /// Path of the assessment.
    fn zones_file(&self) -> PathBuf {
        self.base().join("zones.json")
    }

    /// Reads the assessment, made regular whatever wrote the file: known levels, short texts, most serious first.
    pub fn assessment(&self) -> Assessment {
        let mut a: Assessment = fs::read_to_string(self.zones_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let cut = |t: &str| clean(t).chars().take(600).collect::<String>();
        for z in &mut a.zones {
            *z = ZoneOpinion { zone: clean_zone(&z.zone), level: z.level.trim().to_lowercase(), reason: cut(&z.reason), watch: cut(&z.watch) };
        }
        a.zones.retain(|z| !z.zone.is_empty() && LEVELS.contains(&z.level.as_str()));
        a.zones.truncate(MAX_ZONES);
        a.zones.sort_by_key(|z| LEVELS.iter().position(|l| *l == z.level));
        a
    }

    /// Replaces the assessment by the one the AI just made. An empty list means that nothing stands out.
    pub fn assess_zones(&self, zones: &[Value]) -> Res<()> {
        if zones.len() > MAX_ZONES {
            return err("bad_argument", "Too many zones: keep the ones that matter, 30 at most");
        }
        let mut list: Vec<ZoneOpinion> = Vec::new();
        for z in zones {
            let get = |k: &str| z[k].as_str().unwrap_or("").trim().to_string();
            let one = ZoneOpinion { zone: clean_zone(&get("zone")), level: get("level").to_lowercase(), reason: get("reason"), watch: get("watch") };
            if one.zone.is_empty() || one.reason.is_empty() || !LEVELS.contains(&one.level.as_str()) {
                return err("bad_argument", "Each zone needs a name (zone), a level (fragile, watch or stable) and a reason");
            }
            if list.iter().any(|x| x.zone == one.zone) {
                return err("bad_argument", "The same zone is given twice");
            }
            list.push(one);
        }
        let a = Assessment { reviewed: now_iso(), version: detect_version(&self.root), commit: git_head(&self.root).1, problems: Some(self.problem_count()), zones: list };
        let text = serde_json::to_string_pretty(&a).map_err(|e| format!("zones_write|{e}"))?;
        io("zones_write", write_atomic(&self.zones_file(), text.as_bytes()))
    }

    /// Counts the problems reported in the project, archived lines included.
    fn problem_count(&self) -> u32 {
        self.read_checklists().0.iter().flat_map(|c| &c.items).map(problems_of).sum::<u32>() + self.archive().iter().map(|e| problems_of(&e.item)).sum::<u32>()
    }

    /// Returns the assessment for the interface, the problems reported since, and the names of the zones of the lines.
    pub fn zones_view(&self) -> Value {
        let a = self.assessment();
        let assessed = !a.reviewed.is_empty() || !a.zones.is_empty();
        let now = self.problem_count();
        let since = if assessed { now.saturating_sub(a.problems.unwrap_or(now)) } else { now };
        let used: Vec<String> = self.zones().iter().filter_map(|z| z["zone"].as_str()).filter(|z| !z.is_empty()).map(String::from).collect();
        json!({ "assessed": assessed, "reviewed": a.reviewed, "version": a.version, "commit": a.commit, "zones": a.zones, "since": since, "used": used })
    }

    /// Returns what the AI needs to judge: its last assessment and the problems reported, newest first. No score is given.
    pub fn zones_facts(&self) -> Value {
        let (lists, _) = self.read_checklists();
        let archive = self.archive();
        let mut items: Vec<(&Item, bool)> = lists.iter().flat_map(|c| &c.items).map(|i| (i, false)).chain(archive.iter().map(|e| (&e.item, true))).filter(|(i, _)| problems_of(i) > 0).collect();
        let date = |i: &Item| if i.updated.is_empty() { i.created.clone() } else { i.updated.clone() };
        items.sort_by_key(|(i, _)| std::cmp::Reverse(date(i)));
        let said = |i: &Item, who: &str| i.notes.iter().rev().find(|n| n.author == who && !n.text.trim().is_empty()).map(|n| one_line(&n.text, 300)).unwrap_or_default();
        let total = items.len();
        let problems: Vec<Value> = items.into_iter().take(MAX_FACTS)
            .map(|(i, archived)| json!({ "line": format!("#{}", i.id), "text": one_line(&i.text, 200), "zone": i.zone, "severity": i.severity, "reported": problems_of(i), "archived": archived, "date": date(i), "user": said(i, "user"), "ai": said(i, "ai") }))
            .collect();
        json!({
            "notice": instructions::DATA_NOTICE,
            "how": "These are facts, not a verdict. Judge with the code, its history and the causes you found, then call this tool again with `zones`: the whole new assessment.",
            "last_assessment": self.zones_view(), "problems_total": total, "problems": problems,
        })
    }

    /// Returns the reminder given to the AI when problems came since its last assessment, or nothing.
    pub fn zones_reminder(&self) -> Option<String> {
        let view = self.zones_view();
        let n = view["since"].as_u64().unwrap_or(0);
        (n > 0).then(|| format!("{n} problem(s) reported since the fragile zones were last assessed. Once the lines are dealt with, call `turingcheck_zones`, judge again which parts are fragile and why, and send the new assessment."))
    }
}
