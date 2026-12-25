//! End-to-end tests of the engine, through the same command entry point as the interface.

mod archive;
mod lines;
mod projects;
mod security;

use turingcheck_core::api::{dispatch, Ctx};
use turingcheck_core::model::ClipContent;
use turingcheck_core::settings::{Config, Settings};
use turingcheck_core::store::Project;
use turingcheck_core::util::new_id;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

/// A temporary software data folder and a temporary project folder.
struct Env {
    ctx: Ctx,
    project: PathBuf,
    root: PathBuf,
}

impl Env {
    /// Creates empty folders for one test.
    fn new() -> Env {
        let root = std::env::temp_dir().join(format!("turingcheck-test-{}", new_id()));
        let project = root.join("my-project");
        fs::create_dir_all(&project).unwrap();
        let env = Env { ctx: Ctx { data_dir: root.join("data") }, project, root };
        // The older tests expect the files inside the project and the pointers written without a question.
        env.settings(json!({}));
        env
    }

    /// Runs a command on the test project and returns its result.
    fn call(&self, cmd: &str, mut args: Value) -> Value {
        args["path"] = json!(self.project.to_string_lossy());
        dispatch(&self.ctx, cmd, &args).unwrap_or_else(|e| panic!("{cmd} failed: {e}"))
    }

    /// Runs a command that must fail and returns its error code.
    fn fail(&self, cmd: &str, mut args: Value) -> String {
        args["path"] = json!(self.project.to_string_lossy());
        dispatch(&self.ctx, cmd, &args).unwrap_err().split('|').next().unwrap().to_string()
    }

    /// Saves settings changed from the defaults.
    fn settings(&self, mut changes: Value) -> Settings {
        for (key, value) in [("files_location", "project"), ("pointer_mode", "auto")] {
            if changes.get(key).is_none() {
                changes[key] = json!(value);
            }
        }
        let out = dispatch(&self.ctx, "set_settings", &json!({ "settings": changes })).unwrap();
        Settings::from_value(&out["settings"])
    }

    /// Returns a path inside the `turingcheck` folder.
    fn data(&self, rel: &str) -> PathBuf {
        self.project.join("turingcheck").join(rel)
    }

    /// Creates a checklist with one line and returns both identifiers.
    fn line(&self, text: &str) -> (String, String) {
        let cl = self.call("create_checklist", json!({ "title": "Release 1.0" }))["result"].as_str().unwrap().to_string();
        let item = self.call("add_item", json!({ "checklist": cl, "text": text }))["result"].as_str().unwrap().to_string();
        (cl, item)
    }
}

impl Drop for Env {
    /// Removes the temporary folders.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// A small opaque red picture.
fn picture() -> ClipContent {
    ClipContent::Image { width: 4, height: 3, rgba: [255, 0, 0, 255].repeat(12) }
}
