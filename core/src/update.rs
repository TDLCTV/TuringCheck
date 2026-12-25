//! Optional module: finds new versions on the GitHub releases of TuringCheck, downloads them and puts them in place.
//! It only contacts that repository, sends nothing about the user, refuses a file whose SHA-256 is not the one given by
//! GitHub, and never installs without a click of the user. Nothing here runs while the module is off.

use crate::settings::Settings;
use crate::util::{now_secs, write_atomic};
use crate::{err, location, Res};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

/// Version of this program. A nightly is built with its full name, for example `0.11.2-nightly.20261223`.
pub const CURRENT: &str = match option_env!("TURINGCHECK_NIGHTLY") {
    Some(name) => name,
    None => env!("CARGO_PKG_VERSION"),
};
/// Where the latest release is described: GitHub never gives a nightly there.
const API: &str = "https://api.github.com/repos/TDLCTV/TuringCheck/releases/latest";
/// Where the last releases and nightlies are described, for the copies that are a nightly.
const API_ALL: &str = "https://api.github.com/repos/TDLCTV/TuringCheck/releases?per_page=50";
/// The only place files are taken from.
const FILES: &str = "https://github.com/TDLCTV/TuringCheck/releases/download/";
/// Page of the latest release.
const PAGE: &str = "https://github.com/TDLCTV/TuringCheck/releases/latest";
/// Page of every version, nightlies included.
const PAGE_ALL: &str = "https://github.com/TDLCTV/TuringCheck/releases";
/// Largest file accepted, in bytes.
const MAX_FILE: u64 = 300 * 1024 * 1024;
/// End of the names of the files replaced by a portable update, deleted at the next start.
const OLD: &str = ".old-update";
/// End of the names of the files being put in place.
const NEW: &str = ".new-update";

/// A file downloaded and checked in this session.
#[derive(Clone)]
struct Ready {
    version: String,
    file: PathBuf,
    sha256: String,
}

static READY: Mutex<Option<Ready>> = Mutex::new(None);
static BUSY: AtomicBool = AtomicBool::new(false);
static DONE: AtomicU64 = AtomicU64::new(0);
static TOTAL: AtomicU64 = AtomicU64::new(0);

/// What the window must do once an update is in place.
#[derive(Debug, PartialEq)]
pub enum Next {
    /// The files were replaced: start the program again.
    Restart,
    /// The installer was started: close the program, the installer opens it again.
    Quit,
}

/// Returns the file that is ready to be installed, even after a failure in another thread.
fn ready() -> MutexGuard<'static, Option<Ready>> {
    READY.lock().unwrap_or_else(|p| p.into_inner())
}

/// Returns the address of the releases and the start every file address must have. A debug build can use a local server.
fn source(nightly: bool) -> (String, String) {
    #[cfg(debug_assertions)]
    if let Ok(base) = std::env::var("TURINGCHECK_UPDATE_TEST") {
        if base.starts_with("http://127.0.0.1:") {
            return (format!("{base}/{}", if nightly { "all" } else { "latest" }), format!("{base}/download/"));
        }
    }
    (if nightly { API_ALL } else { API }.to_string(), FILES.to_string())
}

/// Returns the page shown to the user: a nightly shows every version.
pub fn page() -> &'static str {
    if is_nightly(CURRENT) { PAGE_ALL } else { PAGE }
}

/// Returns how this copy can be updated: `installed`, `portable`, or `notify` when only the news can be given.
pub fn kind() -> &'static str {
    if !cfg!(windows) {
        "notify"
    } else if location::installed() {
        "installed"
    } else {
        "portable"
    }
}

/// Returns the name of the release file made for this copy of the program.
fn file_name(version: &str, kind: &str) -> Option<String> {
    match kind {
        "installed" => Some(format!("TuringCheck-{version}-setup.exe")),
        "portable" => Some(format!("TuringCheck-{version}-windows-x64.zip")),
        _ => None,
    }
}

/// Rank of a version: its three numbers, whether it is final, then the day and the number of a nightly.
type Rank = ([u64; 3], bool, [u64; 2]);

/// Reads `1.2.3`, `1.2.3-nightly.20261223` or `1.2.3-nightly.20261223.2` (`v` in front is accepted).
/// A nightly comes before the final version of the same number.
fn rank(version: &str) -> Option<Rank> {
    let list = |text: &str| text.split('.').map(|p| p.parse().ok()).collect::<Option<Vec<u64>>>();
    let version = version.strip_prefix('v').unwrap_or(version);
    let (base, night) = match version.split_once("-nightly.") {
        Some((base, night)) => (base, Some(night)),
        None => (version, None),
    };
    let numbers = list(base)?.try_into().ok()?;
    match night.map(list) {
        None => Some((numbers, true, [0, 0])),
        Some(night) => match night?[..] {
            [day] => Some((numbers, false, [day, 1])),
            [day, n] => Some((numbers, false, [day, n])),
            _ => None,
        },
    }
}

/// Returns true for the name of a nightly.
pub fn is_nightly(version: &str) -> bool {
    rank(version).is_some_and(|r| !r.1)
}

/// Returns true when a version comes after another one.
pub fn is_newer(version: &str, than: &str) -> bool {
    matches!((rank(version), rank(than)), (Some(a), Some(b)) if a > b)
}

/// Returns true when a version can be offered to a copy: a nightly is only offered to a nightly.
fn offered(version: &str, current: &str) -> bool {
    is_newer(version, current) && (!is_nightly(version) || is_nightly(current))
}

/// Returns the version a nightly must be offered: the last final version when it is newer than this copy (a nightly is not
/// meant to be kept then), else the last nightly.
fn newest(list: &Value, current: &str, files: &str, kind: &str) -> Res<Value> {
    let found = list.as_array().into_iter().flatten().filter_map(|v| read_release(v, files, kind).ok());
    let order = |v: &Value| {
        let version = v["version"].as_str().unwrap_or("");
        (!is_nightly(version) && is_newer(version, current), rank(version))
    };
    found.max_by_key(order).ok_or_else(|| "update_none|No usable version was published".to_string())
}

/// Checks the file of a version, whether GitHub just described it or it was read again from `update.json`: its name is
/// the one made for this copy, its address is exactly the one of that name in the release of that version, its
/// fingerprint is a SHA-256 and its size is plausible. Returns its name, address, fingerprint and size.
fn checked_file(version: &str, name: Option<&str>, url: Option<&str>, sha: Option<&str>, size: Option<u64>, files: &str, kind: &str) -> Option<(String, String, String, u64)> {
    let wanted = file_name(version, kind).filter(|_| rank(version).is_some())?;
    let (url, sha, size) = (url?, sha?.to_lowercase(), size.filter(|s| *s > 0 && *s <= MAX_FILE)?);
    // The local test server of a debug build is the only address that is not secure.
    let secure = files.starts_with("https://") || (cfg!(debug_assertions) && files.starts_with("http://127.0.0.1:"));
    let expected = [format!("{files}v{version}/{wanted}"), format!("{files}{version}/{wanted}")];
    let right = name == Some(wanted.as_str()) && secure && expected.iter().any(|e| e == url) && sha.len() == 64 && sha.chars().all(|c| c.is_ascii_hexdigit());
    right.then(|| (wanted, url.to_string(), sha, size))
}

/// Keeps what matters in the answer of GitHub; the file is left out when it cannot be trusted.
fn read_release(v: &Value, files: &str, kind: &str) -> Res<Value> {
    let version = v["tag_name"].as_str().unwrap_or("").trim_start_matches('v').to_string();
    // Only a nightly may be marked as a pre-release.
    if rank(&version).is_none() || v["draft"] == true || (v["prerelease"] == true) != is_nightly(&version) {
        return err("update_answer", "The release has no usable version number");
    }
    let wanted = file_name(&version, kind);
    let file = v["assets"].as_array().into_iter().flatten().find(|a| a["name"].as_str() == wanted.as_deref() && wanted.is_some()).and_then(|a| {
        let sha = a["digest"].as_str().and_then(|d| d.strip_prefix("sha256:"));
        let (name, url, sha, size) = checked_file(&version, a["name"].as_str(), a["browser_download_url"].as_str(), sha, a["size"].as_u64(), files, kind)?;
        Some(json!({ "name": name, "url": url, "sha256": sha, "size": size }))
    });
    Ok(json!({
        "version": version,
        "notes": v["body"].as_str().unwrap_or("").chars().take(20_000).collect::<String>(),
        "date": v["published_at"].as_str().unwrap_or(""),
        "file": file,
    }))
}

/// Opens an address; only secure addresses are accepted (except the local test server of a debug build).
fn get(url: &str, seconds: u64) -> Res<ureq::http::Response<ureq::Body>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(!url.starts_with("http://127.0.0.1:"))
        .user_agent("TuringCheck")
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_global(Some(Duration::from_secs(seconds)))
        .build()
        .into();
    agent.get(url).header("Accept", "application/vnd.github+json, application/octet-stream").call().map_err(|e| match e {
        ureq::Error::StatusCode(404) => "update_none|No release was published".to_string(),
        e => format!("update_network|{e}"),
    })
}

/// Reads what the last look found.
fn load(data: &Path) -> Value {
    fs::read_to_string(data.join("update.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).filter(Value::is_object).unwrap_or_else(|| json!({}))
}

/// Describes the state of the module for the interface.
fn state(data: &Path, settings: &Settings) -> Value {
    let saved = load(data);
    let version = saved["latest"]["version"].as_str().unwrap_or("");
    let newer = offered(version, CURRENT);
    let downloaded = ready().as_ref().is_some_and(|r| r.version == version && r.file.is_file());
    json!({
        "current": CURRENT,
        "kind": kind(),
        "page": page(),
        "nightly": is_nightly(CURRENT),
        "checked": saved["checked"].as_u64().unwrap_or(0),
        "latest": if newer { saved["latest"].clone() } else { Value::Null },
        "skipped": newer && settings.update_skip == version,
        "ready": newer && downloaded,
        "busy": BUSY.load(Ordering::SeqCst),
        "done": DONE.load(Ordering::SeqCst),
        "total": TOTAL.load(Ordering::SeqCst),
    })
}

/// Asks GitHub for the latest version (a nightly looks among the nightlies and the final versions), unless the last look is recent enough and `force` is false.
fn check(data: &Path, settings: &Settings, force: bool) -> Res<()> {
    let last = load(data)["checked"].as_u64().unwrap_or(0);
    let now = now_secs();
    let recent = last <= now && ((now - last) as f64) < settings.update_hours * 3600.0;
    if !force && (!settings.update_auto || recent) {
        return Ok(());
    }
    let nightly = is_nightly(CURRENT);
    let (api, files) = source(nightly);
    let mut answer = get(&api, 30)?;
    let text = answer.body_mut().with_config().limit(4 * 1024 * 1024).read_to_string().map_err(|e| format!("update_network|{e}"))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("update_answer|{e}"))?;
    let latest = if nightly { newest(&v, CURRENT, &files, kind())? } else { read_release(&v, &files, kind())? };
    let saved = json!({ "checked": now, "latest": latest });
    write_atomic(&data.join("update.json"), format!("{saved:#}").as_bytes()).map_err(|e| format!("config_write|{e}"))
}

/// Opens the downloaded file for reading and computes its SHA-256 from that same opening, which is given back at the
/// start of the file. On Windows nothing can write, rename or delete the file while it stays open: what was checked is
/// what is used.
fn open_checked(path: &Path) -> Res<(fs::File, String)> {
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_SHARE_READ alone: other programs may read the file, not change it.
        options.share_mode(1);
    }
    let mut file = options.open(path).map_err(|e| format!("update_file|{e}"))?;
    let mut hash = Sha256::new();
    std::io::copy(&mut file, &mut hash).map_err(|e| format!("update_file|{e}"))?;
    file.rewind().map_err(|e| format!("update_file|{e}"))?;
    Ok((file, hex(&hash.finalize())))
}

/// Writes bytes as hexadecimal text.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Downloads the file of the latest version, and keeps it only when its size and SHA-256 are the announced ones.
fn download(data: &Path) -> Res<()> {
    let latest = load(data)["latest"].clone();
    let version = latest["version"].as_str().unwrap_or("").to_string();
    if !offered(&version, CURRENT) {
        return err("update_none", "There is no newer version");
    }
    let (_, files) = source(false);
    // `update.json` is a file anything could have changed since the look: what it says is checked as strictly as a
    // fresh answer of GitHub.
    let f = &latest["file"];
    if f.is_null() {
        return err("update_unsafe", "This release has no file that can be verified for this copy of TuringCheck");
    }
    let Some((name, url, sha, size)) = checked_file(&version, f["name"].as_str(), f["url"].as_str(), f["sha256"].as_str(), f["size"].as_u64(), &files, kind()) else {
        return err("update_unsafe", "The address of the file is not the expected one");
    };
    let (url, sha) = (url.as_str(), sha.as_str());
    TOTAL.store(size, Ordering::SeqCst);
    DONE.store(0, Ordering::SeqCst);
    let folder = data.join("updates");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).map_err(|e| format!("update_file|{e}"))?;
    let part = folder.join(format!("{name}.part"));
    let mut answer = get(url, 3600)?;
    let mut reader = answer.body_mut().with_config().limit(size + 1).reader();
    let mut out = fs::File::create(&part).map_err(|e| format!("update_file|{e}"))?;
    let (mut hash, mut buffer, mut total) = (Sha256::new(), vec![0u8; 64 * 1024], 0u64);
    loop {
        let n = reader.read(&mut buffer).map_err(|e| format!("update_network|{e}"))?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > size {
            break;
        }
        hash.update(&buffer[..n]);
        out.write_all(&buffer[..n]).map_err(|e| format!("update_file|{e}"))?;
        DONE.store(total, Ordering::SeqCst);
    }
    out.sync_all().map_err(|e| format!("update_file|{e}"))?;
    drop(out);
    if total != size || hex(&hash.finalize()) != sha {
        let _ = fs::remove_dir_all(&folder);
        return err("update_unsafe", "The downloaded file is not the published one: it was deleted");
    }
    let file = folder.join(name);
    fs::rename(&part, &file).map_err(|e| format!("update_file|{e}"))?;
    *ready() = Some(Ready { version, file, sha256: sha.to_string() });
    Ok(())
}

/// Runs a command of the interface. Everything is refused while the module is off.
pub fn command(data: &Path, settings: &Settings, cmd: &str, args: &Value) -> Res<Value> {
    if !settings.module_update {
        return err("module_off", "The update module is off");
    }
    match cmd {
        "update_state" => {}
        "update_check" => check(data, settings, args["force"] == true)?,
        "update_download" => {
            if BUSY.swap(true, Ordering::SeqCst) {
                return err("update_busy", "A download is already running");
            }
            let out = download(data);
            BUSY.store(false, Ordering::SeqCst);
            out?;
        }
        other => return err("unknown_command", format!("Unknown command: {other}")),
    }
    Ok(state(data, settings))
}

/// Puts the downloaded version in place, after a click of the user: starts the installer, or replaces a portable copy.
pub fn install(settings: &Settings) -> Res<Next> {
    if !settings.module_update {
        return err("module_off", "The update module is off");
    }
    let Some(r) = ready().clone() else { return err("update_none", "No downloaded version") };
    // The file is checked again, right before it is used: something may have replaced it since the download. It stays
    // open, closed to any change, until the installer is started or the package is read.
    let (file, sha) = open_checked(&r.file)?;
    if sha != r.sha256 || !offered(&r.version, CURRENT) {
        drop(file);
        *ready() = None;
        let _ = fs::remove_file(&r.file);
        return err("update_unsafe", "The downloaded file was changed: it was deleted");
    }
    if kind() == "installed" {
        std::process::Command::new(&r.file).args(["/SILENT", "/NORESTART", "/RELAUNCH=1"]).spawn().map_err(|e| format!("update_file|{e}"))?;
        drop(file);
        return Ok(Next::Quit);
    }
    let Some(dir) = location::program_dir().filter(|_| kind() == "portable") else {
        return err("update_none", "This copy of TuringCheck is updated by the system");
    };
    replace_files(file, &dir)?;
    *ready() = None;
    Ok(Next::Restart)
}

/// Replaces the files of a portable copy by those of a zip, read from the opening that was just checked. Everything is
/// put back when one of them cannot be replaced.
fn replace_files(zip: fs::File, dir: &Path) -> Res<()> {
    let bad = |e: String| format!("update_file|{e}");
    let mut archive = zip::ZipArchive::new(zip).map_err(|e| bad(e.to_string()))?;
    let mut names: Vec<PathBuf> = Vec::new();
    let result = (|| -> Res<()> {
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).map_err(|e| bad(e.to_string()))?;
            // Windows writes `\` in the names of its zip files.
            let name = entry.name().map_err(|e| bad(e.to_string()))?.replace('\\', "/");
            if name.ends_with('/') {
                continue;
            }
            if name.split('/').any(|p| p.is_empty() || p == "." || p == ".." || p.contains(':')) {
                return err("update_unsafe", "The package holds a file with a wrong name");
            }
            let target = dir.join(&name);
            fs::create_dir_all(target.parent().unwrap_or(dir)).map_err(|e| bad(e.to_string()))?;
            let mut out = fs::File::create(with_end(&target, NEW)).map_err(|e| bad(e.to_string()))?;
            names.push(target);
            std::io::copy(&mut entry.by_ref().take(MAX_FILE), &mut out).and_then(|_| out.sync_all()).map_err(|e| bad(e.to_string()))?;
        }
        if !names.iter().any(|n| n.file_name().is_some_and(|f| f.eq_ignore_ascii_case("TuringCheck.exe"))) {
            return err("update_unsafe", "The package does not hold TuringCheck");
        }
        Ok(())
    })();
    let mut placed: Vec<(&PathBuf, bool)> = Vec::new();
    let result = result.and_then(|_| {
        for target in &names {
            // A running program can be renamed, not overwritten.
            let old = with_end(target, OLD);
            let _ = fs::remove_file(&old);
            let had = target.exists();
            if had {
                fs::rename(target, &old).map_err(|e| bad(format!("{}: {e}", target.display())))?;
            }
            placed.push((target, had));
            fs::rename(with_end(target, NEW), target).map_err(|e| bad(format!("{}: {e}", target.display())))?;
        }
        Ok(())
    });
    if result.is_err() {
        for (target, had) in placed.into_iter().rev() {
            let _ = fs::remove_file(target);
            if had {
                let _ = fs::rename(with_end(target, OLD), target);
            }
        }
        for target in &names {
            let _ = fs::remove_file(with_end(target, NEW));
        }
    }
    result
}

/// Adds an ending to the name of a file.
fn with_end(path: &Path, end: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(end);
    PathBuf::from(name)
}

/// Deletes what an earlier update left: the replaced files of a portable copy and the downloaded file.
pub fn clean(data: &Path) {
    if ready().is_none() && !BUSY.load(Ordering::SeqCst) {
        let _ = fs::remove_dir_all(data.join("updates"));
    }
    if kind() != "portable" {
        return;
    }
    let Some(dir) = location::program_dir() else { return };
    for folder in [dir.clone(), dir.join("docs")] {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(OLD) || name.ends_with(NEW) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Versions are compared as numbers, and anything else is never newer.
    #[test]
    fn versions_are_compared_as_numbers() {
        assert!(is_newer("0.11.0", "0.9.9") && is_newer("v1.0.0", "0.11.0"));
        assert!(!is_newer("0.11.0", "0.11.0") && !is_newer("0.9.0", "0.10.0"));
        assert!(!is_newer("1.0.0-nightly", "0.1.0") && !is_newer("1.0.0-nightly.1.2.3", "0.1.0"));
        assert!(!is_newer("1.0.0-beta", "0.1.0") && !is_newer("", "0.1.0") && !is_newer("9.9", "0.1.0"));
    }

    /// A nightly comes before the final version of its number, after the earlier ones, and is only offered to a nightly.
    #[test]
    fn nightlies_have_their_place() {
        let night = "0.11.2-nightly.20261223";
        assert!(is_newer("0.11.2", night) && is_newer(night, "0.11.1") && !is_newer(night, "0.11.2"));
        assert!(is_newer("0.11.2-nightly.20261224", night) && is_newer("0.11.2-nightly.20261223.2", night) && is_newer("0.11.2-nightly.20261223.10", "0.11.2-nightly.20261223.2"));
        assert!(offered("0.11.3-nightly.20270101", night) && offered("0.11.2", night) && !offered("0.11.3-nightly.20270101", "0.11.2"));
        assert!(is_nightly(night) && !is_nightly("0.11.2"));
    }

    /// A nightly looks at the whole list: a newer final version first, else the last nightly; drafts and odd names are left out.
    #[test]
    fn a_nightly_finds_both_kinds() {
        let one = |tag: &str, pre: bool| json!({ "tag_name": tag, "prerelease": pre, "assets": [] });
        let last = |list: Value| newest(&list, "0.11.2-nightly.20261222", FILES, "installed").map(|v| v["version"].as_str().unwrap().to_string());
        assert_eq!(last(json!([one("v0.11.2-nightly.20261223", true), one("v0.11.2", false), one("v0.11.0", false)])).unwrap(), "0.11.2");
        assert_eq!(last(json!([one("v0.11.3-nightly.20270101", true), one("v0.11.2", false)])).unwrap(), "0.11.2");
        assert_eq!(last(json!([one("v0.11.1", false), one("v0.11.3-nightly.20270102", true), one("v0.11.3-nightly.20270101", true)])).unwrap(), "0.11.3-nightly.20270102");
        assert_eq!(last(json!([one("v0.12.0", true), one("test", true), { "tag_name": "v0.13.0", "draft": true }, one("v0.11.2", false)])).unwrap(), "0.11.2");
        assert!(last(json!([])).unwrap_err().starts_with("update_none"));
        // The file of a nightly carries its full name.
        let (name, sha) = ("TuringCheck-0.11.2-nightly.20261223-setup.exe", format!("sha256:{}", "a".repeat(64)));
        let mut v = release(name, &format!("{FILES}v0.11.2-nightly.20261223/{name}"), json!(sha));
        v["tag_name"] = json!("v0.11.2-nightly.20261223");
        v["prerelease"] = json!(true);
        assert_eq!(newest(&json!([v]), "0.11.1", FILES, "installed").unwrap()["file"]["name"], name);
    }

    /// Builds the answer of GitHub for one file.
    fn release(name: &str, url: &str, digest: Value) -> Value {
        json!({ "tag_name": "v9.1.0", "body": "News", "assets": [{ "name": name, "browser_download_url": url, "digest": digest, "size": 10 }] })
    }

    /// A file without a fingerprint, or hosted elsewhere, is never offered.
    #[test]
    fn only_verifiable_files_are_offered() {
        let sha = format!("sha256:{}", "a".repeat(64));
        let name = "TuringCheck-9.1.0-setup.exe";
        let good = format!("{FILES}v9.1.0/{name}");
        let file = |v: Value, kind: &str| read_release(&v, FILES, kind).unwrap()["file"].clone();
        assert_eq!(file(release(name, &good, json!(sha)), "installed")["sha256"], "a".repeat(64));
        assert!(file(release(name, &good, Value::Null), "installed").is_null());
        assert!(file(release(name, &good, json!("sha1:abc")), "installed").is_null());
        assert!(file(release(name, "https://example.com/TuringCheck-9.1.0-setup.exe", json!(sha)), "installed").is_null());
        assert!(file(release(name, &good, json!(sha)), "portable").is_null());
        assert!(file(release(name, &good, json!(sha)), "notify").is_null());
        assert!(read_release(&json!({ "tag_name": "nightly" }), FILES, "installed").is_err());
    }

    /// What `update.json` says is checked like a fresh answer: another place, release, name or fingerprint is refused.
    #[test]
    fn a_changed_update_file_is_refused() {
        let (name, sha) = ("TuringCheck-9.1.0-setup.exe", "a".repeat(64));
        let good = format!("{FILES}v9.1.0/{name}");
        let check = |name: &str, url: &str, sha: &str, size: u64| checked_file("9.1.0", Some(name), Some(url), Some(sha), Some(size), FILES, "installed").is_some();
        assert!(check(name, &good, &sha, 10) && check(name, &format!("{FILES}9.1.0/{name}"), &sha.to_uppercase(), MAX_FILE));
        assert!(!check(name, &format!("https://example.com/v9.1.0/{name}"), &sha, 10));
        assert!(!check(name, &format!("{FILES}v9.1.0/../../../../other/repo/releases/download/v9.1.0/{name}"), &sha, 10));
        assert!(!check(name, &format!("{FILES}v9.0.0/{name}"), &sha, 10) && !check(name, &format!("{good}?x=1"), &sha, 10));
        assert!(!check(name, &good.replace("https://", "http://"), &sha, 10));
        assert!(!check("other.exe", &good, &sha, 10) && !check(name, &good, "abc", 10) && !check(name, &good, &"g".repeat(64), 10));
        assert!(!check(name, &good, &sha, 0) && !check(name, &good, &sha, MAX_FILE + 1));
        assert!(checked_file("9.1.0", Some(name), Some(&good), Some(&sha), Some(10), "http://example.com/", "installed").is_none());
        assert!(checked_file("nine", Some(name), Some(&good), Some(&sha), Some(10), FILES, "installed").is_none());
        // Nothing is asked to the network for a file that fails the check.
        let root = std::env::temp_dir().join(format!("turingcheck-update-{}", crate::util::new_id()));
        fs::create_dir_all(&root).unwrap();
        let own = file_name("9.1.0", kind()).unwrap_or_default();
        let saved = json!({ "checked": 1, "latest": { "version": "9.1.0", "file": { "name": own, "url": format!("https://example.com/v9.1.0/{own}"), "sha256": sha, "size": 10 } } });
        fs::write(root.join("update.json"), saved.to_string()).unwrap();
        assert!(download(&root).unwrap_err().starts_with("update_unsafe"));
        assert!(!root.join("updates").exists());
        fs::remove_dir_all(root).unwrap();
    }

    /// The fingerprint is computed from the opening that is then used, and on Windows the file cannot change meanwhile.
    #[test]
    fn the_checked_file_stays_as_it_was_checked() {
        let root = std::env::temp_dir().join(format!("turingcheck-update-{}", crate::util::new_id()));
        fs::create_dir_all(&root).unwrap();
        let path = root.join("setup.exe");
        fs::write(&path, "0123456789").unwrap();
        let (mut file, sha) = open_checked(&path).unwrap();
        assert_eq!(sha, hex(&Sha256::digest(b"0123456789")));
        if cfg!(windows) {
            assert!(fs::write(&path, "changed").is_err() && fs::remove_file(&path).is_err());
        }
        let mut text = String::new();
        file.read_to_string(&mut text).unwrap();
        assert_eq!(text, "0123456789");
        drop(file);
        fs::remove_dir_all(root).unwrap();
    }

    /// Writes a zip with the given files.
    fn package(path: &Path, files: &[(&str, &str)]) {
        let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
        for (name, text) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
    }

    /// A portable copy gets its new files, keeps the others, and stays whole when the package is wrong.
    #[test]
    fn portable_files_are_replaced_or_left_alone() {
        let root = std::env::temp_dir().join(format!("turingcheck-update-{}", crate::util::new_id()));
        let dir = root.join("app");
        fs::create_dir_all(dir.join("TuringCheckData")).unwrap();
        fs::write(dir.join("TuringCheck.exe"), "old").unwrap();
        fs::write(dir.join("TuringCheckData/config.json"), "mine").unwrap();
        let zip = root.join("p.zip");
        package(&zip, &[("TuringCheck.exe", "bad"), ("../outside.txt", "x")]);
        assert!(replace_files(fs::File::open(&zip).unwrap(), &dir).unwrap_err().starts_with("update_unsafe"));
        assert_eq!(fs::read_to_string(dir.join("TuringCheck.exe")).unwrap(), "old");
        assert!(!root.join("outside.txt").exists() && !dir.join("TuringCheck.exe.new-update").exists());
        package(&zip, &[("TuringCheck.exe", "new"), ("docs\\MCP.md", "doc")]);
        replace_files(fs::File::open(&zip).unwrap(), &dir).unwrap();
        assert_eq!(fs::read_to_string(dir.join("TuringCheck.exe")).unwrap(), "new");
        assert_eq!(fs::read_to_string(dir.join("docs/MCP.md")).unwrap(), "doc");
        assert_eq!(fs::read_to_string(dir.join("TuringCheckData/config.json")).unwrap(), "mine");
        fs::remove_dir_all(root).unwrap();
    }

    /// Looks for a version on a local server, downloads it, and refuses it once its content is not the announced one.
    #[test]
    fn a_changed_file_is_refused() {
        let root = std::env::temp_dir().join(format!("turingcheck-update-{}", crate::util::new_id()));
        fs::create_dir_all(&root).unwrap();
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let base = format!("http://{}", server.server_addr());
        std::env::set_var("TURINGCHECK_UPDATE_TEST", &base);
        let sha = hex(&Sha256::digest(b"0123456789"));
        let answer = {
            let assets: Vec<Value> = ["TuringCheck-9.1.0-setup.exe", "TuringCheck-9.1.0-windows-x64.zip"]
                .iter()
                .map(|n| json!({ "name": n, "browser_download_url": format!("{base}/download/v9.1.0/{n}"), "digest": format!("sha256:{sha}"), "size": 10 }))
                .collect();
            json!({ "tag_name": "v9.1.0", "body": "News", "assets": assets })
        };
        std::thread::spawn(move || {
            let mut downloads = 0;
            for request in server.incoming_requests() {
                let body = if request.url() == "/latest" { answer.to_string() } else if request.url() == "/all" { json!([answer]).to_string() } else { downloads += 1; if downloads == 1 { "0123456789".into() } else { "012345678X".into() } };
                let _ = request.respond(tiny_http::Response::from_string(body));
            }
        });
        let mut settings = Settings::default();
        assert!(command(&root, &settings, "update_check", &json!({})).unwrap_err().starts_with("module_off"));
        settings.module_update = true;
        let found = command(&root, &settings, "update_check", &json!({ "force": true })).unwrap();
        assert_eq!(found["latest"]["version"], "9.1.0");
        if kind() == "notify" {
            assert!(command(&root, &settings, "update_download", &json!({})).unwrap_err().starts_with("update_unsafe"));
        } else {
            assert_eq!(command(&root, &settings, "update_download", &json!({})).unwrap()["ready"], true);
            assert!(command(&root, &settings, "update_download", &json!({})).unwrap_err().starts_with("update_unsafe"));
            assert!(!root.join("updates").exists());
        }
        std::env::remove_var("TURINGCHECK_UPDATE_TEST");
        fs::remove_dir_all(root).unwrap();
    }
}
