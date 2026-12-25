//! Links on the disk (symbolic links, and junctions on Windows) are never followed inside the data of a project:
//! a checklist folder received from someone else could point anywhere on the computer.

use std::fs;
use std::io;
use std::path::Path;

/// Returns true when a path is itself a symbolic link or a junction (a missing path is not one).
pub fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).map(|m| m.file_type().is_symlink()).unwrap_or(false)
}

/// Returns true for a real folder: one that exists and is not reached through a link at its own name.
pub fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).map(|m| m.is_dir() && !m.file_type().is_symlink()).unwrap_or(false)
}

/// Returns true for a real file: one that exists and is not a link.
pub fn is_real_file(path: &Path) -> bool {
    fs::symlink_metadata(path).map(|m| m.is_file() && !m.file_type().is_symlink()).unwrap_or(false)
}

/// Removes a link itself, never what it points at.
pub fn unlink(path: &Path) -> io::Result<()> {
    // A link to a folder is removed as a folder on Windows, as a file elsewhere.
    fs::remove_file(path).or_else(|_| fs::remove_dir(path))
}

/// Returns true when `path`, or one of its parents below `base`, is a link. `base` itself is not looked at.
pub fn link_below(base: &Path, path: &Path) -> bool {
    let Ok(rest) = path.strip_prefix(base) else { return true };
    let mut current = base.to_path_buf();
    rest.components().any(|part| {
        current.push(part);
        is_link(&current)
    })
}

/// Returns true when `path` is a real folder placed directly in `parent`, itself reached without any link below `base`.
pub fn is_child_dir(base: &Path, parent: &Path, path: &Path) -> bool {
    path.parent() == Some(parent) && is_real_dir(path) && !link_below(base, path)
}

/// Returns the total size in bytes of every real file below a folder; links are not counted nor followed.
pub fn dir_size(path: &Path) -> u64 {
    if !is_real_dir(path) {
        return 0;
    }
    let mut total = 0;
    for entry in fs::read_dir(path).into_iter().flatten().flatten() {
        let p = entry.path();
        match fs::symlink_metadata(&p) {
            Ok(m) if m.file_type().is_symlink() => {}
            Ok(m) if m.is_dir() => total += dir_size(&p),
            Ok(m) => total += m.len(),
            Err(_) => {}
        }
    }
    total
}
