//! Catalogue of labels.

use super::*;

/// A label of the catalogue: what the quick menu offers and how it is drawn.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct TagDef {
    pub name: String,
    /// `#rrggbb`.
    pub color: String,
    /// Shown in the quick menu.
    pub quick: bool,
    /// Spelling the user chose for a built-in label; empty shows the translated name.
    pub label: String,
}

/// Most labels the catalogue can hold.
pub(super) const MAX_TAGS: usize = 200;

/// Returns the labels offered by default. Their names are stable identifiers: the interface shows them translated.
pub(super) fn default_tags() -> Vec<TagDef> {
    [("bug", "#ff5d73"), ("critical", "#ff3b3b"), ("to-test", "#4aa8ff"), ("in-progress", "#ffb454"), ("done", "#37d99a"), ("cosmetic", "#b58cff"), ("question", "#35d0ff")]
        .iter()
        .map(|(name, color)| TagDef { name: name.to_string(), color: color.to_string(), quick: true, label: String::new() })
        .collect()
}

/// Reads the catalogue of labels: wrong or repeated entries are left out, a missing catalogue gives the default one.
pub(super) fn pick_tags(v: &Value) -> Vec<TagDef> {
    let Some(list) = v.get("tag_catalog").and_then(Value::as_array) else { return default_tags() };
    let mut out: Vec<TagDef> = Vec::new();
    for t in list {
        let Some(name) = crate::store::clean_tags(&[t["name"].as_str().unwrap_or("").to_string()]).pop() else { continue };
        if out.len() < MAX_TAGS && !out.iter().any(|o| o.name.to_lowercase() == name.to_lowercase()) {
            let color = t["color"].as_str().filter(|c| is_hex_color(c)).unwrap_or("#7c6cff").to_lowercase();
            out.push(TagDef { name, color, quick: t["quick"].as_bool().unwrap_or(true), label: t["label"].as_str().unwrap_or("").trim().chars().take(300).filter(|c| !c.is_control()).collect() });
        }
    }
    out
}
