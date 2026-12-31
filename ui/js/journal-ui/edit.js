/* TuringCheck — editing in place */

'use strict';

/* ---------- Editing a text where it was double-clicked: notes, lines, checklists, journal entries ---------- */

/** The text being edited in place: `{ kind, checklist, item, note, entry, key, was, at }`, or `null`. */
let EDIT = null;
let DRAWING = false;

const noteBefore = noteHtml;
noteHtml = function (n, readonly, pending) {
  if (!EDIT || EDIT.kind !== 'note' || EDIT.note !== n.id || readonly) return noteBefore(n, readonly, pending);
  return noteBefore({ ...n, text: '' }, readonly, pending).replace('<div class="atts">', `${editBoxHtml()}<div class="atts">`);
};

/** Returns the field that edits a text in place, with its hint. */
function editBoxHtml() {
  const rows = EDIT.kind === 'title' ? 1 : Math.min(14, Math.max(EDIT.kind === 'line' || EDIT.kind === 'context' ? 1 : 2, String(S.drafts[EDIT.key] || '').split('\n').length + (EDIT.kind === 'note' ? 1 : 0)));
  return `<textarea class="field note-edit e-${EDIT.kind}" data-draft="${esc(EDIT.key)}" rows="${rows}"></textarea><div class="hint">${esc(t(editByEnter() ? 'edit_hint_enter' : 'note_edit_hint'))}</div>`;
}

/** Returns true when Enter alone saves the text being edited (short texts). */
function editByEnter() {
  return !!EDIT && ['line', 'title', 'jtitle'].includes(EDIT.kind);
}

/** Finds, on the screen, the text an editing is about. */
function editPlace(edit) {
  if (edit.entry) {
    const card = $$('#main .jr[data-entry]').find((x) => x.dataset.entry === edit.entry);
    return card && $(edit.kind === 'jtitle' ? 'h3' : '.jr-text', card);
  }
  if (edit.item) {
    const line = $$('#main .item[data-item]').find((x) => x.dataset.item === edit.item);
    return line && $(edit.kind === 'line' ? '.item-text' : `.kv [data-kv="${edit.kind}"]`, line);
  }
  const card = $$('#main section.cl[data-cl]').find((x) => x.dataset.cl === edit.checklist);
  return card && $(edit.kind === 'title' ? '.cl-head h3' : '.cl-head p', card);
}

/** Puts the field back in place after each drawing, with the caret where it was. */
function dressEdit() {
  if (!EDIT) return;
  if (EDIT.kind !== 'note') {
    const place = editPlace(EDIT);
    if (!place) return;
    place.innerHTML = editBoxHtml();
    place.classList.add('editing');
  }
  const box = $('.note-edit');
  if (!box) return;
  box.value = S.drafts[EDIT.key] || '';
  if ($('.veil')) return;
  box.focus({ preventScroll: true });
  box.setSelectionRange(EDIT.at, EDIT.at);
}

/** Saves the new text of what was edited. */
async function saveEdit(edit, text) {
  if (edit.kind === 'note') return act('update_note', { checklist: edit.checklist, item: edit.item, note: edit.note, text });
  if (edit.entry) return journalAct('journal_update', { entry: edit.entry, [edit.kind === 'jtitle' ? 'title' : 'text']: text });
  if (edit.item) {
    const item = findItem(edit.checklist, edit.item);
    return item && act('update_item', { checklist: edit.checklist, item: edit.item, text: item.text, steps: item.steps, expected: item.expected, [edit.kind === 'line' ? 'text' : edit.kind]: text });
  }
  const c = S.project.checklists.find((x) => x.id === edit.checklist);
  return c && act('update_checklist', { checklist: c.id, title: c.title, context: c.context, mode: c.mode, [edit.kind]: text });
}

/** Ends the editing: saves the new text, or leaves it as it was. */
async function endEdit(save) {
  const edit = EDIT;
  if (!edit) return;
  EDIT = null;
  const text = (S.drafts[edit.key] || '').trim();
  delete S.drafts[edit.key];
  // Only what can be empty is emptied: a line or a title keeps its text.
  if (save && text !== edit.was.trim() && (text || ['steps', 'expected', 'context'].includes(edit.kind))) await saveEdit(edit, text);
  render();
}

/** Returns what a double-click asks to edit, with its present text, or `null`. */
function editTarget(target) {
  const ctx = contextOf(target);
  if (S.view === 'journal') {
    const e = ctx.entry && J.list.find((x) => x.id === ctx.entry);
    // What the AI wrote stays as it is.
    if (!e || e.author !== 'user') return null;
    if (target.closest('h3') && e.title) return { kind: 'jtitle', entry: e.id, was: e.title };
    return target.closest('.jr-text') ? { kind: 'jtext', entry: e.id, was: e.text } : null;
  }
  const item = ctx.item && findItem(ctx.checklist, ctx.item);
  const at = { checklist: ctx.checklist, item: ctx.item };
  if (target.closest('.note')) {
    const el = target.closest('.note:not(.ai)');
    const note = el && target.closest('.pre') && $('[data-act="note-menu"]', el) && item && item.notes.find((n) => n.id === el.dataset.note);
    return note ? { kind: 'note', ...at, note: note.id, was: note.text } : null;
  }
  if (S.view !== 'tests') return null;
  if (item) {
    const kv = target.closest('[data-kv]');
    if (kv) return { kind: kv.dataset.kv, ...at, was: item[kv.dataset.kv] || '' };
    return target.closest('.item-row') ? { kind: 'line', ...at, was: item.text } : null;
  }
  const c = target.closest('section.cl[data-cl] > .cl-head') && S.project.checklists.find((x) => x.id === ctx.checklist);
  if (!c) return null;
  return target.closest('.cl-head p') ? { kind: 'context', checklist: c.id, item: '', was: c.context } : { kind: 'title', checklist: c.id, item: '', was: c.title };
}

document.addEventListener('dblclick', (e) => {
  if (!e.target.closest || !S.project || EDIT || SEL.on || e.ctrlKey || e.metaKey || e.shiftKey || !['tests', 'quick', 'journal'].includes(S.view)) return;
  if (e.target.closest('button, a, input, textarea, select, .tag, .veil, .att, #sidebar')) return;
  const edit = editTarget(e.target);
  if (!edit) return;
  // Where the click fell in the text, to put the caret at the same place.
  edit.at = edit.was.length;
  const box = e.target.closest('.pre, .item-text, h3, p, .jr-text');
  const hit = box && document.caretRangeFromPoint ? document.caretRangeFromPoint(e.clientX, e.clientY) : null;
  if (hit && box.contains(hit.startContainer)) {
    const before = document.createRange();
    before.setStart(box, 0);
    before.setEnd(hit.startContainer, hit.startOffset);
    edit.at = $('.md', box) ? mdCaret(edit.was, before.toString()) : Math.min(edit.was.length, before.toString().length);
  }
  getSelection().removeAllRanges();
  edit.key = `edit:${edit.kind}:${edit.note || edit.entry || edit.item || edit.checklist}`;
  EDIT = edit;
  S.drafts[edit.key] = edit.was;
  render();
});

document.addEventListener('keydown', (e) => {
  if (!EDIT || !e.target.classList || !e.target.classList.contains('note-edit')) return;
  if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); endEdit(false); }
  else if (e.key === 'Enter' && !e.isComposing && (e.ctrlKey || e.metaKey || (editByEnter() && !e.shiftKey))) { e.preventDefault(); e.stopPropagation(); endEdit(true); }
}, true);

// The caret is remembered, so that a drawing of the page while typing leaves it where it is.
document.addEventListener('selectionchange', () => {
  const box = document.activeElement;
  if (EDIT && !DRAWING && box && box.classList && box.classList.contains('note-edit')) EDIT.at = box.selectionStart;
});

document.addEventListener('focusout', (e) => {
  if (!EDIT || DRAWING || !e.target.classList || !e.target.classList.contains('note-edit')) return;
  // A click elsewhere saves; a drawing of the page in between does not count.
  setTimeout(() => { if (EDIT && !$('.note-edit:focus')) endEdit(true); }, 120);
});
