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
    /// What the assistants must do with what carries this label; always empty for a built-in label.
    pub rule: String,
    pub rule_on: bool,
    /// What carries the label is given to the assistants until one of them answered.
    pub rule_ask: bool,
}

/// Longest rule of a label.
const MAX_RULE: usize = 2_000;

/// Names of the labels TuringCheck comes with: they are too general to carry a rule.
const BUILT_IN: [(&str, &str); 7] = [("bug", "#ff5d73"), ("critical", "#ff3b3b"), ("to-test", "#4aa8ff"), ("in-progress", "#ffb454"), ("done", "#37d99a"), ("cosmetic", "#b58cff"), ("question", "#35d0ff")];

impl TagDef {
    /// Returns true when the label has a rule the assistants must follow.
    pub fn has_rule(&self) -> bool {
        self.rule_on && !self.rule.is_empty()
    }
}

/// Most labels the catalogue can hold.
pub(super) const MAX_TAGS: usize = 200;

/// Returns the labels offered by default. Their names are stable identifiers: the interface shows them translated.
pub(super) fn default_tags() -> Vec<TagDef> {
    BUILT_IN
        .iter()
        .map(|(name, color)| TagDef { name: name.to_string(), color: color.to_string(), quick: true, label: String::new(), rule: String::new(), rule_on: false, rule_ask: false })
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
            let built_in = BUILT_IN.iter().any(|b| b.0 == name.to_lowercase());
            let rule: String = if built_in { String::new() } else { t["rule"].as_str().unwrap_or("").trim().chars().filter(|c| !c.is_control() || *c == '\n').take(MAX_RULE).collect() };
            out.push(TagDef {
                name,
                color,
                quick: t["quick"].as_bool().unwrap_or(true),
                label: t["label"].as_str().unwrap_or("").trim().chars().take(300).filter(|c| !c.is_control()).collect(),
                rule_on: !rule.is_empty() && t["rule_on"].as_bool().unwrap_or(true),
                rule_ask: !rule.is_empty() && t["rule_ask"].as_bool().unwrap_or(false),
                rule,
            });
        }
    }
    out
}
