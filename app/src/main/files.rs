//! File pickers and the file explorer of the system.

use super::*;

/// Opens the system folder picker and returns the chosen folder.
#[tauri::command(async)]
pub(super) fn pick_folder() -> Option<String> {
    rfd::FileDialog::new().pick_folder().map(|p| p.to_string_lossy().to_string())
}

/// Asks where to write an export file and returns the chosen path.
#[tauri::command(async)]
pub(super) fn pick_save(name: String) -> Option<String> {
    rfd::FileDialog::new().set_file_name(name).add_filter("TuringCheck (.zip)", &["zip"]).save_file().map(|p| p.to_string_lossy().to_string())
}

/// Asks for an export file to import and returns its path.
#[tauri::command(async)]
pub(super) fn pick_export() -> Option<String> {
    rfd::FileDialog::new().add_filter("TuringCheck (.zip)", &["zip"]).pick_file().map(|p| p.to_string_lossy().to_string())
}

/// Opens the file explorer on a folder, or on the folder of a file with that file selected.
pub(super) fn explore(target: &Path) -> Result<(), String> {
    if !target.exists() {
        return Err("file_missing|This file no longer exists".into());
    }
    let mut command = if cfg!(windows) {
        let mut c = Command::new("explorer");
        if target.is_file() {
            // Explorer only understands the quotes around the path, not around the whole argument.
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                let mut plain = target.to_string_lossy().replace('/', "\\");
                if let Some(rest) = plain.strip_prefix("\\\\?\\UNC\\") {
                    plain = format!("\\\\{rest}");
                } else if let Some(rest) = plain.strip_prefix("\\\\?\\") {
                    plain = rest.to_string();
                }
                c.raw_arg(format!("/select,\"{plain}\""));
            }
        } else {
            c.arg(target);
        }
        c
    } else {
        if target.is_file() && select_in_file_manager(target) {
            return Ok(());
        }
        let mut c = Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" });
        c.arg(if target.is_file() { target.parent().unwrap_or(target) } else { target });
        c
    };
    let mut child = command.spawn().map_err(|e| format!("reveal|{e}"))?;
    // Waiting for its end keeps no dead process behind on Linux.
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Asks the file manager of a Linux desktop to open the folder of a file with that file selected; false when it cannot.
pub(super) fn select_in_file_manager(target: &Path) -> bool {
    if !cfg!(target_os = "linux") {
        return false;
    }
    let Ok(full) = std::fs::canonicalize(target) else { return false };
    Command::new("dbus-send")
        .args(["--session", "--print-reply", "--reply-timeout=3000", "--dest=org.freedesktop.FileManager1", "/org/freedesktop/FileManager1", "org.freedesktop.FileManager1.ShowItems"])
        .arg(format!("array:string:{}", file_url(&full.to_string_lossy())))
        .arg("string:")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Writes a full path as a `file://` address, with every special character encoded.
pub(super) fn file_url(path: &str) -> String {
    let mut out = String::from("file://");
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Shows the data folder of a project, or one of its embedded files, in the file explorer.
#[tauri::command(async)]
pub(super) fn reveal(state: State<AppState>, path: String, file: String) -> Result<(), String> {
    let project = open(&state.ctx, &Config::load(&state.ctx.data_dir), &path)?;
    let target = if file.is_empty() { project.base() } else { project.attachment_path(&file)? };
    explore(&target)
}

/// Shows a file or a folder in the file explorer, only when it is in the data of TuringCheck, in a project or a workspace
/// of the list, or is an export file written during this session.
#[tauri::command(async)]
pub(super) fn reveal_path(state: State<AppState>, file: String) -> Result<(), String> {
    let target = Path::new(&file);
    let exported = state.exports.lock().unwrap_or_else(|p| p.into_inner()).iter().any(|e| e == target);
    if !exported && !may_reveal(&state.ctx, target) {
        return Err("reveal|This place is not one of TuringCheck".into());
    }
    explore(target)
}
