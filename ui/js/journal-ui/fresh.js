/* TuringCheck — new checklists on top, section of a new line */

'use strict';

/* ---------- A new checklist stays on top until it is used ---------- */

/** The checklist just created and the time until which it stays on top; `null` when there is none. */
let FRESH = null;
const FRESH_MS = 5 * 60 * 1000;

/** Marks a checklist as just created: on top and shown whatever the filters, for five minutes without a new line. */
function markFresh(id) {
  FRESH = { id, until: Date.now() + FRESH_MS };
  clearTimeout(markFresh.timer);
  markFresh.timer = setTimeout(() => { if (FRESH && Date.now() >= FRESH.until) { FRESH = null; render(); } }, FRESH_MS + 500);
}

/** Restarts the five minutes of the new checklist when a line is added to it. */
function keepFresh(id) {
  if (FRESH && FRESH.id === id) markFresh(id);
}

/** Returns true when this checklist is the new one and its time is not over. */
function isFresh(c) {
  return !!FRESH && FRESH.id === c.id && Date.now() < FRESH.until;
}

/** Returns the checklists with the new one first. */
function freshFirst(rows) {
  return FRESH ? rows.slice().sort((a, b) => Number(isFresh(b.c)) - Number(isFresh(a.c))) : rows;
}

/* ---------- Section of a new line ---------- */

/** Returns the section remembered for the new lines of a checklist ('' when none, or when it no longer exists). */
function addSec(id) {
  let all = {};
  try { all = JSON.parse(localStorage.getItem('turingcheck.addsec') || '{}'); } catch { all = {}; }
  const list = S.project && S.project.checklists.find((c) => c.id === id);
  const key = `${S.project ? S.project.path : ''}|${id}`;
  const name = typeof all[key] === 'string' ? all[key] : '';
  return list && sectionNames(list).includes(name) ? name : '';
}

/** Remembers the section of the next lines of a checklist. */
function setAddSec(id, name) {
  let all = {};
  try { all = JSON.parse(localStorage.getItem('turingcheck.addsec') || '{}'); } catch { all = {}; }
  all[`${S.project.path}|${id}`] = name;
  localStorage.setItem('turingcheck.addsec', JSON.stringify(all));
}

/** Returns the small list that chooses the section of the next line; nothing when the checklist has no section. */
function addSecHtml(c) {
  const names = sectionNames(c);
  if (!names.length) return '';
  const now = addSec(c.id);
  return `<select class="field add-sec" data-add-sec="${esc(c.id)}" title="${esc(t('add_sec'))}"><option value="">${esc(t('add_sec_none'))}</option>${names.map((n) => `<option value="${esc(n)}" ${n === now ? 'selected' : ''}>${esc(n)}</option>`).join('')}</select>`;
}

document.addEventListener('change', (e) => {
  const id = e.target.dataset && e.target.dataset.addSec;
  if (!id) return;
  setAddSec(id, e.target.value);
  const input = $$('[data-draft]').find((x) => x.dataset.draft === `line:${id}`);
  if (input) input.focus();
});
