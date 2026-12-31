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

/// Returns the temporary folder of TuringCheck. Where the temporary folder is shared by every user of the computer
/// (Linux), it is a folder of this user alone (`private_dir`).
#[cfg(unix)]
fn private_temp(create: bool) -> Option<PathBuf> {
    private_dir(&std::env::temp_dir(), create)
}

/// Returns the folder of this user alone inside a shared folder (`TuringCheck-<uid>`, mode 0700), made when `create` is
/// true; `None` when it exists and is a link, belongs to someone else, or cannot be closed to the others.
#[cfg(unix)]
fn private_dir(shared: &Path, create: bool) -> Option<PathBuf> {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
    extern "C" {
        fn getuid() -> u32;
    }
    // SAFETY: `getuid` takes no argument, always succeeds and touches no memory.
    let uid = unsafe { getuid() };
    let dir = shared.join(format!("TuringCheck-{uid}"));
    if create {
        let _ = fs::DirBuilder::new().mode(0o700).create(&dir);
    }
    let meta = match fs::symlink_metadata(&dir) {
        Ok(meta) => meta,
        Err(_) => return (!create).then_some(dir),
    };
    if !meta.is_dir() || meta.file_type().is_symlink() || meta.uid() != uid {
        return None;
    }
    if meta.mode() & 0o077 != 0 {
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).ok()?;
    }
    Some(dir)
}

/// Returns the temporary folder of TuringCheck: on this system the temporary folder already belongs to the user.
#[cfg(not(unix))]
fn private_temp(_create: bool) -> Option<PathBuf> {
    Some(std::env::temp_dir().join("TuringCheck"))
}

/// Lists the places outside of the projects where embedded files can be kept. The temporary one falls back on the
/// data folder when it cannot be trusted.
pub(super) fn files_roots(ctx: &Ctx) -> [PathBuf; 3] {
    let account = location::account_dir().unwrap_or_else(|| ctx.data_dir.clone());
    let temp = private_temp(false).map(|d| d.join("files")).unwrap_or_else(|| ctx.data_dir.join("files"));
    [ctx.data_dir.join("files"), account.join("TuringCheck").join("files"), temp]
}

/// Writes an existing file or folder one single way, whatever the letters, the links or the network name used to reach it.
fn real_key(path: &Path) -> Option<String> {
    fs::canonicalize(path).ok().map(|p| path_key(p.to_string_lossy().trim_end_matches(['\\', '/'])))
}

/// Returns true when a path written by `real_key` is another one, or is inside it.
fn within(inner: &str, outer: &str) -> bool {
    inner == outer || inner.strip_prefix(outer).is_some_and(|rest| rest.starts_with(['\\', '/']))
}

/// Checks the project folder an assistant names by itself, and returns the path to use for it. It is accepted when it
/// is one of the `starts` (the folders the assistant was started in) or inside one, a project of the list of
/// TuringCheck, or a project shown by one of its workspaces: an assistant never makes TuringCheck write in any other folder.
pub fn allowed_project(ctx: &Ctx, wanted: &str, starts: &[PathBuf]) -> Res<String> {
    let wanted = tidy_path(wanted);
    let Some(key) = real_key(Path::new(&wanted)).filter(|_| Path::new(&wanted).is_dir()) else {
        return err("folder_missing", format!("Folder not found: {wanted}"));
    };
    if starts.iter().filter_map(|s| real_key(s)).any(|s| within(&key, &s)) {
        return Ok(wanted);
    }
    let cfg = Config::load(&ctx.data_dir);
    let same = |p: &String| real_key(Path::new(p)).as_deref() == Some(key.as_str());
    if let Some(known) = cfg.projects.iter().chain([&cfg.last_project]).find(|p| same(p)) {
        return Ok(known.clone());
    }
    // A workspace is only searched when the folder is inside it: listing one is slow on a network drive.
    let depth = cfg.settings.workspace_scan_depth as usize;
    for w in cfg.workspaces.iter().filter(|w| real_key(Path::new(w)).is_some_and(|w| within(&key, &w))) {
        if let Some(found) = find_projects(Path::new(w), depth).iter().map(|p| p.to_string_lossy().to_string()).find(|p| same(p)) {
            return Ok(found);
        }
    }
    err("project_refused", format!("`project` refused: {wanted} is not a project known to TuringCheck. Accepted: a project opened in TuringCheck or shown by one of its workspaces, the folder you were started in, or a folder inside it. Leave `project` empty to use the folder you work in, or ask the user to open this folder in TuringCheck first"))
}

/// Returns true when the file explorer may be opened on a path for the interface: the data folder of TuringCheck, a
/// folder of embedded files, or something inside a project or a workspace of the list.
pub fn may_reveal(ctx: &Ctx, path: &Path) -> bool {
    let Some(key) = real_key(path) else { return false };
    let cfg = Config::load(&ctx.data_dir);
    let places = cfg.projects.iter().chain(&cfg.workspaces).chain([&cfg.last_project]).filter(|p| !p.trim().is_empty()).map(PathBuf::from);
    let allowed = files_roots(ctx).into_iter().chain([ctx.data_dir.clone()]).chain(places).filter_map(|r| real_key(&r)).any(|r| within(&key, &r));
    allowed
}

/// Opens a project with the storage place of its embedded files and the answer given about the pointers.
pub fn open(ctx: &Ctx, cfg: &Config, path: &str) -> Res<Project> {
    let mut p = Project::new(path)?;
    let key = files_key(path);
    let inside = p.base();
    let [app, appdata, temp] = files_roots(ctx).map(|r| r.join(&key));
    let account = location::account_dir().unwrap_or_else(|| ctx.data_dir.clone());
    // Where the files were kept under the former name: they are brought back like after a change of setting.
    // Nothing is ever read from a temporary folder shared by every user of the computer.
    let mut former = vec![account.join("Checkdeck").join("files").join(&key)];
    if !cfg!(unix) {
        former.push(std::env::temp_dir().join("Checkdeck").join("files").join(&key));
    }
    p.files = match cfg.settings.files_location.as_str() {
        "project" => inside.clone(),
        "appdata" => appdata.clone(),
        // The folder of this user is made now; when it cannot be trusted, the files stay with the data of TuringCheck.
        "temp" => private_temp(true).map(|d| d.join("files").join(&key)).unwrap_or_else(|| app.clone()),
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
    p.aside = cfg.settings.checks_aside;
    p.count_aside = cfg.settings.checks_count;
    p.inbox_cut = cfg.settings.inbox_cut as usize;
    p.rules = cfg.settings.tag_catalog.iter().filter(|t| t.has_rule()).cloned().collect();
    Ok(p)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// The folder of the user in a shared temporary folder is closed to the others, and a link in its place is refused.
    #[test]
    fn the_shared_temporary_folder_gets_a_private_folder() {
        let shared = std::env::temp_dir().join(format!("turingcheck-private-{}", new_id()));
        fs::create_dir_all(&shared).unwrap();
        let expected = private_dir(&shared, false).unwrap();
        assert!(!expected.exists(), "nothing is made before it is needed");
        let dir = private_dir(&shared, true).unwrap();
        assert_eq!((dir.clone(), fs::metadata(&dir).unwrap().permissions().mode() & 0o777), (expected, 0o700));
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o777)).unwrap();
        assert_eq!(private_dir(&shared, false).map(|d| fs::metadata(d).unwrap().permissions().mode() & 0o777), Some(0o700));
        fs::remove_dir(&dir).unwrap();
        let elsewhere = shared.join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &dir).unwrap();
        assert!(private_dir(&shared, true).is_none() && private_dir(&shared, false).is_none());
        fs::remove_dir_all(shared).unwrap();
    }
}
