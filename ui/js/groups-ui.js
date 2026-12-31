/* TuringCheck — categories of the checklists, discussions, and the side panel of the git validations */

'use strict';

Object.assign(ICON, { talk: P('<path d="M4 5.5h16v10.5H11l-4.5 3.5V16H4z"/><path d="M8 9.5h8M8 12.5h5"/>') });
Object.assign(window.I18N.en, {
  mode_discussion: 'Discussion — nothing to validate', discussion_badge: 'Discussion', mode_discussion_hint: 'Each line is a subject: you and the AI answer each other in the notes. Nothing is validated; you close a subject when it is over', to_discussion: 'Convert to a discussion', sel_discussion: 'Discussion',
  add_line__discussion: 'New subject, then Enter…', note_placeholder__discussion: 'Your message for the AI…  (Ctrl+Enter to send)', add_note__discussion: 'Send', talk_wait: 'Waiting for the AI', talk_answer: 'The AI answered', talk_close: 'Close the discussion', talk_closed: 'Discussion closed and archived', reason_discussed: 'Discussed', talk_n: '{n} subject(s)', whole_talk: 'Close every subject', err_discussion_open: 'A subject of a discussion is not validated: answer it in a note.',
  cat: 'Category', cat_menu: 'Category', cat_none: 'No category', cat_auto: 'Automatic', cat_new: 'New category…', cat_rename: 'Rename the category', cat_remove: 'Remove the category (keeps its checklists)', cat_optional: 'Category (optional)', cat_fold: 'Fold or unfold',
  'cat_@branch': 'Git branches', 'cat_@commit': 'Commits', checks: 'Git checks', checks_d: 'Checks of work already done, sorted by branch and by commit. They are optional: you can leave this panel closed.', checks_none: 'No check to do.', checks_only: 'Only optional git checks are left.', checks_ignore: 'Ignore all these checks', checks_close: 'Close the panel',
  checks_aside: 'Put the git checks in their own panel', h_checks_aside: 'The simple checklists an AI makes in a git project leave the main list. Off: everything stays together.', checks_count: 'Count and announce the git checks', h_checks_count: 'Adds them to the numbers, to "To do now" and to the notifications.', checks_width: 'Width of the panel of git checks', h_checks_width: 'In pixels. You can also drag its edge with the mouse.',
});
Object.assign(window.I18N.fr, {
  mode_discussion: 'Discussion — rien à valider', discussion_badge: 'Discussion', mode_discussion_hint: 'Chaque ligne est un sujet : vous et l\'IA vous répondez dans les notes. Rien ne se valide ; vous fermez un sujet quand il est terminé', to_discussion: 'Convertir en discussion', sel_discussion: 'Discussion',
  add_line__discussion: 'Nouveau sujet, puis Entrée…', note_placeholder__discussion: 'Votre message pour l\'IA…  (Ctrl+Entrée pour envoyer)', add_note__discussion: 'Envoyer', talk_wait: 'En attente de l\'IA', talk_answer: 'L\'IA a répondu', talk_close: 'Clore la discussion', talk_closed: 'Discussion close et archivée', reason_discussed: 'Discuté', talk_n: '{n} sujet(s)', whole_talk: 'Clore tous les sujets', err_discussion_open: 'Un sujet de discussion ne se valide pas : répondez dans une note.',
  cat: 'Catégorie', cat_menu: 'Catégorie', cat_none: 'Sans catégorie', cat_auto: 'Automatique', cat_new: 'Nouvelle catégorie…', cat_rename: 'Renommer la catégorie', cat_remove: 'Retirer la catégorie (garde ses checklists)', cat_optional: 'Catégorie (facultatif)', cat_fold: 'Réduire ou déplier',
  'cat_@branch': 'Branches git', 'cat_@commit': 'Commits', checks: 'Validations git', checks_d: 'Validations de travaux déjà faits, rangées par branche et par commit. Elles sont facultatives : ce volet peut rester fermé.', checks_none: 'Aucune validation à faire.', checks_only: 'Il ne reste que des validations git facultatives.', checks_ignore: 'Ignorer toutes ces validations', checks_close: 'Fermer le volet',
  checks_aside: 'Ranger les validations git dans un volet à part', h_checks_aside: 'Les checklists simples créées par une IA dans un projet git quittent la liste principale. Éteint : tout reste ensemble.', checks_count: 'Compter et annoncer les validations git', h_checks_count: 'Les ajoute aux nombres, à « À faire maintenant » et aux notifications.', checks_width: 'Largeur du volet des validations git', h_checks_width: 'En pixels. On peut aussi tirer son bord à la souris.',
});

/** The two categories of git, in the order of the panel. */
const GIT_GROUPS = ['@branch', '@commit'];

/* ---------- Discussions ---------- */

/** Returns true when a line waits for the user, in a checklist of this kind; a discussion never does. */
function waitsUser(item, mode) {
  if (mode === 'discussion') return false;
  return (item.status === 'todo' && !doubleKind(mode)) || (item.status === 'review' && !item.human_ok);
}

/** Returns true when a subject waits for the AI: the user spoke last, or opened it without a message. */
function talkWaits(item) {
  const said = item.notes.filter((n) => !n.text.startsWith('\u2714'));
  return (said.length ? said[said.length - 1].author : item.author) !== 'ai';
}

/** Closes a subject of a discussion, with a way back. */
async function closeTalk(ctx) {
  await flushNote(ctx);
  const out = await act('close_talk', { checklist: ctx.checklist, item: ctx.item });
  if (!out) return;
  S.open.delete(ctx.item);
  if (archFilter()) await loadArchive();
  render();
  const entry = out.result.archived;
  toast(t('talk_closed'), { action: { label: t('undo'), fn: async () => { if (await act('restore_entry', { entry: entry.id })) { if (archFilter()) await loadArchive(); render(); } } } });
}

/* ---------- Categories ---------- */

/** Returns the category a checklist is shown in, as the engine chose it ('' for none). */
function catOf(c, project = S.project) {
  return ((project && project.groups) || {})[c.id] || '';
}

/** Returns true for a checklist shown in the side panel. */
function isAside(c, project = S.project) {
  return S.config.settings.checks_aside && GIT_GROUPS.includes(catOf(c, project));
}

/** Returns true for a checklist the numbers and the notifications leave out. */
function isQuiet(c, project = S.project) {
  return isAside(c, project) && !S.config.settings.checks_count;
}

/** Returns the name of a category for the user. */
function catName(name) {
  return GIT_GROUPS.includes(name) ? t(`cat_${name}`) : name;
}

/** Returns the names of the categories of the main list, in the order they appear. */
function catNames() {
  return [...new Set(S.project.checklists.filter((c) => !isAside(c)).map((c) => catOf(c)).filter(Boolean))];
}

/** Returns the checklists of the main list by category: first those without one. */
function catSets() {
  const main = S.project.checklists.filter((c) => !isAside(c));
  return ['', ...catNames()].map((name) => ({ name, lists: main.filter((c) => catOf(c) === name) }));
}

/** Key that remembers a folded category, beside the folded sections. */
function catKey(name) {
  return `@cat|${name}`;
}

/** Returns the title of a category of the main list. */
function catHeadHtml(name, lists, folded) {
  const left = lists.reduce((n, c) => n + c.items.filter((i) => waitsUser(i, c.mode)).length, 0);
  return `<div class="cat-head ${folded ? 'closed' : ''}" data-act="toggle-cat" data-group="${esc(name)}" title="${esc(t('cat_fold'))}"><span class="chev">${ICON.chev}</span><b>${esc(catName(name))}</b><span class="chip">${ICON.list}${lists.length}</span>${left ? `<span class="chip">${left} ${esc(t('stat_todo'))}</span>` : ''}<span class="spacer"></span><button class="icon-btn" data-act="cat-menu">${ICON.dots}</button></div>`;
}

/** Puts checklists in a category, as one step that can be undone. */
async function setCategory(ids, category) {
  if (!(await act('batch', { action: 'list_category', category, targets: ids.map((checklist) => ({ checklist })) }))) return;
  S.closedSecs.delete(catKey(category));
  if (SEL.on) selStop();
  render();
}

/** Asks for the name of a category, then puts checklists in it. */
async function askCategory(ids, value = '') {
  const out = await modal({ title: t(value ? 'cat_rename' : 'cat_new'), fields: [{ key: 'name', label: t('cat'), value }] });
  if (out && out.name.trim()) setCategory(ids, out.name.trim());
}

/** Returns the entries that put checklists in a category. */
function categoryEntries(ids) {
  const lists = S.project.checklists.filter((c) => ids.includes(c.id));
  const now = lists.length === 1 ? catOf(lists[0]) : null;
  const to = (label, value, icon) => ({ label, icon, fn: () => setCategory(ids, value) });
  return [
    ...(now === '' ? [] : [to(t('cat_none'), 'none', 'x')]),
    ...catNames().filter((n) => n !== now && !GIT_GROUPS.includes(n)).map((n) => to(n, n, 'layers')),
    { label: t('cat_new'), icon: 'plus', fn: () => askCategory(ids) }, '-',
    ...GIT_GROUPS.filter((n) => n !== now).map((n) => to(catName(n), n, 'branch')),
    ...(lists.some((c) => c.category) ? [to(t('cat_auto'), '', 'undo')] : []),
  ];
}

/** Returns the menu of a category. */
function categoryMenu(name) {
  const lists = S.project.checklists.filter((c) => catOf(c) === name), ids = lists.map((c) => c.id), git = GIT_GROUPS.includes(name);
  return [
    ...(git ? [] : [{ label: t('cat_rename'), icon: 'edit', fn: () => askCategory(ids, name) }]),
    { label: t('cat_remove'), icon: 'x', fn: () => setCategory(ids, 'none') },
    ...(lists.some((c) => c.items.length) ? ['-', ...wholeActions(lists)] : []),
  ];
}

/* ---------- Side panel of the git validations ---------- */

/** Returns true when the user opened the panel; it stays closed until then. */
function checksOpen() {
  return localStorage.getItem('turingcheck.checks') === '1';
}

/** Returns the checklists of the panel. */
function asideLists() {
  return S.project.checklists.filter((c) => isAside(c));
}

/** Returns the button of the bar that opens the panel; it is not there when the panel would be empty. */
function checksButton() {
  const lists = asideLists();
  if (!S.config.settings.checks_aside || (!lists.length && !checksOpen())) return '';
  const n = lists.reduce((sum, c) => sum + c.items.filter((i) => waitsUser(i, c.mode)).length, 0);
  return `<button class="btn checks-btn ${checksOpen() ? 'on' : ''}" data-act="checks" title="${esc(t('checks_d'))}">${ICON.branch}${esc(t('checks'))}${n ? `<small>${n}</small>` : ''}</button>`;
}

/** Returns one checklist of the panel, on one line until it is opened. */
function checkCard(c) {
  const items = c.items.filter(searchMatch), open = S.closedSecs.has(`@open|${c.id}`) || !!S.search.trim();
  const left = c.items.filter((i) => waitsUser(i, c.mode)).length, failed = c.items.filter((i) => i.status === 'failed').length;
  return `<section class="card cl mini ${open ? '' : 'closed'}" data-cl="${esc(c.id)}"><header class="cl-head" data-act="toggle-check"><span class="chev">${ICON.chev}</span><h3 class="grow" title="${esc(c.context || c.title)}">${esc(c.title)}</h3>
    ${failed ? `<span class="badge bad">${failed}</span>` : ''}<span class="chip">${left}</span>${c.commit ? `<span class="chip mono">${esc(c.commit.slice(0, 7))}</span>` : ''}<button class="icon-btn" data-act="cl-menu">${ICON.dots}</button></header>
    ${open ? `<div class="fold"><div>${sectionsHtml(c, items, (it) => itemHtml(it, 0, false, c))}</div></div>` : ''}</section>`;
}

/** Returns the panel: the git branches, then the commits, each group folds. */
function checksHtml() {
  if (S.view !== 'tests' || !S.project || X.overlay || !S.config.settings.checks_aside || !checksOpen()) return '';
  const lists = asideLists().filter((c) => !S.search.trim() || c.items.some(searchMatch));
  const groups = GIT_GROUPS.map((name) => {
    const own = lists.filter((c) => catOf(c) === name);
    if (!own.length) return '';
    const folded = S.closedSecs.has(catKey(name));
    const body = folded ? '' : groupRows(own, (c) => c.branch || '').map((rows) => `${rows[0].branch ? `<div class="check-branch">${ICON.branch}${esc(rows[0].branch)}</div>` : ''}${rows.map(checkCard).join('')}`).join('');
    return catHeadHtml(name, own, folded) + body;
  }).join('');
  return `<aside class="checks" aria-label="${esc(t('checks'))}"><div class="grip grip-checks" data-grip="checks_width" title="${esc(t('grip_hint'))}"></div>
    <header class="checks-head"><h2>${esc(t('checks'))}</h2><span class="spacer"></span>${lists.some((c) => c.items.some((i) => waitsUser(i, c.mode))) ? `<button class="btn small" data-act="quick-checks">${ICON.bolt}${esc(t('quick'))}</button><button class="icon-btn" data-act="checks-ignore" title="${esc(t('checks_ignore'))}">${ICON.skip}</button>` : ''}
      <button class="icon-btn" data-act="checks" title="${esc(t('checks_close'))}">${ICON.x}</button></header>
    <div class="checks-list"><p class="hint">${esc(t('checks_d'))}</p>${groups || `<div class="hint">${esc(t('checks_none'))}</div>`}</div></aside>`;
}

/** Runs the actions of this file; returns true when the action was handled. */
async function groupAction(name, el, ctx) {
  const flip = (key) => { S.closedSecs.has(key) ? S.closedSecs.delete(key) : S.closedSecs.add(key); sessionSoon(); render(); };
  const group = el.closest('[data-group]');
  switch (name) {
    case 'toggle-cat': flip(catKey(group.dataset.group)); return true;
    case 'cat-menu': { const r = el.getBoundingClientRect(); showMenu(r.left, r.bottom + 4, categoryMenu(group.dataset.group)); return true; }
    case 'toggle-check': flip(`@open|${ctx.checklist}`); return true;
    case 'checks': localStorage.setItem('turingcheck.checks', checksOpen() ? '0' : '1'); render(); return true;
    case 'quick-checks': X.quick.checks = true; X.quick.note = false; X.quick.pin = ''; showView('quick'); return true;
    case 'checks-ignore': {
      const targets = asideLists().flatMap((c) => c.items.filter((i) => waitsUser(i, c.mode)).map((i) => ({ checklist: c.id, item: i.id })));
      if (!targets.length || !(await modal({ title: t('whole_q', { what: t('checks_ignore'), n: targets.length }), ok: 'OK' }))) return true;
      if (await act('batch', { action: 'ignore', targets })) { if (archFilter()) await loadArchive(); render(); toast(t('sel_done', { n: targets.length }), S.config.settings.undo_limit ? { action: { label: t('undo'), fn: () => goHistory('undo') } } : {}); }
      return true;
    }
    default: return false;
  }
}
