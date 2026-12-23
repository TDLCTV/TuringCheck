//! User settings and the list of known projects, saved next to the software.
//! Every value read from disk or from the interface is validated; a wrong value falls back to its default.

use crate::util::write_atomic;
use crate::Res;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// All user settings.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Settings {
    /// `auto`, `en` or `fr`.
    pub language: String,
    /// `auto`, `dark` or `light`.
    pub theme: String,
    /// Accent colour, `#rrggbb`.
    pub accent: String,
    pub animations: bool,
    /// Interface zoom, 0.7 to 1.6.
    pub ui_scale: f64,
    /// Archive a line as soon as the user validates it.
    pub archive_on_pass: bool,
    /// Archive a line as soon as the AI marks it `resolved`.
    pub archive_on_resolved: bool,
    /// Delete a checklist file once its last line is archived.
    pub remove_empty_checklists: bool,
    /// What happens to embedded files on archive: `delete`, `keep_session` (until TuringCheck closes), `keep_limited` or `keep_all`.
    pub attachment_policy: String,
    /// Size of archived files to keep, in `keep_limit_unit`.
    pub keep_limit_value: f64,
    /// `MB` or `GB`.
    pub keep_limit_unit: String,
    /// Largest file accepted as an embedded file, in MB.
    pub max_attachment_mb: f64,
    /// Seconds between two checks for changes made by an AI.
    pub refresh_seconds: f64,
    /// Add a pointer to the instructions in `CLAUDE.md`.
    pub instruction_claude_md: bool,
    /// Add a pointer to the instructions in `AGENTS.md`.
    pub instruction_agents_md: bool,
    /// Extra rules appended to the generated instructions.
    pub custom_instructions: String,
    /// Extension of quotation files: `md` or `txt`.
    pub quote_extension: String,
    pub confirm_delete: bool,
    /// Folder depth explored when a workspace is opened, 1 to 6.
    pub workspace_scan_depth: f64,
    /// Where embedded files are stored: `app` (next to the software), `appdata`, `temp` or `project`.
    pub files_location: String,
    /// Pointers in `CLAUDE.md` / `AGENTS.md`: `ask` at the first opening, `auto` or `never`.
    pub pointer_mode: String,
    /// What happens when the AI closes a line: `archive` or `retest` (back to the user first).
    pub resolved_action: String,
    /// Separators between checklists: `none`, `version`, `branch` or `version_branch`.
    pub group_by: String,
    pub notify_enabled: bool,
    pub notify_sound: bool,
    /// Volume of the notification sound, 0 to 1.
    pub notify_volume: f64,
    /// Where a notification is shown: `windows`, `turingcheck` (own small window, shown even when Windows is on "do not disturb") or `both`.
    pub notify_style: String,
    /// Seconds the own notification window stays on screen.
    pub notify_seconds: f64,
    /// Opacity of the pinned widget while another program has the keyboard, 0.15 to 1.
    pub widget_opacity: f64,
    /// What is drawn behind the pinned widget: `none` (plain transparency), `blur`, `acrylic` or `system`.
    pub widget_effect: String,
    /// Width of the pinned widget in pixels, 260 to 1200; its height follows its content.
    pub overlay_width: f64,
    /// Show the number of lines to test on the taskbar icon.
    pub taskbar_badge: bool,
    /// What the number on the taskbar icon counts: the open `project`, or `all` the known projects.
    pub badge_scope: String,
    /// Keyboard shortcuts that work while another program is in front.
    pub global_shortcuts: bool,
    pub shortcut_validate: String,
    pub shortcut_fail: String,
    pub shortcut_skip: String,
    pub shortcut_ignore: String,
    pub shortcut_note: String,
    pub shortcut_capture: String,
    pub shortcut_overlay: String,
    /// Add a pointer in `GEMINI.md` (Gemini CLI).
    pub instruction_gemini_md: bool,
    /// Add a pointer in `.github/copilot-instructions.md` (GitHub Copilot).
    pub instruction_copilot: bool,
    /// Write the rule file `.cursor/rules/turingcheck.mdc` (Cursor).
    pub instruction_cursor: bool,
    /// Age after which the kept files of an archived line are deleted, in `archive_expire_unit` (0: never).
    pub archive_expire_value: f64,
    /// `hours` or `days`.
    pub archive_expire_unit: String,
    /// Keys V, P, I and N on the line under the mouse: `off`, `plain` (no modifier), `shift`, `alt` or `ctrl`.
    pub hover_keys: String,
    /// Reopen the window where it was left: screen, open lines, scroll and notes being written.
    pub restore_session: bool,
    /// How many actions can be undone with Ctrl+Z, 0 to 1000 (0: turned off).
    pub undo_limit: f64,
    /// Speed of the page when something is dragged near its top or bottom (0: it does not move).
    pub drag_scroll: f64,
    /// Tint one line out of two in a checklist.
    pub zebra: bool,
    /// Optional module: reads the branch and the commit of the project (never writes, never runs git).
    pub module_git: bool,
    /// Git module: keeps the commit and the branch of each validation or problem.
    pub git_stamp: bool,
    /// Git module: marks the lines validated on a commit that is no longer the current one.
    pub git_stale: bool,
}

impl Default for Settings {
    /// Returns the safe default settings.
    fn default() -> Self {
        Settings {
            language: "auto".into(),
            theme: "dark".into(),
            accent: "#7c6cff".into(),
            animations: true,
            ui_scale: 1.0,
            archive_on_pass: true,
            archive_on_resolved: true,
            remove_empty_checklists: true,
            attachment_policy: "keep_session".into(),
            keep_limit_value: 500.0,
            keep_limit_unit: "MB".into(),
            max_attachment_mb: 200.0,
            refresh_seconds: 2.0,
            instruction_claude_md: true,
            instruction_agents_md: true,
            custom_instructions: String::new(),
            quote_extension: "md".into(),
            confirm_delete: true,
            workspace_scan_depth: 2.0,
            files_location: "app".into(),
            pointer_mode: "ask".into(),
            resolved_action: "archive".into(),
            group_by: "version_branch".into(),
            notify_enabled: true,
            notify_sound: false,
            notify_volume: 0.5,
            notify_style: "both".into(),
            notify_seconds: 6.0,
            widget_opacity: 0.45,
            widget_effect: "none".into(),
            overlay_width: 420.0,
            taskbar_badge: true,
            badge_scope: "project".into(),
            global_shortcuts: true,
            shortcut_validate: "Ctrl+Alt+V".into(),
            shortcut_fail: "Ctrl+Alt+P".into(),
            shortcut_skip: "Ctrl+Alt+S".into(),
            shortcut_ignore: "Ctrl+Alt+I".into(),
            shortcut_note: "Ctrl+Alt+N".into(),
            shortcut_capture: "Ctrl+Alt+C".into(),
            shortcut_overlay: "Ctrl+Alt+O".into(),
            instruction_gemini_md: false,
            instruction_copilot: false,
            instruction_cursor: false,
            archive_expire_value: 0.0,
            archive_expire_unit: "days".into(),
            hover_keys: "shift".into(),
            restore_session: true,
            undo_limit: 50.0,
            drag_scroll: 1.0,
            zebra: true,
            module_git: true,
            git_stamp: true,
            git_stale: true,
        }
    }
}

/// Reads a boolean, or returns the default for any other type.
fn pick_bool(v: &Value, key: &str, default: bool) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(default)
}

/// Reads a finite number inside `[min, max]`; out-of-range values are clamped, wrong types give the default.
fn pick_num(v: &Value, key: &str, default: f64, min: f64, max: f64) -> f64 {
    match v.get(key).and_then(Value::as_f64) {
        Some(n) if n.is_finite() => n.clamp(min, max),
        _ => default,
    }
}

/// Reads a word that must be one of the allowed choices, or returns the default.
fn pick_choice(v: &Value, key: &str, default: &str, choices: &[&str]) -> String {
    match v.get(key).and_then(Value::as_str) {
        Some(s) if choices.contains(&s) => s.to_string(),
        _ => default.to_string(),
    }
}

/// Reads a keyboard shortcut such as `Ctrl+Alt+V`; an empty text turns it off, a wrong one gives the default.
fn pick_shortcut(v: &Value, key: &str, default: &str) -> String {
    const MODS: [&str; 4] = ["Ctrl", "Alt", "Shift", "Super"];
    let Some(text) = v.get(key).and_then(Value::as_str) else { return default.to_string() };
    let parts: Vec<&str> = text.split('+').map(str::trim).collect();
    if text.trim().is_empty() {
        return String::new();
    }
    let Some((last, mods)) = parts.split_last() else { return default.to_string() };
    let key_ok = !MODS.contains(last) && !last.is_empty() && last.len() <= 12 && last.chars().all(|c| c.is_ascii_alphanumeric());
    if key_ok && !mods.is_empty() && mods.iter().all(|m| MODS.contains(m)) {
        parts.join("+")
    } else {
        default.to_string()
    }
}

/// Returns true for a `#rrggbb` colour.
fn is_hex_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

impl Settings {
    /// Builds valid settings from any JSON value: each wrong or missing field takes its default.
    pub fn from_value(v: &Value) -> Settings {
        let d = Settings::default();
        Settings {
            language: pick_choice(v, "language", &d.language, &["auto", "en", "fr"]),
            theme: pick_choice(v, "theme", &d.theme, &["auto", "dark", "light"]),
            accent: match v.get("accent").and_then(Value::as_str) {
                Some(s) if is_hex_color(s) => s.to_lowercase(),
                _ => d.accent.clone(),
            },
            animations: pick_bool(v, "animations", d.animations),
            ui_scale: pick_num(v, "ui_scale", d.ui_scale, 0.7, 1.6),
            archive_on_pass: pick_bool(v, "archive_on_pass", d.archive_on_pass),
            archive_on_resolved: pick_bool(v, "archive_on_resolved", d.archive_on_resolved),
            remove_empty_checklists: pick_bool(v, "remove_empty_checklists", d.remove_empty_checklists),
            attachment_policy: pick_choice(v, "attachment_policy", &d.attachment_policy, &["delete", "keep_session", "keep_limited", "keep_all"]),
            keep_limit_value: pick_num(v, "keep_limit_value", d.keep_limit_value, 0.0, 1_000_000.0),
            keep_limit_unit: pick_choice(v, "keep_limit_unit", &d.keep_limit_unit, &["MB", "GB"]),
            max_attachment_mb: pick_num(v, "max_attachment_mb", d.max_attachment_mb, 0.1, 102_400.0),
            refresh_seconds: pick_num(v, "refresh_seconds", d.refresh_seconds, 0.5, 3_600.0),
            instruction_claude_md: pick_bool(v, "instruction_claude_md", d.instruction_claude_md),
            instruction_agents_md: pick_bool(v, "instruction_agents_md", d.instruction_agents_md),
            custom_instructions: v
                .get("custom_instructions")
                .and_then(Value::as_str)
                .map(|s| s.chars().take(20_000).collect())
                .unwrap_or_default(),
            quote_extension: pick_choice(v, "quote_extension", &d.quote_extension, &["md", "txt"]),
            confirm_delete: pick_bool(v, "confirm_delete", d.confirm_delete),
            workspace_scan_depth: pick_num(v, "workspace_scan_depth", d.workspace_scan_depth, 1.0, 6.0).round(),
            files_location: pick_choice(v, "files_location", &d.files_location, &["app", "appdata", "temp", "project"]),
            pointer_mode: pick_choice(v, "pointer_mode", &d.pointer_mode, &["ask", "auto", "never"]),
            resolved_action: pick_choice(v, "resolved_action", &d.resolved_action, &["archive", "retest"]),
            group_by: pick_choice(v, "group_by", &d.group_by, &["none", "version", "branch", "version_branch"]),
            notify_enabled: pick_bool(v, "notify_enabled", d.notify_enabled),
            notify_sound: pick_bool(v, "notify_sound", d.notify_sound),
            notify_volume: pick_num(v, "notify_volume", d.notify_volume, 0.0, 1.0),
            // "checkdeck" is the value saved under the former name of the program.
            notify_style: pick_choice(v, "notify_style", &d.notify_style, &["windows", "turingcheck", "both", "checkdeck"]).replace("checkdeck", "turingcheck"),
            notify_seconds: pick_num(v, "notify_seconds", d.notify_seconds, 1.0, 120.0),
            widget_opacity: pick_num(v, "widget_opacity", d.widget_opacity, 0.15, 1.0),
            // Before 0.4.1 this was an on/off switch.
            widget_effect: pick_choice(v, "widget_effect", if v.get("overlay_blur").and_then(Value::as_bool) == Some(false) { "none" } else { &d.widget_effect }, &["none", "blur", "acrylic", "system"]),
            overlay_width: pick_num(v, "overlay_width", d.overlay_width, 260.0, 1200.0).round(),
            taskbar_badge: pick_bool(v, "taskbar_badge", d.taskbar_badge),
            badge_scope: pick_choice(v, "badge_scope", &d.badge_scope, &["project", "all"]),
            global_shortcuts: pick_bool(v, "global_shortcuts", d.global_shortcuts),
            shortcut_validate: pick_shortcut(v, "shortcut_validate", &d.shortcut_validate),
            shortcut_fail: pick_shortcut(v, "shortcut_fail", &d.shortcut_fail),
            shortcut_skip: pick_shortcut(v, "shortcut_skip", &d.shortcut_skip),
            shortcut_ignore: pick_shortcut(v, "shortcut_ignore", &d.shortcut_ignore),
            shortcut_note: pick_shortcut(v, "shortcut_note", &d.shortcut_note),
            shortcut_capture: pick_shortcut(v, "shortcut_capture", &d.shortcut_capture),
            shortcut_overlay: pick_shortcut(v, "shortcut_overlay", &d.shortcut_overlay),
            instruction_gemini_md: pick_bool(v, "instruction_gemini_md", d.instruction_gemini_md),
            instruction_copilot: pick_bool(v, "instruction_copilot", d.instruction_copilot),
            instruction_cursor: pick_bool(v, "instruction_cursor", d.instruction_cursor),
            archive_expire_value: pick_num(v, "archive_expire_value", d.archive_expire_value, 0.0, 100_000.0),
            archive_expire_unit: pick_choice(v, "archive_expire_unit", &d.archive_expire_unit, &["hours", "days"]),
            hover_keys: pick_choice(v, "hover_keys", &d.hover_keys, &["off", "plain", "shift", "alt", "ctrl"]),
            restore_session: pick_bool(v, "restore_session", d.restore_session),
            undo_limit: pick_num(v, "undo_limit", d.undo_limit, 0.0, 1_000.0).round(),
            drag_scroll: pick_num(v, "drag_scroll", d.drag_scroll, 0.0, 5.0),
            zebra: pick_bool(v, "zebra", d.zebra),
            module_git: pick_bool(v, "module_git", d.module_git),
            git_stamp: pick_bool(v, "git_stamp", d.git_stamp),
            git_stale: pick_bool(v, "git_stale", d.git_stale),
        }
    }

    /// Returns the size of archived files to keep, in bytes.
    pub fn keep_limit_bytes(&self) -> u64 {
        let unit = if self.keep_limit_unit == "GB" { 1_073_741_824.0 } else { 1_048_576.0 };
        (self.keep_limit_value * unit) as u64
    }

    /// Returns the age after which kept archive files are deleted, in seconds (0: never).
    pub fn archive_expire_secs(&self) -> u64 {
        let unit = if self.archive_expire_unit == "hours" { 3_600.0 } else { 86_400.0 };
        (self.archive_expire_value * unit) as u64
    }

    /// Returns the largest accepted embedded file, in bytes.
    pub fn max_attachment_bytes(&self) -> u64 {
        (self.max_attachment_mb * 1_048_576.0) as u64
    }

    /// Returns the bounds of each numeric setting, for the interface.
    pub fn bounds() -> Value {
        json!({
            "ui_scale": [0.7, 1.6],
            "keep_limit_value": [0, 1_000_000],
            "archive_expire_value": [0, 100_000],
            "max_attachment_mb": [0.1, 102_400],
            "refresh_seconds": [0.5, 3_600],
            "workspace_scan_depth": [1, 6],
            "undo_limit": [0, 1000],
            "drag_scroll": [0, 5],
            "notify_volume": [0, 1],
            "notify_seconds": [1, 120],
            "widget_opacity": [0.15, 1],
            "overlay_width": [260, 1200]
        })
    }
}

/// What the software remembers between two launches.
#[derive(Clone, Debug, Default)]
pub struct Config {
    pub settings: Settings,
    pub projects: Vec<String>,
    pub workspaces: Vec<String>,
    pub last_project: String,
    /// Answer given, per project folder, to "add the pointers to CLAUDE.md / AGENTS.md?".
    pub pointer_choice: BTreeMap<String, bool>,
}

/// Reads a list of non-empty strings from a JSON value.
fn string_list(v: Option<&Value>) -> Vec<String> {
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
            pointer_choice: v
                .get("pointer_choice")
                .and_then(Value::as_object)
                .map(|o| o.iter().filter_map(|(k, b)| b.as_bool().map(|b| (k.clone(), b))).collect())
                .unwrap_or_default(),
        }
    }

    /// Saves the configuration next to the software.
    pub fn save(&self, data_dir: &Path) -> Res<()> {
        let v = json!({
            "settings": self.settings,
            "projects": self.projects,
            "workspaces": self.workspaces,
            "last_project": self.last_project,
            "pointer_choice": self.pointer_choice,
        });
        let text = serde_json::to_string_pretty(&v).map_err(|e| format!("config_write|{e}"))?;
        write_atomic(&data_dir.join("config.json"), text.as_bytes()).map_err(|e| format!("config_write|{e}"))
    }
}
