/* TuringCheck — choosing several elements at once: lines, checklists, archived lines, journal entries, projects. */

'use strict';

Object.assign(window.I18N.en, {
  sel_btn: 'Select', sel_tip: 'Choose several elements (or Ctrl + click, Shift + click, Ctrl+A, or draw a box from an empty place)', sel_n: '{n} selected', sel_all: 'All', sel_stop: 'Leave the selection (Esc)', sel_more: 'More…', sel_done: '{n} element(s) changed', sel_some: '{n} changed, {s} left as they were',
  sel_hint: 'Click the elements to choose', sel_move: 'Move to…', sel_seen: 'Mark as seen', sel_sev: 'Severity', sel_sev_none: 'No severity', sel_fold: 'Fold', sel_unfold: 'Unfold', sel_simple: 'Simple validation', sel_double: 'Double validation', sel_pin: 'Pin', sel_unpin: 'Unpin', sel_delete_q: 'Delete these {n} elements?', sel_read: 'Mark as read', sel_unread: 'Mark as not read', hk_select: 'Choose several elements', sel_removed: '{n} project(s) removed from the list. Their files are untouched.',
});
Object.assign(window.I18N.fr, {
  sel_btn: 'Sélectionner', sel_tip: 'Choisir plusieurs éléments (ou Ctrl + clic, Maj + clic, Ctrl+A, ou cliquer-glisser depuis une zone vide)', sel_n: '{n} sélectionné(s)', sel_all: 'Tout', sel_stop: 'Quitter la sélection (Échap)', sel_more: 'Plus…', sel_done: '{n} élément(s) modifié(s)', sel_some: '{n} modifié(s), {s} laissé(s) tels quels',
  sel_hint: 'Cliquez sur les éléments à choisir', sel_move: 'Déplacer vers…', sel_seen: 'Marquer comme vues', sel_sev: 'Gravité', sel_sev_none: 'Sans gravité', sel_fold: 'Replier', sel_unfold: 'Déplier', sel_simple: 'Validation simple', sel_double: 'Double validation', sel_pin: 'Épingler', sel_unpin: 'Ne plus épingler', sel_delete_q: 'Supprimer ces {n} éléments ?', sel_read: 'Marquer comme lues', sel_unread: 'Marquer comme non lues', hk_select: 'Choisir plusieurs éléments', sel_removed: '{n} projet(s) retiré(s) de la liste. Leurs fichiers restent intacts.',
});

/** What is selected: one kind at a time (`item`, `list`, `entry`, `jr` or `proj`), by key. */
const SEL = { on: false, kind: '', keys: new Set(), last: '' };

/** Selector of the elements of each kind, and how their key is read. */
const SEL_KINDS = {
  item: { css: '#main .item[data-item]:not(.arch)', key: (el) => el.dataset.item, target: (el) => ({ kind: 'item', checklist: el.closest('[data-cl]').dataset.cl, item: el.dataset.item }) },
  list: { css: '#main section.cl[data-cl]', key: (el) => el.dataset.cl, target: (el) => ({ kind: 'checklist', checklist: el.dataset.cl }) },
  entry: { css: '#main .entry[data-entry], #main .item.arch[data-entry]', key: (el) => el.dataset.entry, target: (el) => ({ kind: 'archive', entry: el.dataset.entry }) },
  jr: { css: '#main .jr[data-entry]', key: (el) => el.dataset.entry, target: (el) => ({ kind: 'journal', entry: el.dataset.entry }) },
  proj: { css: '#sidebar .proj[data-path]', key: (el) => el.dataset.path, target: (el) => ({ kind: 'place', path: el.dataset.path, workspace: el.closest('.ws') ? el.closest('.ws').dataset.path : '' }) },
};

/** Returns the elements of a kind on the screen, in order. */
function selAll(kind) {
  return $$(SEL_KINDS[kind].css);
}

/** Returns the targets of the selection, in the order of the screen. */
function selTargets() {
  if (!SEL.kind) return [];
  const { key, target } = SEL_KINDS[SEL.kind];
  const seen = new Set();
  return selAll(SEL.kind).filter((el) => SEL.keys.has(key(el)) && !seen.has(key(el)) && seen.add(key(el))).map(target);
}

/** Returns what a click asks to select: `{ kind, el }`, or `null`. */
function selHit(target) {
  if (target.closest('#menu, .veil, #selbar, .grip, .toolbar, .topbar, .tag-x')) return null;
  const proj = target.closest('#sidebar .proj[data-path]');
  if (proj) return target.closest('.icon-btn') ? null : { kind: 'proj', el: proj };
  if (target.closest('button, a, input, textarea, select, label')) return null;
  const jr = target.closest('#main .jr[data-entry]');
  if (jr) return { kind: 'jr', el: jr };
  const old = target.closest('#main .entry-head, #main .item.arch > .item-row');
  if (old) return { kind: 'entry', el: old.closest('[data-entry]') };
  if (S.view !== 'tests') return null;
  const row = target.closest('#main .item-row');
  if (row && row.closest('.item[data-item]')) return { kind: 'item', el: row.closest('.item') };
  const head = target.closest('#main section.cl[data-cl] > .cl-head');
  return head ? { kind: 'list', el: head.closest('section.cl') } : null;
}

/** Leaves the selection. */
function selStop() {
  SEL.on = false; SEL.kind = ''; SEL.last = ''; SEL.keys.clear();
  dressSelection();
}

/** Marks the selected elements after each drawing, forgets those no longer shown, and draws the bar of actions. */
function dressSelection() {
  const bar = $('#selbar');
  if (!bar || X.overlay) return;
  $$('.sel').forEach((x) => x.classList.remove('sel'));
  if (SEL.kind) {
    const { key } = SEL_KINDS[SEL.kind];
    const shown = selAll(SEL.kind);
    // Nothing is changed that the user cannot see: what a filter hides leaves the selection.
    const keys = new Set(shown.map(key));
    SEL.keys.forEach((k) => { if (!keys.has(k)) SEL.keys.delete(k); });
    shown.forEach((el) => el.classList.toggle('sel', SEL.keys.has(key(el))));
  }
  document.body.classList.toggle('selecting', SEL.on);
  $$('[data-act="sel-mode"]').forEach((b) => b.classList.toggle('on', SEL.on));
  bar.hidden = !SEL.on;
  if (!SEL.on) return;
  const n = SEL.keys.size;
  const main = n ? selActions().filter((a) => a !== '-' && a.main) : [];
  bar.innerHTML = `<b>${esc(n ? t('sel_n', { n }) : t('sel_hint'))}</b><button class="btn small" data-act="sel-all">${esc(t('sel_all'))}</button>
    ${main.map((a) => `<button class="btn small ${a.cls || ''}" data-sel="${esc(a.id)}">${ICON[a.icon] || ''}${esc(a.label)}</button>`).join('')}
    ${n ? `<button class="btn small" data-act="sel-more">${ICON.dots}${esc(t('sel_more'))}</button>` : ''}<button class="icon-btn" data-act="sel-stop" title="${esc(t('sel_stop'))}">${ICON.x}</button>`;
}

/** Runs one action on the selection, as one step that can be undone. */
async function selRun(action, args = {}) {
  const targets = selTargets();
  if (!targets.length) return;
  if (SEL.kind === 'item' && !['tags', 'severity', 'zone', 'section', 'seen'].includes(action)) for (const x of targets) await flushNote(x);
  const out = await act('batch', { action, targets, ...args });
  if (!out) return;
  const { done, skipped } = out.result;
  if (SEL.kind === 'jr') { await loadJournal(); J.unread = S.project.journal_unread || 0; }
  if (S.view === 'archive') await loadArchive();
  S.seen.clear();
  selStop();
  render();
  toast(t(skipped ? 'sel_some' : 'sel_done', { n: done, s: skipped }), { id: 'sel', ...(S.config.settings.undo_limit ? { action: { label: t('undo'), fn: () => goHistory('undo') } } : {}) });
}

/** Asks for a text, then runs an action on the selection with it. */
async function selAsk(action, key, label) {
  const out = await modal({ title: label, fields: [{ key, label }] });
  if (out) selRun(action, { [key]: out[key] });
}

/** Opens a second menu at the place of the first one. */
function subMenu(entries) {
  const menu = $('#menu'), zoom = S.config.settings.ui_scale;
  const r = menu.hidden && !menu.style.left ? { x: innerWidth / 2, y: innerHeight / 2 } : { x: parseFloat(menu.style.left) * zoom, y: parseFloat(menu.style.top) * zoom };
  showMenu(r.x, r.y, entries);
}

/** Returns the actions of the selection; those marked `main` are also buttons of the bar. */
function selActions() {
  const targets = selTargets(), n = targets.length;
  const remove = (action) => ({ id: 'delete', main: true, label: t('delete'), icon: 'trash', cls: 'danger', fn: async () => { if (await confirmDelete(t('sel_delete_q', { n }))) selRun(action); } });
  const tags = { id: 'tags', main: true, label: t('tags_edit'), icon: 'tag', stay: true, fn: (x, y) => {
    const target = SEL.kind === 'proj' ? { paths: targets.map((p) => p.path) } : { targets };
    if (x !== undefined) showMenu(x, y, tagMenu(target)); else tagEntry(target).fn();
  } };
  if (SEL.kind === 'item') {
    const status = (id, value, label, icon) => ({ id, main: true, label: t(label), icon, fn: () => selRun('status', { status: value }) });
    return [status('pass', 'passed', 'validate', 'check'), status('fail', 'failed', 'problem', 'alert'), status('todo', 'todo', 'reset', 'undo'), tags,
      { id: 'move', main: true, label: t('sel_move'), icon: 'arrow', stay: true, fn: (x, y) => { const m = selMoveMenu(); if (x !== undefined) showMenu(x, y, m); else subMenu(m); } }, '-',
      { label: t('ignore'), icon: 'skip', fn: () => selRun('ignore') }, { label: t('abandon'), icon: 'x', fn: () => selRun('abandon') }, { label: t('sel_seen'), icon: 'eye', fn: () => selRun('seen') }, '-', ...clipEntries({ items: targets.map(({ checklist, item }) => ({ checklist, item })) }),
      { label: t('section_edit'), icon: 'layers', fn: () => selAsk('section', 'section', t('section')) }, { label: t('zone_edit'), icon: 'layers', fn: () => selAsk('zone', 'zone', t('zone')) },
      { label: t('sel_sev'), icon: 'alert', stay: true, fn: () => subMenu(['blocking', 'annoying', 'cosmetic', ''].map((s) => ({ label: t(s ? `sev_${s}` : 'sel_sev_none'), icon: 'alert', fn: () => selRun('severity', { severity: s }) }))) }, '-', remove('delete')];
  }
  if (SEL.kind === 'list') {
    const fold = (on) => () => { targets.forEach((x) => (on ? S.closed.add(x.checklist) : S.closed.delete(x.checklist))); render(); };
    return [tags, { id: 'pin', main: true, label: t('sel_pin'), icon: 'pin', fn: () => selRun('list_pin', { pinned: true }) }, { label: t('sel_unpin'), icon: 'pin', fn: () => selRun('list_pin', { pinned: false }) }, '-',
      { label: t('sel_fold'), icon: 'chev', fn: fold(true) }, { label: t('sel_unfold'), icon: 'chev', fn: fold(false) }, '-', ...clipEntries({ lists: targets.map((x) => x.checklist) }), sendEntry({ lists: targets.map((x) => x.checklist) }), '-', ...wholeActions(S.project.checklists.filter((c) => targets.some((x) => x.checklist === c.id))), '-',
      { label: t('mode'), icon: 'layers', stay: true, fn: () => subMenu(kindEntries()) }, { label: t('cat_menu'), icon: 'folder', stay: true, fn: () => subMenu(categoryEntries(targets.map((x) => x.checklist))) }, '-',
      remove('list_delete')];
  }
  if (SEL.kind === 'entry') return [{ id: 'restore', main: true, label: t('restore'), icon: 'undo', fn: () => selRun('restore') }, tags, remove('entry_delete')];
  if (SEL.kind === 'jr') return [{ id: 'read', main: true, label: t('sel_read'), icon: 'check', fn: () => selRun('journal_read', { read: true }) }, { id: 'unread', main: true, label: t('sel_unread'), icon: 'bell', fn: () => selRun('journal_read', { read: false }) }, tags, remove('journal_delete')];
  if (SEL.kind === 'proj') {
    const inside = targets.filter((x) => x.workspace), listed = targets.filter((x) => !x.workspace).map((x) => x.path);
    const mask = (hidden) => async () => { const by = groupRows(inside, (x) => x.workspace); selStop(); for (const l of by) await hideProjects(l[0].workspace, l.map((x) => x.path), hidden); };
    return [tags, ...(inside.length ? [{ id: 'hide', main: true, label: t('proj_hide'), icon: 'eyeoff', fn: mask(true) }, { id: 'unhide', main: true, label: t('proj_unhide'), icon: 'eye', fn: mask(false) }] : []),
      ...(listed.length ? [{ id: 'remove', main: true, label: t('remove_from_list'), icon: 'x', fn: () => { selStop(); removeProjects(listed); } }] : [])];
  }
  return [];
}

/** Returns the menu that moves the selected lines to another checklist, or to a new one. */
function selMoveMenu() {
  const from = new Set(selTargets().map((x) => x.checklist));
  const lists = S.project.checklists.filter((c) => from.size > 1 || !from.has(c.id));
  return [...lists.map((c) => ({ label: c.title, icon: 'list', fn: () => selRun('move', { to: c.id }) })), ...(lists.length ? ['-'] : []), { label: t('move_new'), icon: 'plus', fn: async () => {
    const out = await modal({ title: t('move_new'), fields: [{ key: 'title', label: t('title'), value: '' }] });
    if (out && out.title.trim()) selRun('move', { new_title: out.title });
  } }, sendEntry({ items: selTargets().map(({ checklist, item }) => ({ checklist, item })) }, 'tr_other')];
}

/** Removes projects from the list (never from the disk), with a way back. */
async function removeProjects(paths) {
  const before = S.config.projects.map((p) => p.path);
  const gone = paths.map((p) => p.toLowerCase());
  try { S.config = await api('remove_project', { paths }); } catch (e) { toast(errText(e), { type: 'bad' }); return; }
  const open = S.project && gone.includes(S.project.path.toLowerCase()) ? S.project.path : '';
  if (open) S.project = null;
  render({ swap: !S.project });
  toast(t('sel_removed', { n: paths.length }), { action: { label: t('undo'), fn: async () => {
    S.config = await api('restore_projects', { paths: before });
    if (open && !S.project) await openProject(open); else render();
  } } });
}

/** Returns the menu of an archived line, or of a journal entry. */
function entryMenu(ctx) {
  const card = $$('.jr[data-entry]').find((x) => x.dataset.entry === ctx.entry);
  if (card) { const button = $('[data-j="menu"]', card); if (button) button.click(); return $('#menu')._entries || []; }
  return [
    { label: t('restore'), icon: 'undo', cls: 'strong', fn: async () => { if (await act('restore_entry', { entry: ctx.entry })) { S.seen.clear(); toast(t('restored')); reloadArchive(); } } },
    ...S.archive.filter((e) => e.id === ctx.entry).map((e) => ({ label: t('copy_mention'), icon: 'copy', fn: () => copyText(`#${e.item.id}`) })),
    tagEntry({ kind: 'archive', entry: ctx.entry }), '-',
    { label: t('delete'), icon: 'trash', cls: 'danger', fn: async () => { if (await confirmDelete(t('del_entry_q')) && (await act('delete_entry', { entry: ctx.entry }))) reloadArchive(); } },
  ];
}

/** Returns the selected lines when the line being dragged is one of several selected ones. */
function draggedGroup(id) {
  return SEL.kind === 'item' && SEL.keys.size > 1 && SEL.keys.has(id) ? selTargets() : null;
}

/** Drops the selected lines together, in their order, where the mouse let them go. */
async function dropGroup(targets, where) {
  const moving = new Set(targets.map((x) => x.item));
  let before = where.before || '';
  const c = S.project.checklists.find((x) => x.id === where.list);
  // The line that follows may be part of the group: the next one that stays is used.
  if (before && moving.has(before) && c) {
    const rows = c.items.filter((i) => (i.section || '') === (where.section || ''));
    const next = rows.slice(rows.findIndex((i) => i.id === before)).find((i) => !moving.has(i.id));
    before = next ? next.id : '';
  }
  await selRun('place', { to: where.list, before, ...(where.section !== undefined ? { section: where.section } : {}) });
}

/** Returns the button that starts the choice of several elements. */
function selButtonHtml() {
  return `<button class="btn sq" data-act="sel-mode" title="${esc(t('sel_tip'))}" aria-label="${esc(t('sel_btn'))}">${ICON.select}</button>`;
}

/** Runs the buttons of the selection; returns true when the action was handled. */
function selAction(name, el) {
  switch (name) {
    case 'sel-mode': if (SEL.on) selStop(); else { SEL.on = true; dressSelection(); } return true;
    case 'sel-stop': selStop(); return true;
    case 'sel-all': selectEverything(); return true;
    case 'sel-more': { const r = el.getBoundingClientRect(); showMenu(r.left, r.top - 330, selActions()); return true; }
    default: return false;
  }
}

/** Selects everything of the present kind; the kind follows the screen when nothing is selected. */
function selectEverything() {
  const kind = SEL.kind || { tests: 'item', archive: 'entry', journal: 'jr' }[S.view];
  if (!kind) return;
  SEL.on = true; SEL.kind = kind;
  // The side panel is only taken with the rest when the selection began there.
  const aside = $$('.checks .sel').length > 0;
  selAll(kind).filter((el) => !!el.closest('.checks') === aside).forEach((el) => SEL.keys.add(SEL_KINDS[kind].key(el)));
  dressSelection();
}

document.addEventListener('click', (e) => {
  if (!e.target.closest || X.overlay || X.pick) return;
  const button = e.target.closest('#selbar [data-sel]');
  if (button) {
    const entry = selActions().find((a) => a.id === button.dataset.sel);
    const r = button.getBoundingClientRect();
    e.stopPropagation();
    hideMenu();
    if (entry) entry.fn(r.left, r.top - 330);
    return;
  }
  const many = e.ctrlKey || e.metaKey, range = e.shiftKey;
  if (!SEL.on && !many && !range) return;
  const hit = selHit(e.target);
  // Without a key, the left column keeps opening projects while lines are being chosen.
  if (!hit || (hit.kind === 'proj' && !many && !range && SEL.kind !== 'proj')) return;
  e.preventDefault();
  e.stopPropagation();
  hideMenu();
  const { key } = SEL_KINDS[hit.kind];
  const id = key(hit.el);
  if (SEL.kind !== hit.kind) { SEL.keys.clear(); SEL.last = ''; SEL.kind = hit.kind; }
  const started = SEL.on;
  SEL.on = true;
  if (range && SEL.last) {
    const ids = selAll(hit.kind).map(key);
    const [a, b] = [ids.indexOf(SEL.last), ids.indexOf(id)].sort((x, y) => x - y);
    if (a >= 0) ids.slice(a, b + 1).forEach((x) => SEL.keys.add(x));
  } else if (SEL.keys.has(id)) SEL.keys.delete(id); else SEL.keys.add(id);
  SEL.last = id;
  if (!SEL.keys.size && started) { selStop(); return; }
  dressSelection();
}, true);

document.addEventListener('mousedown', (e) => {
  // Shift + click would otherwise select the text between the two clicks.
  if (e.shiftKey && !X.overlay && e.target.closest && selHit(e.target)) e.preventDefault();
});

document.addEventListener('contextmenu', (e) => {
  if (!SEL.keys.size || !e.target.closest) return;
  const hit = selHit(e.target);
  if (!hit || hit.kind !== SEL.kind || !SEL.keys.has(SEL_KINDS[hit.kind].key(hit.el))) return;
  e.preventDefault();
  e.stopPropagation();
  showMenu(e.clientX, e.clientY, selActions());
}, true);

document.addEventListener('keydown', (e) => {
  if (X.overlay || X.editor || $('.veil') || (e.target.closest && e.target.closest('input, textarea, select'))) return;
  if (e.key === 'Escape' && SEL.on && $('#menu').hidden) { selStop(); return; }
  if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && e.key.toLowerCase() === 'a' && (SEL.kind || ['tests', 'archive', 'journal'].includes(S.view)) && S.project) { e.preventDefault(); selectEverything(); }
  if (e.key === 'Delete' && SEL.keys.size) { const entry = selActions().find((a) => a.id === 'delete'); if (entry) { e.preventDefault(); entry.fn(); } }
}, true);
