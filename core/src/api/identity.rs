//! Follows the projects whose folder was renamed, moved or copied, so that two folders never share the same notes.

use super::*;
use crate::store::move_into;

/// File holding the identifier of a project, inside its data folder. It is kept out of git: a clone is a new project.
const ID_FILE: &str = "project.id";

/// Returns the identifier written in a project folder, if it has one.
fn read_id(path: &str) -> Option<String> {
    let base = Project::new(path).ok()?.base();
    let text = fs::read_to_string(base.join(ID_FILE)).ok()?;
    Some(text.trim().to_string()).filter(|id| is_safe_id(id))
}

/// Writes the identifier of a project and keeps git away from it.
fn write_id(path: &str, id: &str) -> bool {
    let Ok(project) = Project::new(path) else { return false };
    let base = project.base();
    let ignore = base.join(".gitignore");
    let mut text = fs::read_to_string(&ignore).unwrap_or_default();
    if !text.lines().any(|l| l.trim() == ID_FILE) {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(ID_FILE);
        text.push('\n');
        if write_atomic(&ignore, text.as_bytes()).is_err() {
            return false;
        }
    }
    write_atomic(&base.join(ID_FILE), id.as_bytes()).is_ok()
}

/// Returns true when a folder is there and holds TuringCheck data.
fn present(path: &str) -> bool {
    Path::new(path).is_dir() && has_data(Path::new(path))
}

/// Copies the files of a folder that the target does not have yet.
fn copy_missing(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        for entry in fs::read_dir(from)?.flatten() {
            copy_missing(&entry.path(), &to.join(entry.file_name()))?;
        }
    } else if from.is_file() && !to.exists() {
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(from, to)?;
    }
    Ok(())
}

/// Gives a moved (or copied) project the embedded files kept outside of its folder under its former path.
fn follow_files(ctx: &Ctx, from: &str, to: &str, copy: bool) {
    for root in files_roots(ctx) {
        let (old, new) = (root.join(files_key(from)), root.join(files_key(to)));
        if old == new || !old.is_dir() {
            continue;
        }
        if copy {
            let _ = copy_missing(&old, &new);
        } else if move_into(&old, &new).is_ok() {
            let _ = fs::remove_dir_all(&old);
        }
    }
}

/// Replaces the former path of a project everywhere the configuration names it.
fn remap(cfg: &mut Config, from: &str, to: &str) {
    let (old, new) = (path_key(from), path_key(to));
    for p in cfg.projects.iter_mut().filter(|p| path_key(p) == old) {
        *p = to.to_string();
    }
    let mut seen = std::collections::HashSet::new();
    cfg.projects.retain(|p| seen.insert(path_key(p)));
    if path_key(&cfg.last_project) == old {
        cfg.last_project = to.to_string();
    }
    if let Some(v) = cfg.pointer_choice.remove(&old) {
        cfg.pointer_choice.insert(new.clone(), v);
    }
    if let Some(v) = cfg.guide_choice.remove(&old) {
        cfg.guide_choice.insert(new.clone(), v);
    }
    if let Some(v) = cfg.inbox_choice.remove(&old) {
        cfg.inbox_choice.insert(new.clone(), v);
    }
    if let Some(v) = cfg.inbox_custom.remove(&old) {
        cfg.inbox_custom.insert(new.clone(), v);
    }
    if let Some(v) = cfg.place_tags.remove(&old) {
        cfg.place_tags.insert(new.clone(), v);
    }
    for p in cfg.hidden.values_mut().flatten().filter(|p| **p == old) {
        *p = new.clone();
    }
}

/// Looks for moved and copied projects; returns the moves as (former path, new path).
pub(super) fn follow_projects(ctx: &Ctx, cfg: &mut Config) -> Vec<(String, String)> {
    let mut paths = known_projects(cfg);
    // A renamed project that is not in a workspace is looked for beside its former folder.
    let mut parents = std::collections::BTreeSet::new();
    for (old, id) in &cfg.project_ids {
        if let (false, Some(parent)) = (present(old), Path::new(old).parent()) {
            parents.insert((parent.to_path_buf(), id.clone()));
        }
    }
    for (parent, id) in parents {
        let Ok(entries) = fs::read_dir(parent) else { continue };
        for p in entries.flatten().map(|e| e.path().to_string_lossy().to_string()) {
            if present(&p) && read_id(&p).as_deref() == Some(id.as_str()) {
                paths.push(p);
            }
        }
    }
    let known = |cfg: &Config, p: &str| cfg.project_ids.keys().find(|k| same_path(k, p)).cloned();
    // The folders already registered come first: they keep their identifier.
    paths.sort_by_key(|p| known(cfg, p).is_none());
    let mut moves = Vec::new();
    let mut done = std::collections::HashSet::new();
    for p in paths {
        if !done.insert(path_key(&p)) || !present(&p) {
            continue;
        }
        let entry = known(cfg, &p);
        let found = read_id(&p);
        let mut id = match found.clone().or_else(|| entry.as_ref().map(|k| cfg.project_ids[k].clone())) {
            Some(id) => id,
            None => new_id(),
        };
        if found.is_none() && !write_id(&p, &id) {
            continue;
        }
        if entry.is_none() {
            let others: Vec<String> = cfg.project_ids.iter().filter(|(k, v)| **v == id && !same_path(k, &p)).map(|(k, _)| k.clone()).collect();
            if let Some(original) = others.iter().find(|o| present(o) && read_id(o).as_deref() == Some(id.as_str())) {
                // A copy, unless both paths lead to the same folder (two drive letters of a network share).
                let fresh = new_id();
                if !write_id(&p, &fresh) {
                    continue;
                }
                if read_id(original).as_deref() == Some(fresh.as_str()) {
                    write_id(&p, &id);
                } else {
                    follow_files(ctx, original, &p, true);
                    id = fresh;
                }
            } else if let Some(old) = others.iter().find(|o| !present(o)) {
                follow_files(ctx, old, &p, false);
                remap(cfg, old, &p);
                cfg.project_ids.remove(old);
                moves.push((old.clone(), p.clone()));
            }
        }
        if let Some(k) = entry {
            cfg.project_ids.remove(&k);
        }
        cfg.project_ids.insert(p, id);
    }
    moves
}

/// Creates the data folder and the AI instruction files of the workspace projects that do not have them yet.
pub(super) fn init_new_projects(ctx: &Ctx, cfg: &Config) -> usize {
    let mut made = 0;
    for w in &cfg.workspaces {
        for found in scan_workspace(Path::new(w), cfg.settings.workspace_scan_depth as usize) {
            let path = found["path"].as_str().unwrap_or("");
            if found["initialized"] == true || cfg.is_hidden(w, path) {
                continue;
            }
            let Ok(mut project) = open(ctx, cfg, path) else { continue };
            // The setting asks for the files; "never" and a refusal given before still win for the pointers.
            project.pointers = Some(cfg.settings.pointer_mode != "never" && cfg.pointer_choice.get(&path_key(path)) != Some(&false));
            if project.ensure(&cfg.settings).and_then(|_| project.write_inbox()).is_ok() {
                made += 1;
            }
        }
    }
    made
}
