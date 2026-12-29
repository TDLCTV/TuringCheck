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
  add_sec: 'Section of the new line', add_sec_none: 'No section', note_edit_hint: 'Ctrl+Enter or a click outside saves · Esc cancels', edit_hint_enter: 'Enter or a click elsewhere saves · Esc cancels · Shift+Enter: new line', fresh_list: 'New',
  now_btn: 'To do now', now_title: 'To do now', now_all: 'All projects', now_intro: 'The lines waiting for you, by project, checklist and section.', now_empty: 'Nothing is waiting for you.', now_open: 'Open the project',
  zone: 'Zone', zone_edit: 'Zone…', zone_hint: 'The part of the product this line tests, in one or two words (settings, capture…).', zone_known: 'Zones already used: {list}',
  zones_fragile: 'Fragile', zones_watch: 'To watch', zones_stable: 'Solid', zones_check: 'To check:', zones_reviewed: 'Assessed on {d}', zones_calm: 'Nothing stands out.', zones_since: '{n} problem(s) reported since: the AI is asked to look again.', zones_title: 'Fragile zones', zones_intro: 'The parts that need care, according to the AI: it judges from the causes, the code and its history.', zones_none: 'The AI has not given its opinion yet. It will after dealing with the problems you report, or as soon as you ask for it.', 
  
  j_group_version: 'Version', j_no_version: 'No version', j_copy: 'Copy the text', j_cite: 'Mention it in the note of the open line', dnd_hint: 'Drag to move',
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
  add_sec: 'Catégorie de la nouvelle ligne', add_sec_none: 'Sans catégorie', note_edit_hint: 'Ctrl+Entrée ou un clic ailleurs enregistre · Échap annule', edit_hint_enter: 'Entrée ou un clic ailleurs enregistre · Échap annule · Maj+Entrée : nouvelle ligne', fresh_list: 'Nouvelle',
  now_btn: 'À faire maintenant', now_title: 'À faire maintenant', now_all: 'Tous les projets', now_intro: 'Les lignes qui vous attendent, par projet, checklist et catégorie.', now_empty: 'Rien ne vous attend.', now_open: 'Ouvrir le projet',
  zone: 'Zone', zone_edit: 'Zone…', zone_hint: 'La partie du produit que cette ligne teste, en un ou deux mots (réglages, capture…).', zone_known: 'Zones déjà utilisées : {list}',
  zones_fragile: 'Fragile', zones_watch: 'À surveiller', zones_stable: 'Solide', zones_check: 'À vérifier :', zones_reviewed: 'Avis donné le {d}', zones_calm: 'Rien ne ressort.', zones_since: '{n} problème(s) signalé(s) depuis : l\'IA est invitée à revoir son avis.', zones_title: 'Zones fragiles', zones_intro: 'Les parties à surveiller, d\'après l\'IA : elle juge selon les causes, le code et son historique.', zones_none: 'L\'IA n\'a pas encore donné son avis. Elle le fera après avoir traité les problèmes que vous signalez, ou dès que vous le lui demandez.', 
  
  j_group_version: 'Version', j_no_version: 'Sans version', j_copy: 'Copier le texte', j_cite: 'La citer dans la note de la ligne ouverte', dnd_hint: 'Glisser pour déplacer',
});

/** Names of the filters of the Journal screen. */
const J_FILTERS = ['all', 'unread', 'critical', 'notes', 'ideas'];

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
  const text = plain([e.title, e.text, e.relevance, ...(e.tags || []).map((x) => `#${tagName(x)}`), e.version && `v${e.version}`, e.branch, e.commit, ...e.replies.map((r) => r.text)].join('\n'));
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
          ${closed ? `<span class="badge">${esc(t(`j_state_${e.state}`))}</span>` : ''}${tagsHtml(e.tags)}<span class="chip">${esc(t(e.author === 'ai' ? 'j_by_ai' : 'j_by_user'))} · ${esc(when(e.created))}</span>${origin}${line}</div></div>
      <button class="icon-btn" data-act="copy-text" data-text="#${esc(e.id)}" title="${esc(t('copy_mention'))}">${ICON.copy}</button><button class="icon-btn" data-j="menu">${ICON.dots}</button></header>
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
    <div class="seg">${J_FILTERS.map((f) => `<button class="${J.filter === f ? 'on' : ''}" data-j="filter" data-f="${f}">${esc(t(`j_${f}`))} <small>${count(f)}</small></button>`).join('')}</div>
    <label class="search">${ICON.search}<input class="field" data-j-search placeholder="${esc(t('j_search'))}" spellcheck="false" value="${esc(J.search)}"></label>
    ${zoomHtml()}${selButtonHtml()}<button class="btn primary" data-j="new-idea">${ICON.plus}${esc(t('j_new_idea'))}</button></div>`;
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

/** Writes the mention of an entry in the note field of the line opened last, and goes back to that line. */
function citeEntry(id) {
  const key = `note:${S.active.item}`, text = (S.drafts[key] || '').trimEnd();
  S.drafts[key] = `${text}${text ? ' ' : ''}#${id} `;
  gotoLine(S.active.item, '');
  openItem(S.active);
  sessionSoon();
}

/** Runs the action of a button of the Journal screen. */
async function journalClick(el) {
  const card = el.closest('[data-entry]');
  const id = card ? card.dataset.entry : '';
  const e = J.list.find((x) => x.id === id);
  switch (el.dataset.j) {
    case 'filter': J.filter = el.dataset.f; sessionSoon(); render(); break;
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
        { label: t('copy_mention'), icon: 'copy', fn: () => copyText(`#${id}`) },
        ...(S.active && findItem(S.active.checklist, S.active.item) ? [{ label: t('j_cite'), icon: 'note', fn: () => citeEntry(id) }] : []),
        tagEntry({ kind: 'journal', entry: id }),
        ...(e.kind === 'note' && e.state !== 'obsolete' ? [{ label: t('j_obsolete'), icon: 'skip', fn: () => journalAct('journal_update', { entry: id, state: 'obsolete' }) }] : []),
        '-', { label: t('j_delete'), icon: 'trash', cls: 'danger', fn: async () => { if (await confirmDelete(t('j_delete'))) journalAct('journal_delete', { entry: id }); } },
      ]);
      break;
    }
    default:
  }
}
