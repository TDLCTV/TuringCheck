// TuringCheck — the Journal screen (notes of the AI and ideas, tied to versions and commits)
// and moving things with the mouse: lines into sections or other checklists, checklists among themselves.
'use strict';

Object.assign(window.I18N.en, {
  tab_journal: 'Journal', j_intro: 'What the AI wants you to remember (advice, warnings, limits, things it could not check) and the ideas, kept with the version and the commit of the moment.',
  j_critical_notif: 'Critical note to read',
  j_all: 'Everything', j_unread: 'Not read', j_notes: 'Notes of the AI', j_ideas: 'Ideas', j_critical: 'Critical', j_search: 'Search in the journal… (word, version, commit)',
  j_new_idea: 'New idea', j_idea_title: 'The idea in a few words', j_idea_text: 'Details (optional)', j_empty: 'Nothing here yet.', j_empty_hint: 'The AI writes here what it would otherwise only say in the conversation. You can also note your ideas.',
  j_note: 'Note', j_idea: 'Idea', j_by_ai: 'AI', j_by_user: 'You', j_imp_info: 'Information', j_imp_important: 'Important', j_imp_critical: 'Critical',
  j_when: 'When this matters', j_read: 'I have read it', j_read_done: 'Read', j_unclear: 'I do not understand', j_unclear_done: 'Explanation asked', j_unclear_q: 'What is not clear? (optional)',
  j_unclear_sent: 'The AI will explain it again', j_reply: 'Answer', j_keep: 'Make it a checklist line', j_drop: 'Drop', j_reopen: 'Reopen', j_obsolete: 'No longer applies', j_delete: 'Delete',
  j_state_kept: 'Kept', j_state_dropped: 'Dropped', j_state_obsolete: 'No longer applies', j_line: 'See the line', j_to_which: 'Which checklist?', j_new_list: 'New checklist…', j_kept_toast: 'Idea added to the checklist',
  now_order: 'Order: the lines the AI marked as important, then its other messages not read, then the oldest lines.',
  add_sec: 'Section of the new line', add_sec_none: 'No section', note_edit_hint: 'Ctrl+Enter or a click outside saves · Esc cancels', fresh_list: 'New',
  now_btn: 'To do now', now_title: 'To do now', now_all: 'All projects', now_intro: 'The lines waiting for you, by project, checklist and section.', now_empty: 'Nothing is waiting for you.', now_open: 'Open the project',
  zone: 'Zone', zone_edit: 'Zone…', zone_hint: 'The part of the product this line tests, in one or two words (settings, capture…). TuringCheck counts the problems per zone.', zone_known: 'Zones already used: {list}',
  zones_title: 'Fragile zones', zones_intro: 'The parts that break most often: problems reported per zone, archived lines included.', zones_none: 'No zone yet. The AI gives a zone to each new line; you can also set one from the menu of a line.',
  zones_no_zone: 'no zone', zones_fails: '{n} problem(s)', zones_lines: '{n} line(s)', zones_open: '{n} open now',
  j_group_version: 'Version', j_no_version: 'No version', j_copy: 'Copy the text', dnd_hint: 'Drag to move',
});
Object.assign(window.I18N.fr, {
  tab_journal: 'Journal', j_intro: 'Ce que l\'IA veut que vous reteniez (conseils, avertissements, limites, choses qu\'elle n\'a pas pu vérifier) et les idées, gardés avec la version et le commit du moment.',
  j_critical_notif: 'Note critique à lire',
  j_all: 'Tout', j_unread: 'Non lues', j_notes: 'Notes de l\'IA', j_ideas: 'Idées', j_critical: 'Critiques', j_search: 'Chercher dans le journal… (mot, version, commit)',
  j_new_idea: 'Nouvelle idée', j_idea_title: 'L\'idée en quelques mots', j_idea_text: 'Détails (facultatif)', j_empty: 'Rien ici pour l\'instant.', j_empty_hint: 'L\'IA écrit ici ce qu\'elle ne dirait sinon que dans la conversation. Vous pouvez aussi y noter vos idées.',
  j_note: 'Note', j_idea: 'Idée', j_by_ai: 'IA', j_by_user: 'Vous', j_imp_info: 'Information', j_imp_important: 'Important', j_imp_critical: 'Critique',
  j_when: 'Quand c\'est utile', j_read: 'J\'ai lu', j_read_done: 'Lu', j_unclear: 'Je ne comprends pas', j_unclear_done: 'Explication demandée', j_unclear_q: 'Qu\'est-ce qui n\'est pas clair ? (facultatif)',
  j_unclear_sent: 'L\'IA va réexpliquer', j_reply: 'Répondre', j_keep: 'En faire une ligne de checklist', j_drop: 'Écarter', j_reopen: 'Rouvrir', j_obsolete: 'Ne s\'applique plus', j_delete: 'Supprimer',
  j_state_kept: 'Retenue', j_state_dropped: 'Écartée', j_state_obsolete: 'Ne s\'applique plus', j_line: 'Voir la ligne', j_to_which: 'Dans quelle checklist ?', j_new_list: 'Nouvelle checklist…', j_kept_toast: 'Idée ajoutée à la checklist',
  now_order: 'Ordre : les lignes que l\'IA a marquées importantes, puis ses autres messages non lus, puis les lignes les plus anciennes.',
  add_sec: 'Catégorie de la nouvelle ligne', add_sec_none: 'Sans catégorie', note_edit_hint: 'Ctrl+Entrée ou un clic ailleurs enregistre · Échap annule', fresh_list: 'Nouvelle',
  now_btn: 'À faire maintenant', now_title: 'À faire maintenant', now_all: 'Tous les projets', now_intro: 'Les lignes qui vous attendent, par projet, checklist et catégorie.', now_empty: 'Rien ne vous attend.', now_open: 'Ouvrir le projet',
  zone: 'Zone', zone_edit: 'Zone…', zone_hint: 'La partie du produit que cette ligne teste, en un ou deux mots (réglages, capture…). TuringCheck compte les problèmes par zone.', zone_known: 'Zones déjà utilisées : {list}',
  zones_title: 'Zones fragiles', zones_intro: 'Les parties qui cassent le plus souvent : problèmes signalés par zone, lignes archivées comprises.', zones_none: 'Aucune zone pour l\'instant. L\'IA donne une zone à chaque nouvelle ligne ; vous pouvez aussi en mettre une depuis le menu d\'une ligne.',
  zones_no_zone: 'sans zone', zones_fails: '{n} problème(s)', zones_lines: '{n} ligne(s)', zones_open: '{n} en cours',
  j_group_version: 'Version', j_no_version: 'Sans version', j_copy: 'Copier le texte', dnd_hint: 'Glisser pour déplacer',
});

/** State of the Journal screen. */
const J = { list: [], filter: 'all', search: '', path: '', unread: -1 };

/** Loads the journal of the open project. */
async function loadJournal() {
  if (!S.project) { J.list = []; return; }
  const out = await api('journal', { path: S.project.path }).catch(() => null);
  J.list = out && Array.isArray(out.result) ? out.result : [];
  J.path = S.project.path;
}

/** Returns true when a journal entry matches the filter and the search of the screen. */
function journalMatch(e) {
  if (J.filter === 'unread' && (e.read || e.state === 'obsolete')) return false;
  if (J.filter === 'notes' && e.kind !== 'note') return false;
  if (J.filter === 'ideas' && e.kind !== 'idea') return false;
  if (J.filter === 'critical' && e.importance !== 'critical') return false;
  const q = plain(J.search).split(/\s+/).filter(Boolean);
  if (!q.length) return true;
  const text = plain([e.title, e.text, e.relevance, e.version && `v${e.version}`, e.branch, e.commit, ...e.replies.map((r) => r.text)].join('\n'));
  return q.every((w) => text.includes(w));
}

/** Returns the HTML of one journal entry. */
function journalEntryHtml(e) {
  const idea = e.kind === 'idea';
  const closed = e.state === 'kept' || e.state === 'dropped' || e.state === 'obsolete';
  const origin = `${e.version ? `<span class="chip origin">v${esc(e.version)}</span>` : ''}${e.commit ? `<span class="chip origin" title="${esc(e.branch)}">${ICON.branch || ''}${esc(e.branch ? `${e.branch} @ ` : '')}${esc(e.commit)}</span>` : ''}`;
  const line = e.item && findItem(e.checklist, e.item) ? `<button class="chip link" data-j="goto">${ICON.list}${esc(t('j_line'))}</button>` : '';
  return `<article class="card jr ${idea ? 'idea' : 'note'} imp-${esc(e.importance || 'info')} ${e.read ? 'read' : 'unread'} ${closed ? 'closed' : ''}" data-entry="${esc(e.id)}">
    <header><span class="jr-ic">${idea ? ICON.bolt : ICON.bot}</span>
      <div class="grow"><h3>${esc(e.title || e.text.slice(0, 80))}</h3>
        <div class="item-sub"><span class="badge ${idea ? 'warn' : 'ai'}">${esc(t(idea ? 'j_idea' : 'j_note'))}</span>${e.importance && e.importance !== 'info' ? `<span class="badge ${e.importance === 'critical' ? 'bad' : 'warn'}">${esc(t(`j_imp_${e.importance}`))}</span>` : ''}
          ${closed ? `<span class="badge">${esc(t(`j_state_${e.state}`))}</span>` : ''}<span class="chip">${esc(t(e.author === 'ai' ? 'j_by_ai' : 'j_by_user'))} · ${esc(when(e.created))}</span>${origin}${line}</div></div>
      <button class="icon-btn" data-j="menu">${ICON.dots}</button></header>
    ${e.title && e.text ? `<div class="jr-text">${rich(e.text)}</div>` : ''}
    ${e.relevance ? `<div class="jr-when"><b>${esc(t('j_when'))}</b><span>${rich(e.relevance)}</span></div>` : ''}
    ${e.replies.length ? `<div class="jr-replies">${e.replies.map((r) => `<div class="jr-reply ${r.author === 'ai' ? 'ai' : ''}"><b>${esc(t(r.author === 'ai' ? 'j_by_ai' : 'j_by_user'))}</b><span>${rich(r.text)}</span><small>${esc(when(r.created))}</small></div>`).join('')}</div>` : ''}
    <footer>${e.author === 'ai' ? `<button class="btn small ${e.read ? 'hl-btn on' : e.importance === 'critical' ? 'danger solid' : 'primary'}" data-j="read">${ICON.check}${esc(t(e.read ? 'j_read_done' : 'j_read'))}</button>
      <button class="btn small ${e.unclear ? 'on-warn' : ''}" data-j="unclear">${esc(t(e.unclear ? 'j_unclear_done' : 'j_unclear'))}</button>` : ''}
      ${idea && !closed ? `<button class="btn small primary" data-j="keep">${ICON.plus}${esc(t('j_keep'))}</button><button class="btn small" data-j="drop">${esc(t('j_drop'))}</button>` : ''}
      ${closed ? `<button class="btn small" data-j="reopen">${esc(t('j_reopen'))}</button>` : ''}
      <button class="btn small" data-j="reply">${ICON.note}${esc(t('j_reply'))}</button></footer>
  </article>`;
}

/** Returns the HTML of the Journal screen: filters, search, then the entries grouped by version, newest first. */
function viewJournal() {
  const shown = J.list.filter(journalMatch).slice().reverse();
  const count = (f) => { const keep = J.filter; J.filter = f; const s0 = J.search; J.search = ''; const n = J.list.filter(journalMatch).length; J.filter = keep; J.search = s0; return n; };
  let html = `<div class="toolbar stick"><div class="hint jr-intro">${esc(t('j_intro'))}</div>
    <div class="seg">${['all', 'unread', 'critical', 'notes', 'ideas'].map((f) => `<button class="${J.filter === f ? 'on' : ''}" data-j="filter" data-f="${f}">${esc(t(`j_${f}`))} <small>${count(f)}</small></button>`).join('')}</div>
    <label class="search">${ICON.search}<input class="field" data-j-search placeholder="${esc(t('j_search'))}" spellcheck="false" value="${esc(J.search)}"></label>
    <button class="btn primary" data-j="new-idea">${ICON.plus}${esc(t('j_new_idea'))}</button></div>`;
  if (!shown.length) return `${html}<div class="empty"><b>${esc(t('j_empty'))}</b><div class="hint">${esc(t('j_empty_hint'))}</div></div>`;
  let group = null;
  for (const e of shown) {
    const key = e.version ? `${t('j_group_version')} ${e.version}` : t('j_no_version');
    if (key !== group) html += `<div class="origin-sep"><span>${esc(key)}</span></div>`;
    group = key;
    html += journalEntryHtml(e);
  }
  return html;
}

/** Sends a change of one journal entry, then reloads and redraws. */
async function journalAct(cmd, args) {
  const out = await act(cmd, args);
  if (!out) return null;
  await loadJournal();
  // The count is already known: no second drawing for it.
  J.unread = S.project.journal_unread || 0;
  render();
  return out;
}

/** Runs the action of a button of the Journal screen. */
async function journalClick(el) {
  const card = el.closest('[data-entry]');
  const id = card ? card.dataset.entry : '';
  const e = J.list.find((x) => x.id === id);
  switch (el.dataset.j) {
    case 'filter': J.filter = el.dataset.f; render(); break;
    case 'new-idea': {
      const out = await modal({ title: t('j_new_idea'), fields: [{ key: 'title', label: t('j_idea_title'), value: '' }, { key: 'text', label: t('j_idea_text'), area: true, value: '' }] });
      if (out && (out.title.trim() || out.text.trim())) await journalAct('journal_add', { kind: 'idea', title: out.title, text: out.text });
      break;
    }
    case 'read': if (e) await journalAct('journal_update', { entry: id, read: !e.read }); break;
    case 'unclear': {
      if (!e) break;
      if (e.unclear) { await journalAct('journal_update', { entry: id, unclear: false }); break; }
      const out = await modal({ title: t('j_unclear'), fields: [{ key: 'q', label: t('j_unclear_q'), area: true, value: '' }], ok: t('j_unclear') });
      if (out && (await journalAct('journal_update', { entry: id, unclear: true, reply: out.q }))) toast(t('j_unclear_sent'));
      break;
    }
    case 'reply': {
      const out = await modal({ title: t('j_reply'), fields: [{ key: 'reply', label: t('j_reply'), area: true, value: '' }] });
      if (out && out.reply.trim()) await journalAct('journal_update', { entry: id, reply: out.reply });
      break;
    }
    case 'keep': {
      const lists = S.project.checklists.map((c) => [c.id, c.title]);
      const out = await modal({ title: t('j_keep'), fields: [{ key: 'to', label: t('j_to_which'), options: [...lists, ['', t('j_new_list')]], value: lists.length ? lists[0][0] : '' }, { key: 'title', label: t('j_new_list'), value: '' }] });
      if (!out) break;
      const args = out.to ? { to: out.to } : { new_title: out.title.trim() || (e && e.title) || t('j_ideas') };
      if (await journalAct('idea_to_line', { entry: id, ...args })) toast(t('j_kept_toast'));
      break;
    }
    case 'drop': await journalAct('journal_update', { entry: id, state: 'dropped' }); break;
    case 'reopen': await journalAct('journal_update', { entry: id, state: 'open' }); break;
    case 'goto': if (e) { S.view = 'tests'; S.filter = 'all'; S.search = ''; S.open.add(e.item); render(); const row = document.querySelector(`.item[data-item="${e.item}"]`); if (row) row.scrollIntoView({ block: 'center' }); } break;
    case 'menu': {
      const r = el.getBoundingClientRect();
      showMenu(r.left, r.bottom + 4, [
        { label: t('j_copy'), icon: 'paste', fn: () => copyText([e.title, e.text, e.relevance].filter(Boolean).join('\n\n')) },
        ...(e.kind === 'note' && e.state !== 'obsolete' ? [{ label: t('j_obsolete'), icon: 'skip', fn: () => journalAct('journal_update', { entry: id, state: 'obsolete' }) }] : []),
        '-', { label: t('j_delete'), icon: 'trash', cls: 'danger', fn: async () => { if (await confirmDelete(t('j_delete'))) journalAct('journal_delete', { entry: id }); } },
      ]);
      break;
    }
    default:
  }
}

/* ---------- Fragile zones ---------- */

/** Problems counted per zone for the open project, loaded with the Archive screen. */
const ZONES = { list: [], path: '', mark: '' };

/** Loads the count of problems per zone of the open project. */
async function loadZones() {
  const out = await api('zones', { path: S.project.path }).catch(() => null);
  ZONES.list = out && Array.isArray(out.result) ? out.result : [];
  ZONES.path = S.project.path;
  ZONES.mark = S.project.fingerprint;
}

/** Returns the card of the fragile zones: one bar per zone, the longest for the zone that broke most. */
function zonesHtml() {
  const named = ZONES.list.filter((z) => z.zone);
  const max = Math.max(1, ...ZONES.list.map((z) => z.fails));
  const row = (z) => `<div class="zone-row" title="${esc(t('zones_lines', { n: z.lines }))}"><span class="zone-name">${esc(z.zone || t('zones_no_zone'))}</span>
    <div class="zone-bar"><i style="width:${Math.max(z.fails ? 3 : 0, (z.fails / max) * 100)}%" class="${z.open ? 'open' : ''}"></i></div>
    <span class="zone-n"><b>${z.fails}</b> · ${esc(t('zones_lines', { n: z.lines }))}${z.open ? ` · <em>${esc(t('zones_open', { n: z.open }))}</em>` : ''}</span></div>`;
  return `<section class="card zones"><h2>${esc(t('zones_title'))}</h2><div class="hint">${esc(t(named.length ? 'zones_intro' : 'zones_none'))}</div>${named.length ? ZONES.list.map(row).join('') : ''}</section>`;
}

/** Asks for the zone of a line and saves it. */
async function editZone(ctx) {
  const item = findItem(ctx.checklist, ctx.item);
  if (!item) return;
  if (ZONES.path !== S.project.path) await loadZones();
  const known = ZONES.list.map((z) => z.zone).filter(Boolean);
  const out = await modal({ title: t('zone'), text: `${t('zone_hint')}${known.length ? `\n${t('zone_known', { list: known.join(', ') })}` : ''}`, fields: [{ key: 'zone', label: t('zone'), value: item.zone || '' }] });
  if (out && (await act('set_zone', { checklist: ctx.checklist, item: ctx.item, zone: out.zone }))) { await loadZones(); render(); }
}

// The menu of a line gets the entry that sets its zone, and a line shows its zone beside its other marks.
const lineMenuBefore = itemMenu;
itemMenu = function (ctx) {
  const entries = lineMenuBefore(ctx);
  if (entries.length) entries.splice(Math.max(0, entries.length - 2), 0, { label: t('zone_edit'), icon: 'layers', fn: () => editZone(ctx) });
  return entries;
};
const lineMarksBefore = metaHtml;
metaHtml = function (item) {
  return `${item.zone ? `<span class="chip zone-chip" title="${esc(t('zone'))}">${esc(item.zone)}</span>` : ''}${lineMarksBefore(item)}`;
};

/* ---------- "To do now": the waiting lines of every known project ---------- */

/** Lines waiting for the user in every project, loaded when the screen opens. */
const NOW = { rows: [] };

/** Loads the lines waiting for the user in every known project, most serious first, then oldest. */
async function loadNow() {
  const out = await api('watch').catch(() => null);
  const rank = { blocking: 0, annoying: 1, '': 2, cosmetic: 3 };
  const rows = [];
  for (const p of (out && out.projects) || []) {
    for (const c of p.checklists) {
      for (const i of c.items) {
        const waiting = c.mode === 'double' ? i.status === 'review' && !i.human_ok : i.status === 'todo';
        if (waiting) rows.push({ p, c, i });
      }
    }
  }
  const call = (i) => (i.highlight && !i.highlight_read ? (i.highlight_important ? 0 : 1) : 2);
  rows.sort((a, b) => (call(a.i) - call(b.i)) || (rank[a.i.severity || ''] - rank[b.i.severity || '']) || String(a.i.created).localeCompare(String(b.i.created)));
  NOW.rows = rows;
}

/** Returns the project chosen in the "To do now" screen ('' for all, also when the chosen one has nothing waiting). */
function nowProject() {
  const chosen = localStorage.getItem('turingcheck.now') || '';
  return NOW.rows.some((r) => r.p.path === chosen) ? chosen : '';
}

/** Returns the rows cut into groups of the same key, in the order each key first appears. */
function groupRows(rows, key) {
  const map = new Map();
  rows.forEach((r) => { const k = key(r); if (map.has(k)) map.get(k).push(r); else map.set(k, [r]); });
  return [...map.values()];
}

/** Returns the HTML of one waiting line of the "To do now" screen. */
function nowRowHtml({ p, i }, index) {
  return `<div class="item now-row ${index % 2 ? 'alt' : ''}" data-now="${esc(p.path)}" data-now-item="${esc(i.id)}" title="${esc(t('now_open'))}">
    <div class="item-row"><span class="check"></span><div class="item-main"><div class="item-text">${esc(i.text)}</div>
      <div class="item-sub">${metaHtml({ ...i, tested_commit: '' })}${i.highlight && !i.highlight_read ? `<span class="badge ${i.highlight_important ? 'bad' : 'ai'}">${esc(t('hl_title'))}</span>` : ''}<span class="chip">${esc(when(i.created))}</span></div></div></div></div>`;
}

/** Returns the HTML of the "To do now" screen: a filter by project, then each project with its checklists and their sections. */
function viewNow() {
  const chosen = nowProject();
  const projects = groupRows(NOW.rows, (r) => r.p.path);
  const pick = (path, name, n) => `<button class="${chosen === path ? 'on' : ''}" data-now-project="${esc(path)}" title="${esc(path)}">${esc(name)} <small>${n}</small></button>`;
  const shown = projects.filter((rows) => !chosen || rows[0].p.path === chosen);
  const head = `<div class="toolbar"><div class="grow"><h2 class="now-h">${esc(t('now_title'))} <span class="chip">${shown.reduce((n, rows) => n + rows.length, 0)}</span></h2><div class="hint">${esc(t('now_intro'))} ${esc(t('now_order'))}</div></div></div>
    ${projects.length > 1 ? `<div class="seg now-pick">${pick('', t('now_all'), NOW.rows.length)}${projects.map((rows) => pick(rows[0].p.path, rows[0].p.name, rows.length)).join('')}</div>` : ''}`;
  if (!NOW.rows.length) return `${head}<div class="empty"><b>${esc(t('now_empty'))}</b></div>`;
  return head + shown.map((rows) => `<div class="origin-sep"><span>${ICON.folder}${esc(rows[0].p.name)}</span></div>${groupRows(rows, (r) => r.c.id).map((list) => {
    const c = list[0].c;
    const names = ['', ...sectionNames(c)];
    let index = 0;
    return `<section class="card cl ${S.config.settings.zebra ? 'zebra' : ''}"><header class="cl-head now-head"><div class="grow"><h3>${esc(c.title)}</h3></div><span class="chip">${list.length}</span></header>
      ${names.map((name) => { const part = list.filter((r) => (r.i.section || '') === name); return part.length ? `${name ? `<div class="sec"><div class="sec-head now-head"><b>${esc(name)}</b><span class="chip">${part.length}</span></div>` : ''}${part.map((r) => nowRowHtml(r, index++)).join('')}${name ? '</div>' : ''}` : ''; }).join('')}</section>`;
  }).join('')}`).join('');
}

// The Journal is one more screen: its tab is added after each drawing, and it draws itself when chosen.
/** Critical entries already announced, by project, so that each one is announced once. */
const ANNOUNCED = { path: '', unread: -1 };

/** Announces, once each, the critical entries of the journal that are not read yet. */
async function announceCritical() {
  const path = S.project.path;
  const out = await api('journal', { path }).catch(() => null);
  const list = out && Array.isArray(out.result) ? out.result : [];
  let seen = [];
  try { seen = JSON.parse(localStorage.getItem('turingcheck.critical') || '[]'); } catch { seen = []; }
  const fresh = list.filter((e) => e.importance === 'critical' && !e.read && !seen.includes(e.id));
  if (!fresh.length) return;
  localStorage.setItem('turingcheck.critical', JSON.stringify(seen.concat(fresh.map((e) => e.id)).slice(-200)));
  notify(`${t('j_critical_notif')} — ${S.project.name || 'TuringCheck'}`, `${fresh[0].title}\n${fresh[0].text}`.slice(0, 400));
}

/** Adds the "To do now" button to the left column when it is not there. */
function dressSidebar() {
  const side = $('#sidebar');
  if (!side || $('[data-now-open]', side)) return;
  const anchor = $('[data-act="open-project"]', side);
  if (anchor) anchor.insertAdjacentHTML('beforebegin', `<button class="btn now-btn ${S.view === 'now' ? 'on' : ''}" data-now-open>${ICON.bolt}${esc(t('now_btn'))}</button>`);
}

// The left column is also drawn alone (counts of the projects): the button is put back each time.
const sidebarBefore = renderSidebar;
renderSidebar = function () {
  sidebarBefore();
  dressSidebar();
};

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

/* ---------- Editing a note where it was double-clicked ---------- */

/** The note being edited in place: `{ checklist, item, note, was }`, or `null`. */
let EDIT = null;
let DRAWING = false;

const noteBefore = noteHtml;
noteHtml = function (n, readonly, pending) {
  if (!EDIT || EDIT.note !== n.id || readonly) return noteBefore(n, readonly, pending);
  const rows = Math.min(14, Math.max(2, String(EDIT.was).split('\n').length + 1));
  return noteBefore({ ...n, text: '' }, readonly, pending).replace('<div class="atts">', `<textarea class="field note-edit" data-draft="edit:${esc(n.id)}" rows="${rows}"></textarea><div class="hint">${esc(t('note_edit_hint'))}</div><div class="atts">`);
};

/** Ends the editing of a note: saves the new text, or leaves the note as it was. */
async function endEdit(save) {
  const edit = EDIT;
  if (!edit) return;
  EDIT = null;
  const key = `edit:${edit.note}`;
  const text = (S.drafts[key] || '').trim();
  delete S.drafts[key];
  if (save && text && text !== edit.was.trim()) await act('update_note', { checklist: edit.checklist, item: edit.item, note: edit.note, text });
  render();
}

document.addEventListener('dblclick', (e) => {
  const pre = e.target.closest ? e.target.closest('.note:not(.ai) > .pre') : null;
  if (!pre || EDIT || !['tests', 'quick'].includes(S.view)) return;
  const el = pre.closest('.note');
  if (!$('[data-act="note-menu"]', el)) return;
  const ctx = contextOf(el);
  const item = ctx && findItem(ctx.checklist, ctx.item);
  const note = item && item.notes.find((n) => n.id === el.dataset.note);
  if (!note) return;
  // Where the click fell in the text, to put the caret at the same place.
  let at = note.text.length;
  const hit = document.caretRangeFromPoint ? document.caretRangeFromPoint(e.clientX, e.clientY) : null;
  if (hit && pre.contains(hit.startContainer)) {
    const before = document.createRange();
    before.setStart(pre, 0);
    before.setEnd(hit.startContainer, hit.startOffset);
    at = Math.min(note.text.length, before.toString().length);
  }
  getSelection().removeAllRanges();
  EDIT = { checklist: ctx.checklist, item: ctx.item, note: note.id, was: note.text };
  S.drafts[`edit:${note.id}`] = note.text;
  render();
  const box = $('.note-edit');
  if (box) { box.focus(); box.setSelectionRange(at, at); }
});

document.addEventListener('keydown', (e) => {
  if (!EDIT || !e.target.classList || !e.target.classList.contains('note-edit')) return;
  if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); endEdit(false); }
  else if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); e.stopPropagation(); endEdit(true); }
}, true);

document.addEventListener('focusout', (e) => {
  if (!EDIT || DRAWING || !e.target.classList || !e.target.classList.contains('note-edit')) return;
  // A click elsewhere saves; a drawing of the page in between does not count.
  setTimeout(() => { if (EDIT && !$('.note-edit:focus')) endEdit(true); }, 120);
});

/* ---------- Each screen keeps its place ---------- */

/** Scroll position of each screen of each project, and the screen that is fully drawn now. */
const PLACE = { top: {}, shown: null };

/** Returns the name under which the place of the current screen is kept. */
function placeKey() {
  return `${S.project ? S.project.path : ''}|${S.view}`;
}

const drawBefore = render;
render = function (options) {
  const old = $('#main .view');
  if (old && PLACE.shown) PLACE.top[PLACE.shown] = old.scrollTop;
  const came = PLACE.shown;
  PLACE.shown = null;
  DRAWING = true;
  try { drawBefore(options); } finally { DRAWING = false; }
  dressSidebar();
  if (S.project && (ANNOUNCED.path !== S.project.path || ANNOUNCED.unread !== (S.project.journal_unread || 0))) {
    ANNOUNCED.path = S.project.path;
    ANNOUNCED.unread = S.project.journal_unread || 0;
    if (ANNOUNCED.unread) announceCritical();
  }
  const tabs = $('#main .tabs');
  if (tabs && S.project && !$('[data-view="journal"]', tabs)) {
    const n = S.project.journal_unread || 0;
    const settings = $('[data-view="settings"]', tabs);
    const html = `<button class="tab ${S.view === 'journal' ? 'on' : ''}" data-act="view" data-view="journal">${ICON.note}${esc(t('tab_journal'))}${n ? `<span class="count jr-count">${n}</span>` : ''}</button>`;
    if (settings) settings.insertAdjacentHTML('beforebegin', html); else tabs.insertAdjacentHTML('beforeend', html);
    // The tab just added pushed the next ones: the pill goes back under the chosen one.
    movePill();
  }
  if (S.view === 'archive' && S.project) {
    // The fragile zones open the Archive screen; they are counted again when the project changed.
    if (ZONES.path !== S.project.path || ZONES.mark !== S.project.fingerprint) { loadZones().then(() => { if (S.view === 'archive') render(); }); }
    const view = $('#main .view');
    const bar = view && $('.toolbar', view);
    if (view && !$('.zones', view)) (bar || view).insertAdjacentHTML(bar ? 'afterend' : 'afterbegin', zonesHtml());
  }
  if (S.view === 'now') {
    const view = $('#main .view');
    if (view) view.innerHTML = viewNow();
    $$('#main .tab.on').forEach((x) => x.classList.remove('on'));
    if (typeof movePill === 'function') movePill();
    settlePlace(came);
    return;
  }
  if (S.view === 'journal' && S.project) {
    const view = $('#main .view');
    // Another project, or the AI wrote since the last look: read the file again.
    if (J.path !== S.project.path || J.unread !== (S.project.journal_unread || 0)) {
      // The place is not kept from this unfinished drawing.
      J.unread = S.project.journal_unread || 0;
      if (view) view.innerHTML = viewJournal();
      loadJournal().then(() => render());
      settlePlace(came);
      return;
    }
    if (view) view.innerHTML = viewJournal();
    if (typeof movePill === 'function') movePill();
  }
  dressDrag();
  settlePlace(came);
};

/** Puts the screen just drawn back where the user left it, and the caret back in the field it was in. */
function settlePlace(came) {
  const key = placeKey();
  const view = $('#main .view');
  if (view) view.scrollTop = PLACE.top[key] || 0;
  if (came !== key) {
    const field = PLACE.field && PLACE.field[key];
    const el = field && !$('.modal') ? $$('[data-draft]', view || document).find((x) => x.dataset.draft === field.name) : null;
    if (el) { el.focus({ preventScroll: true }); try { el.setSelectionRange(field.from, field.to); } catch { /* not a text field */ } }
  }
  PLACE.shown = key;
}

// The field being typed in is remembered for each screen.
document.addEventListener('focusin', (e) => {
  if (!e.target.dataset || !e.target.dataset.draft || !PLACE.shown) return;
  (PLACE.field = PLACE.field || {})[PLACE.shown] = { name: e.target.dataset.draft, from: 0, to: 0 };
});
document.addEventListener('selectionchange', () => {
  const el = document.activeElement;
  const kept = PLACE.field && PLACE.shown && PLACE.field[PLACE.shown];
  if (kept && el && el.dataset && el.dataset.draft === kept.name) { kept.from = el.selectionStart || 0; kept.to = el.selectionEnd || 0; }
});

// Opening the Journal tab reloads it from the disk: the AI may have written since.
const showBefore = showView;
showView = async function (view) {
  if (view === 'journal') { S.view = 'journal'; await loadJournal(); render({ swap: true }); return; }
  return showBefore(view);
};

document.addEventListener('click', async (e) => {
  if (!e.target.closest) return;
  if (e.target.closest('[data-now-open]')) { S.view = 'now'; await loadNow(); render({ swap: true }); return; }
  const pick = e.target.closest('[data-now-project]');
  if (pick) { localStorage.setItem('turingcheck.now', pick.dataset.nowProject); render(); return; }
  const row = e.target.closest('[data-now]');
  if (!row) return;
  // Opens the project of the line, then shows the line on the Tests screen.
  await openProject(row.dataset.now);
  if (S.project && S.project.path === row.dataset.now) gotoLine(row.dataset.nowItem, '');
});

document.addEventListener('click', (e) => {
  const el = e.target.closest && e.target.closest('[data-j]');
  if (!el) return;
  e.stopPropagation();
  hideMenu();
  journalClick(el);
}, true);

document.addEventListener('input', (e) => {
  if (!e.target.matches || !e.target.matches('[data-j-search]')) return;
  J.search = e.target.value;
  const at = e.target.selectionStart;
  render();
  const field = $('[data-j-search]');
  if (field) { field.focus(); try { field.setSelectionRange(at, at); } catch { /* not a text field */ } }
});

/* ---------- Moving with the mouse ---------- */

/** What is being dragged: a line (`item`), a section (`sec`) or a checklist (`list`). */
let DRAG = null;

/** Makes the lines and the checklist titles of the Tests screen draggable. */
function dressDrag() {
  if (S.view !== 'tests') return;
  $$('#main .item:not(.arch) > .item-row').forEach((row) => { row.draggable = true; });
  $$('#main .sec[data-sec] > .sec-head').forEach((head) => { head.draggable = true; head.title = t('dnd_hint'); });
  $$('#main section.cl[data-cl] > .cl-head').forEach((head) => { head.draggable = true; head.title = t('dnd_hint'); });
}

/** Removes the marks that show where the dragged thing would land. */
function clearDrop() {
  $$('.drop-before, .drop-after, .drop-in').forEach((x) => x.classList.remove('drop-before', 'drop-after', 'drop-in'));
}

/** Returns where a drop would land for the thing being dragged: the element to mark and what it means. */
function dropTarget(target) {
  if (!DRAG) return null;
  const list = target.closest('section.cl[data-cl]');
  if (!list) return null;
  const to = list.dataset.cl;
  // Something dropped on what follows it lands after it: before it, nothing would move.
  const place = (ids, over) => { const from = ids.indexOf(DRAG.id), at = ids.indexOf(over); return from >= 0 && from < at ? { mark: 'drop-after', before: ids[at + 1] || '' } : { mark: 'drop-before', before: over }; };
  if (DRAG.kind === 'list') return to === DRAG.id ? null : { el: list, list: to, ...place($$('#main section.cl[data-cl]').map((s) => s.dataset.cl), to) };
  const c = S.project.checklists.find((x) => x.id === to);
  if (!c) return null;
  if (DRAG.kind === 'sec') {
    const over = target.closest('.sec[data-sec]');
    if (!over) return { el: list, mark: 'drop-in', list: to, before: '' };
    if (to === DRAG.list) return over.dataset.sec === DRAG.id ? null : { el: over, list: to, ...place(sectionNames(c), over.dataset.sec) };
    return { el: over, mark: 'drop-before', list: to, before: over.dataset.sec };
  }
  const row = target.closest('.item:not(.arch)[data-item]');
  if (row) {
    const section = (row.closest('.sec[data-sec]') || { dataset: { sec: '' } }).dataset.sec;
    return row.dataset.item === DRAG.id ? null : { el: row, list: to, section, ...place(c.items.filter((i) => (i.section || '') === section).map((i) => i.id), row.dataset.item) };
  }
  const sec = target.closest('.sec[data-sec]');
  if (sec) return { el: sec, mark: 'drop-in', list: list.dataset.cl, before: '', section: sec.dataset.sec };
  return { el: list, mark: 'drop-in', list: list.dataset.cl, before: '', section: list.dataset.cl === DRAG.list ? undefined : '' };
}

document.addEventListener('dragstart', (e) => {
  if (S.view !== 'tests' || !e.target.closest) return;
  if (e.target.closest('input, textarea, button, select')) { e.preventDefault(); return; }
  const row = e.target.closest('.item-row');
  const head = e.target.closest('.cl-head');
  const sec = e.target.closest('.sec-head');
  if (row) { const it = row.closest('.item'); DRAG = { kind: 'item', id: it.dataset.item, list: it.closest('section.cl').dataset.cl }; it.classList.add('dragging'); }
  else if (sec) { const el = sec.closest('.sec'); DRAG = { kind: 'sec', id: el.dataset.sec, list: el.closest('section.cl').dataset.cl }; el.classList.add('dragging'); }
  else if (head) { const s = head.closest('section.cl'); DRAG = { kind: 'list', id: s.dataset.cl }; s.classList.add('dragging'); }
  else return;
  e.dataTransfer.effectAllowed = 'move';
  e.dataTransfer.setData('text/plain', DRAG.id);
});

/** Height, in pixels, of the zones at the top and the bottom of the page that make it scroll during a drag. */
const DRAG_EDGE = 90;

/** Place of the mouse during a drag, and the timer of the scrolling (0: not running). */
const DRAG_MOVE = { y: 0, timer: 0 };

/** Returns how far the page moves at each step for a mouse at this height: nothing in the middle, faster near the edges. */
function dragStep(y, top, bottom) {
  const edge = Math.min(DRAG_EDGE, (bottom - top) / 3);
  const near = y < top + edge ? (y - top - edge) / edge : y > bottom - edge ? (y - bottom + edge) / edge : 0;
  return Math.max(-1.5, Math.min(1.5, near)) * 18 * S.config.settings.drag_scroll;
}

/** Scrolls the page while something is held near its top or its bottom; the mouse wheel is silent during a drag. */
function dragScroll() {
  const view = $('#main .view');
  if (!DRAG || !view) { clearInterval(DRAG_MOVE.timer); DRAG_MOVE.timer = 0; return; }
  const box = view.getBoundingClientRect();
  // The fixed bar covers the top of the page.
  const bar = $('.toolbar.stick', view);
  const step = dragStep(DRAG_MOVE.y, box.top + (bar ? bar.offsetHeight : 0), box.bottom);
  if (step) view.scrollTop += step;
}

document.addEventListener('dragover', (e) => {
  if (!DRAG) return;
  DRAG_MOVE.y = e.clientY;
  if (!DRAG_MOVE.timer && S.config.settings.drag_scroll) DRAG_MOVE.timer = setInterval(dragScroll, 16);
});

document.addEventListener('dragover', (e) => {
  const where = e.target.closest ? dropTarget(e.target) : null;
  if (!where) return;
  e.preventDefault();
  e.dataTransfer.dropEffect = 'move';
  if (!where.el.classList.contains(where.mark)) { clearDrop(); where.el.classList.add(where.mark); }
});

document.addEventListener('drop', async (e) => {
  const where = e.target.closest ? dropTarget(e.target) : null;
  const drag = DRAG;
  clearDrop();
  if (!where || !drag) return;
  e.preventDefault();
  e.stopPropagation();
  DRAG = null;
  if (drag.kind === 'list') {
    const ids = $$('#main section.cl[data-cl]').map((s) => s.dataset.cl).filter((id) => id !== drag.id);
    ids.splice(where.before ? ids.indexOf(where.before) : ids.length, 0, drag.id);
    if (await act('reorder_checklists', { ids })) render();
    return;
  }
  if (drag.kind === 'sec') {
    if (await act('move_section', { checklist: drag.list, section: drag.id, to: where.list, before: where.before })) render();
    return;
  }
  const args = { checklist: drag.list, item: drag.id, to: where.list, before: where.before || '' };
  if (where.section !== undefined) args.section = where.section;
  if (await act('place_item', args)) render();
}, true);

/** Returns true when the drag carries files from outside the window. */
function dragHasFiles(e) {
  return !DRAG && e.dataTransfer && Array.from(e.dataTransfer.types || []).includes('Files');
}

document.addEventListener('dragover', (e) => {
  if (!dragHasFiles(e)) return;
  e.preventDefault();
  e.dataTransfer.dropEffect = 'copy';
  const veil = $('#drop-veil');
  if (veil) { $('div', veil).textContent = t('drop_here'); veil.classList.add('on'); }
});
document.addEventListener('dragleave', (e) => {
  if (!e.relatedTarget && $('#drop-veil')) $('#drop-veil').classList.remove('on');
});
document.addEventListener('drop', async (e) => {
  if (!dragHasFiles(e)) return;
  e.preventDefault();
  const veil = $('#drop-veil');
  if (veil) veil.classList.remove('on');
  const under = contextOf(document.elementFromPoint(e.clientX, e.clientY));
  const ctx = under && under.item ? under : S.active;
  if (!ctx || !['tests', 'quick'].includes(S.view) || !S.project) { toast(t('open_line_first'), { type: 'info', id: 'hint' }); return; }
  const drop = { checklist: ctx.checklist, item: ctx.item, note: '' };
  for (const file of Array.from(e.dataTransfer.files || [])) {
    const data = await new Promise((done) => { const r = new FileReader(); r.onload = () => done(String(r.result)); r.onerror = () => done(''); r.readAsDataURL(file); });
    if (!data) continue;
    const out = await act('attach_data', { ...drop, note: noteTarget(drop), name: file.name, data });
    if (out) finishAttach(drop, out.result);
  }
});

document.addEventListener('dragend', () => {
  DRAG = null;
  clearDrop();
  $$('.dragging').forEach((x) => x.classList.remove('dragging'));
});
