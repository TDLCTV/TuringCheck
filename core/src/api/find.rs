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

/// Returns true for a folder a workspace never looks into.
fn is_skipped(name: &str) -> bool {
    name.starts_with('.') || name.starts_with('_') || ["node_modules", "target", "dist", "build", "vendor", "release"].contains(&name)
}

/// Returns true when a workspace shows a project, without listing its other folders (slow on a network drive).
pub(super) fn workspace_holds(root: &str, project: &str, depth: usize) -> bool {
    let (root_key, key) = (path_key(root), path_key(project));
    let Some(rest) = key.strip_prefix(&root_key).and_then(|r| r.strip_prefix(['\\', '/'])) else { return false };
    let names: Vec<&str> = rest.split(['\\', '/']).filter(|n| !n.is_empty()).collect();
    if names.is_empty() || names.len() > depth.max(1) || names.iter().any(|n| is_skipped(n)) {
        return false;
    }
    // A project inside another project is not listed.
    let above = Path::new(project).ancestors().skip(1).take(names.len() - 1).any(is_project_dir);
    !above && is_project_dir(Path::new(project))
}

/// Lists the paths of the project folders found below a workspace folder.
fn find_projects(root: &Path, depth: usize) -> Vec<PathBuf> {
    /// Walks one level of folders and collects the projects.
    fn walk(dir: &Path, left: usize, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        let mut dirs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        dirs.sort();
        for d in dirs {
            let name = d.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if is_skipped(&name) || out.len() >= 500 {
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
}

/// Describes the project folders found below a workspace folder.
pub fn scan_workspace(root: &Path, depth: usize) -> Vec<Value> {
    find_projects(root, depth)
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
        paths.extend(find_projects(Path::new(w), depth).iter().filter(|p| has_data(p)).map(|p| p.to_string_lossy().to_string()));
    }
    let mut seen = std::collections::HashSet::new();
    paths.retain(|p| seen.insert(path_key(p)));
    paths
}

/// Lists the known projects without the ones that are only in a workspace where they are hidden (when the settings leave
/// them out of the counters). The open project is always listed.
pub(super) fn watched_projects(cfg: &Config) -> Vec<String> {
    without_hidden(cfg, known_projects(cfg))
}

/// Takes the silent hidden projects out of the known ones.
pub(super) fn without_hidden(cfg: &Config, mut all: Vec<String>) -> Vec<String> {
    if cfg.settings.hidden_silent && !cfg.hidden.is_empty() {
        let depth = cfg.settings.workspace_scan_depth as usize;
        let mut hidden = Vec::new();
        let mut shown: Vec<String> = cfg.projects.iter().chain([&cfg.last_project]).map(|p| path_key(p)).collect();
        for w in &cfg.workspaces {
            for p in find_projects(Path::new(w), depth).iter().map(|p| p.to_string_lossy().to_string()) {
                if cfg.is_hidden(w, &p) { hidden.push(path_key(&p)) } else { shown.push(path_key(&p)) }
            }
        }
        all.retain(|p| !hidden.contains(&path_key(p)) || shown.contains(&path_key(p)));
    }
    all
}

/// Returns the name of the folder holding the embedded files of a project kept outside of it.
pub(super) fn files_key(path: &str) -> String {
    format!("{}-{}", slugify(&folder_name(path)), stable_hash(&path_key(path)))
}

/// Lists the places outside of the projects where embedded files can be kept.
pub(super) fn files_roots(ctx: &Ctx) -> [PathBuf; 3] {
    let account = location::account_dir().unwrap_or_else(|| ctx.data_dir.clone());
    [ctx.data_dir.join("files"), account.join("TuringCheck").join("files"), std::env::temp_dir().join("TuringCheck").join("files")]
}

/// Opens a project with the storage place of its embedded files and the answer given about the pointers.
pub fn open(ctx: &Ctx, cfg: &Config, path: &str) -> Res<Project> {
    let mut p = Project::new(path)?;
    let key = files_key(path);
    let inside = p.base();
    let [app, appdata, temp] = files_roots(ctx).map(|r| r.join(&key));
    let account = location::account_dir().unwrap_or_else(|| ctx.data_dir.clone());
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
    p.rules = cfg.settings.tag_catalog.iter().filter(|t| t.has_rule()).cloned().collect();
    Ok(p)
}
