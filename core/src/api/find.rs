//! Finds the projects on the disk and opens them.

use super::*;

/// Returns true when a folder is a project: it has a usual project file, or TuringCheck data.
/// A sub-folder that is merely *named* `turingcheck` (a project of that name) does not count.
pub(super) fn is_project_dir(dir: &Path) -> bool {
    MARKERS.iter().any(|m| dir.join(m).exists()) || has_data(dir)
}

/// Returns true when a folder holds TuringCheck data (and not a project that happens to be named `turingcheck`).
pub(super) fn has_data(dir: &Path) -> bool {
    let data = dir.join(DIR);
    (data.join("checklists").is_dir() && !name_taken(&data))
        || LEGACY_DIRS.iter().chain([&HIDDEN_DIR]).any(|n| dir.join(n).join("checklists").is_dir() && !name_taken(&dir.join(n)))
}

/// Lists the project folders found below a workspace folder.
pub fn scan_workspace(root: &Path, depth: usize) -> Vec<Value> {
    const SKIP: [&str; 6] = ["node_modules", "target", "dist", "build", "vendor", "release"];
    /// Walks one level of folders and collects the projects.
    fn walk(dir: &Path, left: usize, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        let mut dirs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        dirs.sort();
        for d in dirs {
            let name = d.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if name.starts_with('.') || name.starts_with('_') || SKIP.contains(&name.as_str()) || out.len() >= 500 {
                continue;
            }
            if is_project_dir(&d) {
                out.push(d);
            } else if left > 1 {
                walk(&d, left - 1, out);
            }
        }
    }
    let mut found = Vec::new();
    walk(root, depth.max(1), &mut found);
    found
        .iter()
        .map(|p| {
            let path = p.to_string_lossy().to_string();
            json!({ "name": folder_name(&path), "path": path, "initialized": has_data(p), "linked": instructions::is_linked(p) })
        })
        .collect()
}

/// Lists the projects of the sidebar and the initialized projects of the workspaces.
pub(super) fn known_projects(cfg: &Config) -> Vec<String> {
    let depth = cfg.settings.workspace_scan_depth as usize;
    let mut paths = cfg.projects.clone();
    for w in &cfg.workspaces {
        paths.extend(scan_workspace(Path::new(w), depth).iter().filter(|p| p["initialized"] == true).filter_map(|p| p["path"].as_str().map(String::from)));
    }
    let mut seen = std::collections::HashSet::new();
    paths.retain(|p| seen.insert(path_key(p)));
    paths
}

/// Lists the known projects without the ones that are only in a workspace where they are hidden (when the settings leave
/// them out of the counters). The open project is always listed.
pub(super) fn watched_projects(cfg: &Config) -> Vec<String> {
    let mut all = known_projects(cfg);
    if cfg.settings.hidden_silent && !cfg.hidden.is_empty() {
        let depth = cfg.settings.workspace_scan_depth as usize;
        let mut hidden = Vec::new();
        let mut shown: Vec<String> = cfg.projects.iter().chain([&cfg.last_project]).map(|p| path_key(p)).collect();
        for w in &cfg.workspaces {
            for p in scan_workspace(Path::new(w), depth).iter().filter_map(|p| p["path"].as_str()) {
                if cfg.is_hidden(w, p) { hidden.push(path_key(p)) } else { shown.push(path_key(p)) }
            }
        }
        all.retain(|p| !hidden.contains(&path_key(p)) || shown.contains(&path_key(p)));
    }
    all
}

/// Opens a project with the storage place of its embedded files and the answer given about the pointers.
pub fn open(ctx: &Ctx, cfg: &Config, path: &str) -> Res<Project> {
    let mut p = Project::new(path)?;
    let key = format!("{}-{}", slugify(&folder_name(path)), stable_hash(&path_key(path)));
    let inside = p.base();
    let app = ctx.data_dir.join("files").join(&key);
    let account = location::account_dir().unwrap_or_else(|| ctx.data_dir.clone());
    let appdata = account.join("TuringCheck").join("files").join(&key);
    let temp = std::env::temp_dir().join("TuringCheck").join("files").join(&key);
    // Where the files were kept under the former name: they are brought back like after a change of setting.
    let former = [account, std::env::temp_dir()].map(|d| d.join("Checkdeck").join("files").join(&key));
    p.files = match cfg.settings.files_location.as_str() {
        "project" => inside.clone(),
        "appdata" => appdata.clone(),
        "temp" => temp.clone(),
        _ => app.clone(),
    };
    p.other_files = vec![inside, app, appdata, temp];
    p.other_files.extend(former);
    p.pointers = match cfg.settings.pointer_mode.as_str() {
        "auto" => Some(true),
        "never" => Some(false),
        _ => cfg.pointer_choice.get(&path_key(path)).copied(),
    };
    p.light_guide = cfg.guide_choice.get(&path_key(path)).unwrap_or(&cfg.settings.guide_style) == "light";
    p.inbox = cfg.inbox_choice.get(&path_key(path)).unwrap_or(&cfg.settings.inbox_style).clone();
    p.inbox_custom = cfg.inbox_custom.get(&path_key(path)).unwrap_or(&cfg.settings.inbox_custom).clone();
    p.inbox_cut = cfg.settings.inbox_cut as usize;
    Ok(p)
}
