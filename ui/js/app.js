/* TuringCheck interface: draws the screens and sends every action to the Rust engine. */
'use strict';

const T = window.__TAURI__ || null;
const $ = (sel, root = document) => root.querySelector(sel);
const $$ = (sel, root = document) => [...root.querySelectorAll(sel)];

/** Everything the interface remembers while it runs. */
const S = {
  config: null, project: null, view: 'tests', filter: 'all', search: '', lang: 'en',
  open: new Set(), closed: new Set(), closedSecs: new Set(), seen: new Set(), openEntries: new Set(),
  active: null, archive: [], ai: null, drafts: {}, pending: {}, files: new Map(), counts: {}, pill: null, timer: 0,
};

const P = (d) => `<svg viewBox="0 0 24 24">${d}</svg>`;
const ICON = {
  check: P('<path d="M5 12.5l4.5 4.5L19 7.5"/>'), x: P('<path d="M6 6l12 12M18 6L6 18"/>'),
  dots: P('<circle cx="5" cy="12" r="1.2"/><circle cx="12" cy="12" r="1.2"/><circle cx="19" cy="12" r="1.2"/>'),
  plus: P('<path d="M12 5v14M5 12h14"/>'), chev: P('<path d="M6 9l6 6 6-6"/>'),
  folder: P('<path d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>'),
  layers: P('<path d="M12 3l9 5-9 5-9-5z"/><path d="M3 13l9 5 9-5"/>'),
  gear: P('<circle cx="12" cy="12" r="3"/><path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M18.7 5.3l-2.1 2.1M7.4 16.6l-2.1 2.1"/>'),
  paste: P('<rect x="6" y="5" width="12" height="16" rx="2"/><path d="M9 5a3 3 0 0 1 6 0M9.5 13l2 2 3.5-4"/>'),
  note: P('<path d="M5 4h14v11l-5 5H5z"/><path d="M14 20v-5h5M8.5 9h7M8.5 12.5h4"/>'),
  trash: P('<path d="M4 7h16M9 7V4.5h6V7M6.5 7l1 13h9l1-13"/>'), edit: P('<path d="M4 20l1-4.5L16.5 4l3.5 3.5L8.5 19z"/>'),
  undo: P('<path d="M8 5L3.5 9.5 8 14"/><path d="M4 9.5h10a6 6 0 0 1 0 12h-3"/>'), alert: P('<path d="M12 4l9.5 16h-19z"/><path d="M12 10v4.5M12 17.4v.1"/>'),
  archive: P('<rect x="3" y="4.5" width="18" height="5" rx="1.5"/><path d="M5 9.5V19h14V9.5M10 13.5h4"/>'),
  bot: P('<rect x="4.5" y="8" width="15" height="11" rx="3"/><path d="M12 8V4.5M9 13v1.5M15 13v1.5"/><circle cx="12" cy="3.6" r="1"/>'),
  list: P('<path d="M9 6.5h11M9 12h11M9 17.5h11M4 6.5l1 1 1.8-2M4 12l1 1 1.8-2M4 17.5l1 1 1.8-2"/>'),
  image: P('<rect x="3.5" y="5" width="17" height="14" rx="2.5"/><circle cx="9" cy="10" r="1.5"/><path d="M4 17l5-4.5 3.5 3 3-2.5 4.5 4"/>'),
  file: P('<path d="M7 3.5h7l4 4V20.5H7z"/><path d="M14 3.5v4h4"/>'), quote: P('<path d="M5 17v-5a4 4 0 0 1 4-4M13 17v-5a4 4 0 0 1 4-4"/>'),
  search: P('<circle cx="11" cy="11" r="6"/><path d="M20 20l-4.5-4.5"/>'), copy: P('<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/>'),
  eye: P('<path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z"/><circle cx="12" cy="12" r="2.8"/>'),
};

/** Returns true when the engine runs on Windows (also before the configuration is known). */
function onWindows() {
  return !S.config || !S.config.platform || S.config.platform === 'windows';
}

/** Joins the parts of a path with the separator of the system. */
function joinPath(...parts) {
  return parts.join(onWindows() ? '\\' : '/');
}

/** Returns the text of a key in the current language, with `{name}` values replaced. */
function t(key, vars) {
  // A text that names Windows has another version, with the suffix `_unix`, for the other systems.
  if (!onWindows() && window.I18N.en[`${key}_unix`]) key += '_unix';
  let text = (window.I18N[S.lang] && window.I18N[S.lang][key]) || window.I18N.en[key] || key;
  for (const k in vars || {}) text = text.replace(`{${k}}`, vars[k]);
  return text;
}

/** Makes a text safe to insert in HTML. */
function esc(value) {
  return String(value ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
}

/** Waits a number of milliseconds (none when animations are off). */
function sleep(ms) {
  return new Promise((done) => setTimeout(done, S.config && !S.config.settings.animations ? 0 : ms));
}

/** Formats a size in bytes for reading. */
function bytes(n) {
  n = Number(n) || 0;
  const fr = S.lang === 'fr';
  const units = fr ? ['o', 'Ko', 'Mo', 'Go'] : ['B', 'KB', 'MB', 'GB'];
  let i = 0;
  while (n >= 1024 && i < units.length - 1) { n /= 1024; i++; }
  return `${n >= 100 || i === 0 ? Math.round(n) : n.toFixed(1)} ${units[i]}`;
}

/** Formats an ISO date for reading in the current language. */
function when(iso) {
  const d = new Date(iso);
  if (isNaN(d)) return '';
  return new Intl.DateTimeFormat(S.lang, { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' }).format(d);
}

/** Sends one command to the engine: through the window, or through the test server in a browser. */
async function api(cmd, args = {}) {
  if (T) return T.core.invoke('call', { cmd, args });
  const response = await fetch('/api', { method: 'POST', headers: { 'Content-Type': 'application/json', 'X-TuringCheck': '1' }, body: JSON.stringify({ cmd, args }) });
  const out = await response.json();
  if (out.error) throw out.error;
  return out.ok;
}

/** Turns an engine error (`code|message`) into a readable text. */
function errText(error) {
  const [code, message] = String(error && error.message ? error.message : error).split('|');
  const key = `err_${code}`;
  return window.I18N.en[key] ? t(key) : (message || code);
}

/** Runs a command on the open project, refreshes the state and shows any error. */
async function act(cmd, args = {}) {
  const path = S.project.path;
  try {
    X.actSeq = (X.actSeq || 0) + 1;
    X.userAct.set(path, Date.now());
    const out = await api(cmd, { path, ...args });
    X.actSeq++;
    X.userAct.set(path, Date.now());
    // Another project may have been opened while waiting: a late answer never replaces it.
    if (out && out.state && S.project && S.project.path === path) S.project = out.state;
    if (archFilter()) await loadArchive();
    clearTimeout(X.badgeTimer);
    X.badgeTimer = setTimeout(refreshBadges, 500);
    return out;
  } catch (e) {
    toast(errText(e), { type: 'bad' });
    return null;
  }
}

/** Loads the archived lines of the open project; a late answer about another project is ignored. */
async function loadArchive() {
  if (!S.project) return;
  const path = S.project.path;
  const rows = await api('get_archive', { path }).catch(() => null);
  if (rows && S.project && S.project.path === path) S.archive = rows;
}

/** Shows a short message at the bottom right, with an optional action button. */
function toast(text, { type = 'ok', action = null, id = '' } = {}) {
  const box = $('#toasts');
  if (id) $$(`[data-toast="${id}"]`, box).forEach((el) => el.remove());
  const el = document.createElement('div');
  el.className = `toast ${type}`;
  el.dataset.toast = id;
  el.innerHTML = `<span class="ic">${type === 'bad' ? ICON.alert : type === 'info' ? ICON.bot : ICON.check}</span><span>${esc(text)}</span>${action ? `<button>${esc(action.label)}</button>` : ''}`;
  const close = () => { el.classList.add('out'); setTimeout(() => el.remove(), 320); };
  if (action) $('button', el).addEventListener('click', () => { close(); action.fn(); });
  box.appendChild(el);
  setTimeout(close, action ? 7000 : 3200);
}

/** Opens a dialog with optional fields; resolves with the values, or null when cancelled. */
function modal({ title, text = '', fields = [], ok = t('save'), danger = false, cancel = t('cancel') }) {
  return new Promise((resolve) => {
    const veil = document.createElement('div');
    veil.className = 'veil';
    veil.innerHTML = `<form class="modal"><h3>${esc(title)}</h3>${text ? `<div class="hint pre">${esc(text)}</div>` : ''}
      ${fields.map((f) => `<label>${esc(f.label)}${f.options
        ? `<select class="field" name="${f.key}">${f.options.map(([v, l]) => `<option value="${esc(v)}" ${v === f.value ? 'selected' : ''}>${esc(l)}</option>`).join('')}</select>`
        : f.area
        ? `<textarea class="field" name="${f.key}" rows="${f.rows || 4}" placeholder="${esc(f.placeholder || '')}">${esc(f.value || '')}</textarea>`
        : `<input class="field" name="${f.key}" value="${esc(f.value || '')}" placeholder="${esc(f.placeholder || '')}" autocomplete="off" spellcheck="false">`}</label>`).join('')}
      <div class="actions"><button type="button" class="btn ghost" data-x>${esc(cancel)}</button><button type="submit" class="btn ${danger ? 'danger solid' : 'primary'}">${esc(ok)}</button></div></form>`;
    const done = (value) => { veil.classList.add('out'); setTimeout(() => veil.remove(), 180); resolve(value); };
    veil.addEventListener('mousedown', (e) => { if (e.target === veil) done(null); });
    $('[data-x]', veil).addEventListener('click', () => done(null));
    veil.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') done(null);
      if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); $('form', veil).requestSubmit(); }
    });
    $('form', veil).addEventListener('submit', (e) => {
      e.preventDefault();
      done(Object.fromEntries(fields.map((f) => [f.key, e.target.elements[f.key].value])));
    });
    $('#modal-root').appendChild(veil);
    const first = $('.field', veil) || $('button[type=submit]', veil);
    first.focus();
    if (first.select) first.select();
  });
}

/** Asks before deleting, unless the user turned the question off. */
async function confirmDelete(question) {
  if (!S.config.settings.confirm_delete) return true;
  return (await modal({ title: question, ok: t('delete'), danger: true })) !== null;
}

/** Shows a floating menu at a screen position. */
function showMenu(x, y, entries) {
  const menu = $('#menu');
  menu._entries = entries;
  menu.innerHTML = entries.map((e, i) => (e === '-' ? '<hr>' : `<button data-i="${i}" class="${e.cls || ''}">${ICON[e.icon] || ''}<span>${esc(e.label)}</span></button>`)).join('');
  menu.hidden = false;
  const zoom = S.config ? S.config.settings.ui_scale : 1;
  const w = menu.offsetWidth * zoom, h = menu.offsetHeight * zoom;
  menu.style.left = `${Math.max(8, Math.min(x, innerWidth - w - 8)) / zoom}px`;
  menu.style.top = `${Math.max(8, Math.min(y, innerHeight - h - 8)) / zoom}px`;
}

/** Hides the floating menu. */
function hideMenu() {
  $('#menu').hidden = true;
}

/** Applies language, theme, accent colour, size and animations to the page. */
function applyAppearance() {
  const s = S.config.settings;
  S.lang = s.language === 'auto' ? ((navigator.language || 'en').toLowerCase().startsWith('fr') ? 'fr' : 'en') : s.language;
  const root = document.documentElement;
  root.lang = S.lang;
  root.dataset.theme = s.theme === 'auto' ? (matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark') : s.theme;
  root.style.setProperty('--accent', s.accent);
  root.style.setProperty('--zoom', s.ui_scale);
  root.classList.toggle('no-anim', !s.animations);
}

/* ---------- Screens ---------- */

/** Draws the left column: actions, projects and workspaces. */
function renderSidebar() {
  const cur = S.project ? S.project.path.toLowerCase() : '';
  const row = (p, removable) => `<button class="proj ${p.path.toLowerCase() === cur ? 'active' : ''} ${p.exists === false ? 'gone' : ''}" data-act="select-project" data-path="${esc(p.path)}" title="${esc(p.path)}${p.exists === false ? ` (${t('missing')})` : ''}">
      <i class="dot ${p.linked ? 'on' : p.initialized || removable ? 'half' : ''}" title="${esc(t(p.linked ? 'dot_linked' : p.initialized || removable ? 'dot_unlinked' : 'dot_none'))}"></i><span class="n">${esc(p.name)}</span>${badgeHtml(p.path)}
      ${removable ? `<span class="icon-btn x" data-act="remove-project" title="${esc(t('remove_from_list'))}">${ICON.x}</span>` : ''}</button>`;
  $('#sidebar').innerHTML = `
    <div class="brand"><div class="brand-mark">${ICON.check}</div><div><b>TuringCheck</b><small>v${esc(S.config.version)}</small></div></div>
    <div class="side-actions">
      <button class="btn primary" data-act="open-project">${ICON.folder}${esc(t('open_project'))}</button>
      <button class="btn" data-act="open-workspace">${ICON.layers}${esc(t('open_workspace'))}</button>
    </div>
    <div class="side-scroll">
      <div class="side-title">${esc(t('projects'))}</div>
      ${S.config.projects.map((p) => row(p, true)).join('') || `<div class="side-empty">${esc(t('no_projects'))}</div>`}
      ${S.config.workspaces.length ? `<div class="side-title">${esc(t('workspaces'))}</div>` : ''}
      ${S.config.workspaces.map((w) => `<div class="ws" data-path="${esc(w.path)}"><div class="ws-name" title="${esc(w.path)}">${ICON.layers}<span>${esc(w.name)}</span>
        <button class="icon-btn" data-act="remove-workspace" title="${esc(t('remove_from_list'))}">${ICON.x}</button></div>
        <div class="ws-children">${w.projects.map((p) => row(p, false)).join('') || `<div class="side-empty">—</div>`}</div></div>`).join('')}
    </div>
    <div class="side-foot"><button class="btn ghost small" data-act="view" data-view="settings">${ICON.gear}${esc(t('settings'))}</button><button class="btn ghost small" data-act="view" data-view="help">${ICON.eye}${esc(t('help'))}</button></div>`;
}

/** Returns the HTML of one embedded file, from the cache when its content is already loaded. */
function attHtml(a) {
  const icon = ICON[a.kind === 'image' ? 'image' : a.kind === 'quote' ? 'quote' : 'file'];
  if (a.kept === false) return `<div class="att gone"><div class="meta">${icon}<span>${esc(a.name)}</span><span>· ${esc(t('file_removed'))}</span></div></div>`;
  const data = S.files.get(a.file);
  return `<div class="att" data-file="${esc(a.file)}" ${data ? '' : 'data-load'}>${data ? attBody(data) : '<div class="skeleton"></div>'}
    <div class="meta">${icon}<span title="${esc(a.name)}">${esc(a.name)}</span><span>${bytes(a.size)}</span></div></div>`;
}

/** Returns the preview of a loaded embedded file. */
function attBody(data) {
  if (data.kind === 'image') return `<img src="${data.data_url}" alt="" data-act="zoom">`;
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
    if (sk) sk.outerHTML = attBody(data);
  }
}

/** Returns the HTML of one note. */
function noteHtml(n, readonly, pending) {
  return `<div class="note ${n.author === 'ai' ? 'ai' : ''} ${pending ? 'pending' : ''}" data-note="${esc(n.id)}">
    <div class="note-head">${n.author === 'ai' ? ICON.bot : ICON.note}<b>${esc(t(n.author === 'ai' ? 'by_ai' : 'by_user'))}</b><time>${esc(when(n.created))}</time>
      ${readonly ? '' : `<button class="icon-btn" data-act="note-menu">${ICON.dots}</button>`}</div>
    ${n.text ? `<div class="pre">${rich(n.text)}</div>` : ''}
    <div class="atts">${(n.attachments || []).map(attHtml).join('')}</div></div>`;
}

/** Returns the dialog field that chooses the kind of a checklist. */
function modeField(value) {
  return { key: 'mode', label: t('mode'), value, options: [['simple', t('mode_simple')], ['double', t('mode_double')]] };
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

/** Returns true when a line matches the current filter and search. */
function matches(item) {
  if (!hasFilter('all')) {
    const st = item.status;
    const ok = (hasFilter('todo') && (st === 'todo' || st === 'review')) || (hasFilter('review') && st === 'review') || (hasFilter('failed') && st === 'failed') || (hasFilter('done') && (st === 'passed' || st === 'resolved'));
    if (!ok) return false;
  }
  const q = S.search.trim().toLowerCase();
  if (!q) return true;
  return [item.text, item.steps, item.expected, ...(item.tags || []).map((x) => `#${x}`), item.severity ? t(`sev_${item.severity}`) : '', ...item.notes.map((n) => n.text)].join('\n').toLowerCase().includes(q);
}

/** Returns the HTML of one checklist line. */
function itemHtml(item, index, fresh, c) {
  const double = c.mode === 'double';
  const pend = pendingNote(c.id, item.id);
  const files = item.notes.reduce((n, x) => n + x.attachments.length, 0);
  const open = S.open.has(item.id);
  const active = S.active && S.active.item === item.id;
  let tag = { failed: `<span class="badge bad">${esc(t(double && item.rework ? 'rework_asked' : 'waiting_ai'))}</span>`, passed: `<span class="badge ok">${esc(t(double ? 'confirmed_wait_ai' : 'validated'))}</span>`,
    resolved: `<span class="badge ai">${esc(t('resolved'))}</span>`, review: `<span class="badge warn">${esc(t('to_confirm'))}</span>` }[item.status] || '';
  if (item.unseen) tag = `<button class="badge new" data-act="seen" title="${esc(t('new_hint'))}">${esc(t('new_line'))}</button>` + tag;
  if (double) {
    tag += `<span class="val ${item.status === 'review' ? 'on' : ''}">${ICON.bot}${esc(t('val_ai'))}</span><span class="val ${item.human_ok ? 'on' : ''}">${ICON.check}${esc(t('val_you'))}</span>`;
    if (item.rework) tag += `<span class="chip">${esc(t('round', { n: item.rework + 1 }))}</span>`;
  }
  return `<div class="item s-${item.status} ${open ? 'open' : ''} ${active ? 'active' : ''} ${fresh ? 'enter' : ''} ${index % 2 ? 'alt' : ''} ${item.highlight && !item.highlight_read ? (item.highlight_important ? 'hl hl-imp' : 'hl') : ''} ${item.unseen ? 'new' : ''}" data-item="${esc(item.id)}" style="--i:${index}">
    <div class="item-row" data-act="toggle-item">
      <button class="check" data-act="pass" title="${esc(t(double ? (item.status === 'passed' ? 'reset' : 'confirm') : item.status === 'todo' || item.status === 'failed' ? 'validate' : 'reset'))}">${ICON.check}</button>
      <div class="item-main"><div class="item-text">${esc(item.text)}</div>
        <div class="item-sub">${tag}${metaHtml(item)}${item.notes.length ? `<span class="chip">${ICON.note}${item.notes.length}</span>` : ''}${files ? `<span class="chip">${ICON.paste}${files}</span>` : ''}</div></div>
      <div class="item-tools">
        ${item.status === 'failed' ? '' : `<button class="btn small danger" data-act="fail">${ICON.x}${esc(t(double ? 'rework' : 'problem'))}</button>`}
        <button class="icon-btn" data-act="paste" title="${esc(t('paste_file'))}">${ICON.paste}</button>
        <button class="icon-btn" data-act="item-menu">${ICON.dots}</button>
      </div>
    </div>
    ${hlBarHtml(item, true)}
    <div class="fold"><div><div class="item-body">
      ${item.steps || item.expected ? `<div class="kv">${item.steps ? `<div><div class="label">${esc(t('steps'))}</div><div class="pre">${esc(item.steps)}</div></div>` : ''}${item.expected ? `<div><div class="label">${esc(t('expected'))}</div><div class="pre">${esc(item.expected)}</div></div>` : ''}</div>` : ''}
      ${item.status === 'failed' || item.severity ? severityHtml(item) : ''}
      <div class="notes">${item.notes.map((n) => noteHtml(n, false, pend && pend.id === n.id)).join('')}</div>
      <div class="composer">
        <textarea class="field" rows="2" data-draft="note:${esc(item.id)}" data-enter="add-note" placeholder="${esc(t('note_placeholder'))}"></textarea>
        <div class="row"><button class="btn small primary" data-act="add-note">${ICON.note}${esc(t('add_note'))}<kbd>Ctrl+↵</kbd></button>
          <button class="btn small" data-act="paste">${ICON.paste}${esc(t('paste_file'))}</button>${T ? `<button class="btn small" data-act="capture">${ICON.camera}${esc(t('capture'))}</button>` : ''}${pend ? `<span class="cite" title="${esc(t('cite_hint'))}">${ICON.paste}${esc(citation(pend))}</span>` : `<span class="hint">${esc(t('paste_hint'))}</span>`}</div>
      </div>
    </div></div></div>
  </div>`;
}

/** Returns the HTML of the Tests screen. */
function viewTests(swap) {
  const p = S.project;
  const origins = originChoices();
  if (S.origin && !origins.some(([v]) => v === S.origin)) S.origin = '';
  const filtering = !hasFilter('all') || S.search.trim() !== '' || !!S.origin;
  const stat = (cls, key, n, label) => `<div class="stat ${cls}"><b class="${S.counts[key] !== undefined && S.counts[key] !== n ? 'bump' : ''}">${n}</b><span>${esc(t(label))}</span></div>`;
  let html = `<div class="toolbar stick">
    <div class="stats">${stat('todo', 'todo', p.waiting, 'stat_todo')}${stat('failed', 'failed', p.counts.failed, 'stat_failed')}${stat('arch', 'arch', p.archive_count, 'stat_archived')}</div>
    <span class="spacer"></span>
    <div class="seg">${['all', 'todo', 'review', 'failed', 'done', 'ignored', 'abandoned'].map((f) => `<button class="${hasFilter(f) ? 'on' : ''}" data-act="filter" data-f="${f}" title="${esc(t('filter_hint'))}">${esc(t(`f_${f}`))}</button>`).join('')}</div>
    <label class="search">${ICON.search}<input class="field" data-draft="search" placeholder="${esc(t('search'))}" spellcheck="false"></label>
    ${origins.length > 1 ? `<select class="field origin-sel" data-origin title="${esc(t('origin_filter'))}"><option value="">${esc(t('origin_all'))}</option>${origins.map(([v, l]) => `<option value="${esc(v)}" ${S.origin === v ? 'selected' : ''}>${esc(l)}</option>`).join('')}</select>` : ''}
    <button class="btn" data-act="quick-start" title="V · P · S · N">${ICON.bolt}${esc(t('quick'))}</button>${T ? `<button class="btn" data-act="overlay" title="${esc(S.config.settings.shortcut_overlay)}">${ICON.pin}${esc(t('pin'))}</button>` : ''}
    <button class="btn primary" data-act="new-checklist">${ICON.plus}${esc(t('new_checklist'))}</button></div>`;
  S.counts = { todo: p.waiting, failed: p.counts.failed, arch: p.archive_count };
  if (p.errors.length) html += `<div class="alert">${ICON.alert}<div><b>${esc(t('file_errors'))}</b><div class="mono">${p.errors.map((e) => `${esc(e.file)} — ${esc(e.message)}`).join('<br>')}</div></div></div>`;
  let shown = 0, index = 0, group = null;
  X.archUsed = new Set();
  for (const { c } of freshFirst(groupedLists(p.checklists))) {
    if (!originMatch(c) && !isFresh(c)) continue;
    const items = c.items.filter(matches);
    const old = archRowsFor(c.id);
    if (filtering && !items.length && !old && !isFresh(c) && !staysEmpty(c)) continue;
    shown++;
    const key = originKey(c);
    if (key && key !== group) html += `<div class="origin-sep"><span>${ICON.branch}${esc(key)}</span></div>`;
    group = key;
    const todo = c.items.filter((i) => i.status === 'todo' || i.status === 'review').length;
    const failed = c.items.filter((i) => i.status === 'failed').length;
    const total = Math.max(1, c.items.length);
    html += `<section class="card cl ${S.closed.has(c.id) ? 'closed' : ''} ${S.config.settings.zebra ? 'zebra' : ''}" data-cl="${esc(c.id)}" style="--i:${shown}">
      <header class="cl-head" data-act="toggle-cl"><span class="chev">${ICON.chev}</span>
        <div class="grow"><h3>${esc(c.title)}</h3>${c.context ? `<p>${esc(c.context)}</p>` : ''}</div>
        ${c.pinned ? `<span class="chip pinned" title="${esc(t('pinned'))}">${ICON.pin}</span>` : ''}${originHtml(c)}${c.mode === 'double' ? `<span class="badge warn" title="${esc(t('mode_double_hint'))}">${esc(t('double_badge'))}</span>` : ''}
        <span class="badge ${c.source === 'ai' ? 'ai' : ''}">${esc(t(c.source === 'ai' ? 'by_ai' : 'by_user'))}</span>
        <span class="chip">${todo} ${esc(t('stat_todo'))}</span>${failed ? `<span class="badge bad">${failed} ${esc(t('f_failed').toLowerCase())}</span>` : ''}
        <button class="icon-btn" data-act="cl-menu">${ICON.dots}</button></header>
      <div class="cl-meter"><i class="t" style="width:${(todo / total) * 100}%"></i><i class="f" style="width:${(failed / total) * 100}%"></i></div>
      <div class="fold"><div>
        ${sectionsHtml(c, items, (it) => itemHtml(it, index++, swap || !S.seen.has(it.id), c))}${old}
        <div class="add-line">${ICON.plus}<input class="field" data-draft="line:${esc(c.id)}" data-enter="add-item" placeholder="${esc(t('add_line'))}">${addSecHtml(c)}</div>
      </div></div></section>`;
  }
  p.checklists.forEach((c) => c.items.forEach((i) => S.seen.add(i.id)));
  const rest = archRestCards();
  if (rest) { html += rest; shown++; }
  if (!shown) {
    html += filtering && p.checklists.length
      ? `<div class="empty"><div class="orb">${ICON.search}</div><p>${esc(t('empty_filter'))}</p></div>`
      : `<div class="empty"><div class="orb">${ICON.list}</div><h2>${esc(t('empty_title'))}</h2><p>${esc(t('empty_text'))}</p>
          <button class="btn primary" data-act="new-checklist">${ICON.plus}${esc(t('new_checklist'))}</button></div>`;
  }
  return html;
}

/** Returns the HTML of one archived line. */
function entryHtml(e, i) {
  return `<div class="card entry ${S.openEntries.has(e.id) ? 'open' : ''}" data-entry="${esc(e.id)}" style="--i:${Math.min(i, 14) + 1}">
    <div class="entry-head" data-act="entry-toggle"><span class="badge ${e.reason === 'ai_resolved' ? 'ai' : e.reason === 'ignored' || e.reason === 'abandoned' ? '' : 'ok'}">${esc(t(`reason_${e.reason}`))}</span>
      <span class="t">${esc(e.item.text)}</span>
      ${e.item.notes.length ? `<span class="chip">${ICON.note}${e.item.notes.length}</span>` : ''}<span class="from">${esc(e.checklist_title)}${e.version ? ` · v${esc(e.version)}` : ''}</span><time>${esc(when(e.archived_at))}</time>
      <button class="icon-btn" data-act="restore" title="${esc(t('restore'))}">${ICON.undo}</button><button class="icon-btn" data-act="delete-entry" title="${esc(t('delete'))}">${ICON.trash}</button></div>
    <div class="fold"><div><div class="inner">
      ${e.item.steps ? `<div><div class="label">${esc(t('steps'))}</div><div class="pre">${esc(e.item.steps)}</div></div>` : ''}
      ${e.item.expected ? `<div><div class="label">${esc(t('expected'))}</div><div class="pre">${esc(e.item.expected)}</div></div>` : ''}
      ${e.item.notes.map((n) => noteHtml(n, true)).join('') || `<span class="hint">${esc(t('no_notes'))}</span>`}
    </div></div></div></div>`;
}

/** Returns the HTML of the Archive screen. */
function viewArchive() {
  const p = S.project, s = S.config.settings;
  const limit = s.keep_limit_value * (s.keep_limit_unit === 'GB' ? 1073741824 : 1048576);
  const rule = s.attachment_policy === 'delete' ? t('policy_delete_now')
    : s.attachment_policy === 'keep_all' ? `${bytes(p.archive_bytes)} · ${t('no_limit')}` : s.attachment_policy === 'keep_session' ? `${bytes(p.archive_bytes)} · ${t('until_close')}` : `${bytes(p.archive_bytes)} / ${bytes(limit)}`;
  const pct = s.attachment_policy === 'keep_limited' && limit > 0 ? Math.min(100, (p.archive_bytes / limit) * 100) : (p.archive_bytes ? 100 : 0);
  let html = `<div class="toolbar stick"><div class="stats"><div class="stat arch"><b>${S.archive.length}</b><span>${esc(t('entries'))}</span></div></div>
    <div class="quota"><small>${esc(t('kept_files'))} — ${esc(rule)}</small><div class="bar"><i style="width:${pct}%"></i></div></div><span class="spacer"></span>
    <div class="seg">${['all', 'ok', 'ai', 'ignored', 'abandoned'].map((f) => `<button class="${X.archTab === f ? 'on' : ''}" data-act="arch-tab" data-f="${f}">${esc(t(`af_${f}`))}</button>`).join('')}</div>
    <label class="search">${ICON.search}<input class="field" data-draft="search" placeholder="${esc(t('search'))}" spellcheck="false"></label>
    <button class="btn" data-act="export-report">${ICON.report}${esc(t('export_report'))}</button>
    ${S.archive.length ? `<button class="btn danger" data-act="clear-archive">${ICON.trash}${esc(t('clear_archive'))}</button>` : ''}</div>`;
  if (!S.archive.length) return `${html}<div class="empty"><div class="orb">${ICON.archive}</div><h2>${esc(t('archive_empty_t'))}</h2><p>${esc(t('archive_empty_d'))}</p></div>`;
  const rows = S.archive.filter(archTabMatch);
  html += rows.map(entryHtml).join('') || `<div class="empty"><div class="orb">${ICON.search}</div><p>${esc(t('empty_filter'))}</p></div>`;
  return html;
}

/** Returns the HTML of the AI instruction screen. */
function viewAi() {
  const a = S.ai || { text: '', file: '', pointers: [] };
  const any = a.pointers.some((p) => p.present);
  const pointer = (on) => `<span class="badge ${on ? 'ok' : ''}">${esc(t(on ? 'pointer_on' : 'pointer_off'))}</span>`;
  return `<div class="ai-grid"><div class="card ai-doc">${esc(a.text)}</div>
    <div class="card side-card"><b>${esc(t('ai_title'))}</b><span class="hint">${esc(t('ai_intro'))}</span>
      <div><div class="label">${esc(t('instruction_file'))}</div><div class="mono">${esc(a.file)}</div></div>
      ${a.pointers.filter((p) => p.wanted || p.present).map((p) => `<div class="line"><span class="mono">${esc(p.file)}</span>${pointer(p.present)}</div>`).join('')}
      <button class="btn" data-act="pointers" data-allow="${any ? '0' : '1'}">${esc(t(any ? 'ptr_remove' : 'ptr_add'))}</button>
      <button class="btn primary" data-act="copy-instruction">${ICON.copy}${esc(t('copy'))}</button>
      ${T ? `<button class="btn" data-act="reveal-data">${ICON.folder}${esc(t('open_data_folder'))}</button>` : ''}
      <button class="btn ghost" data-act="view" data-view="settings">${ICON.gear}${esc(t('settings'))}</button>
      <div class="chat-box"><b>${esc(t('chat_title'))}</b><span class="hint">${esc(t('chat_intro'))}</span>
        <button class="btn primary" data-act="chat-copy">${ICON.copy}${esc(t('chat_copy'))}</button>
        <button class="btn" data-act="chat-paste">${ICON.paste}${esc(t('chat_paste'))}</button></div></div></div>`;
}

/** Returns the HTML of the Settings screen. */
function viewSettings() {
  const s = S.config.settings, b = S.config.bounds;
  const sw = (key) => `<div class="set"><div class="txt">${esc(t(key))}</div><label class="switch"><input type="checkbox" data-set="${key}" ${s[key] ? 'checked' : ''}><i></i></label></div>`;
  const sel = (key, options, label = key) => `<div class="set"><div class="txt">${esc(t(label))}</div><select class="field" data-set="${key}">${options.map(([v, l]) => `<option value="${v}" ${s[key] === v ? 'selected' : ''}>${esc(l)}</option>`).join('')}</select></div>`;
  const num = (key, extra = '', cls = '') => `<div class="set ${cls}"><div class="txt">${esc(t(key))}<small>${esc(t('range', { min: b[key][0], max: b[key][1] }))}</small></div>
    <input class="field num" data-set="${key}" data-type="num" value="${esc(s[key])}" inputmode="decimal" spellcheck="false">${extra}</div>`;
  const limited = s.attachment_policy === 'keep_limited';
  return `<div class="settings">
    <div class="card" data-cat="appearance"><h2>${esc(t('s_appearance'))}</h2>
      ${sel('language', [['auto', t('lang_auto')], ['en', 'English'], ['fr', 'Français']])}
      ${sel('theme', [['dark', t('theme_dark')], ['light', t('theme_light')], ['auto', t('theme_auto')]])}
      <div class="set"><div class="txt">${esc(t('accent'))}</div><input type="color" data-set="accent" value="${esc(s.accent)}"></div>
      <div class="set"><div class="txt">${esc(t('ui_scale'))}<small>${Math.round(s.ui_scale * 100)} %</small></div><input type="range" data-set="ui_scale" data-type="num" min="${b.ui_scale[0]}" max="${b.ui_scale[1]}" step="0.05" value="${s.ui_scale}"></div>
      ${sw('animations')}${sw('zebra')}</div>
    <div class="card" data-cat="modules"><h2>${esc(t('s_modules'))}</h2><div class="hint" style="margin:-2px 0 10px">${esc(t('modules_hint'))}</div>
      ${sw('module_git')}<div class="hint" style="margin:-4px 0 10px">${esc(t('module_git_hint'))}</div>
      ${s.module_git ? `${sw('git_stamp')}${sw('git_stale')}` : ''}</div>
    <div class="card" data-cat="tests"><h2>${esc(t('s_tests'))}</h2>${sw('archive_on_pass')}${sw('archive_on_resolved')}
      ${sel('resolved_action', [['archive', t('ra_archive')], ['retest', t('ra_retest')]])}${sel('group_by', [['version_branch', t('gb_version_branch')], ['version', t('gb_version')], ['branch', t('gb_branch')], ['none', t('gb_none')]])}
      ${sw('remove_empty_checklists')}${sw('confirm_delete')}${num('undo_limit')}${num('drag_scroll')}</div>
    <div class="card" data-cat="files"><h2>${esc(t('s_files'))}</h2>
      ${dataFolderHtml()}
      ${sel('files_location', [['app', t('fl_app')], ['appdata', t('fl_appdata')], ['temp', t('fl_temp')], ['project', t('fl_project')]])}
      ${S.project ? `<div class="set"><div class="txt"><small>${esc(t('files_now'))} <span class="mono">${esc(S.project.files_dir)}</span></small></div></div>` : ''}
      ${sel('attachment_policy', [['delete', t('policy_delete')], ['keep_session', t('policy_keep_session')], ['keep_limited', t('policy_keep_limited')], ['keep_all', t('policy_keep_all')]])}
      <div class="set ${limited ? '' : 'dim'}"><div class="txt">${esc(t('keep_limit'))}<small>${esc(t('keep_limit_d'))} ${esc(t('range', { min: b.keep_limit_value[0], max: b.keep_limit_value[1] }))}</small></div>
        <input class="field num" data-set="keep_limit_value" data-type="num" value="${esc(s.keep_limit_value)}" inputmode="decimal">
        <select class="field" style="width:86px" data-set="keep_limit_unit"><option value="MB" ${s.keep_limit_unit === 'MB' ? 'selected' : ''}>${S.lang === 'fr' ? 'Mo' : 'MB'}</option><option value="GB" ${s.keep_limit_unit === 'GB' ? 'selected' : ''}>${S.lang === 'fr' ? 'Go' : 'GB'}</option></select></div>
      <div class="set ${s.attachment_policy === 'delete' ? 'dim' : ''}"><div class="txt">${esc(t('archive_expire'))}<small>${esc(t('archive_expire_d'))} ${esc(t('range', { min: b.archive_expire_value[0], max: b.archive_expire_value[1] }))}</small></div>
        <input class="field num" data-set="archive_expire_value" data-type="num" value="${esc(s.archive_expire_value)}" inputmode="decimal">
        <select class="field" style="width:110px" data-set="archive_expire_unit"><option value="hours" ${s.archive_expire_unit === 'hours' ? 'selected' : ''}>${esc(t('unit_hours'))}</option><option value="days" ${s.archive_expire_unit === 'days' ? 'selected' : ''}>${esc(t('unit_days'))}</option></select></div>
      ${num('max_attachment_mb')}
      ${sel('quote_extension', [['md', 'Markdown (.md)'], ['txt', 'Text (.txt)']])}</div>
    <div class="card" data-cat="ai"><h2>${esc(t('s_ai'))}</h2>${sel('pointer_mode', [['ask', t('pm_ask')], ['auto', t('pm_auto')], ['never', t('pm_never')]])}${sw('instruction_claude_md')}${sw('instruction_agents_md')}${sw('instruction_gemini_md')}${sw('instruction_copilot')}${sw('instruction_cursor')}
      <div class="set col"><div class="txt">${esc(t('custom_instructions'))}</div><textarea class="field" rows="3" data-set="custom_instructions" placeholder="${esc(t('custom_ph'))}">${esc(s.custom_instructions)}</textarea></div></div>
    ${extraSettings(sw, sel)}
    <div class="card" data-cat="advanced"><h2>${esc(t('s_advanced'))}</h2>${num('refresh_seconds')}${num('workspace_scan_depth')}${sw('restore_session')}</div>
    <div><button class="btn danger" data-act="reset-settings">${ICON.undo}${esc(t('reset_defaults'))}</button></div></div>`;
}

/** Returns the HTML of the welcome screen shown before any project is open. */
function viewWelcome() {
  const step = (n, icon) => `<div class="card" style="--i:${n + 2}"><div class="num">${ICON[icon]}</div><b>${esc(t(`step${n}_t`))}</b><span>${esc(t(`step${n}_d`))}</span></div>`;
  return `<div class="welcome"><div class="empty" style="padding:0"><div class="orb">${ICON.check}</div></div>
    <h2>${esc(t('welcome_title'))}</h2><p class="lead">${esc(t('welcome_text'))}</p>
    <div class="row"><button class="btn primary" data-act="open-project">${ICON.folder}${esc(t('open_project'))}</button><button class="btn" data-act="open-workspace">${ICON.layers}${esc(t('open_workspace'))}</button><button class="btn ghost" data-act="view" data-view="help">${ICON.eye}${esc(t('help'))}</button></div>
    <p class="hint" style="max-width:560px;text-align:center">${esc(t('welcome_which'))}</p>
    <div class="flow view swap" style="overflow:visible;padding:0">${step(1, 'bot')}${step(2, 'list')}${step(3, 'eye')}${step(4, 'archive')}</div></div>`;
}

/** Redraws the whole window; `swap` plays the entrance animation of a new screen. */
function render({ swap = false } = {}) {
  const main = $('#main');
  const focus = document.activeElement && document.activeElement.dataset ? document.activeElement.dataset.draft : null;
  const caret = focus ? [document.activeElement.selectionStart, document.activeElement.selectionEnd] : null;
  const scroll = $('.view', main) ? $('.view', main).scrollTop : 0;
  renderSidebar();
  const settings = S.view === 'settings' || S.view === 'help';
  let body;
  if (S.view === 'help') body = viewHelp();
  else if (settings) body = viewSettings();
  else if (!S.project) body = viewWelcome();
  else body = S.view === 'quick' ? viewQuick() : S.view === 'archive' ? viewArchive() : S.view === 'ai' ? viewAi() : viewTests(swap);
  const tab = (view, icon, label, count) => `<button class="tab ${S.view === view ? 'on' : ''}" data-act="view" data-view="${view}">${ICON[icon]}${esc(t(label))}${count ? `<span class="count">${count}</span>` : ''}</button>`;
  const p = S.project;
  main.innerHTML = `<div class="topbar"><div style="min-width:0"><h1>${esc(settings && !p ? t(S.view === 'help' ? 'help' : 'settings') : p ? p.name : 'TuringCheck')}</h1>${p ? `<div class="path">${esc(p.path)}</div>` : ''}</div>
    ${p ? `${historyHtml()}<div class="tabs"><i class="tab-pill"></i>${tab('tests', 'list', 'tab_tests', p.waiting + p.counts.failed)}${tab('archive', 'archive', 'tab_archive', p.archive_count)}${tab('ai', 'bot', 'tab_ai')}${tab('settings', 'gear', 'settings')}</div>` : ''}</div>
    <div class="view ${swap ? 'swap' : ''}">${body}</div>`;
  $$('[data-draft]', main).forEach((el) => { el.value = el.dataset.draft === 'search' ? S.search : (S.drafts[el.dataset.draft] || ''); });
  if (!swap) $('.view', main).scrollTop = scroll;
  if (focus) {
    const el = $$('[data-draft]', main).find((x) => x.dataset.draft === focus);
    if (el) { el.focus(); try { el.setSelectionRange(caret[0], caret[1]); } catch { /* not a text field */ } }
  }
  movePill();
  hydrate();
}

/** Slides the highlighted pill under the active tab. */
function movePill() {
  const pill = $('.tab-pill'), on = $('.tab.on');
  if (!pill || !on) return;
  const next = { x: on.offsetLeft, w: on.offsetWidth };
  const from = S.pill || next;
  pill.style.transition = 'none';
  pill.style.transform = `translateX(${from.x}px)`;
  pill.style.width = `${from.w}px`;
  pill.getBoundingClientRect();
  pill.style.transition = '';
  pill.style.transform = `translateX(${next.x}px)`;
  pill.style.width = `${next.w}px`;
  S.pill = next;
}

/* ---------- Actions ---------- */

/** Finds the checklist, line, note, file and archive entry an element belongs to. */
function contextOf(el) {
  if (!el || !el.closest) return null;
  const item = el.closest('[data-item]'), cl = el.closest('[data-cl]');
  const note = el.closest('[data-note]'), att = el.closest('[data-file]'), entry = el.closest('[data-entry]');
  return {
    checklist: cl ? cl.dataset.cl : '', item: item ? item.dataset.item : '', note: note ? note.dataset.note : '',
    file: att ? att.dataset.file : '', entry: entry ? entry.dataset.entry : '', el: item,
  };
}

/** Returns a line of the open project from its identifiers. */
function findItem(cl, id) {
  const c = S.project.checklists.find((x) => x.id === cl);
  return c ? c.items.find((i) => i.id === id) : null;
}

/** Asks for a folder: system picker in the window, a path field in a browser. */
async function pickFolder(titleKey) {
  if (T) return T.core.invoke('pick_folder');
  const out = await modal({ title: t(titleKey), fields: [{ key: 'path', label: t('folder_path'), placeholder: onWindows() ? 'C:\\…' : '/home/…' }], ok: t('open_project') });
  return out ? out.path : null;
}

/** Returns what a project keeps while another one is shown. */
function projectView() {
  return { filter: S.filter, search: S.search, origin: S.origin || '', closed: [...S.closed], closedSecs: [...S.closedSecs], lines: Object.fromEntries(Object.entries(S.drafts).filter(([k, v]) => k.startsWith('line:') && v)) };
}

/** Opens a project: its files are created if needed, then its checklists are shown. */
async function openProject(path, force = false) {
  const turn = X.openSeq = (X.openSeq || 0) + 1;
  try {
    const out = await api('open_project', { path, remember: true, force });
    // Another project was chosen in the meantime: only the last choice is shown.
    if (turn !== X.openSeq) return;
    if (!S.project || S.project.path !== out.state.path) {
      // Each project keeps its own filters, search, folded parts and lines being typed: two projects can have checklists of the same name.
      if (S.project) X.projView[S.project.path] = projectView();
      const kept = X.projView[out.state.path] || {};
      S.files.clear(); S.open.clear(); S.seen.clear(); S.active = null; S.counts = {};
      S.archive = [];
      S.closed = new Set(kept.closed || []); S.closedSecs = new Set(kept.closedSecs || []);
      Object.keys(S.drafts).filter((k) => k.startsWith('line:')).forEach((k) => delete S.drafts[k]);
      Object.assign(S.drafts, kept.lines || {});
      S.search = typeof kept.search === 'string' ? kept.search : '';
      S.filter = validFilter(kept.filter);
      S.origin = typeof kept.origin === 'string' ? kept.origin : '';
    }
    S.project = out.state;
    S.view = 'tests';
    S.ai = null;
    S.config = await api('get_config');
    if (X.overlay) S.view = 'quick';
    // The filter "All" also lists the archived lines: they are loaded with the project.
    if (archFilter()) await loadArchive();
    if (turn !== X.openSeq) return;
    render({ swap: true });
    if (out.result.archived.length) toast(t('ai_archived', { n: out.result.archived.length }), { type: 'info' });
    if (out.result.ask_pointers && !X.overlay) await askPointers();
    refreshBadges();
  } catch (e) {
    if (String(e).startsWith('holds_projects')) return offerWorkspace(path);
    toast(errText(e), { type: 'bad' });
  }
}

/** Switches to another screen, loading what it needs first. */
async function showView(view) {
  S.view = view;
  if (S.project && (view === 'archive' || archFilter())) await loadArchive();
  if (S.project && view === 'ai') S.ai = await api('get_instructions', { path: S.project.path }).catch(() => null);
  render({ swap: true });
}

/** Validates a line with its animation, then archives it when the settings say so. */
async function passItem(ctx) {
  const item = findItem(ctx.checklist, ctx.item);
  if (!item) return;
  await flushNote(ctx);
  const list = S.project.checklists.find((x) => x.id === ctx.checklist);
  const double = !!list && list.mode === 'double';
  if (item.status === 'passed' || (!double && item.status === 'resolved')) {
    await act('set_status', { checklist: ctx.checklist, item: ctx.item, status: 'todo' });
    return render();
  }
  const leaves = S.config.settings.archive_on_pass && (!double || item.status === 'review');
  const el = ctx.el;
  if (el) {
    el.classList.add('passing');
    await sleep(430);
    if (leaves) {
      el.style.maxHeight = `${el.offsetHeight}px`;
      el.classList.add('leaving');
      await sleep(400);
    }
  }
  const out = await act('set_status', { checklist: ctx.checklist, item: ctx.item, status: 'passed' });
  S.open.delete(ctx.item);
  render();
  if (double && !leaves && out) toast(t('confirmed_toast'), { type: 'info', id: 'hint' });
  const entry = out && out.result && out.result.archived;
  if (entry) {
    toast(t('archived_toast'), { action: { label: t('undo'), fn: async () => { if (await act('restore_entry', { entry: entry.id })) { S.seen.delete(ctx.item); render(); toast(t('restored')); } } } });
  }
}

/** Marks a line as a problem and opens it so the user can describe what happened. */
async function failItem(ctx) {
  await flushNote(ctx);
  if (!(await act('set_status', { checklist: ctx.checklist, item: ctx.item, status: 'failed' }))) return;
  openItem(ctx);
  toast(t('failed_hint'), { type: 'info', id: 'hint' });
}

/** Opens a line and puts the cursor in its note field. */
function openItem(ctx) {
  S.open.add(ctx.item);
  S.active = { checklist: ctx.checklist, item: ctx.item };
  render();
  const field = $$('[data-draft]').find((x) => x.dataset.draft === `note:${ctx.item}`);
  if (field) setTimeout(() => field.focus(), 60);
}

/** Embeds the clipboard content (picture, text or files) as a file in a line or in a note. */
async function pasteInto(ctx) {
  const out = await act('paste', { checklist: ctx.checklist, item: ctx.item, note: noteTarget(ctx) });
  if (!out) return;
  finishAttach(ctx, out.result);
}

/** Returns the note that receives new files: the chosen one, or the one being prepared in the note field. */
function noteTarget(ctx) {
  if (ctx.note) return ctx.note;
  const pend = pendingNote(ctx.checklist, ctx.item);
  return pend ? pend.id : '';
}

/** Opens the line that received files and announces them. */
function finishAttach(ctx, note) {
  if (!ctx.note && !note.text) S.pending[ctx.item] = note.id;
  S.open.add(ctx.item);
  S.active = { checklist: ctx.checklist, item: ctx.item };
  render();
  const names = note.attachments.slice(-3).map((a) => a.name).join(', ');
  toast(t('pasted', { name: names }));
}

/** Adds the note typed in the field of a line. */
async function addNote(ctx) {
  const key = `note:${ctx.item}`;
  const text = (S.drafts[key] || '').trim();
  const pend = pendingNote(ctx.checklist, ctx.item);
  if (!text && !pend) return openItem(ctx);
  // The files pasted while writing and the text become one single note.
  if (text && pend && !(await act('update_note', { checklist: ctx.checklist, item: ctx.item, note: pend.id, text }))) return;
  if (text && !pend && !(await act('add_note', { checklist: ctx.checklist, item: ctx.item, text }))) return;
  delete S.pending[ctx.item];
  if (S.view === 'quick') { S.drafts[key] = ''; toast(t('note_added'), { id: 'note' }); return quickAfterNote(); }
  S.drafts[key] = '';
  render();
  toast(t('note_added'), { id: 'note' });
}

/** Opens the dialog that edits the text, the steps and the expected result of a line. */
async function editItem(ctx) {
  const item = findItem(ctx.checklist, ctx.item);
  if (!item) return;
  const out = await modal({ title: t('edit'), fields: [
    { key: 'text', label: t('line_text'), value: item.text, area: true, rows: 2 },
    { key: 'steps', label: t('steps'), value: item.steps, area: true, rows: 3 },
    { key: 'expected', label: t('expected'), value: item.expected, area: true, rows: 2 }] });
  if (out && (await act('update_item', { checklist: ctx.checklist, item: ctx.item, ...out }))) render();
}

/** Returns the menu of a line. */
function itemMenu(ctx) {
  const item = findItem(ctx.checklist, ctx.item);
  if (!item) return [];
  return [
    { label: t('paste_file'), icon: 'paste', cls: 'strong', fn: () => pasteInto({ ...ctx, note: '' }) },
    { label: t('add_note'), icon: 'note', fn: () => openItem(ctx) },
    ...(T ? [{ label: t('capture'), icon: 'camera', fn: () => { S.active = { checklist: ctx.checklist, item: ctx.item }; startCapture(false); } }] : []),
    '-',
    { label: t('validate'), icon: 'check', fn: () => passItem({ ...ctx, el: $$('[data-item]').find((e) => e.dataset.item === ctx.item) }) },
    ...(item.status !== 'failed' ? [{ label: t('problem'), icon: 'alert', fn: () => failItem(ctx) }] : []),
    ...(item.status !== 'todo' ? [{ label: t('reset'), icon: 'undo', fn: async () => { await act('set_status', { checklist: ctx.checklist, item: ctx.item, status: 'todo' }); render(); } }] : []),
    ...(isDouble(ctx.checklist) && item.status !== 'review' ? [{ label: t('back_review'), icon: 'bot', fn: async () => { if (await act('set_status', { checklist: ctx.checklist, item: ctx.item, status: 'review' })) render(); } }] : []),
    { label: t('ignore'), icon: 'skip', fn: () => ignoreItem(ctx) },
    { label: t('abandon'), icon: 'x', fn: () => abandonItem(ctx) },
    '-',
    { label: t('tags_edit'), icon: 'tag', fn: () => editTags(ctx) },
    { label: t('section_edit'), icon: 'layers', fn: () => editSection(ctx) },
    { label: t('move_line'), icon: 'arrow', fn: () => setTimeout(() => { const row = document.querySelector(`.item[data-item="${ctx.item}"] .item-tools`); const r = row ? row.getBoundingClientRect() : { left: 300, bottom: 200 }; showMenu(r.left, r.bottom + 4, moveMenu(ctx)); }, 0) },
    { label: t('copy_mention'), icon: 'copy', fn: () => copyText(`#${ctx.item}`) },
    { label: t('edit'), icon: 'edit', fn: () => editItem(ctx) },
    { label: t('delete'), icon: 'trash', cls: 'danger', fn: async () => { if (await confirmDelete(t('del_item_q')) && (await act('delete_item', { checklist: ctx.checklist, item: ctx.item }))) render(); } },
  ];
}

/** Returns the menu of a note. */
function noteMenu(ctx) {
  const item = findItem(ctx.checklist, ctx.item);
  const note = item && item.notes.find((n) => n.id === ctx.note);
  if (!note) return [];
  return [
    { label: t('paste_in_note'), icon: 'paste', cls: 'strong', fn: () => pasteInto(ctx) },
    { label: t(note.text ? 'edit_note' : 'add_caption'), icon: 'edit', fn: async () => {
      const out = await modal({ title: t(note.text ? 'edit_note' : 'add_caption'), fields: [{ key: 'text', label: t('notes'), value: note.text, area: true }] });
      if (out && (await act('update_note', { checklist: ctx.checklist, item: ctx.item, note: ctx.note, text: out.text }))) render();
    } },
    { label: t('copy_mention'), icon: 'copy', fn: () => copyText(`#${ctx.item}.${ctx.note}`) },
    { label: t('delete_note'), icon: 'trash', cls: 'danger', fn: async () => { if (await confirmDelete(t('del_note_q')) && (await act('delete_note', { checklist: ctx.checklist, item: ctx.item, note: ctx.note }))) render(); } },
  ];
}

/** Returns the menu of an embedded file. */
function fileMenu(ctx) {
  const kept = $$('.att[data-file]').some((x) => x.dataset.file === ctx.file);
  return [
    ...(kept ? [{ label: t(/\.(png|jpe?g|gif|webp|bmp)$/i.test(ctx.file) ? 'annotate' : 'annotate_text'), icon: 'pen', cls: 'strong', fn: () => annotateFile(ctx) }] : []),
    ...(T ? [{ label: t('show_in_folder'), icon: 'folder', fn: () => T.core.invoke('reveal', { path: S.project.path, file: ctx.file }).catch((e) => toast(errText(e), { type: 'bad' })) }] : []),
    { label: t('delete_file'), icon: 'trash', cls: 'danger', fn: async () => { if (await act('delete_attachment', { checklist: ctx.checklist, item: ctx.item, note: ctx.note, file: ctx.file })) { S.files.delete(ctx.file); render(); } } },
  ];
}

/** Returns the menu of a checklist (its button, or a right-click on it). */
function checklistMenu(ctx) {
  const c = S.project.checklists.find((x) => x.id === ctx.checklist);
  if (!c) return [];
  const closed = S.closed.has(c.id);
  const change = async (cmd, args) => { if (await act(cmd, { checklist: c.id, ...args })) render(); };
  return [
    { label: t(closed ? 'cl_open' : 'cl_close'), icon: 'chev', cls: 'strong', fn: () => { closed ? S.closed.delete(c.id) : S.closed.add(c.id); render(); } },
    { label: t('rename'), icon: 'edit', fn: async () => {
      const out = await modal({ title: t('rename'), fields: [{ key: 'title', label: t('title'), value: c.title }, { key: 'context', label: t('context'), value: c.context, area: true, rows: 2 }, modeField(c.mode),
        { key: 'version', label: t('version'), value: c.version }, { key: 'branch', label: t('branch'), value: c.branch }] });
      if (out) change('update_checklist', out);
    } },
    { label: t(c.mode === 'double' ? 'to_simple' : 'to_double'), icon: 'layers', fn: () => change('update_checklist', { title: c.title, context: c.context, mode: c.mode === 'double' ? 'simple' : 'double' }) },
    { label: t(c.pinned ? 'unpin_cl' : 'pin_cl'), icon: 'pin', fn: () => change('set_pinned', { pinned: !c.pinned }) },
    { label: t('sec_new'), icon: 'plus', fn: () => newSection(c.id) },
    { label: t('save_template'), icon: 'copy', fn: () => saveTemplate(c) },
    '-',
    ...(T ? [{ label: t('show_file'), icon: 'file', fn: () => T.core.invoke('reveal_path', { file: joinPath(S.project.data_dir, 'checklists', `${c.id}.json`) }).catch((e) => toast(errText(e), { type: 'bad' })) },
      { label: t('open_data_folder'), icon: 'folder', fn: () => T.core.invoke('reveal', { path: S.project.path, file: '' }) }] : []),
    { label: t('copy_path'), icon: 'copy', fn: () => copyText(joinPath(S.project.data_dir, 'checklists', `${c.id}.json`)) },
    '-',
    ...(c.items.length ? [{ label: t('archive_cl'), icon: 'archive', fn: async () => {
      if (!(await modal({ title: t('archive_cl_q', { n: c.items.length }), ok: t('archive_cl') }))) return;
      const out = await act('archive_checklist', { checklist: c.id });
      if (out) { render(); toast(t('archived_n', { n: out.result.archived })); }
    } }] : []),
    { label: t('delete'), icon: 'trash', cls: 'danger', fn: async () => { if (await confirmDelete(t('del_cl_q')) && (await act('delete_checklist', { checklist: c.id }))) render(); } },
  ];
}

/** Saves one changed setting; the engine validates it and returns the value really kept. */
async function saveSetting(el) {
  const key = el.dataset.set;
  const next = { ...S.config.settings };
  let value = el.type === 'checkbox' ? el.checked : el.value;
  if (el.dataset.type === 'num') {
    value = parseFloat(String(el.value).replace(',', '.'));
    if (!Number.isFinite(value)) { toast(t('invalid_number'), { type: 'bad', id: 'set' }); return render(); }
  }
  next[key] = value;
  try {
    S.config = await api('set_settings', { settings: next });
  } catch (e) { return toast(errText(e), { type: 'bad' }); }
  applyAppearance();
  const bound = S.config.bounds[key];
  if (el.dataset.type === 'num' && S.config.settings[key] !== value) toast(t('adjusted', { min: bound[0], max: bound[1] }), { type: 'info', id: 'set' });
  else if (el.dataset.type === 'shortcut' && S.config.settings[key] !== value.trim()) toast(t('shortcut_invalid'), { type: 'info', id: 'set' });
  else toast(t('saved'), { id: 'set' });
  if (T) T.core.invoke('apply_shortcuts').catch(() => {});
  if (S.project) { await act('open_project', {}); S.ai = null; }
  render();
  schedulePoll();
}

/** Runs the action named by a clicked element. */
async function onAction(el, event) {
  const ctx = contextOf(el);
  const name = el.dataset.act;
  const menuAt = (entries) => { const r = el.getBoundingClientRect(); event.stopPropagation(); showMenu(r.left, r.bottom + 4, entries); };
  switch (name) {
    case 'open-project': { const path = await pickFolder('pick_title_project'); if (path) openProject(path); break; }
    case 'open-workspace': {
      const path = await pickFolder('pick_title_workspace');
      if (!path) break;
      try { S.config = await api('add_workspace', { path }); render(); } catch (e) { toast(errText(e), { type: 'bad' }); }
      break;
    }
    case 'select-project': openProject(el.dataset.path); break;
    case 'remove-project': {
      const path = el.closest('[data-path]').dataset.path;
      S.config = await api('remove_project', { path });
      if (S.project && S.project.path.toLowerCase() === path.toLowerCase()) S.project = null;
      render({ swap: !S.project });
      break;
    }
    case 'remove-workspace': S.config = await api('remove_workspace', { path: el.closest('[data-path]').dataset.path }); render(); break;
    case 'view': showView(el.dataset.view); break;
    case 'filter': toggleFilter(el.dataset.f); if (archFilter()) await loadArchive(); render(); break;
    case 'new-checklist': newChecklist(); break;
    case 'toggle-cl': { const id = ctx.checklist; S.closed.has(id) ? S.closed.delete(id) : S.closed.add(id); el.closest('.cl').classList.toggle('closed'); break; }
    case 'cl-menu': menuAt(checklistMenu(ctx)); break;
    case 'ack-hl': { const read = !el.classList.contains('on'); if (await act('ack_highlight', { checklist: ctx.checklist, item: ctx.item, read })) { toast(t(read ? 'hl_done' : 'hl_undone')); render(); } break; }
    case 'seen': if (await act('mark_seen', { checklist: ctx.checklist, items: [ctx.item] })) render(); break;
    case 'abandon': abandonItem(ctx); break;
    case 'toggle-item': {
      if (ctx.el.classList.contains('new')) { ctx.el.classList.remove('new'); const b = $('.badge.new', ctx.el); if (b) b.remove(); act('mark_seen', { checklist: ctx.checklist, items: [ctx.item] }); }
      S.open.has(ctx.item) ? S.open.delete(ctx.item) : S.open.add(ctx.item);
      S.active = { checklist: ctx.checklist, item: ctx.item };
      $$('.item.active').forEach((x) => x.classList.remove('active'));
      ctx.el.classList.toggle('open', S.open.has(ctx.item));
      ctx.el.classList.add('active');
      hydrate();
      break;
    }
    case 'pass': passItem(ctx); break;
    case 'fail': failItem(ctx); break;
    case 'paste': pasteInto({ ...ctx, note: '' }); break;
    case 'add-note': addNote(ctx); break;
    case 'item-menu': menuAt(itemMenu(ctx)); break;
    case 'note-menu': menuAt(noteMenu(ctx)); break;
    case 'zoom': $('#lightbox').innerHTML = `<img src="${el.src}" alt="">`; $('#lightbox').hidden = false; break;
    case 'entry-toggle': S.openEntries.has(ctx.entry) ? S.openEntries.delete(ctx.entry) : S.openEntries.add(ctx.entry); el.closest('[data-entry]').classList.toggle('open'); hydrate(); break;
    case 'restore': if (await act('restore_entry', { entry: ctx.entry })) { S.seen.clear(); toast(t('restored')); reloadArchive(); } break;
    case 'delete-entry': if (await confirmDelete(t('del_entry_q')) && (await act('delete_entry', { entry: ctx.entry }))) reloadArchive(); break;
    case 'clear-archive': if ((await modal({ title: t('clear_archive_q'), ok: t('clear_archive'), danger: true })) && (await act('clear_archive'))) showView('archive'); break;
    case 'copy-instruction':
      try { await navigator.clipboard.writeText(S.ai.text); toast(t('copied')); } catch { toast('Clipboard unavailable', { type: 'bad' }); }
      break;
    case 'reveal-data': T.core.invoke('reveal', { path: S.project.path, file: '' }); break;
    case 'reset-settings':
      S.config = await api('set_settings', { settings: S.config.defaults });
      applyAppearance();
      if (S.project) await act('open_project', {});
      render();
      toast(t('saved'), { id: 'set' });
      break;
    default: await extraAction(name, el, ctx); break;
  }
}

/** Checks whether an AI changed the files, and redraws when it did. */
async function poll() {
  if (!S.project || document.hidden || $('.veil') || $('.item.passing')) return;
  try {
    const seq = X.actSeq || 0;
    const out = await api('open_project', { path: S.project.path });
    if (!S.project || out.state.path !== S.project.path || seq !== (X.actSeq || 0)) return;
    const archived = out.result.archived.length;
    if (++X.tick % 8 === 0) refreshBadges();
    if (out.state.fingerprint !== S.project.fingerprint) {
      refreshBadges();
      S.project = out.state;
      if (S.view === 'archive' || archFilter()) await loadArchive();
      if (S.view !== 'settings' && S.view !== 'ai') render();
      else renderSidebar();
    }
    if (archived) toast(t('ai_archived', { n: archived }), { type: 'info' });
  } catch { /* the folder may be unavailable for a moment */ }
}

/** Restarts the timer that looks for changes, at the interval chosen in the settings. */
function schedulePoll() {
  clearInterval(S.timer);
  S.timer = setInterval(poll, Math.max(500, S.config.settings.refresh_seconds * 1000));
}

/** Connects every mouse, keyboard, clipboard and drop event of the window. */
function bindEvents() {
  document.addEventListener('click', (e) => {
    const inMenu = e.target.closest('#menu button');
    if (inMenu) { const entry = $('#menu')._entries[Number(inMenu.dataset.i)]; hideMenu(); if (entry && entry.fn) entry.fn(); return; }
    hideMenu();
    if (pickClick(e)) return;
    sessionSoon();
    if (e.target.closest('#lightbox')) { $('#lightbox').hidden = true; return; }
    const el = e.target.closest('[data-act]');
    if (!el || e.target.closest('.veil')) return;
    if (e.target.closest('textarea, input, select') && el.dataset.act.startsWith('toggle')) return;
    onAction(el, e);
  });
  document.addEventListener('contextmenu', (e) => {
    if (e.target.closest('input, textarea')) return;
    e.preventDefault();
    const ctx = contextOf(e.target);
    if (!ctx || ctx.entry) return hideMenu();
    const sec = e.target.closest('.sec-head');
    if (sec && !ctx.item) return showMenu(e.clientX, e.clientY, sectionMenu(ctx.checklist, sec.closest('[data-sec]').dataset.sec));
    if (!ctx.item) return ctx.checklist ? showMenu(e.clientX, e.clientY, checklistMenu(ctx)) : hideMenu();
    S.active = { checklist: ctx.checklist, item: ctx.item };
    const entries = ctx.file ? [...fileMenu(ctx), '-', ...noteMenu(ctx)] : ctx.note ? noteMenu(ctx) : itemMenu(ctx);
    showMenu(e.clientX, e.clientY, entries);
  });
  document.addEventListener('input', (e) => {
    const key = e.target.dataset && e.target.dataset.draft;
    if (!key) return;
    if (key === 'search') { S.search = e.target.value; render(); } else { S.drafts[key] = e.target.value; pickWatch(e.target); }
    sessionSoon();
  });
  document.addEventListener('change', (e) => { if (e.target.dataset && e.target.dataset.set) saveSetting(e.target); });
  document.addEventListener('keydown', async (e) => {
    if (extraKey(e)) return;
    if (e.key === 'Escape') { hideMenu(); endPick(); $('#lightbox').hidden = true; return; }
    const enter = e.target.dataset && e.target.dataset.enter;
    if (e.key !== 'Enter' || !enter) return;
    const ctx = contextOf(e.target);
    if (enter === 'add-note' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); addNote(ctx); }
    if (enter === 'add-item') {
      const key = e.target.dataset.draft, text = e.target.value.trim();
      if (!text) return;
      S.drafts[key] = '';
      e.target.value = '';
      keepFresh(ctx.checklist);
      if (await act('add_item', { checklist: ctx.checklist, text, section: addSec(ctx.checklist) })) render();
    }
  });
  document.addEventListener('paste', (e) => {
    const field = e.target.closest && e.target.closest('input, textarea');
    const types = e.clipboardData ? [...e.clipboardData.types] : [];
    const hasFiles = types.includes('Files');
    if ((field && !hasFiles) || $('.veil') || !['tests', 'quick'].includes(S.view) || !S.project) return;
    const here = contextOf(e.target);
    const ctx = here && here.item ? here : S.active;
    if (!ctx) { toast(t('open_line_first'), { type: 'info', id: 'hint' }); return; }
    e.preventDefault();
    pasteInto({ checklist: ctx.checklist, item: ctx.item, note: '' });
  });
  if (T && T.event) {
    const veil = $('#drop-veil');
    T.event.listen('tauri://drag-enter', () => { $('div', veil).textContent = t('drop_here'); veil.classList.add('on'); });
    T.event.listen('tauri://drag-leave', () => veil.classList.remove('on'));
    T.event.listen('tauri://drag-drop', async (e) => {
      veil.classList.remove('on');
      const pos = e.payload.position || { x: 0, y: 0 };
      const under = contextOf(document.elementFromPoint(pos.x / devicePixelRatio, pos.y / devicePixelRatio));
      const ctx = under && under.item ? under : S.active;
      if (!ctx || !['tests', 'quick'].includes(S.view) || !S.project) return toast(t('open_line_first'), { type: 'info', id: 'hint' });
      const drop = { checklist: ctx.checklist, item: ctx.item, note: '' };
      const out = await act('attach_files', { ...drop, note: noteTarget(drop), files: e.payload.paths || [] });
      if (out) finishAttach(drop, out.result);
    });
  }
  matchMedia('(prefers-color-scheme: light)').addEventListener('change', () => applyAppearance());
}

/** Starts the interface: loads the configuration and reopens the last project. */
async function start() {
  let report = { ok: false };
  try {
    S.config = await api('get_config');
    applyAppearance();
    bindEvents();
    initExtras();
    render({ swap: true });
    const last = S.config.last_project;
    if (last) await openProject(last);
    await restoreSession();
    schedulePoll();
    report = { ok: true, version: S.config.version, lang: S.lang, sidebar: !!$('.brand'), main: !!$('.view') };
  } catch (e) {
    report = { ok: false, error: String(e) };
    document.body.insertAdjacentHTML('beforeend', `<pre style="position:fixed;inset:20px;z-index:99;color:#ff5d73">${esc(String(e))}</pre>`);
  }
  if (T) T.core.invoke('ui_ready', { report }).catch(() => {});
}

window.addEventListener('DOMContentLoaded', start);
