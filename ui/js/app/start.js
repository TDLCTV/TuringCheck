/* TuringCheck — events and start */

'use strict';

/** When the user last typed in a text field, and whether a letter is being composed (accent, input method). */
const TYPING = { at: -1e9, composing: false, pause: 1500 };

/** Returns true while the user is typing: a redraw would then replace the field under the keys. */
function isTyping() {
  const el = document.activeElement;
  return !!el && el.matches('input, textarea') && (TYPING.composing || performance.now() - TYPING.at < TYPING.pause);
}

['keydown', 'input'].forEach((name) => document.addEventListener(name, (e) => { if (e.target.matches && e.target.matches('input, textarea')) TYPING.at = performance.now(); }, true));
document.addEventListener('compositionstart', () => { TYPING.composing = true; }, true);
document.addEventListener('compositionend', () => { TYPING.composing = false; TYPING.at = performance.now(); }, true);
document.addEventListener('focusout', () => { TYPING.composing = false; }, true);

/** Redraws the window once the user stops typing. */
async function calmRender() {
  while (isTyping()) await new Promise((done) => setTimeout(done, 200));
  render();
}

/** Checks whether an AI changed the files, and redraws when it did; what changed while the user types shows at the next pause. */
async function poll() {
  if (isTyping()) return;
  if (!S.project || document.hidden || $('.veil') || $('.item.passing') || DRAG || TAG_DRAG) return;
  try {
    const seq = X.actSeq || 0;
    const out = await api('open_project', { path: S.project.path });
    if (!S.project || out.state.path !== S.project.path || seq !== (X.actSeq || 0) || (isTyping() && !out.result.archived.length)) return;
    const archived = out.result.archived.length;
    if (++X.tick % 8 === 0) refreshBadges();
    if (out.state.fingerprint !== S.project.fingerprint) {
      refreshBadges();
      S.project = out.state;
      if (S.view === 'archive' || archFilter()) await loadArchive();
      if (S.view !== 'settings' && S.view !== 'ai') await calmRender();
      else renderSidebar();
    }
    if (archived) toast(t('ai_archived', { n: archived }), { type: 'info' });
  } catch { /* the folder may be unavailable for a moment */ }
}

/** Restarts the timer that looks for changes, at the interval chosen in the settings. */
function schedulePoll() {
  clearInterval(S.timer);
  S.timer = setInterval(() => background('poll', poll), Math.max(S.config.low_power ? 5000 : 500, S.config.settings.refresh_seconds * 1000));
  clearInterval(S.placesTimer);
  S.placesTimer = setInterval(() => { if (!document.hidden && !$('.veil') && !DRAG && !TAG_DRAG) background('places', refreshPlaces); }, S.config.settings.places_seconds * 1000);
}

/** Connects every mouse, keyboard, clipboard and drop event of the window. */
function bindEvents() {
  document.addEventListener('click', (e) => {
    const inMenu = e.target.closest('#menu button');
    if (inMenu) { const entry = $('#menu')._entries[Number(inMenu.dataset.i)]; if (!entry || !entry.stay) hideMenu(); if (entry && entry.fn) entry.fn(); return; }
    if (e.target.closest('#menu')) return;
    hideMenu();
    if (pickClick(e)) return;
    sessionSoon();
    if (e.target.closest('#lightbox')) { $('#lightbox').hidden = true; return; }
    const el = e.target.closest('[data-act]');
    if (!el || e.target.closest('.veil')) return;
    if (e.target.closest('textarea, input, select') && el.dataset.act.startsWith('toggle')) return;
    onAction(el, e);
  });
  // The pinned window follows the mouse as soon as a button is down, and then gets no click: the menu closes before.
  document.addEventListener('mousedown', (e) => { if (!$('#menu').hidden && !e.target.closest('#menu')) hideMenu(); }, true);
  window.addEventListener('blur', hideMenu);
  document.addEventListener('contextmenu', (e) => {
    if (e.target.closest('input, textarea')) return;
    e.preventDefault();
    const ctx = contextOf(e.target);
    if (ctx && ctx.entry) return showMenu(e.clientX, e.clientY, entryMenu(ctx));
    if (!ctx) return hideMenu();
    const cat = e.target.closest('.cat-head');
    if (cat) return showMenu(e.clientX, e.clientY, categoryMenu(cat.dataset.group));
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
      if (!text) { if ((HELD.get(heldKey(ctx.checklist)) || []).length) toast(t('held_text'), { type: 'info', id: 'hint' }); return; }
      S.drafts[key] = '';
      e.target.value = '';
      keepFresh(ctx.checklist);
      // A refused line comes back in its field.
      if (!(await addLineWithFiles(ctx.checklist, { checklist: ctx.checklist, text, section: addSec(ctx.checklist) }))) S.drafts[key] = S.drafts[key] || text;
      render();
    }
  });
  document.addEventListener('paste', (e) => {
    if (holdPaste(e)) return;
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
    await seedDetailsTag();
    render({ swap: true });
    const last = S.config.last_project;
    if (last) await openProject(last);
    await restoreSession();
    schedulePoll();
    startUpdates();
    report = { ok: true, version: S.config.version, lang: S.lang, sidebar: !!$('.brand'), main: !!$('.view') };
  } catch (e) {
    report = { ok: false, error: String(e) };
    document.body.insertAdjacentHTML('beforeend', `<pre style="position:fixed;inset:20px;z-index:99;color:#ff5d73">${esc(String(e))}</pre>`);
  }
  if (T) T.core.invoke('ui_ready', { report }).catch(() => {});
}

window.addEventListener('DOMContentLoaded', start);
