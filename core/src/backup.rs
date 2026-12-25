//! Export and import of the data: one zip file with the checklists, the archive, the journal, the embedded files and,
//! if wanted, the settings. Importing only adds what is missing: nothing already there is replaced or deleted.

use crate::model::{ArchiveEntry, Checklist, Item, JournalEntry};
use crate::links::{is_link, is_real_file};
use crate::store::{resolve_file, resolve_inside, Project};
use crate::util::{is_safe_id, now_iso};
use crate::{err, Res};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

/// Largest text accepted from an export file, so a damaged file cannot fill the memory.
const MAX_TEXT: u64 = 512 * 1024 * 1024;

/// What an import added to one project.
#[derive(Default)]
pub struct Added {
    pub lists: usize,
    pub lines: usize,
    pub archived: usize,
    pub journal: usize,
    pub files: usize,
}

/// Maps an error of the export file to an engine error.
fn bad<T, E: std::fmt::Display>(code: &str, r: Result<T, E>) -> Res<T> {
    r.map_err(|e| format!("{code}|{e}"))
}

/// Adds a file, or everything below a folder, to the zip; the files put aside for "undo" and the links stay out.
fn put(zip: &mut ZipWriter<File>, path: &Path, name: &str) -> Res<()> {
    if is_link(path) {
        return Ok(());
    }
    if path.is_dir() {
        for entry in bad("export", fs::read_dir(path))?.flatten() {
            let child = entry.file_name().to_string_lossy().to_string();
            if child != ".trash" {
                put(zip, &entry.path(), &format!("{name}/{child}"))?;
            }
        }
        return Ok(());
    }
    let Ok(mut source) = File::open(path) else { return Ok(()) };
    let large = source.metadata().map(|m| m.len() > 0xF000_0000).unwrap_or(false);
    bad("export", zip.start_file(name, SimpleFileOptions::default().large_file(large)))?;
    bad("export", std::io::copy(&mut source, zip)).map(|_| ())
}

/// Writes the export file; `settings` holds the settings and models to include, or `Null`.
pub fn export(projects: &[Project], file: &Path, with_files: bool, settings: &Value) -> Res<()> {
    if !file.is_absolute() {
        return err("export", "Choose a full file path");
    }
    // Written beside, then renamed: an earlier export is only replaced by a complete one.
    let part = file.with_extension("part");
    let result = (|| {
        let mut zip = ZipWriter::new(bad("export", File::create(&part))?);
        let mut listed = Vec::new();
        for (n, p) in projects.iter().enumerate() {
            let base = p.base();
            let to = format!("projects/{n}");
            for sub in ["checklists", "archive/archive.jsonl", "journal/journal.jsonl"] {
                if base.join(sub).exists() {
                    put(&mut zip, &base.join(sub), &format!("{to}/{sub}"))?;
                }
            }
            for sub in ["attachments", "archive/files"] {
                if with_files && p.files.join(sub).is_dir() {
                    put(&mut zip, &p.files.join(sub), &format!("{to}/files/{sub}"))?;
                }
            }
            let (lists, _) = p.load_checklists();
            let name = p.root().file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
            listed.push(json!({ "name": name, "path": p.root().to_string_lossy(), "checklists": lists.len(), "lines": lists.iter().map(|c| c.items.len()).sum::<usize>(), "archived": p.archive().len() }));
        }
        let mut text = |name: &str, v: &Value| -> Res<()> {
            bad("export", zip.start_file(name, SimpleFileOptions::default()))?;
            bad("export", zip.write_all(format!("{v:#}").as_bytes()))
        };
        if !settings.is_null() {
            text("settings.json", settings)?;
        }
        text("manifest.json", &json!({ "turingcheck_export": 1, "version": env!("CARGO_PKG_VERSION"), "created": now_iso(), "files": with_files, "settings": !settings.is_null(), "projects": listed }))?;
        bad("export", zip.finish()).map(|_| ())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&part);
        return result;
    }
    let _ = fs::remove_file(file);
    bad("export", fs::rename(&part, file))
}

/// An export file opened for reading.
pub struct Import {
    zip: ZipArchive<File>,
    pub manifest: Value,
}

impl Import {
    /// Opens an export file and checks that TuringCheck wrote it.
    pub fn open(file: &str) -> Res<Import> {
        let source = bad("import_file", File::open(file.trim().trim_matches('"')))?;
        let mut zip = ZipArchive::new(source).map_err(|_| "import_file|This is not a TuringCheck export".to_string())?;
        let manifest: Value = read_text(&mut zip, "manifest.json").and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
        match manifest["turingcheck_export"].as_u64().or_else(|| manifest["checkdeck_export"].as_u64()) {
            Some(1) => Ok(Import { zip, manifest }),
            Some(_) => err("import_newer", "This file comes from a newer version of TuringCheck"),
            None => err("import_file", "This is not a TuringCheck export"),
        }
    }

    /// Returns the settings and models of the file (`Null` when it has none).
    pub fn settings(&mut self) -> Value {
        read_text(&mut self.zip, "settings.json").and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
    }

    /// Reads the rows of a JSON-lines file; the lines that cannot be read are left out.
    fn rows<T: DeserializeOwned>(&mut self, name: &str) -> Vec<T> {
        read_text(&mut self.zip, name).map(|t| t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()).unwrap_or_default()
    }

    /// Copies the embedded files of one line, or of one archived line, that the project does not have yet.
    fn extract(&mut self, n: usize, folder: &str, root: &Path) -> Res<usize> {
        let start = format!("projects/{n}/files/");
        let prefix = format!("{start}{folder}/");
        let names: Vec<String> = self.zip.file_names().filter_map(Result::ok).filter(|f| f.starts_with(&prefix) && !f.ends_with('/')).map(|f| f.into_owned()).collect();
        let mut done = 0;
        for name in names {
            // A name that would leave the folder is refused.
            let Ok(target) = resolve_inside(root, &name[start.len()..]) else { continue };
            if target.exists() {
                continue;
            }
            if let Some(parent) = target.parent() {
                bad("import", fs::create_dir_all(parent))?;
            }
            let mut source = bad("import", self.zip.by_name(&name))?;
            let mut out = bad("import", File::create(&target))?;
            bad("import", std::io::copy(&mut source, &mut out))?;
            done += 1;
        }
        Ok(done)
    }

    /// Adds to a project what it does not have yet from the project number `n` of the file.
    pub fn add_to(&mut self, n: usize, project: &Project) -> Res<Added> {
        let mut added = Added::default();
        let (lists, _) = project.load_checklists();
        let mut archive = project.archive();
        let mut lines: HashSet<String> = lists.iter().flat_map(|c| &c.items).chain(archive.iter().map(|e| &e.item)).map(|i| i.id.clone()).collect();
        let prefix = format!("projects/{n}/checklists/");
        let mut names: Vec<String> = self.zip.file_names().filter_map(Result::ok).filter(|f| f.starts_with(&prefix) && f.ends_with(".json")).map(|f| f.into_owned()).collect();
        names.sort();
        for name in names {
            let id = name[prefix.len()..].trim_end_matches(".json").to_string();
            let Some(mut c) = read_text(&mut self.zip, &name).and_then(|t| serde_json::from_str::<Checklist>(t.trim_start_matches('\u{feff}')).ok()) else { continue };
            if !is_safe_id(&id) {
                continue;
            }
            c.id = id;
            let was_empty = c.items.is_empty();
            c.items.retain(|i| is_safe_id(&i.id) && lines.insert(i.id.clone()));
            for item in &mut c.items {
                added.files += self.extract(n, &format!("attachments/{}", item.id), &project.files)?;
                check_files(item, &project.files);
            }
            let count = c.items.len();
            match lists.iter().find(|x| x.id == c.id) {
                Some(present) if count > 0 => {
                    let mut all = present.clone();
                    all.items.append(&mut c.items);
                    project.save_checklist(&all)?;
                }
                None if count > 0 || was_empty => {
                    project.save_checklist(&c)?;
                    added.lists += 1;
                }
                _ => {}
            }
            added.lines += count;
        }
        let known: HashSet<String> = archive.iter().map(|e| e.id.clone()).collect();
        for mut e in self.rows::<ArchiveEntry>(&format!("projects/{n}/archive/archive.jsonl")) {
            if !is_safe_id(&e.id) || known.contains(&e.id) || !lines.insert(e.item.id.clone()) {
                continue;
            }
            added.files += self.extract(n, &format!("archive/files/{}", e.id), &project.files)?;
            check_files(&mut e.item, &project.files);
            e.files_kept = e.item.notes.iter().flat_map(|x| &x.attachments).any(|a| a.kept);
            archive.push(e);
            added.archived += 1;
        }
        if added.archived > 0 {
            archive.sort_by(|a, b| a.archived_at.cmp(&b.archived_at));
            bad("import", fs::create_dir_all(project.base().join("archive")))?;
            project.save_archive(&archive)?;
        }
        let mut journal = project.journal();
        let known: HashSet<String> = journal.iter().map(|e| e.id.clone()).collect();
        for e in self.rows::<JournalEntry>(&format!("projects/{n}/journal/journal.jsonl")) {
            if !e.id.is_empty() && !known.contains(&e.id) {
                journal.push(e);
                added.journal += 1;
            }
        }
        if added.journal > 0 {
            journal.sort_by(|a, b| a.created.cmp(&b.created));
            project.save_journal(&journal)?;
        }
        Ok(added)
    }
}

/// Reads one text of the export file, or `None` when it is absent or too large.
fn read_text(zip: &mut ZipArchive<File>, name: &str) -> Option<String> {
    let entry = zip.by_name(name).ok()?;
    let mut text = String::new();
    let size = entry.take(MAX_TEXT + 1).read_to_string(&mut text).ok()?;
    (size as u64 <= MAX_TEXT).then_some(text)
}

/// Marks each embedded file of a line as kept only when it is really on the disk, as a real file of the embedded files.
fn check_files(item: &mut Item, root: &Path) {
    for a in item.notes.iter_mut().flat_map(|n| n.attachments.iter_mut()) {
        a.kept = resolve_file(root, &a.file).map(|p| is_real_file(&p)).unwrap_or(false);
    }
}
