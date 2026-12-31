/* TuringCheck — filters, sections, mentions, archived lines, keys on the hovered line */

'use strict';

/* ---------- Sections, mentions, archived lines in the list, keys on the hovered line, session ---------- */

/** Returns true when the Tests screen also lists archived lines (filters "validated" and "ignored"). */
function archFilter() {
  return S.view === 'tests' && ['all', 'done', 'ignored', 'abandoned'].some(hasFilter);
}

/** Names of the filters of the Tests screen. */
const FILTERS = ['all', 'todo', 'review', 'failed', 'done', 'ignored', 'abandoned'];

/** Names of the filters of the Archive screen. */
const ARCH_TABS = ['all', 'ok', 'ai', 'ignored', 'abandoned'];

/** Returns true when a filter of the Tests screen is chosen (several can be chosen at once). */
function hasFilter(name) {
  return S.filter.split(',').includes(name);
}

/** Returns a saved choice of filters when it is valid, "all" otherwise. */
function validFilter(value) {
  return typeof value === 'string' && value.split(',').every((f) => FILTERS.includes(f)) ? value : 'all';
}

document.addEventListener('change', (e) => {
  // Origin filter of the Tests screen: one branch or one version.
  if (!e.target.matches || !e.target.matches('[data-origin]')) return;
  S.origin = e.target.value;
  sessionSoon();
  render();
});

/** Returns the menu that moves a line: one entry per other checklist, and one that makes a new checklist for it. */
function moveMenu(ctx) {
  const go = async (args) => { await flushNote(ctx); if (await act('move_item', { checklist: ctx.checklist, item: ctx.item, ...args })) { toast(t('moved')); render(); } };
  const others = S.project.checklists.filter((c) => c.id !== ctx.checklist).map((c) => ({ label: c.title, icon: 'list', fn: () => go({ to: c.id }) }));
  return [...others, ...(others.length ? ['-'] : []), { label: t('move_new'), icon: 'plus', fn: async () => {
    const out = await modal({ title: t('move_new'), fields: [{ key: 'title', label: t('title'), value: '' }] });
    if (out && out.title.trim()) go({ new_title: out.title });
  } }, sendEntry({ items: [{ checklist: ctx.checklist, item: ctx.item }] }, 'tr_other')];
}

/** Adds or removes one filter; "all" replaces the others, and no choice at all means "all". */
function toggleFilter(name) {
  let chosen = S.filter.split(',').filter((f) => FILTERS.includes(f) && f !== 'all');
  if (name === 'all') chosen = [];
  else if (chosen.includes(name)) chosen = chosen.filter((f) => f !== name);
  else chosen.push(name);
  S.filter = chosen.length ? FILTERS.filter((f) => chosen.includes(f)).join(',') : 'all';
}

/** Returns the message the AI highlighted on a line, with the button that shows and changes its "read" state (no button in the archive). */
function hlBarHtml(item, live) {
  if (!item.highlight) return '';
  const read = !!item.highlight_read;
  const imp = !!item.highlight_important;
  const state = live ? `<button class="btn small hl-btn ${read ? 'on' : imp ? 'danger solid' : 'primary'}" data-act="ack-hl" title="${esc(t(read ? 'hl_undo' : 'hl_ack'))}">${ICON.check}${esc(t(read ? 'hl_read' : 'hl_ack'))}</button>`
    : `<span class="badge ${read ? 'ok' : imp ? 'bad' : 'ai'}">${read ? ICON.check : ''}${esc(t(read ? 'hl_read' : 'hl_unread'))}</span>`;
  return `<div class="hl-bar ${read ? 'read' : ''} ${imp ? 'imp' : ''}"><span class="hl-ic">${ICON.bot}</span><div class="hl-txt"><b>${esc(t(imp ? 'hl_important' : 'hl_title'))}</b><span>${rich(item.highlight)}</span></div>${state}</div>`;
}

/** Returns the kind of an archived line: `ign`, `abn`, `ai` or `ok`. */
function archKind(e) {
  return e.reason === 'ignored' ? 'ign' : e.reason === 'abandoned' ? 'abn' : e.reason === 'ai_resolved' ? 'ai' : 'ok';
}

/** Archives a line as "abandoned" (it will not be done), with a way back. */
async function abandonItem(ctx) {
  if (kindOf(ctx.checklist) === 'discussion') return closeTalk(ctx);
  await flushNote(ctx);
  const out = await act('abandon_item', { checklist: ctx.checklist, item: ctx.item });
  if (!out) return;
  S.open.delete(ctx.item);
  if (archFilter()) await loadArchive();
  render();
  const entry = out.result.archived;
  toast(t('abandoned_toast'), { action: { label: t('undo'), fn: async () => { if (await act('restore_entry', { entry: entry.id })) { S.seen.delete(ctx.item); if (archFilter()) await loadArchive(); render(); } } } });
}

/** Reloads the archive and redraws the screen that shows it. */
async function reloadArchive() {
  await loadArchive();
  render();
}

/** Returns true when the lines of a checklist wait for an answer of the user: ideas or questions. */
function isIdeas(id) {
  const c = S.project && S.project.checklists.find((x) => x.id === id);
  return !!c && answerKind(c.mode);
}

/** Returns true when a checklist asks for a double validation. */
function isDouble(id) {
  const c = S.project.checklists.find((x) => x.id === id);
  return !!c && doubleKind(c.mode);
}

/** Saves the note being written on a line before an action moves that line, so the text is never lost. */
async function flushNote(ctx) {
  const key = `note:${ctx.item}`;
  const text = (S.drafts[key] || '').trim();
  if (!text) return;
  const pend = pendingNote(ctx.checklist, ctx.item);
  const args = { checklist: ctx.checklist, item: ctx.item, text };
  if (!(pend ? await act('update_note', { ...args, note: pend.id }) : await act('add_note', args))) return;
  S.drafts[key] = '';
  delete S.pending[ctx.item];
}

/** Returns the archived lines the Tests screen must show for the filters "validated" and "ignored". */
function archEntries() {
  if (!archFilter()) return [];
  const q = S.search.trim().toLowerCase();
  const want = hasFilter('all') ? null : [...(hasFilter('done') ? ['ok', 'ai'] : []), ...(hasFilter('ignored') ? ['ign'] : []), ...(hasFilter('abandoned') ? ['abn'] : [])];
  return S.archive.filter((e) => !want || want.includes(archKind(e))).filter(originMatch).filter((e) => tagMatch(e.item, null)).filter((e) => !q || [e.item.text, ...(e.item.tags || []).map((x) => `#${tagName(x)}`), e.checklist_title, ...e.item.notes.map((n) => n.text)].join('\n').toLowerCase().includes(q));
}

/** Returns true when an archived line matches the filter and the search of the Archive screen. */
function archTabMatch(e) {
  const kind = { ign: 'ignored', abn: 'abandoned', ai: 'ai', ok: 'ok' }[archKind(e)];
  if (X.archTab !== 'all' && X.archTab !== kind) return false;
  const q = S.search.trim().toLowerCase();
  return !q || [e.item.text, ...(e.item.tags || []).map((x) => `#${tagName(x)}`), e.checklist_title, ...e.item.notes.map((n) => n.text)].join('\n').toLowerCase().includes(q);
}

/** Returns an archived line drawn like a line of a checklist: green when validated, accent colour when closed by the AI, grey when ignored. */
function archRowHtml(e) {
  const kind = archKind(e);
  const it = e.item;
  return `<div class="item arch a-${kind} ${S.openEntries.has(e.id) ? 'open' : ''}" data-entry="${esc(e.id)}">
    <div class="item-row" data-act="entry-toggle"><span class="check">${kind === 'ign' ? ICON.skip : kind === 'abn' ? ICON.x : ICON.check}</span>
      <div class="item-main"><div class="item-text">${esc(it.text)}</div>
        <div class="item-sub"><span class="badge ${kind === 'ai' ? 'ai' : kind === 'ok' ? 'ok' : ''}">${esc(t(`reason_${e.reason}`))}</span>${metaHtml({ ...it, retest: 0 })}${it.notes.length ? `<span class="chip">${ICON.note}${it.notes.length}</span>` : ''}<span class="chip">${ICON.archive}${esc(when(e.archived_at))}</span></div></div>
      <div class="item-tools"><button class="icon-btn" data-act="copy-text" data-text="#${esc(it.id)}" title="${esc(t('copy_mention'))}">${ICON.copy}</button><button class="icon-btn" data-act="restore" title="${esc(t('restore'))}">${ICON.undo}</button><button class="icon-btn" data-act="delete-entry" title="${esc(t('delete'))}">${ICON.trash}</button></div></div>
    ${hlBarHtml(it, false)}
    <div class="fold"><div><div class="item-body">
      ${it.steps || it.expected ? `<div class="kv">${it.steps ? `<div><div class="label">${esc(t('steps'))}</div><div class="pre">${esc(it.steps)}</div></div>` : ''}${it.expected ? `<div><div class="label">${esc(t('expected'))}</div><div class="pre">${esc(it.expected)}</div></div>` : ''}</div>` : ''}
      <div class="notes">${it.notes.map((n) => noteHtml(n, true)).join('') || `<span class="hint">${esc(t('no_notes'))}</span>`}</div>
    </div></div></div></div>`;
}

/** Returns the archived lines of one checklist, to draw inside its card. */
function archRowsFor(id) {
  const rows = archEntries().filter((e) => e.checklist_id === id);
  rows.forEach((e) => X.archUsed.add(e.id));
  return rows.map(archRowHtml).join('');
}

/** Returns one card per checklist that no longer exists, holding its archived lines. */
function archRestCards() {
  const aside = (e) => S.config.settings.checks_aside && GIT_GROUPS.includes(e.category);
  const rest = archEntries().filter((e) => !X.archUsed.has(e.id) && !aside(e)).slice(0, 400);
  const ids = [...new Set(rest.map((e) => e.checklist_id))];
  return ids.map((id) => {
    const rows = rest.filter((e) => e.checklist_id === id);
    return `<section class="card cl"><header class="cl-head" style="cursor:default"><div class="grow"><h3>${esc(rows[0].checklist_title || id)}</h3></div>
      ${rows[0].version ? `<span class="chip origin">v${esc(rows[0].version)}</span>` : ''}<span class="chip">${ICON.archive}${rows.length} ${esc(t('archived_tag'))}</span></header>
      <div class="fold"><div>${rows.map(archRowHtml).join('')}</div></div></section>`;
  }).join('');
}

/** Returns the lines of a checklist, grouped under the title of their section when they have one. */
function sectionsHtml(c, items, draw) {
  // Lines without a section come first, so they never look like the end of the section above them.
  // An empty section is only drawn when it is pinned, whatever the filter; a search only shows what it finds.
  const names = ['', ...sectionNames(c).filter((n) => items.some((i) => i.section === n) || (sectionPinned(c, n) && (!S.search.trim() || isNewSection(c, n))))];
  return names.map((name) => {
    const rows = items.filter((i) => (i.section || '') === name);
    if (!name) return rows.map(draw).join('');
    const closed = S.closedSecs.has(`${c.id}|${name}`);
    const left = rows.filter((i) => i.status === 'todo' || i.status === 'review').length;
    return `<div class="sec ${closed ? 'closed' : ''}" data-sec="${esc(name)}"><div class="sec-head" data-act="toggle-sec"><span class="chev">${ICON.chev}</span><b>${esc(name)}</b>${tagsHtml(((c.sections || []).find((s) => s.name === name) || {}).tags)}${tagAddHtml()}${sectionPinned(c, name) ? `<span class="chip pinned" title="${esc(t('sec_pinned'))}">${ICON.pin}</span>` : ''}<span class="chip">${left} / ${rows.length}</span>
      <span class="spacer"></span><button class="icon-btn" data-act="sec-menu" title="${esc(t('sec_menu'))}">${ICON.dots}</button><button class="icon-btn" data-act="sec-add" title="${esc(t('add_line'))}">${ICON.plus}</button></div>${closed ? '' : rows.map(draw).join('')}</div>`;
  }).join('');
}

/** Opens the dialog that puts a line in a section. */
async function editSection(ctx) {
  const item = findItem(ctx.checklist, ctx.item);
  const c = S.project.checklists.find((x) => x.id === ctx.checklist);
  if (!item || !c) return;
  const known = sectionNames(c);
  const out = await modal({ title: t('section'), text: `${t('section_hint')}${known.length ? `\n${t('section_known', { list: known.join(', ') })}` : ''}`, fields: [{ key: 'section', label: t('section'), value: item.section || known[known.length - 1] || '' }] });
  if (out && (await act('set_section', { checklist: ctx.checklist, item: ctx.item, section: out.section }))) render();
}

/** Copies a text to the clipboard and says so. */
async function copyText(text) {
  try { await navigator.clipboard.writeText(text); toast(t('copied')); } catch { toast(t('copy_failed'), { type: 'bad' }); }
}

/** Finds a line of the open project by its identifier alone. */
function lineById(id) {
  if (!S.project) return null;
  for (const c of S.project.checklists) {
    const item = c.items.find((i) => i.id === id);
    if (item) return { c, item };
  }
  return null;
}

/** Finds an archived line by its identifier; the archive is read once for each unknown identifier, then the screen is drawn again. */
function archivedById(id) {
  if (!S.project) return null;
  const entry = S.archive.find((e) => e.item.id === id);
  const key = `${S.project.path}|${id}`;
  if (entry || X.archAsked.has(key)) return entry || null;
  X.archAsked.add(key);
  clearTimeout(X.archTimer);
  X.archTimer = setTimeout(async () => { await loadArchive(); render(); }, 30);
  return null;
}

/** Finds a journal entry by its identifier; the journal is read once for each unknown identifier, then the screen is drawn again. */
function journalById(id) {
  if (!S.project) return null;
  const entry = J.path === S.project.path ? J.list.find((e) => e.id === id) : null;
  const key = `journal|${S.project.path}|${id}`;
  if (entry || X.archAsked.has(key)) return entry || null;
  X.archAsked.add(key);
  clearTimeout(X.jrTimer);
  X.jrTimer = setTimeout(async () => { await loadJournal(); render(); }, 30);
  return null;
}

/** Returns the link to a journal entry, with the start of its title. */
function journalMention(entry) {
  const name = entry.title || entry.text;
  return `<a class="mention jr-mention" data-act="goto-journal" data-goto="${esc(entry.id)}" title="#${esc(entry.id)} · ${esc(t('tab_journal'))}">${ICON.note}${esc(name.length > 48 ? `${name.slice(0, 48)}…` : name)}</a>`;
}

/** Shows a journal entry on its screen and makes it blink once. */
async function gotoJournal(id) {
  if (X.overlay) return;
  J.filter = 'all'; J.search = '';
  await loadJournal();
  J.unread = S.project.journal_unread || 0;
  await showView('journal');
  flashTarget($$('#main .jr[data-entry]').find((x) => x.dataset.entry === id));
}

/** Makes a note safe for HTML and turns `#line`, `#line.note` and `#journal entry` into links. */
function rich(text) {
  return esc(text).replace(/(^|[\s(])#([a-z0-9]{6,24})(?:\.([a-z0-9]{6,24}))?/g, (all, pre, id, nid) => {
    const live = lineById(id), entry = live ? null : journalById(id);
    if (entry) return `${pre}${journalMention(entry)}`;
    const hit = live || archivedById(id);
    // A line of the lists may be archived later: it will then be looked for again.
    if (live) X.archAsked.delete(`${S.project.path}|${id}`);
    if (!hit) return all;
    const label = hit.item.text.length > 48 ? `${hit.item.text.slice(0, 48)}…` : hit.item.text;
    return `${pre}<a class="mention ${live ? '' : 'old'}" data-act="goto" data-goto="${id}" data-gnote="${nid || ''}" title="#${id}${nid ? `.${nid}` : ''}${live ? '' : ` · ${esc(t('archived_tag'))}`}">${live ? '' : ICON.archive}${nid ? ICON.note : ''}#${esc(label)}</a>`;
  });
}

/** Shows a mentioned line (and the mentioned note), unfolding what hides it. */
function gotoLine(id, nid) {
  const hit = lineById(id);
  if (X.overlay) return;
  if (!hit) return gotoArchived(id, nid);
  S.view = 'tests'; S.filter = 'all'; S.search = '';
  S.closed.delete(hit.c.id);
  S.closedSecs.delete(catKey(catOf(hit.c)));
  if (isAside(hit.c)) { localStorage.setItem('turingcheck.checks', '1'); S.closedSecs.add(`@open|${hit.c.id}`); }
  S.closedSecs.delete(`${hit.c.id}|${hit.item.section}`);
  S.open.add(id);
  S.active = { checklist: hit.c.id, item: id };
  render();
  const line = $$('[data-item]').find((x) => x.dataset.item === id);
  flashTarget(line, nid);
}

/** Shows an archived line (and one of its notes) on the Archive screen. */
async function gotoArchived(id, nid) {
  await loadArchive();
  const entry = S.archive.find((e) => e.item.id === id);
  if (!entry) return;
  X.archTab = 'all'; S.search = '';
  S.openEntries.add(entry.id);
  await showView('archive');
  flashTarget($$('#main [data-entry]').find((x) => x.dataset.entry === entry.id), nid);
}

/** Scrolls to a line, or to one of its notes, and makes it blink once. */
function flashTarget(line, nid) {
  const target = (nid && line && $$('[data-note]', line).find((x) => x.dataset.note === nid)) || line;
  if (!target) return;
  // Far lines are not drawn yet: a smooth movement would stop before them, so the page jumps there.
  const near = Math.abs(target.getBoundingClientRect().top) < window.innerHeight * 2;
  target.scrollIntoView({ block: 'center', behavior: near && S.config.settings.animations ? 'smooth' : 'auto' });
  target.classList.add('flash');
  setTimeout(() => target.classList.remove('flash'), 1600);
}

/** After each keystroke in a note: a `#` or `@` just typed starts the choice of a line with the mouse. */
function pickWatch(el) {
  const key = el.dataset.draft || '';
  const at = el.selectionStart - 1;
  const ch = el.value[at], before = at > 0 ? el.value[at - 1] : ' ';
  if (!key.startsWith('note:') || el.selectionStart !== el.selectionEnd || (ch !== '#' && ch !== '@') || !/\s/.test(before)) return endPick();
  X.pick = { key, at };
  document.body.classList.add('picking');
  toast(t('pick_hint'), { type: 'info', id: 'pick' });
}

/** Leaves the choice of a line to mention. */
function endPick() {
  X.pick = null;
  document.body.classList.remove('picking');
}

/** While a mention is being chosen, a click on a line or a note writes its identifier in the note; returns true when the click was used. */
function pickClick(e) {
  if (!X.pick || e.target.closest('textarea, input, .composer, .veil')) return false;
  const ctx = contextOf(e.target);
  const { key, at } = X.pick;
  endPick();
  if (!ctx || !ctx.item) return false;
  const token = `#${ctx.item}${ctx.note ? `.${ctx.note}` : ''} `;
  const text = S.drafts[key] || '';
  S.drafts[key] = text.slice(0, at) + token + text.slice(at + 1);
  render();
  const field = $$('[data-draft]').find((x) => x.dataset.draft === key);
  if (field) { field.focus(); field.setSelectionRange(at + token.length, at + token.length); }
  sessionSoon();
  return true;
}

/** Runs V, P, I or N on the line under the mouse, when the setting allows it; returns true when the key was used. */
function hoverKey(e) {
  const mode = S.config.settings.hover_keys;
  const want = { plain: [false, false, false], shift: [true, false, false], alt: [false, true, false], ctrl: [false, false, true] }[mode];
  if (!want || S.view !== 'tests' || $('.veil') || !$('#menu').hidden || (e.target.closest && e.target.closest('input, textarea, select'))) return false;
  if (e.shiftKey !== want[0] || e.altKey !== want[1] || (e.ctrlKey || e.metaKey) !== want[2]) return false;
  const name = { KeyV: 'pass', KeyP: 'fail', KeyI: 'ignore', KeyN: 'note' }[e.code];
  const el = name && X.hover ? $$('.item[data-item]').find((x) => x.dataset.item === X.hover) : null;
  if (!el) return false;
  e.preventDefault();
  const ctx = contextOf(el);
  S.active = { checklist: ctx.checklist, item: ctx.item };
  if (name === 'pass') passItem(ctx); else if (name === 'fail') failItem(ctx); else if (name === 'ignore') ignoreItem(ctx); else openItem(ctx);
  return true;
}
