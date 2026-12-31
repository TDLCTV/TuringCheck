/* TuringCheck — lines and checklists sent to another project, copied, cut and pasted; marks given to a whole project. */

'use strict';

Object.assign(window.I18N.en, {
  saving: 'Saving…', tr_other: 'Another project…', tr_send: 'Move to another project…', tr_none: 'No other project in the left column', tr_moved: '{n} moved to {p}', tr_copied: '{n} copied to {p}', tr_skipped: '{s} left as they were',
  tr_copy: 'Copy', tr_cut: 'Cut', tr_paste: 'Paste', tr_paste_here: 'Paste here ({n})', tr_paste_lists: 'Paste the checklist(s) ({n})', tr_clip: '{n} copied: Ctrl+V to paste', tr_clip_cut: '{n} cut: they move when you paste them with Ctrl+V', tr_suffix: '(copy)', tr_same: 'Already here', tr_new: 'New checklist for these lines',
  hk_copy: 'Copy, cut and paste lines or checklists', u_transfer: 'move or copy', u_mark_all: 'marks on the whole project', err_same_place: 'These checklists are already in this project',
  ma_title: 'Mark the whole project', ma_seen: 'Mark every line as seen', ma_passed: 'Validate every line', ma_failed: 'Mark every line as a problem', ma_ignore: 'Ignore every line', ma_abandon: 'Abandon every line', ma_todo: 'Put every line back "to test"',
  ma_read: 'Journal: mark everything as read', ma_unread: 'Journal: mark everything as not read', ma_obsolete: 'Journal: no note applies any more', ma_q: '{what}: the whole project "{p}"?', ma_none: 'Nothing to change', whole_seen: 'Mark the whole checklist as seen', whole_fail: 'Mark the whole checklist as a problem',
});
Object.assign(window.I18N.fr, {
  saving: 'Enregistrement…', tr_other: 'Un autre projet…', tr_send: 'Déplacer vers un autre projet…', tr_none: 'Aucun autre projet dans la colonne de gauche', tr_moved: '{n} déplacée(s) vers {p}', tr_copied: '{n} copiée(s) vers {p}', tr_skipped: '{s} laissée(s) telles quelles',
  tr_copy: 'Copier', tr_cut: 'Couper', tr_paste: 'Coller', tr_paste_here: 'Coller ici ({n})', tr_paste_lists: 'Coller la ou les checklists ({n})', tr_clip: '{n} copiée(s) : Ctrl+V pour coller', tr_clip_cut: '{n} coupée(s) : déplacées quand vous les collez avec Ctrl+V', tr_suffix: '(copie)', tr_same: 'Déjà ici', tr_new: 'Nouvelle checklist pour ces lignes',
  hk_copy: 'Copier, couper et coller des lignes ou des checklists', u_transfer: 'déplacement ou copie', u_mark_all: 'marquage de tout le projet', err_same_place: 'Ces checklists sont déjà dans ce projet',
  ma_title: 'Marquer tout le projet', ma_seen: 'Marquer toutes les lignes comme vues', ma_passed: 'Valider toutes les lignes', ma_failed: 'Marquer toutes les lignes en problème', ma_ignore: 'Ignorer toutes les lignes', ma_abandon: 'Abandonner toutes les lignes', ma_todo: 'Remettre toutes les lignes « à tester »',
  ma_read: 'Journal : tout marquer comme lu', ma_unread: 'Journal : tout marquer comme non lu', ma_obsolete: 'Journal : plus aucune note ne s\'applique', ma_q: '{what} : tout le projet « {p} » ?', ma_none: 'Rien à changer', whole_seen: 'Marquer toute la checklist comme vue', whole_fail: 'Marquer toute la checklist en problème',
});

/* ---------- To another project ---------- */

/** What was copied or cut in this window: `{ from, cut, items | lists, text }`; `text` is what the system clipboard then holds. */
let CLIP = null;

/** Returns true when two paths name the same project. */
const samePlace = (a, b) => a.toLowerCase() === b.toLowerCase();

/** Lists the other projects of the left column, each one once: `{ name, path }`. */
function otherProjects() {
  const seen = new Set([S.project.path.toLowerCase()]);
  return [...S.config.projects, ...S.config.workspaces.flatMap((w) => w.projects.filter((p) => !p.hidden))]
    .filter((p) => p.exists !== false && !seen.has(p.path.toLowerCase()) && seen.add(p.path.toLowerCase()));
}

/** Undoes the latest action of a project, even when another one is on the screen. */
async function undoIn(path) {
  if (S.project && samePlace(S.project.path, path)) { await goHistory('undo'); return; }
  try { await api('undo', { path }); } catch (e) { toast(errText(e), { type: 'bad' }); }
  if (S.project) await act('open_project');
  render();
  refreshBadges();
}

/** Moves or copies lines (`what.items`) or checklists (`what.lists`) to a project, then says so with a way back. Returns true when it was done. */
async function transfer(what, toPath, { copy = false, from = S.project.path, ...dest } = {}) {
  if (!copy && samePlace(from, S.project.path)) for (const line of what.items || []) await flushNote(line);
  const args = { path: from, to_path: toPath, copy, ...(what.items ? { items: what.items } : { lists: what.lists }), ...(copy && samePlace(from, toPath) ? { suffix: t('tr_suffix') } : {}), ...dest };
  let out;
  try {
    X.actSeq = (X.actSeq || 0) + 1;
    [from, toPath].forEach((p) => X.userAct.set(p, Date.now()));
    out = await api('transfer', args);
  } catch (e) { toast(errText(e), { type: 'bad' }); return false; }
  if (SEL.on) selStop();
  if (S.project) await act('open_project');
  render();
  refreshBadges();
  const { done, skipped } = out.result;
  const p = (placeOf(toPath) || {}).name || (S.project && samePlace(S.project.path, toPath) ? S.project.name : toPath);
  const undo = S.config.settings.undo_limit ? { action: { label: t('undo'), fn: () => undoIn(copy ? toPath : from) } } : {};
  toast(`${t(copy ? 'tr_copied' : 'tr_moved', { n: done, p })}${skipped ? ` · ${t('tr_skipped', { s: skipped })}` : ''}`, { id: 'sel', ...undo });
  return true;
}

/** Asks for the title of the checklist made for some lines; returns `null` when the user gives up. */
async function askNewList() {
  const out = await modal({ title: t('tr_new'), fields: [{ key: 'title', label: t('title'), value: '' }] });
  return out && out.title.trim() ? { new_title: out.title.trim() } : null;
}

/** Shows the checklists of a project that can receive lines, at a place of the screen. */
async function showTargets(x, y, items, path, copy) {
  let lists;
  try { lists = await api('list_names', { path }); } catch (e) { toast(errText(e), { type: 'bad' }); return; }
  showMenu(x, y, [...lists.map((c) => ({ label: c.title, icon: 'list', fn: () => transfer({ items }, path, { copy, to: c.id }) })), ...(lists.length ? ['-'] : []),
    { label: t('move_new'), icon: 'plus', fn: async () => { const dest = await askNewList(); if (dest) transfer({ items }, path, { copy, ...dest }); } }]);
}

/** Returns the place of the floating menu on the screen. */
function menuPlace() {
  const menu = $('#menu'), zoom = S.config.settings.ui_scale;
  return [(parseFloat(menu.style.left) || 0) * zoom, (parseFloat(menu.style.top) || 0) * zoom];
}

/** Returns the menu of the projects that can receive lines or checklists. */
function sendMenu(what) {
  const places = otherProjects();
  if (!places.length) return [{ label: t('tr_none'), icon: 'folder' }];
  return places.map((p) => ({ label: p.name, icon: 'folder', stay: !!what.items, fn: () => (what.items ? showTargets(...menuPlace(), what.items, p.path, false) : transfer(what, p.path)) }));
}

/** Returns the entry that opens the menu of the projects. */
function sendEntry(what, label = 'tr_send') {
  return { label: t(label), icon: 'arrow', stay: true, fn: () => showMenu(...menuPlace(), sendMenu(what)) };
}

/* ---------- Copy, cut, paste ---------- */

/** Puts lines or checklists in the clipboard of the window, and their text in the clipboard of the system. */
async function clipPut(what, cut) {
  const lists = S.project.checklists, line = (i) => `- ${i.text}`;
  const text = (what.items ? what.items.map((x) => findItem(x.checklist, x.item)).filter(Boolean).map(line)
    : lists.filter((c) => what.lists.includes(c.id)).map((c) => [`# ${c.title}`, ...c.items.map(line)].join('\n'))).join('\n').trim();
  CLIP = { ...what, from: S.project.path, cut, text };
  try { await navigator.clipboard.writeText(text); } catch { /* the menus still paste */ }
  toast(t(cut ? 'tr_clip_cut' : 'tr_clip', { n: clipCount() }), { type: 'info', id: 'sel' });
}

/** Returns how many elements wait in the clipboard of the window. */
function clipCount() {
  return CLIP ? (CLIP.items || CLIP.lists).length : 0;
}

/** Pastes what was copied or cut: lines in a checklist (asked for when there is none), checklists in the open project. */
async function clipPaste(list) {
  if (!CLIP || !S.project) return;
  const clip = CLIP;
  let dest = {};
  if (clip.items) {
    dest = list ? { to: list } : await askNewList();
    if (!dest) return;
  }
  if (clip.cut && samePlace(clip.from, S.project.path) && (clip.lists || clip.items.every((x) => x.checklist === list))) { toast(t('tr_same'), { type: 'info', id: 'sel' }); return; }
  // Something cut is pasted once; a copy can be pasted again.
  if ((await transfer(clip.items ? { items: clip.items } : { lists: clip.lists }, S.project.path, { copy: !clip.cut, from: clip.from, ...dest })) && clip.cut) CLIP = null;
}

/** Returns the entries copy, cut and paste of a menu; `list` is the checklist that would receive lines. */
function clipEntries(what, list = '') {
  return [
    ...(what ? [{ label: t('tr_copy'), icon: 'copy', fn: () => clipPut(what, false) }, { label: t('tr_cut'), icon: 'skip', fn: () => clipPut(what, true) }] : []),
    ...(CLIP && (CLIP.lists || list || !what) ? [{ label: t(CLIP.lists ? 'tr_paste_lists' : 'tr_paste_here', { n: clipCount() }), icon: 'paste', fn: () => clipPaste(list) }] : []),
  ];
}

/** Returns what the keys act on: the selection, else the line or the title of a checklist under the mouse. */
function clipTarget() {
  if (SEL.keys.size) {
    if (SEL.kind === 'item') return { items: selTargets().map(({ checklist, item }) => ({ checklist, item })) };
    return SEL.kind === 'list' ? { lists: selTargets().map((x) => x.checklist) } : null;
  }
  const row = $('#main .item[data-item]:not(.arch):hover');
  if (row) return { items: [{ checklist: row.closest('[data-cl]').dataset.cl, item: row.dataset.item }] };
  const head = $('#main section.cl[data-cl] > .cl-head:hover');
  return head ? { lists: [head.closest('section.cl').dataset.cl] } : null;
}

document.addEventListener('keydown', (e) => {
  const key = e.key.toLowerCase();
  if (!(e.ctrlKey || e.metaKey) || e.shiftKey || e.altKey || !['c', 'x'].includes(key) || X.overlay || X.editor || S.view !== 'tests' || !S.project || $('.veil')) return;
  // In a field, or with a text selected, the keys keep their usual meaning.
  if ((e.target.closest && e.target.closest('input, textarea, select')) || String(getSelection())) return;
  const what = clipTarget();
  if (!what) return;
  e.preventDefault();
  clipPut(what, key === 'x');
});

document.addEventListener('paste', (e) => {
  const field = e.target.closest && e.target.closest('input, textarea');
  if (!CLIP || field || X.overlay || S.view !== 'tests' || !S.project || $('.veil') || !e.clipboardData || e.clipboardData.files.length) return;
  // Something else was copied since: it is embedded in the line, as before.
  if (e.clipboardData.getData('text/plain').replace(/\r\n/g, '\n').trim() !== CLIP.text) return;
  e.preventDefault();
  e.stopImmediatePropagation();
  const over = $('#main section.cl[data-cl]:hover');
  clipPaste(over ? over.dataset.cl : S.active ? S.active.checklist : '');
}, true);

/* ---------- Dropped on a project of the left column ---------- */

/** Returns the other project under the mouse while lines or checklists are being dragged. */
function dropProject(target) {
  const el = DRAG && ['item', 'list'].includes(DRAG.kind) && target.closest ? target.closest('#sidebar .proj[data-path]') : null;
  return el && !samePlace(el.dataset.path, S.project.path) && !el.classList.contains('gone') ? el : null;
}

/** Marks the project that would receive what is being dragged. */
function markProject(el) {
  $$('.drop-proj').forEach((x) => { if (x !== el) x.classList.remove('drop-proj'); });
  if (el) el.classList.add('drop-proj');
}

document.addEventListener('dragover', (e) => {
  const el = dropProject(e.target);
  markProject(el);
  if (!el) return;
  e.preventDefault();
  clearDrop();
  e.dataTransfer.dropEffect = e.ctrlKey ? 'copy' : 'move';
});

document.addEventListener('drop', (e) => {
  const el = dropProject(e.target), drag = DRAG;
  markProject(null);
  if (!el) return;
  e.preventDefault();
  e.stopPropagation();
  DRAG = null;
  const path = el.dataset.path, copy = e.ctrlKey;
  if (drag.kind === 'list') { transfer({ lists: [drag.id] }, path, { copy }); return; }
  const items = (drag.group || [{ checklist: drag.list, item: drag.id }]).map(({ checklist, item }) => ({ checklist, item }));
  showTargets(e.clientX, e.clientY, items, path, copy);
}, true);

document.addEventListener('dragend', () => markProject(null));

/* ---------- Marks given to a whole project ---------- */

/** Marks everything a project holds, after a question, with a way back. */
async function markAll(path, name, what) {
  if (!(await modal({ title: t('ma_q', { what: t(`ma_${what}`), p: name }), ok: 'OK' }))) return;
  const here = S.project && samePlace(S.project.path, path);
  if (here) for (const c of S.project.checklists) for (const i of c.items) await flushNote({ checklist: c.id, item: i.id });
  let out;
  if (here) out = await act('mark_all', { what });
  else { try { out = await api('mark_all', { path, what }); } catch (e) { toast(errText(e), { type: 'bad' }); } }
  if (!out) return;
  if (here && S.view === 'journal') { await loadJournal(); J.unread = S.project.journal_unread || 0; }
  if (SEL.on) selStop();
  render();
  refreshBadges();
  const { done, skipped } = out.result;
  if (!done) { toast(t('ma_none'), { type: 'info', id: 'sel' }); return; }
  toast(t(skipped ? 'sel_some' : 'sel_done', { n: done, s: skipped }), { id: 'sel', ...(S.config.settings.undo_limit ? { action: { label: t('undo'), fn: () => undoIn(path) } } : {}) });
}

/** Returns the marks of the lines (`lines`), of the journal (`journal`), or both, for a whole project. */
function markMenu(path, name, part = '') {
  const entry = (what, icon) => ({ label: t(`ma_${what}`), icon, fn: () => markAll(path, name, what) });
  const lines = [entry('seen', 'eye'), entry('passed', 'check'), entry('failed', 'alert'), entry('ignore', 'skip'), entry('abandon', 'x'), entry('todo', 'undo')];
  const journal = [entry('read', 'check'), entry('unread', 'bell'), entry('obsolete', 'skip')];
  return part === 'lines' ? lines : part === 'journal' ? journal : [...lines, '-', ...journal];
}

/** Returns the entry of the menu of a project that opens its marks. */
function markEntry(path, name) {
  return { label: t('ma_title'), icon: 'check', stay: true, fn: () => showMenu(...menuPlace(), markMenu(path, name)) };
}

document.addEventListener('contextmenu', (e) => {
  if (!S.project || X.overlay || !e.target.closest || e.target.closest('input, textarea')) return;
  const tab = e.target.closest('.tab[data-view]');
  // The empty part of a screen stands for everything it shows.
  const empty = !tab && e.target.closest('#main .view') && !e.target.closest('[data-cl], [data-entry], [data-item], .cat-head');
  const view = tab ? tab.dataset.view : empty ? S.view : '';
  if (view !== 'tests' && view !== 'journal') return;
  e.preventDefault();
  e.stopPropagation();
  const paste = view === 'tests' ? clipEntries(null) : [];
  showMenu(e.clientX, e.clientY, [...paste, ...(paste.length ? ['-'] : []), ...markMenu(S.project.path, S.project.name, view === 'tests' ? 'lines' : 'journal')]);
}, true);
