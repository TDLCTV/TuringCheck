/* TuringCheck — sidebar and checklists */

'use strict';

/* ---------- Screens ---------- */

/** What the left column showed last: an animation there only plays for a change. */
const SIDE = { active: '', badges: new Map() };

/** Stops the transitions while a redraw settles: what is under the mouse would otherwise play its hover effect again. */
function calmRedraw() {
  const root = document.documentElement;
  root.classList.add('redrawn');
  clearTimeout(SIDE.calm);
  SIDE.calm = setTimeout(() => root.classList.remove('redrawn'), 120);
}

/** Draws the left column: actions, projects and workspaces. */
function renderSidebar() {
  const cur = S.project ? S.project.path.toLowerCase() : '';
  const moved = cur !== SIDE.active;
  SIDE.active = cur;
  const row = (p, removable) => `<div role="button" tabindex="0" class="proj ${p.hidden ? 'masked' : ''} ${p.path.toLowerCase() === cur ? `active ${moved ? 'fresh' : ''}` : ''} ${p.exists === false ? 'gone' : ''}" data-act="select-project" data-path="${esc(p.path)}" title="${esc(p.path)}${p.exists === false ? ` (${t('missing')})` : ''}">
      <i class="dot ${p.linked ? 'on' : p.initialized || removable ? 'half' : ''}" title="${esc(t(p.linked ? 'dot_linked' : p.initialized || removable ? 'dot_unlinked' : 'dot_none'))}"></i><span class="n">${esc(p.name)}</span>${tagsHtml(p.tags)}${badgeHtml(p.path)}
      ${p.hidden ? `<span class="icon-btn x" data-act="unhide-project" title="${esc(t('proj_unhide'))}">${ICON.eye}</span>` : ''}${removable ? `<span class="icon-btn x" data-act="remove-project" title="${esc(t('remove_from_list'))}">${ICON.x}</span>` : ''}</div>`;
  calmRedraw();
  const place = $('#sidebar .side-scroll'), scroll = place ? place.scrollTop : 0;
  $('#sidebar').innerHTML = `
    <div class="brand"><div class="brand-mark">${ICON.check}</div><div><b>TuringCheck</b><small>v${esc(S.config.version)}</small></div></div>${nightlyHtml(false)}
    <div class="side-actions">
      <button class="btn primary" data-act="open-project">${ICON.folder}${esc(t('open_project'))}</button>
      <button class="btn" data-act="open-workspace">${ICON.layers}${esc(t('open_workspace'))}</button>
    </div>
    <div class="side-scroll">
      <div class="side-title">${esc(t('projects'))}<button class="icon-btn" data-act="refresh-places" title="${esc(t('refresh_places'))}">${ICON.undo}</button></div>
      ${S.config.projects.map((p) => row(p, true)).join('') || `<div class="side-empty">${esc(t('no_projects'))}</div>`}
      ${S.config.workspaces.length ? `<div class="side-title">${esc(t('workspaces'))}</div>` : ''}
      ${S.config.workspaces.map((w) => `<div class="ws ${w.folded ? 'folded' : ''}" data-path="${esc(w.path)}"><div class="ws-name" data-act="ws-fold" title="${esc(w.path)}"><button class="icon-btn ws-chev" aria-expanded="${!w.folded}" title="${esc(t(w.folded ? 'ws_unfold' : 'ws_fold'))}">${ICON.chev}</button><span>${esc(w.name)}</span>${tagsHtml(w.tags)}${w.folded ? foldedBadge(w) : ''}
        <button class="icon-btn" data-act="remove-workspace" title="${esc(t('remove_from_list'))}">${ICON.x}</button></div>
        ${w.folded ? '' : `<div class="ws-children">${w.projects.filter((p) => !p.hidden || w.show_hidden).map((p) => row(p, false)).join('') || `<div class="side-empty">—</div>`}${hiddenHtml(w)}</div>`}</div>`).join('')}
    </div>
    <div class="side-foot"><button class="btn ghost small" data-act="view" data-view="settings">${ICON.gear}${esc(t('settings'))}</button><button class="btn ghost small" data-act="view" data-view="help">${ICON.eye}${esc(t('help'))}</button></div>`;
  // The place in a long list of projects is kept.
  if (scroll) $('#sidebar .side-scroll').scrollTop = scroll;
}

/** Returns the HTML of one embedded file, from the cache when its content is already loaded. */
function attHtml(a) {
  const icon = ICON[a.kind === 'image' ? 'image' : a.kind === 'quote' ? 'quote' : 'file'];
  if (a.kept === false) return `<div class="att gone"><div class="meta">${icon}<span>${esc(a.name)}</span><span>· ${esc(t('file_removed'))}</span></div></div>`;
  const data = S.files.get(a.file);
  return `<div class="att" data-file="${esc(a.file)}" ${data ? '' : 'data-load'}>${data ? attBody(data, a.file) : '<div class="skeleton"></div>'}
    <div class="meta">${icon}<span title="${esc(a.name)}">${esc(a.name)}</span><span>${bytes(a.size)}</span>${tagsHtml(a.tags)}</div></div>`;
}

/** Returns the preview of a loaded embedded file. */
function attBody(data, file) {
  if (data.kind === 'image') return `<img src="${data.data_url}" alt="" decoding="sync" data-act="zoom">`;
  if (data.kind === 'text' && /\.(md|markdown)$/i.test(file) && S.config.settings.markdown !== false) return `<div class="md-file">${md(data.text)}${data.truncated ? '…' : ''}</div>`;
  if (data.kind === 'text') return `<blockquote>${esc(data.text.slice(0, 1500))}${data.truncated || data.text.length > 1500 ? '…' : ''}</blockquote>`;
  return '';
}

/** Loads the previews of the embedded files that are visible and not loaded yet. */
async function hydrate() {
  if (!S.project) return;
  const path = S.project.path;
  for (const el of $$('.item.open .att[data-load], .entry.open .att[data-load]')) {
    el.removeAttribute('data-load');
    const file = el.dataset.file;
    let data = S.files.get(file);
    if (!data) {
      try { data = await api('read_attachment', { path, file }); } catch { data = { kind: 'missing' }; }
      S.files.set(file, data);
    }
    const sk = $('.skeleton', el);
    if (sk) sk.outerHTML = attBody(data, file);
  }
}

/** Returns the HTML of one note. */
function noteHtml(n, readonly, pending) {
  return `<div class="note ${n.author === 'ai' ? 'ai' : ''} ${pending ? 'pending' : ''}" data-note="${esc(n.id)}">
    <div class="note-head">${n.author === 'ai' ? ICON.bot : ICON.note}<b>${esc(t(n.author === 'ai' ? 'by_ai' : 'by_user'))}</b><time>${esc(when(n.created))}</time>${tagsHtml(n.tags)}
      ${readonly ? '' : `<button class="icon-btn" data-act="note-menu">${ICON.dots}</button>`}</div>
    ${n.text ? `<div class="pre">${md(n.text)}</div>` : ''}
    <div class="atts">${(n.attachments || []).map(attHtml).join('')}</div></div>`;
}

/** Returns the dialog field that chooses the kind of a checklist. */
function modeField(value) {
  return { key: 'mode', label: t('mode'), value, options: KINDS.map((m) => [m, t(`mode_${m}`)]) };
}

/** Returns the note that collects the files pasted while the user writes, if it still exists and has no text. */
function pendingNote(cl, itemId) {
  const item = findItem(cl, itemId);
  const note = item && item.notes.find((n) => n.id === S.pending[itemId]);
  if (note && !note.text && note.attachments.length) return note;
  delete S.pending[itemId];
  return null;
}

/** Returns the quotation of the pasted files: "(name)" for one file, "{[a], [b]}" for several. */
function citation(note) {
  const names = note.attachments.map((a) => a.name);
  return names.length === 1 ? `(${names[0]})` : `{${names.map((n) => `[${n}]`).join(', ')}}`;
}

/** Citation shown last under each line: its animation only plays when the pasted files change. */
const CITED = new Map();

/** Returns the badge that quotes the files pasted under a line. */
function citeHtml(itemId, note) {
  const text = citation(note), fresh = CITED.get(itemId) !== text;
  CITED.set(itemId, text);
  return `<span class="cite ${fresh ? 'fresh' : ''}" title="${esc(t('cite_hint'))}">${ICON.paste}${esc(text)}</span>`;
}

/** Returns the HTML of the search field, with a cross that empties it when it holds text. */
function searchHtml() {
  const clear = S.search ? `<button class="icon-btn search-clear" data-act="search-clear" title="${esc(t('search_clear'))}" aria-label="${esc(t('search_clear'))}">${ICON.x}</button>` : '';
  return `<label class="search">${ICON.search}<input class="field" data-draft="search" placeholder="${esc(t('search'))}" spellcheck="false">${clear}</label>`;
}

/** Returns true when a line matches the search, in its text, its notes or its labels. */
function searchMatch(item) {
  const q = S.search.trim().toLowerCase();
  if (!q) return true;
  return [item.text, item.steps, item.expected, ...(item.tags || []).flatMap((x) => [`#${x}`, `#${tagName(x)}`]), item.severity ? t(`sev_${item.severity}`) : '', ...item.notes.map((n) => n.text)].join('\n').toLowerCase().includes(q);
}

/** Returns true when a line of a checklist of this kind matches the current filter and search. */
function matches(item, mode) {
  // A subject of a discussion has no status: it only shows with everything, or while the AI owes an answer.
  if (mode === 'discussion') return (hasFilter('all') || (hasFilter('failed') && talkWaits(item))) && searchMatch(item);
  if (!hasFilter('all')) {
    const st = item.status;
    const ok = (hasFilter('todo') && (st === 'todo' || st === 'review')) || (hasFilter('review') && st === 'review') || (hasFilter('failed') && st === 'failed') || (hasFilter('done') && (st === 'passed' || st === 'resolved'));
    if (!ok) return false;
  }
  return searchMatch(item);
}

/** Returns what an open line shows under its text: steps, severity, notes and the field of a new note. */
function itemBodyHtml(item, c) {
  const pend = pendingNote(c.id, item.id);
  return `<div class="item-body">
      ${item.steps || item.expected ? `<div class="kv">${item.steps ? `<div><div class="label">${esc(t('steps'))}</div><div class="pre" data-kv="steps">${esc(item.steps)}</div></div>` : ''}${item.expected ? `<div><div class="label">${esc(t('expected'))}</div><div class="pre" data-kv="expected">${esc(item.expected)}</div></div>` : ''}</div>` : ''}
      ${item.status === 'failed' || item.severity ? severityHtml(item) : ''}
      <div class="notes">${item.notes.map((n) => noteHtml(n, false, pend && pend.id === n.id)).join('')}</div>
      <div class="composer">
        <textarea class="field" rows="2" data-draft="note:${esc(item.id)}" data-enter="add-note" placeholder="${esc(kindText(c.mode, 'note_placeholder'))}"></textarea>
        <div class="row"><button class="btn small primary" data-act="add-note">${ICON.note}${esc(kindText(c.mode, 'add_note'))}<kbd>Ctrl+↵</kbd></button>
          <button class="btn small" data-act="paste">${ICON.paste}${esc(t('paste_file'))}</button>${T ? `<button class="btn small" data-act="capture">${ICON.camera}${esc(t('capture'))}</button>` : ''}${pend ? citeHtml(item.id, pend) : `<span class="hint">${esc(t('paste_hint'))}</span>`}</div>
      </div>
    </div>`;
}

/** Draws the details of a line that was closed: they are only made when it opens, which keeps long lists light. */
function fillItem(el, ctx) {
  const box = $('.fold > div', el);
  const c = S.project.checklists.find((x) => x.id === ctx.checklist);
  const item = c && c.items.find((i) => i.id === ctx.item);
  if (!box || box.firstElementChild || !item) return;
  box.innerHTML = itemBodyHtml(item, c);
  $$('[data-draft]', box).forEach((x) => { x.value = S.drafts[x.dataset.draft] || ''; });
}

/** Returns the HTML of one checklist line. */
function itemHtml(item, index, fresh, c) {
  const double = doubleKind(c.mode);
  const talk = c.mode === 'discussion', ideas = answerKind(c.mode), kt = (key) => kindText(c.mode, key);
  const files = item.notes.reduce((n, x) => n + x.attachments.length, 0);
  const open = S.open.has(item.id);
  const active = S.active && S.active.item === item.id;
  let tag = { failed: `<span class="badge bad">${esc(kt(double && item.rework ? 'rework_asked' : 'waiting_ai'))}</span>`, passed: `<span class="badge ok">${esc(kt(double ? 'confirmed_wait_ai' : ideas ? 'idea_approved' : 'validated'))}</span>`,
    resolved: `<span class="badge ai">${esc(t('resolved'))}</span>`, review: `<span class="badge warn">${esc(t('to_confirm'))}</span>` }[item.status] || '';
  if (talk) tag = `<span class="badge ${talkWaits(item) ? 'bad' : 'ai'}">${esc(t(talkWaits(item) ? 'talk_wait' : 'talk_answer'))}</span>`;
  if (item.unseen) tag = `<button class="badge new" data-act="seen" title="${esc(t('new_hint'))}">${esc(t('new_line'))}</button>` + tag;
  if (double) {
    tag += `<span class="val ${item.status === 'review' ? 'on' : ''}">${ICON.bot}${esc(t('val_ai'))}</span><span class="val ${item.human_ok ? 'on' : ''}">${ICON.check}${esc(t('val_you'))}</span>`;
    if (item.rework) tag += `<span class="chip">${esc(t('round', { n: item.rework + 1 }))}</span>`;
  }
  const sub = `${tag}${metaHtml(item)}${item.notes.length ? `<span class="chip">${ICON.note}${item.notes.length}</span>` : ''}${files ? `<span class="chip">${ICON.paste}${files}</span>` : ''}`;
  return `<div class="item s-${item.status} ${talk ? 'talk' : ''} ${open ? 'open' : ''} ${active ? 'active' : ''} ${fresh ? 'enter' : ''} ${index % 2 ? 'alt' : ''} ${item.highlight && !item.highlight_read ? (item.highlight_important ? 'hl hl-imp' : 'hl') : ''} ${item.unseen ? 'new' : ''}" data-item="${esc(item.id)}" style="--i:${Math.min(index, 14)}">
    <div class="item-row" data-act="toggle-item">
      ${talk ? `<span class="talk-ic">${ICON.talk}</span>` : `<button class="check" data-act="pass" title="${esc(kt(double ? (item.status === 'passed' ? 'reset' : 'confirm') : item.status === 'todo' || item.status === 'failed' ? (ideas ? 'idea_yes' : 'validate') : 'reset'))}">${ICON.check}</button>`}
      <div class="item-main ${sub ? '' : 'bare'}"><div class="item-text">${rich(item.text)}</div>
        <div class="item-sub">${sub}${tagAddHtml()}</div></div>
      <div class="item-tools">
        ${ideas && item.status === 'todo' ? `<button class="btn small primary" data-act="pass">${ICON.check}${esc(kt('idea_yes'))}</button>` : ''}
        ${item.status === 'failed' || talk ? '' : `<button class="btn small danger" data-act="fail">${ICON.x}${esc(kt(double ? 'rework' : ideas ? 'idea_no' : 'problem'))}</button>`}
        <button class="icon-btn" data-act="tag-menu" title="${esc(t('tag_quick'))}">${ICON.tag}</button>
        <button class="icon-btn" data-act="paste" title="${esc(t('paste_file'))}">${ICON.paste}</button>
        <button class="icon-btn" data-act="item-menu">${ICON.dots}</button>
      </div>
    </div>
    ${hlBarHtml(item, true)}
    <div class="fold"><div>${open ? itemBodyHtml(item, c) : ''}</div></div>
  </div>`;
}

/** Returns the HTML of the Tests screen. */
function viewTests(swap) {
  const p = S.project;
  const origins = originChoices();
  if (S.origin && !origins.some(([v]) => v === S.origin)) S.origin = '';
  checkTagFilter();
  const filtering = !hasFilter('all') || S.search.trim() !== '' || !!S.origin || !!S.tag;
  const stat = (cls, key, n, label) => `<div class="stat ${cls}"><b class="${S.counts[key] !== undefined && S.counts[key] !== n ? 'bump' : ''}">${n}</b><span>${esc(t(label))}</span></div>`;
  let html = `<div class="toolbar stick">
    <div class="stats">${stat('todo', 'todo', p.waiting, 'stat_todo')}${stat('failed', 'failed', p.counts.failed, 'stat_failed')}${stat('arch', 'arch', p.archive_count, 'stat_archived')}</div>
    <span class="spacer"></span>
    <div class="seg">${['all', 'todo', 'review', 'failed', 'done', 'ignored', 'abandoned'].map((f) => `<button class="${hasFilter(f) ? 'on' : ''}" data-act="filter" data-f="${f}" title="${esc(t('filter_hint'))}">${esc(t(`f_${f}`))}</button>`).join('')}</div>
    ${searchHtml()}
    ${origins.length > 1 ? `<select class="field origin-sel" data-origin title="${esc(t('origin_filter'))}"><option value="">${esc(t('origin_all'))}</option>${origins.map(([v, l]) => `<option value="${esc(v)}" ${S.origin === v ? 'selected' : ''}>${esc(l)}</option>`).join('')}</select>` : ''}
    ${tagFilterHtml()}${zoomHtml()}${selButtonHtml()}${checksButton()}
    <button class="btn" data-act="quick-start" title="V · P · S · N">${ICON.bolt}${esc(t('quick'))}</button>${T ? `<button class="btn" data-act="overlay" title="${esc(S.config.settings.shortcut_overlay)}">${ICON.pin}${esc(t('pin'))}</button>` : ''}
    <button class="btn primary" data-act="new-checklist">${ICON.plus}${esc(t('new_checklist'))}</button></div>`;
  S.counts = { todo: p.waiting, failed: p.counts.failed, arch: p.archive_count };
  if (p.errors.length) html += `<div class="alert">${ICON.alert}<div><b>${esc(t('file_errors'))}</b><div class="mono">${p.errors.map((e) => `${esc(e.file)} — ${esc(e.message)}`).join('<br>')}</div></div></div>`;
  let shown = 0, index = 0, group = null;
  X.archUsed = new Set();
  // The archived lines of the side panel are not mixed with the main list.
  asideLists().forEach((c) => archRowsFor(c.id));
  for (const set of catSets()) {
    // A search opens the folded categories: what it finds must be seen.
    const folded = !!set.name && S.closedSecs.has(catKey(set.name)) && !S.search.trim();
    const found = [];
    let part = '';
    group = null;
    for (const { c } of freshFirst(groupedLists(set.lists))) {
      if (!originMatch(c) && !isFresh(c)) continue;
      const items = c.items.filter((i) => matches(i, c.mode) && tagMatch(i, c));
      const old = archRowsFor(c.id);
      if (filtering && !items.length && !old && !isFresh(c) && !staysEmpty(c)) continue;
      shown++; found.push(c);
      if (folded) continue;
      const key = originKey(c);
      if (key && key !== group) part += `<div class="origin-sep"><span>${ICON.branch}${esc(key)}</span></div>`;
      group = key;
      const talk = c.mode === 'discussion', todo = talk ? c.items.length : c.items.filter((i) => i.status === 'todo' || i.status === 'review').length;
      const failed = c.items.filter((i) => (talk ? talkWaits(i) : i.status === 'failed')).length;
      const total = Math.max(1, c.items.length);
      part += `<section class="card cl ${S.closed.has(c.id) ? 'closed' : ''} ${S.config.settings.zebra ? 'zebra' : ''}" data-cl="${esc(c.id)}" style="--i:${Math.min(shown, 14)}">
        <header class="cl-head" data-act="toggle-cl"><span class="chev">${ICON.chev}</span>
          <div class="grow"><h3>${esc(c.title)}</h3>${c.context ? `<p>${esc(c.context)}</p>` : ''}</div>
          ${tagsHtml(c.tags)}${tagAddHtml()}${c.pinned ? `<span class="chip pinned" title="${esc(t('pinned'))}">${ICON.pin}</span>` : ''}${originHtml(c)}${kindBadge(c.mode)}
          <span class="badge ${c.source === 'ai' ? 'ai' : ''}">${esc(t(c.source === 'ai' ? 'by_ai' : 'by_user'))}</span>
          <span class="chip">${talk ? esc(t('talk_n', { n: todo })) : `${todo} ${esc(t('stat_todo'))}`}</span>${failed ? `<span class="badge bad">${failed} ${esc(t(talk ? 'talk_wait' : 'f_failed').toLowerCase())}</span>` : ''}
          <button class="icon-btn" data-act="cl-menu">${ICON.dots}</button></header>
        ${talk ? '' : `<div class="cl-meter"><i class="t" style="width:${(todo / total) * 100}%"></i><i class="f" style="width:${(failed / total) * 100}%"></i></div>`}
        <div class="fold"><div>
          ${sectionsHtml(c, items, (it) => itemHtml(it, index++, index <= 25 && (swap || !S.seen.has(it.id)), c))}${old}
          <div class="add-line">${ICON.plus}<input class="field" data-draft="line:${esc(c.id)}" data-enter="add-item" placeholder="${esc(kindText(c.mode, 'add_line'))}">${addSecHtml(c)}${heldBox(c.id)}</div>
        </div></div></section>`;
    }
    if (found.length) html += (set.name ? catHeadHtml(set.name, found, folded) : '') + part;
  }
  p.checklists.forEach((c) => c.items.forEach((i) => S.seen.add(i.id)));
  const rest = archRestCards();
  if (rest) { html += rest; shown++; }
  if (!shown) {
    html += filtering && p.checklists.length
      ? `<div class="empty"><div class="orb">${ICON.search}</div><p>${esc(t('empty_filter'))}</p></div>`
      : `<div class="empty"><div class="orb">${ICON.list}</div><h2>${esc(t('empty_title'))}</h2><p>${esc(t(asideLists().length ? 'checks_only' : 'empty_text'))}</p>
          <button class="btn primary" data-act="new-checklist">${ICON.plus}${esc(t('new_checklist'))}</button></div>`;
  }
  return html;
}
