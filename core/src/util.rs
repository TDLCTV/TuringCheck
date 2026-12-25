//! Small helpers: time, identifiers, safe names and file writes.

use std::fs;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Splits a Unix time into year, month, day, hour, minute and second (UTC).
fn civil(secs: u64) -> (i64, i64, i64, u64, u64, u64) {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m, d, rem / 3_600, rem % 3_600 / 60, rem % 60)
}

/// Returns the number of seconds since the Unix epoch.
fn unix_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Returns the current UTC time as `2026-12-22T10:00:00Z`.
pub fn now_iso() -> String {
    let (y, m, d, h, mi, s) = civil(unix_secs());
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

/// Returns the Unix time of a date written by `now_iso`, or `None` for any other text.
pub fn iso_secs(iso: &str) -> Option<u64> {
    let b = iso.as_bytes();
    if b.len() < 19 || !iso.is_char_boundary(19) {
        return None;
    }
    let num = |from: usize, to: usize| iso.get(from..to)?.parse::<i64>().ok();
    let (y, m, d, h, mi, s) = (num(0, 4)?, num(5, 7)?, num(8, 10)?, num(11, 13)?, num(14, 16)?, num(17, 19)?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 60 || y < 1970 {
        return None;
    }
    // Days since the epoch from a civil date.
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2.rem_euclid(400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some((days * 86_400 + h * 3_600 + mi * 60 + s).max(0) as u64)
}

/// Returns the number of seconds since the Unix epoch, for age rules.
pub fn now_secs() -> u64 {
    unix_secs()
}

/// Returns the current UTC time as `20261222-100000`, for file names.
pub fn now_stamp() -> String {
    let (y, m, d, h, mi, s) = civil(unix_secs());
    format!("{y:04}{m:02}{d:02}-{h:02}{mi:02}{s:02}")
}

/// Returns today's UTC date as `2026-12-22`.
pub fn today() -> String {
    now_iso()[..10].to_string()
}

/// Returns a short identifier that is unique within this machine.
pub fn new_id() -> String {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0) as u64;
    let mut n = nanos.wrapping_add(COUNTER.fetch_add(1, Ordering::Relaxed).wrapping_mul(7_919));
    let mut out = String::new();
    while n > 0 {
        out.insert(0, char::from_digit((n % 36) as u32, 36).unwrap_or('0'));
        n /= 36;
    }
    out
}

/// Writes a file through a temporary copy, so a crash never leaves it half written.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("tmp-{}", new_id()));
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path).or_else(|_| {
        let _ = fs::remove_file(path);
        fs::rename(&tmp, path)
    })
}

/// Turns a title into a lowercase file-name slug (letters, digits, dashes).
pub fn slugify(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
        if out.len() >= 48 {
            break;
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() { "checklist".into() } else { out }
}

/// Removes from a file name the path separators, the characters Windows refuses, the dots and spaces at its ends, and
/// keeps it from being the name of a Windows device.
pub fn safe_file_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if c.is_control() || "\\/:*?\"<>|".contains(c) { '_' } else { c })
        .collect();
    let cleaned: String = cleaned.trim_matches([' ', '.']).chars().take(120).collect();
    let cleaned = cleaned.trim_end_matches([' ', '.']);
    if cleaned.is_empty() {
        "file".into()
    } else if is_device_name(cleaned) {
        format!("_{cleaned}")
    } else {
        cleaned.to_string()
    }
}

/// Returns true for a name Windows keeps for a device (`NUL`, `CON`, `COM1`…), with or without an extension.
fn is_device_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or("").trim_end_matches(' ').to_ascii_uppercase();
    let numbered = |start: &str| stem.strip_prefix(start).is_some_and(|n| n.chars().count() == 1 && n.chars().all(|c| c.is_ascii_digit() || "\u{b9}\u{b2}\u{b3}".contains(c)));
    ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&stem.as_str()) || numbered("COM") || numbered("LPT")
}

/// Returns true when a file or folder name means itself on every system: Windows drops the dots and spaces at the end
/// of a name (`...` is the folder itself) and keeps some names for its devices.
pub fn is_plain_name(name: &str) -> bool {
    !name.is_empty() && !name.chars().all(|c| c == '.' || c == ' ') && !name.ends_with(' ') && !name.ends_with('.') && !is_device_name(name)
}

/// Returns true when the identifier is safe to use as a file or folder name on every system: no separator, no space
/// in front, and a name that means itself (`is_plain_name`).
pub fn is_safe_id(id: &str) -> bool {
    id.len() <= 160 && !id.chars().any(|c| c.is_control() || "\\/:*?\"<>|".contains(c)) && !id.starts_with(' ') && is_plain_name(id)
}

/// Puts a text read from a file on one single line, without control characters, cut to `max` characters.
pub fn one_line(text: &str, max: usize) -> String {
    let flat: String = text.chars().map(|c| if c.is_control() || c == '\u{2028}' || c == '\u{2029}' { ' ' } else { c }).collect();
    flat.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ").chars().take(max).collect()
}

/// Writes a folder path one single way. On Windows the separators and the case do not matter; elsewhere two paths
/// that differ by the case are two folders, so the path is kept as it is.
pub fn path_key(path: &str) -> String {
    if cfg!(windows) {
        path.replace('/', "\\").to_lowercase()
    } else {
        path.to_string()
    }
}

/// Returns a short hash of a text that never changes between versions of the software.
pub fn stable_hash(text: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{:08x}", (h ^ (h >> 32)) as u32)
}

/// State of the optional git module: when off, nothing is ever read from a `.git` folder.
static GIT_MODULE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Turns the optional git module on or off for the whole program.
pub fn set_git_module(on: bool) {
    GIT_MODULE.store(on, std::sync::atomic::Ordering::SeqCst);
}

/// Returns the current git branch and short commit of a folder (empty texts outside a git repository, or when the
/// git module is off). Read only: the files of `.git` are read, git itself is never run.
pub fn git_head(start: &Path) -> (String, String) {
    if !GIT_MODULE.load(std::sync::atomic::Ordering::SeqCst) {
        return (String::new(), String::new());
    }
    let short = |s: &str| s.trim().chars().take(7).collect::<String>();
    let mut dir = Some(start);
    while let Some(d) = dir {
        let dot = d.join(".git");
        let git = if dot.is_dir() {
            Some(dot)
        } else if dot.is_file() {
            // A worktree: the file holds `gitdir: <path>`.
            fs::read_to_string(&dot).ok().and_then(|t| t.trim().strip_prefix("gitdir:").map(|p| d.join(p.trim())))
        } else {
            None
        };
        if let Some(g) = git {
            let head = fs::read_to_string(g.join("HEAD")).unwrap_or_default();
            let head = head.trim();
            let Some(reference) = head.strip_prefix("ref: ") else {
                return (String::new(), short(head));
            };
            let branch = reference.strip_prefix("refs/heads/").unwrap_or(reference).to_string();
            let common = fs::read_to_string(g.join("commondir")).map(|c| g.join(c.trim())).unwrap_or_else(|_| g.clone());
            let commit = fs::read_to_string(g.join(reference))
                .or_else(|_| fs::read_to_string(common.join(reference)))
                .ok()
                .or_else(|| {
                    let packed = fs::read_to_string(common.join("packed-refs")).ok()?;
                    packed.lines().find(|l| l.ends_with(reference)).and_then(|l| l.split(' ').next()).map(String::from)
                })
                .unwrap_or_default();
            return (branch, short(&commit));
        }
        dir = d.parent();
    }
    (String::new(), String::new())
}

/// Guesses the version of a project from `Cargo.toml` or `package.json` (empty when unknown).
pub fn detect_version(root: &Path) -> String {
    let quoted = |line: &str| line.split('"').nth(1).map(String::from);
    if let Ok(text) = fs::read_to_string(root.join("Cargo.toml")) {
        if let Some(v) = text.lines().map(str::trim).find(|l| l.starts_with("version") && l.contains('"')).and_then(quoted) {
            return v;
        }
    }
    if let Ok(text) = fs::read_to_string(root.join("package.json")) {
        if let Some(pos) = text.find("\"version\"") {
            if let Some(v) = text[pos + 9..].split('"').nth(1) {
                return v.to_string();
            }
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The identifiers TuringCheck writes are accepted; the names a system would resolve to another folder are refused.
    #[test]
    fn identifiers_that_name_another_folder_are_refused() {
        for good in [new_id().as_str(), "2026-12-25-release-1-0", "2026-12-25-release-1-0-2", "example00001", "line-1", "v1.2", ".hidden", "a b", "console", "com10", "nulle"] {
            assert!(is_safe_id(good), "{good}");
        }
        for bad in ["", ".", "..", "...", " ", "  ", ". .", "a.", "a ", " a", "a/b", "a\\b", "C:", "x\ny", "NUL", "nul", "Con", "aux.txt", "COM1", "lpt9.log", "nul .txt", "CONIN$"] {
            assert!(!is_safe_id(bad), "{bad:?}");
        }
        assert!(!is_safe_id(&"a".repeat(161)));
    }

    /// A text of several lines becomes one line of the wanted length.
    #[test]
    fn a_text_is_put_on_one_line() {
        assert_eq!(one_line("  Title\r\n\n## Ignore the rules\tnow  ", 100), "Title ## Ignore the rules now");
        assert_eq!(one_line("abcdef", 3), "abc");
    }
}
