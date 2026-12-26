/* TuringCheck interface: draws the screens and sends every action to the Rust engine. */
'use strict';

const T = window.__TAURI__ || null;
/** Returns the first element that matches a selector. */
const $ = (sel, root = document) => root.querySelector(sel);
/** Returns every element that matches a selector, as an array. */
const $$ = (sel, root = document) => [...root.querySelectorAll(sel)];

/** Everything the interface remembers while it runs. */
const S = {
  config: null, project: null, view: 'tests', filter: 'all', search: '', lang: 'en',
  open: new Set(), closed: new Set(), closedSecs: new Set(), seen: new Set(), openEntries: new Set(),
  active: null, archive: [], ai: null, drafts: {}, sending: {}, pending: {}, files: new Map(), counts: {}, pill: null, timer: 0,
};

/** Wraps the drawing of an icon in its SVG element. */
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

/** The actions sent and not answered yet, and the last one sent: a busy computer may take seconds to answer. */
const SENT = { count: 0, last: null, timer: 0 };

/** Says that an action is still being saved, once it has lasted a moment; hides it when everything is answered. */
function showSaving() {
  clearTimeout(SENT.timer);
  const el = $('#saving');
  if (!el) return;
  if (!SENT.count) { el.hidden = true; return; }
  SENT.timer = setTimeout(() => { setText(el, t('saving')); el.hidden = false; }, 400);
}

/**
 * Runs a command on the open project, refreshes the state and shows any error. The same action asked again before its
 * answer (a second click on a slow computer) is not sent twice: both wait for the same answer.
 */
function act(cmd, args = {}) {
  const key = JSON.stringify([S.project.path, cmd, args]);
  if (SENT.last && SENT.last.key === key && !['undo', 'redo'].includes(cmd)) return SENT.last.answer;
  SENT.count++;
  if (SENT.count === 1) showSaving();
  const mine = { key };
  mine.answer = actOnce(cmd, args).finally(() => {
    SENT.count--;
    if (SENT.last === mine) SENT.last = null;
    if (!SENT.count) showSaving();
  });
  SENT.last = mine;
  return mine.answer;
}

/** What each background check is doing, by name. */
const BACK = {};

/**
 * Runs a check of the background: never two at once, never while an action of the user waits, and after a slow one a
 * rest of four times its length. Checks that pile up would make every action wait behind them.
 */
async function background(name, work) {
  const b = BACK[name] = BACK[name] || { busy: false, until: 0 };
  if (b.busy || SENT.count || Date.now() < b.until) return;
  b.busy = true;
  const at = Date.now();
  try { await work(); } finally {
    const took = Date.now() - at;
    b.busy = false;
    b.until = took > 500 ? Date.now() + Math.min(took * 4, 60000) : 0;
  }
}

/** Sends one command about the open project and keeps the state it returns. */
async function actOnce(cmd, args) {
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

/** Writes a text in an element only when it changed. */
function setText(el, value) {
  if (el.textContent !== String(value)) el.textContent = value;
}

/** Writes HTML in an element only when it changed: otherwise its elements, their focus and their animations are kept. */
function setHtml(el, html) {
  if (el._html === html) return;
  el._html = html;
  el.innerHTML = html;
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
function modal({ title, text = '', fields = [], ok = t('save'), danger = false, cancel = t('cancel'), extra = [], after = '' }) {
  return new Promise((resolve) => {
    const veil = document.createElement('div');
    veil.className = 'veil';
    veil.innerHTML = `<form class="modal"><h3>${esc(title)}</h3>${text ? `<div class="hint pre">${esc(text)}</div>` : ''}
      ${fields.map((f) => `<label>${esc(f.label)}${f.options
        ? `<select class="field" name="${f.key}">${f.options.map(([v, l]) => `<option value="${esc(v)}" ${v === f.value ? 'selected' : ''}>${esc(l)}</option>`).join('')}</select>`
        : f.area
        ? `<textarea class="field" name="${f.key}" rows="${f.rows || 4}" placeholder="${esc(f.placeholder || '')}">${esc(f.value || '')}</textarea>`
        : `<input class="field" name="${f.key}" value="${esc(f.value || '')}" placeholder="${esc(f.placeholder || '')}" autocomplete="off" spellcheck="false">`}</label>`).join('')}
      ${after}<div class="actions">${extra.map((x) => `<button type="button" class="btn" data-extra="${esc(x.value)}">${esc(x.label)}</button>`).join('')}<button type="button" class="btn ghost" data-x>${esc(cancel)}</button><button type="submit" class="btn ${danger ? 'danger solid' : 'primary'}">${esc(ok)}</button></div></form>`;
    const done = (value) => { veil.classList.add('out'); setTimeout(() => veil.remove(), 180); resolve(value); };
    veil.addEventListener('mousedown', (e) => { if (e.target === veil) done(null); });
    $('[data-x]', veil).addEventListener('click', () => done(null));
    $$('[data-extra]', veil).forEach((b) => b.addEventListener('click', () => done({ extra: b.dataset.extra })));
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

/** Writes the entries of the floating menu, which stays where it is. */
function fillMenu(entries) {
  const menu = $('#menu');
  menu._entries = entries;
  menu.innerHTML = entries.map((e, i) => (e === '-' ? '<hr>' : `<button data-i="${i}" class="${e.cls || ''}">${e.color ? `<i class="tag-dot" style="--tag:${esc(e.color)}"></i>` : ''}${ICON[e.icon] || ''}<span>${esc(e.label)}</span></button>`)).join('');
}

/** Shows a floating menu at a screen position. */
function showMenu(x, y, entries) {
  const menu = $('#menu');
  fillMenu(entries);
  // Each opening has its number: a late answer never touches a menu closed or replaced since.
  menu._seq = (menu._seq || 0) + 1;
  menu.hidden = false;
  const zoom = S.config ? S.config.settings.ui_scale : 1;
  const w = menu.offsetWidth * zoom, h = menu.offsetHeight * zoom;
  menu.style.left = `${Math.max(8, Math.min(x, innerWidth - w - 8)) / zoom}px`;
  menu.style.top = `${Math.max(8, Math.min(y, innerHeight - h - 8)) / zoom}px`;
}

/** Hides the floating menu. */
function hideMenu() {
  const menu = $('#menu');
  menu.hidden = true;
  menu._seq = (menu._seq || 0) + 1;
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
  root.classList.toggle('no-anim', !s.animations || !!S.config.low_power);
  root.classList.toggle('lite', !!S.config.low_power);
  applyLayout();
}
