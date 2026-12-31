//! Reads the settings: every value is checked and stays inside its limits.

use super::*;

/// Reads a boolean, or returns the default for any other type.
pub(super) fn pick_bool(v: &Value, key: &str, default: bool) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(default)
}

/// Reads a finite number inside `[min, max]`; out-of-range values are clamped, wrong types give the default.
pub(super) fn pick_num(v: &Value, key: &str, default: f64, min: f64, max: f64) -> f64 {
    match v.get(key).and_then(Value::as_f64) {
        Some(n) if n.is_finite() => n.clamp(min, max),
        _ => default,
    }
}

/// Reads a word that must be one of the allowed choices, or returns the default.
pub(super) fn pick_choice(v: &Value, key: &str, default: &str, choices: &[&str]) -> String {
    match v.get(key).and_then(Value::as_str) {
        Some(s) if choices.contains(&s) => s.to_string(),
        _ => default.to_string(),
    }
}

/// Reads a keyboard shortcut such as `Ctrl+Alt+V`; an empty text turns it off, a wrong one gives the default.
pub(super) fn pick_shortcut(v: &Value, key: &str, default: &str) -> String {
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
pub(super) fn is_hex_color(s: &str) -> bool {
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
            confirm_no_note: pick_bool(v, "confirm_no_note", d.confirm_no_note),
            workspace_scan_depth: pick_num(v, "workspace_scan_depth", d.workspace_scan_depth, 1.0, 6.0).round(),
            places_seconds: pick_num(v, "places_seconds", d.places_seconds, 5.0, 3_600.0),
            auto_instructions: pick_bool(v, "auto_instructions", d.auto_instructions),
            performance: pick_choice(v, "performance", &d.performance, &["auto", "full", "light"]),
            files_location: pick_choice(v, "files_location", &d.files_location, &["app", "appdata", "temp", "project"]),
            pointer_mode: pick_choice(v, "pointer_mode", &d.pointer_mode, &["ask", "auto", "never"]),
            guide_style: pick_choice(v, "guide_style", &d.guide_style, &["full", "light"]),
            inbox_style: v.get("inbox_style").and_then(Value::as_str).filter(|s| crate::store::is_inbox(s)).unwrap_or(&d.inbox_style).to_string(),
            inbox_custom: crate::store::InboxOptions::from_value(v.get("inbox_custom").unwrap_or(&Value::Null)),
            inbox_cut: pick_num(v, "inbox_cut", d.inbox_cut, 100.0, 100_000.0).round(),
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
            markdown: pick_bool(v, "markdown", d.markdown),
            checks_aside: pick_bool(v, "checks_aside", d.checks_aside),
            checks_count: pick_bool(v, "checks_count", d.checks_count),
            checks_width: pick_num(v, "checks_width", d.checks_width, 280.0, 1000.0).round(),
            module_git: pick_bool(v, "module_git", d.module_git),
            git_stamp: pick_bool(v, "git_stamp", d.git_stamp),
            git_stale: pick_bool(v, "git_stale", d.git_stale),
            lists_scale: pick_num(v, "lists_scale", d.lists_scale, 0.4, 2.5),
            top_scale: pick_num(v, "top_scale", d.top_scale, 0.6, 1.8),
            zoom_wheel: pick_bool(v, "zoom_wheel", d.zoom_wheel),
            zoom_step: pick_num(v, "zoom_step", d.zoom_step, 0.01, 0.5),
            pinch_zoom: pick_bool(v, "pinch_zoom", d.pinch_zoom),
            pinch_speed: pick_num(v, "pinch_speed", d.pinch_speed, 0.1, 5.0),
            sticky_add: pick_bool(v, "sticky_add", d.sticky_add),
            sidebar_width: pick_num(v, "sidebar_width", d.sidebar_width, 180.0, 700.0).round(),
            sidebar_hidden: pick_bool(v, "sidebar_hidden", d.sidebar_hidden),
            ai_side_width: pick_num(v, "ai_side_width", d.ai_side_width, 220.0, 900.0).round(),
            hidden_silent: pick_bool(v, "hidden_silent", d.hidden_silent),
            tag_catalog: pick_tags(v),
            details_tag_added: pick_bool(v, "details_tag_added", d.details_tag_added),
            module_update: pick_bool(v, "module_update", d.module_update),
            update_asked: pick_bool(v, "update_asked", d.update_asked),
            nightly_quiet: pick_bool(v, "nightly_quiet", d.nightly_quiet),
            update_auto: pick_bool(v, "update_auto", d.update_auto),
            update_hours: pick_num(v, "update_hours", d.update_hours, 1.0, 8_760.0),
            update_skip: v.get("update_skip").and_then(Value::as_str).filter(|s| s.len() <= 20 && s.chars().all(|c| c.is_ascii_digit() || c == '.')).unwrap_or("").to_string(),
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
            "places_seconds": [5, 3_600],
            "inbox_cut": [100, 100_000],
            "undo_limit": [0, 1000],
            "drag_scroll": [0, 5],
            "notify_volume": [0, 1],
            "notify_seconds": [1, 120],
            "widget_opacity": [0.15, 1],
            "overlay_width": [260, 1200],
            "lists_scale": [0.4, 2.5],
            "top_scale": [0.6, 1.8],
            "zoom_step": [0.01, 0.5],
            "pinch_speed": [0.1, 5],
            "sidebar_width": [180, 700],
            "ai_side_width": [220, 900],
            "checks_width": [280, 1000],
            "update_hours": [1, 8760]
        })
    }
}
