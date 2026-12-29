/* TuringCheck — each screen keeps its place */

'use strict';

/* ---------- Each screen keeps its place ---------- */

/** Scroll position of each screen of each project, and the screen that is fully drawn now. */
const PLACE = { top: {}, shown: null };

/** Returns the name under which the place of the current screen is kept. */
function placeKey() {
  return `${S.project ? S.project.path : ''}|${S.view}`;
}

const drawBefore = render;
render = function (options) {
  const typed = document.activeElement && document.activeElement.matches('[data-j-search]') ? [document.activeElement.selectionStart, document.activeElement.selectionEnd] : null;
  const old = $('#main .view');
  if (old && PLACE.shown) PLACE.top[PLACE.shown] = old.scrollTop;
  const came = PLACE.shown;
  PLACE.shown = null;
  DRAWING = true;
  try { drawBefore(options); dressEdit(); } finally { DRAWING = false; }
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
    dressLayout();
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
      focusJournalSearch(typed);
      loadJournal().then(() => render());
      settlePlace(came);
      return;
    }
    if (view) view.innerHTML = viewJournal();
    focusJournalSearch(typed);
    dressEdit();
    if (typeof movePill === 'function') movePill();
  }
  dressDrag();
  dressLayout();
  dressSelection();
  settlePlace(came);
};

/** Gives the keyboard back to the search field of the journal, which is drawn after the rest of the screen. */
function focusJournalSearch(caret) {
  const field = caret && $('[data-j-search]');
  if (field) { field.focus({ preventScroll: true }); field.setSelectionRange(caret[0], caret[1]); }
}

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
