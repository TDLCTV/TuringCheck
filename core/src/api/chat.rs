//! Copy and paste with an assistant that cannot read files.

use super::*;

/// Builds the message to paste in a chat assistant that cannot read the files (ChatGPT in a browser, for example).
pub(super) fn chat_prompt(waiting: &str, french: bool) -> String {
    let intro = if french {
        "Tu m'aides à développer un logiciel. J'utilise TuringCheck pour les vérifications qu'un humain doit faire à la main.\nTu ne peux pas lire mes fichiers : je te colle ci-dessous ce qui t'attend, et je collerai ta réponse dans TuringCheck.\n\nCe que j'attends de toi :\n1. Pour chaque ligne en attente, lis mes notes, corrige ou réponds, puis donne une réponse dans `answers` (`close: true` quand tu penses que c'est réglé).\n2. Après une modification que je dois vérifier moi-même, propose des vérifications précises et observables dans `new_checklists`.\n3. Si une note parle d'une capture ou d'un fichier, demande-moi de te l'envoyer ici.\n\nTermine TOUJOURS ta réponse par un seul bloc de code JSON à ce format exact (listes vides si rien) :"
    } else {
        "You are helping me build software. I use TuringCheck for the checks a human must do by hand.\nYou cannot read my files: below is what is waiting for you, and I will paste your answer back into TuringCheck.\n\nWhat I expect from you:\n1. For each waiting line, read my notes, fix or answer, then give an answer in `answers` (`close: true` when you think it is dealt with).\n2. After a change I must check myself, propose precise, observable checks in `new_checklists`.\n3. If a note mentions a screenshot or a file, ask me to send it here.\n\nALWAYS end your answer with one JSON code block in this exact format (empty lists if nothing):"
    };
    let format = "```json\n{\n  \"turingcheck\": 1,\n  \"answers\": [\n    { \"checklist\": \"<checklist id>\", \"line\": \"<line id>\", \"note\": \"what you did or answer\", \"close\": true }\n  ],\n  \"new_checklists\": [\n    { \"title\": \"...\", \"context\": \"...\", \"items\": [ { \"text\": \"what to verify\", \"steps\": \"how to test\", \"expected\": \"what must be seen\" } ] }\n  ]\n}\n```";
    let ids = if french {
        "L'identifiant d'une checklist est le nom de son fichier sans `.json` ; celui d'une ligne est le code entre accents graves au début de la ligne. Pour ajouter des lignes à une checklist existante, mets son identifiant dans `\"checklist\"` à la place de `\"title\"`."
    } else {
        "The id of a checklist is its file name without `.json`; the id of a line is the code between backticks at the start of the line. To add lines to an existing checklist, put its id in `\"checklist\"` instead of `\"title\"`."
    };
    format!("{intro}\n\n{format}\n\n{ids}\n\n---\n\n{}", waiting.trim())
}

/// Applies the answer of a chat assistant pasted by the user: notes, closed lines and new checklists.
/// Each entry is applied on its own, so one wrong id does not lose the rest.
pub(super) fn chat_import(ctx: &Ctx, args: &Value) -> Res<Value> {
    let text = arg(args, "text")?;
    let path = arg(args, "path")?;
    // The answer is the first JSON object that carries the "turingcheck" key; the text around it is ignored.
    let found = text.match_indices('{').find_map(|(start, _)| {
        let value = serde_json::Deserializer::from_str(&text[start..]).into_iter::<Value>().next()?.ok()?;
        (value.get("turingcheck").is_some() || value.get("checkdeck").is_some()).then_some(value)
    });
    let Some(data) = found else { return err("chat_no_json", "No TuringCheck answer block was found in this text") };
    let list = |key: &str| data.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
    let (mut notes, mut closed, mut checklists, mut lines) = (0, 0, 0, 0);
    let mut errors: Vec<String> = Vec::new();
    for a in list("answers") {
        let target = json!({ "path": path, "checklist": a["checklist"], "item": a["line"], "text": a["note"].as_str().unwrap_or("") });
        let close = a["close"].as_bool().unwrap_or(false);
        if !close && target["text"].as_str().unwrap_or("").trim().is_empty() {
            continue;
        }
        match dispatch(ctx, if close { "ai_close" } else { "ai_note" }, &target) {
            Ok(_) if close => closed += 1,
            Ok(_) => notes += 1,
            Err(e) => errors.push(format!("{}: {}", a["line"].as_str().unwrap_or("?"), e.split('|').nth(1).unwrap_or(&e))),
        }
    }
    for c in list("new_checklists") {
        let existing = c["checklist"].as_str().unwrap_or("").trim().to_string();
        let mut call = json!({ "path": path, "items": c["items"], "title": c["title"], "context": c["context"].as_str().unwrap_or("") });
        if !existing.is_empty() {
            call["checklist"] = json!(existing);
        }
        match dispatch(ctx, if existing.is_empty() { "ai_add_checklist" } else { "ai_add_lines" }, &call) {
            Ok(out) => {
                checklists += usize::from(existing.is_empty());
                lines += out["result"]["lines"].as_array().map(Vec::len).unwrap_or(0);
            }
            Err(e) => errors.push(format!("{}: {}", c["title"].as_str().unwrap_or(&existing), e.split('|').nth(1).unwrap_or(&e))),
        }
    }
    Ok(json!({ "notes": notes, "closed": closed, "checklists": checklists, "lines": lines, "errors": errors }))
}
