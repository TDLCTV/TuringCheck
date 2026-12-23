//! Where TuringCheck keeps its own data (settings, embedded files, models): next to the program, in the folder of the
//! user, or in any folder they chose. The choice is written outside the program folder, one per copy of the program.

use crate::settings::Config;
use crate::util::{path_key, write_atomic};
use crate::{err, Res};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// What TuringCheck itself writes in its data folder; nothing else is ever copied or deleted.
const OWN: [&str; 6] = ["config.json", "session.json", "templates", "files", "update.json", "updates"];

/// Returns true when files can be written in a folder (it is created if needed).
fn writable(dir: &Path) -> bool {
    let probe = dir.join(".write-test");
    let ok = fs::create_dir_all(dir).is_ok() && fs::write(&probe, b"").is_ok();
    let _ = fs::remove_file(&probe);
    ok
}

/// Returns the folder of the program.
pub fn program_dir() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf))
}

/// Renames the folder left under the former name of the program; keeps using it when it cannot be renamed.
fn adopt(wanted: PathBuf, former: &str) -> PathBuf {
    let old = wanted.with_file_name(former);
    if wanted.exists() || !old.is_dir() || std::fs::rename(&old, &wanted).is_ok() {
        return wanted;
    }
    old
}

/// Returns the data folder next to the program.
pub fn beside_dir() -> Option<PathBuf> {
    program_dir().map(|d| adopt(d.join("TuringCheckData"), "CheckdeckData"))
}

/// Returns the folder where the programs of the user account keep their data.
pub fn account_dir() -> Option<PathBuf> {
    let home = |sub: &str| std::env::var("HOME").ok().map(|h| PathBuf::from(h).join(sub));
    if cfg!(windows) {
        std::env::var("APPDATA").ok().map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        home("Library/Application Support")
    } else {
        // An empty or relative value must be ignored (XDG base directory specification).
        std::env::var("XDG_CONFIG_HOME").ok().map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| home(".config"))
    }
}

/// Returns the TuringCheck folder of the user account.
pub fn user_dir() -> Option<PathBuf> {
    account_dir().map(|d| adopt(d.join("TuringCheck"), "Checkdeck"))
}

/// Returns the file that remembers the chosen folder (`TURINGCHECK_LOCATION` replaces it, for the tests).
fn choice_file() -> Option<PathBuf> {
    match std::env::var("TURINGCHECK_LOCATION") {
        Ok(p) if !p.trim().is_empty() => Some(PathBuf::from(p)),
        _ => user_dir().map(|d| d.join("location.json")),
    }
}

/// Writes a folder one single way, also when it is reached by a drive letter or by its network name.
fn real_key(dir: &Path) -> String {
    // A folder that does not exist yet is named from its closest parent that does.
    let real = dir.ancestors().find_map(|a| Some(fs::canonicalize(a).ok()?.join(dir.strip_prefix(a).ok()?)));
    path_key(real.unwrap_or_else(|| dir.to_path_buf()).to_string_lossy().trim_end_matches(['\\', '/']))
}

/// Returns the key of this copy of the program in the choice file. The window and the AI tool may be started by
/// different paths to the same folder: both must find the same choice.
fn program_key() -> String {
    program_dir().map(|d| real_key(&d)).unwrap_or_default()
}

/// Reads the choice file: one entry per copy of the program.
fn choices() -> Value {
    choice_file().and_then(|f| fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str::<Value>(&t).ok()).filter(Value::is_object).unwrap_or_else(|| json!({}))
}

/// Writes the choice of this copy of the program (`Null` removes it).
fn save_choice(entry: Value) -> Res<()> {
    let Some(file) = choice_file() else { return err("data_folder", "No folder for this user account") };
    let mut all = choices();
    if entry.is_null() {
        all.as_object_mut().map(|o| o.remove(&program_key()));
    } else {
        all[program_key()] = entry;
    }
    write_atomic(&file, format!("{all:#}").as_bytes()).map_err(|e| format!("config_write|{e}"))
}

/// Returns true when the program was put in place by an installer, and is not a portable copy: its folder then belongs to
/// the system, and an update or an uninstall may empty it.
pub fn installed() -> bool {
    let Some(dir) = program_dir() else { return false };
    if cfg!(windows) {
        dir.join("unins000.exe").is_file()
    } else {
        dir.starts_with("/usr") || dir.starts_with("/opt")
    }
}

/// Moves the data that an earlier version kept beside an installed program to the folder of the user account; nothing
/// happens when that folder already holds data, or when the copy fails.
pub fn bring_data(beside: &Path, user: &Path) {
    if !beside.join("config.json").is_file() || user.join("config.json").is_file() {
        return;
    }
    // `config.json` goes last: a copy that stopped halfway is tried again at the next start.
    for name in OWN.iter().rev().filter(|n| beside.join(n).exists()) {
        if fs::create_dir_all(user).and_then(|_| copy_all(&beside.join(name), &user.join(name))).is_err() {
            return;
        }
    }
    remove_own(beside, false);
}

/// Deletes what TuringCheck wrote in a data folder, then the folder itself when nothing else is in it.
fn remove_own(dir: &Path, keep_files: bool) {
    for name in OWN.iter().filter(|n| !(keep_files && **n == "files")) {
        let path = dir.join(name);
        let _ = if path.is_dir() { fs::remove_dir_all(&path) } else { fs::remove_file(&path) };
    }
    let _ = fs::remove_dir(dir);
}

/// Returns the kind of folder used when the user chose nothing: `user` once installed, `beside` for a portable copy.
fn default_kind() -> &'static str {
    if installed() { "user" } else { "beside" }
}

/// Returns the data folder to use: `TURINGCHECK_DATA`, then the folder chosen by the user, then `TuringCheckData` next to
/// a portable program, or the folder of the user account when the program is installed or its folder cannot be written.
pub fn default_data_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("TURINGCHECK_DATA") {
        if !custom.trim().is_empty() {
            return PathBuf::from(custom);
        }
    }
    // A chosen folder that is missing for a moment (network, USB) is still returned: starting afresh elsewhere would look like a loss.
    if let Some(dir) = choices()[program_key()]["dir"].as_str().filter(|d| !d.trim().is_empty()) {
        return PathBuf::from(dir);
    }
    let beside = beside_dir();
    if installed() {
        if let Some(user) = user_dir() {
            if let Some(old) = &beside {
                bring_data(old, &user);
            }
            return user;
        }
    }
    if let Some(dir) = beside.as_ref().filter(|d| writable(d)) {
        return dir.clone();
    }
    user_dir().or(beside).unwrap_or_else(|| PathBuf::from("TuringCheckData"))
}

/// Returns `beside`, `user` or `custom` for a data folder, as shown in the settings.
pub fn kind_of(dir: &Path) -> &'static str {
    let is = |other: Option<PathBuf>| other.map(|o| real_key(&o) == real_key(dir)).unwrap_or(false);
    if is(beside_dir()) {
        "beside"
    } else if is(user_dir()) {
        "user"
    } else {
        "custom"
    }
}

/// Copies a file or a folder with everything below it.
fn copy_all(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy_all(&entry.path(), &to.join(entry.file_name()))?;
        }
        return Ok(());
    }
    fs::copy(from, to).map(|_| ())
}

/// Chooses another data folder and copies the data there. `kind` is `beside`, `user` or `custom` (with `folder`).
/// The program must then restart; the old data goes away at that moment when `remove_old` is true.
/// A folder that already holds TuringCheck data is refused, unless `use_existing` asks to use it as it is.
pub fn change(current: &Path, kind: &str, folder: &str, use_existing: bool, remove_old: bool) -> Res<PathBuf> {
    if std::env::var("TURINGCHECK_DATA").map(|v| !v.trim().is_empty()).unwrap_or(false) {
        return err("data_forced", "The variable TURINGCHECK_DATA already sets the folder");
    }
    let target = match kind {
        "beside" => beside_dir(),
        "user" => user_dir(),
        _ => {
            let chosen = PathBuf::from(folder.trim().trim_matches('"'));
            if !chosen.is_absolute() {
                return err("data_folder", "Choose a full folder path");
            }
            // A folder that holds other things gets a folder of its own inside it.
            let busy = fs::read_dir(&chosen).map(|mut d| d.next().is_some()).unwrap_or(false);
            Some(if busy && !chosen.join("config.json").is_file() { chosen.join("TuringCheckData") } else { chosen })
        }
    };
    let Some(target) = target else { return err("data_folder", "This folder is not available") };
    let (a, b) = (real_key(current), real_key(&target));
    if a == b {
        return Ok(target);
    }
    let sep = std::path::MAIN_SEPARATOR;
    if a.starts_with(&format!("{b}{sep}")) || b.starts_with(&format!("{a}{sep}")) {
        return err("data_folder", "The new folder cannot be inside the old one, or the reverse");
    }
    if !writable(&target) {
        return err("data_folder", format!("Files cannot be written in {}", target.display()));
    }
    if real_key(&target) == a {
        return Ok(target);
    }
    let existing = target.join("config.json").is_file();
    if existing && !use_existing {
        return err("data_exists", "This folder already holds TuringCheck data");
    }
    if !existing {
        // `config.json` goes last: a copy that stopped halfway is never taken for a complete one.
        for name in OWN.iter().rev().filter(|n| current.join(n).exists()) {
            copy_all(&current.join(name), &target.join(name)).map_err(|e| format!("data_copy|{e}"))?;
        }
    }
    let default_again = kind == default_kind();
    let old = if remove_old && !existing { json!(current.to_string_lossy()) } else { Value::Null };
    save_choice(if default_again && old.is_null() { Value::Null } else { json!({ "dir": target.to_string_lossy(), "remove": old }) })?;
    Ok(target)
}

/// Finishes a change of folder at the next start: deletes the old data once the new folder is in use.
pub fn finish_change(current: &Path) {
    let entry = choices()[program_key()].clone();
    let Some(old) = entry["remove"].as_str().map(PathBuf::from) else { return };
    if real_key(&old) == real_key(current) || !current.join("config.json").is_file() {
        return;
    }
    // The folder of the user account may also hold the embedded files, by a setting of its own.
    let shared = kind_of(&old) == "user" && Config::load(current).settings.files_location == "appdata";
    remove_own(&old, shared);
    let _ = save_choice(if kind_of(current) == default_kind() { Value::Null } else { json!({ "dir": current.to_string_lossy() }) });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The data left beside an installed program goes to the user account once, and never replaces data already there.
    #[test]
    fn data_leaves_the_program_folder() {
        let root = std::env::temp_dir().join(format!("turingcheck-move-{}", crate::util::new_id()));
        let (beside, user) = (root.join("beside"), root.join("user"));
        fs::create_dir_all(beside.join("files/p/attachments")).unwrap();
        fs::write(beside.join("files/p/attachments/a.png"), "x").unwrap();
        fs::write(beside.join("config.json"), "{}").unwrap();
        bring_data(&beside, &user);
        assert!(user.join("files/p/attachments/a.png").is_file() && user.join("config.json").is_file());
        assert!(!beside.exists());
        fs::create_dir_all(&beside).unwrap();
        fs::write(beside.join("config.json"), "other").unwrap();
        bring_data(&beside, &user);
        assert_eq!(fs::read_to_string(user.join("config.json")).unwrap(), "{}");
        assert!(beside.join("config.json").is_file());
        fs::remove_dir_all(root).unwrap();
    }
}
