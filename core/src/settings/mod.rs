//! User settings and the list of known projects, saved next to the software.
//! Every value read from disk or from the interface is validated; a wrong value falls back to its default.

mod config;
mod read;
mod tags;

pub use config::Config;
pub use tags::TagDef;
use read::*;
use tags::*;
use crate::util::{path_key, write_atomic};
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
    /// Ask before a line is sent back to the AI without a note, in the quick tests and the pinned window.
    pub confirm_no_note: bool,
    /// Folder depth explored when a workspace is opened, 1 to 6.
    pub workspace_scan_depth: f64,
    /// Seconds between two looks for new, renamed or copied project folders, 5 to 3600.
    pub places_seconds: f64,
    /// Create the AI instruction files of the new projects of the workspaces without opening them.
    pub auto_instructions: bool,
    /// `auto` (light on an ARM Linux computer), `full` or `light` interface.
    pub performance: String,
    /// Where embedded files are stored: `app` (next to the software), `appdata`, `temp` or `project`.
    pub files_location: String,
    /// Pointers in `CLAUDE.md` / `AGENTS.md`: `ask` at the first opening, `auto` or `never`.
    pub pointer_mode: String,
    /// Guide written for the AI in the projects without a choice of their own: `full` or `light`.
    pub guide_style: String,
    /// Version of `AI_TODO.md` in the projects without a choice of their own: `latest`, or the name of a version.
    pub inbox_style: String,
    /// Content of the custom list, for the projects without one of their own.
    pub inbox_custom: crate::store::InboxOptions,
    /// Longest text (steps, answers, context) copied in full in `AI_TODO.md`, in characters.
    pub inbox_cut: f64,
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
    /// Lay out the Markdown of the notes, the journal and the embedded `.md` files.
    pub markdown: bool,
    /// Shows the validations of finished work (git branches and commits) in a panel of their own.
    pub checks_aside: bool,
    /// Counts and announces these validations like the other lines.
    pub checks_count: bool,
    /// Width of their panel, in pixels.
    pub checks_width: f64,
    /// Optional module: reads the branch and the commit of the project (never writes, never runs git).
    pub module_git: bool,
    /// Git module: keeps the commit and the branch of each validation or problem.
    pub git_stamp: bool,
    /// Git module: marks the lines validated on a commit that is no longer the current one.
    pub git_stale: bool,
    /// Zoom of the area of the checklists alone, 0.4 to 2.5.
    pub lists_scale: f64,
    /// Zoom of the fixed area on top of the screen (tabs, filters, buttons), 0.6 to 1.8.
    pub top_scale: f64,
    /// Ctrl + mouse wheel changes `lists_scale`.
    pub zoom_wheel: bool,
    /// What one notch of the wheel changes, 0.01 to 0.5.
    pub zoom_step: f64,
    /// A pinch with two fingers changes `lists_scale`.
    pub pinch_zoom: bool,
    /// Speed of the pinch, 0.1 to 5 (1: follows the fingers).
    pub pinch_speed: f64,
    /// The field that adds a line stays on the screen while its checklist is visible.
    pub sticky_add: bool,
    /// Width of the left column in pixels, 180 to 700.
    pub sidebar_width: f64,
    pub sidebar_hidden: bool,
    /// Width of the right column of the "AI instruction" screen in pixels, 220 to 900.
    pub ai_side_width: f64,
    /// Projects hidden in a workspace are also left out of the counters, the notifications and "To do now".
    pub hidden_silent: bool,
    /// Labels offered by the quick menu, with their colours.
    pub tag_catalog: Vec<TagDef>,
    /// True once the interface added the label "Details wanted" with its rule: a user who deletes it does not see it again.
    pub details_tag_added: bool,
    /// Optional module: looks for new versions on the GitHub page of the project.
    pub module_update: bool,
    /// True once the user answered whether TuringCheck may look for new versions.
    pub update_asked: bool,
    /// Nightly versions: shows the warning small and grey, and names the version in the window title.
    pub nightly_quiet: bool,
    /// Update module: looks by itself, every `update_hours`.
    pub update_auto: bool,
    /// Hours between two looks, 1 to 8760.
    pub update_hours: f64,
    /// Version the user does not want to hear about (empty: none).
    pub update_skip: String,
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
            confirm_no_note: true,
            workspace_scan_depth: 2.0,
            places_seconds: 30.0,
            auto_instructions: false,
            performance: "auto".into(),
            files_location: "app".into(),
            pointer_mode: "ask".into(),
            guide_style: "full".into(),
            inbox_style: "latest".into(),
            inbox_custom: Default::default(),
            inbox_cut: 1200.0,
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
            markdown: true,
            checks_aside: true,
            checks_count: false,
            checks_width: 400.0,
            module_git: true,
            git_stamp: true,
            git_stale: true,
            lists_scale: 1.0,
            top_scale: 1.0,
            zoom_wheel: true,
            zoom_step: 0.05,
            pinch_zoom: true,
            pinch_speed: 1.0,
            sticky_add: true,
            sidebar_width: 272.0,
            sidebar_hidden: false,
            ai_side_width: 300.0,
            hidden_silent: true,
            tag_catalog: default_tags(),
            details_tag_added: false,
            module_update: false,
            update_asked: false,
            nightly_quiet: false,
            update_auto: true,
            update_hours: 24.0,
            update_skip: String::new(),
        }
    }
}
