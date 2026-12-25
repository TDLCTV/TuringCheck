//! TuringCheck engine: manual test checklists stored inside each project,
//! with notes, embedded files, an archive and an instruction file for AI assistants.

pub mod api;
pub mod backup;
pub mod bulk;
pub mod clip;
pub mod history;
pub mod instructions;
pub mod links;
pub mod location;
pub mod model;
pub mod settings;
pub mod store;
pub mod update;
pub mod util;

/// Result type of the engine: the error is `code|English message`.
pub type Res<T> = Result<T, String>;

/// Builds an engine error from a stable code and a readable message.
pub fn err<T>(code: &str, message: impl AsRef<str>) -> Res<T> {
    Err(format!("{code}|{}", message.as_ref()))
}
