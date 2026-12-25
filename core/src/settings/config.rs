//! What TuringCheck remembers between two starts: settings, projects, workspaces.

use super::*;

/// The two versions of the guide written for the AI.
pub const GUIDES: [&str; 2] = ["full", "light"];

/// What the software remembers between two launches.
#[derive(Clone, Debug, Default)]
pub struct Config {
    pub settings: Settings,
    pub projects: Vec<String>,
    pub workspaces: Vec<String>,
    pub last_project: String,
    /// Identifier last seen in each project folder, to notice the folders renamed or copied.
    pub project_ids: BTreeMap<String, String>,
    /// Answer given, per project folder, to "add the pointers to CLAUDE.md / AGENTS.md?".
    pub pointer_choice: BTreeMap<String, bool>,
    /// Guide chosen per project folder, `full` or `light`; a project without a choice follows the setting `guide_style`.
    pub guide_choice: BTreeMap<String, String>,
    /// Version of `AI_TODO.md` chosen per project folder, or `latest`; without a choice the setting `inbox_style` decides.
    pub inbox_choice: BTreeMap<String, String>,
    /// Custom list of the projects that have their own; the others use the setting `inbox_custom`.
    pub inbox_custom: BTreeMap<String, crate::store::InboxOptions>,
    /// Projects hidden in each workspace (keys of the workspace, then of the projects).
    pub hidden: BTreeMap<String, Vec<String>>,
    /// Workspaces whose hidden projects are shown for now.
    pub show_hidden: Vec<String>,
    /// Workspaces folded in the left column.
    pub folded: Vec<String>,
    /// Labels of the projects and of the workspaces, by key of their folder.
    pub place_tags: BTreeMap<String, Vec<String>>,
}

/// Reads an object whose values are lists of texts.
pub(super) fn list_map(v: Option<&Value>) -> BTreeMap<String, Vec<String>> {
    v.and_then(Value::as_object).map(|o| o.iter().map(|(k, l)| (k.clone(), string_list(Some(l)))).filter(|(_, l)| !l.is_empty()).collect()).unwrap_or_default()
}

/// Reads a list of non-empty strings from a JSON value.
pub(super) fn string_list(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).filter(|s| !s.trim().is_empty()).map(String::from).collect())
        .unwrap_or_default()
}

impl Config {
    /// Loads the configuration; a missing or broken file gives the defaults.
    pub fn load(data_dir: &Path) -> Config {
        let v: Value = fs::read_to_string(data_dir.join("config.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or(Value::Null);
        Config {
            settings: Settings::from_value(v.get("settings").unwrap_or(&Value::Null)),
            projects: string_list(v.get("projects")),
            workspaces: string_list(v.get("workspaces")),
            last_project: v.get("last_project").and_then(Value::as_str).unwrap_or("").to_string(),
            project_ids: v
                .get("project_ids")
                .and_then(Value::as_object)
                .map(|o| o.iter().filter_map(|(k, s)| s.as_str().map(|s| (k.clone(), s.to_string()))).collect())
                .unwrap_or_default(),
            pointer_choice: v
                .get("pointer_choice")
                .and_then(Value::as_object)
                .map(|o| o.iter().filter_map(|(k, b)| b.as_bool().map(|b| (k.clone(), b))).collect())
                .unwrap_or_default(),
            guide_choice: v
                .get("guide_choice")
                .and_then(Value::as_object)
                .map(|o| o.iter().filter_map(|(k, s)| s.as_str().filter(|s| GUIDES.contains(s)).map(|s| (k.clone(), s.to_string()))).collect())
                .unwrap_or_default(),
            inbox_choice: v
                .get("inbox_choice")
                .and_then(Value::as_object)
                .map(|o| o.iter().filter_map(|(k, s)| s.as_str().filter(|s| crate::store::is_inbox(s)).map(|s| (k.clone(), s.to_string()))).collect())
                .unwrap_or_default(),
            inbox_custom: v.get("inbox_custom").and_then(Value::as_object).map(|o| o.iter().map(|(k, s)| (k.clone(), crate::store::InboxOptions::from_value(s))).collect()).unwrap_or_default(),
            hidden: list_map(v.get("hidden")),
            show_hidden: string_list(v.get("show_hidden")),
            folded: string_list(v.get("folded")),
            place_tags: list_map(v.get("place_tags")),
        }
    }

    /// Returns true when a project is hidden in a workspace, whether or not the workspace shows its hidden projects for now.
    pub fn is_hidden(&self, workspace: &str, project: &str) -> bool {
        self.hidden.get(&path_key(workspace)).is_some_and(|l| l.contains(&path_key(project)))
    }

    /// Saves the configuration next to the software.
    pub fn save(&self, data_dir: &Path) -> Res<()> {
        let v = json!({
            "settings": self.settings,
            "projects": self.projects,
            "workspaces": self.workspaces,
            "last_project": self.last_project,
            "project_ids": self.project_ids,
            "pointer_choice": self.pointer_choice,
            "guide_choice": self.guide_choice,
            "inbox_choice": self.inbox_choice,
            "inbox_custom": self.inbox_custom,
            "hidden": self.hidden,
            "show_hidden": self.show_hidden,
            "folded": self.folded,
            "place_tags": self.place_tags,
        });
        let text = serde_json::to_string_pretty(&v).map_err(|e| format!("config_write|{e}"))?;
        write_atomic(&data_dir.join("config.json"), text.as_bytes()).map_err(|e| format!("config_write|{e}"))
    }
}
