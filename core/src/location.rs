//! Where TuringCheck keeps its own data (settings, embedded files, models): next to the program, in the folder of the
//! user, or in any folder they chose. The choice is written outside the program folder, one per copy of the program.

use crate::settings::Config;
use crate::util::{path_key, write_atomic};
use crate::{err, Res};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// What TuringCheck itself writes in its data folder; nothing else is ever copied or deleted.
const OWN: [&str; 4] = ["config.json", "session.json", "templates", "files"];

/// Returns true when files can be written in a folder (it is created if needed).
fn writable(dir: &Path) -> bool {
    let probe = dir.join(".write-test");
    let ok = fs::create_dir_all(dir).is_ok() && fs::write(&probe, b"").is_ok();
    let _ = fs::remove_file(&probe);
    ok
}

/// Returns the folder of the program.
fn program_dir() -> Option<PathBuf> {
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

/// Returns the TuringCheck folder of the user account.
pub fn user_dir() -> Option<PathBuf> {
    let home = |sub: &str| std::env::var("HOME").map(|h| PathBuf::from(h).join(sub));
    let user = if cfg!(windows) {
        std::env::var("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        home("Library/Application Support")
    } else {
        std::env::var("XDG_CONFIG_HOME").map(PathBuf::from).or_else(|_| home(".config"))
    };
    user.ok().map(|d| adopt(d.join("TuringCheck"), "Checkdeck"))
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

/// Returns the data folder to use: `TURINGCHECK_DATA`, then the folder chosen by the user, then `TuringCheckData` next to
/// the program, or the folder of the user account when that place cannot be written.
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
    if a.starts_with(&format!("{b}\\")) || b.starts_with(&format!("{a}\\")) {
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
    let default_again = kind == "beside";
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
    for name in OWN.iter().filter(|n| !(shared && **n == "files")) {
        let path = old.join(name);
        let _ = if path.is_dir() { fs::remove_dir_all(&path) } else { fs::remove_file(&path) };
    }
    let _ = fs::remove_dir(&old);
    let _ = save_choice(if kind_of(current) == "beside" { Value::Null } else { json!({ "dir": current.to_string_lossy() }) });
}
