/* TuringCheck — flicker test, for the test server only (never loaded by the program).
   An interface that is updated must change in place: no entrance animation played again, no part removed and drawn again.
   In the console of the page of the test server:
     document.head.append(Object.assign(document.createElement('script'), { src: '/flicker-test.js' }))
     await flickerTest('.upd-veil', async (i) => { ...change the data, let the interface update itself... })
     await flickerScreens()
     await flickerWindows()
   Every result must have `ok: true`. */

'use strict';

/** Waits some milliseconds. */
const flickerWait = (ms) => new Promise((done) => setTimeout(done, ms));

/**
 * Updates an interface several times and reports what would flicker.
 * `root` is the selector of the interface, `update(i)` makes one update, `replaced: false` accepts new elements without
 * animation (a full redraw of a screen, invisible when nothing is animated), `still: true` also refuses any movement
 * (a transition), for an update that changes nothing.
 */
async function flickerTest(root, update, { times = 5, gap = 120, replaced = true, still = false } = {}) {
  // Let the first entrance end: only what the updates start again counts.
  await flickerWait(900);
  const box = document.querySelector(root);
  if (!box) return { ok: false, error: `${root} is not on the page` };
  const animated = new Map(), removed = new Map(), moved = new Map();
  const add = (map, el, more = '') => {
    if (!el || el.nodeType !== 1) return;
    const name = `${el.tagName.toLowerCase()}${el.className && el.className.baseVal === undefined ? `.${String(el.className).trim().split(/\s+/).join('.')}` : ''}${more}`;
    map.set(name, (map.get(name) || 0) + 1);
  };
  const inside = (el) => el.closest && el.closest(root);
  const onStart = (e) => { if (inside(e.target)) add(animated, e.target, `${e.pseudoElement} ${e.animationName}`); };
  const watcher = new MutationObserver((list) => list.forEach((m) => m.removedNodes.forEach((n) => add(removed, n))));
  // The switch of the left column really changes when the column is hidden: it may move.
  const real = (el) => { const row = el.closest('.set'); return !!row && !!row.querySelector('[data-set="sidebar_hidden"]'); };
  const onMove = (e) => { if (inside(e.target) && !real(e.target)) add(moved, e.target, `${e.pseudoElement} ${e.propertyName}`); };
  document.addEventListener('animationstart', onStart, true);
  document.addEventListener('transitionrun', onMove, true);
  watcher.observe(box, { childList: true, subtree: true });
  for (let i = 0; i < times; i++) { await update(i); await flickerWait(gap); }
  document.removeEventListener('animationstart', onStart, true);
  document.removeEventListener('transitionrun', onMove, true);
  watcher.disconnect();
  const kept = document.querySelector(root) === box;
  const ok = !animated.size && (!still || !moved.size) && (!replaced || (!removed.size && kept));
  return { ok, animated: Object.fromEntries(animated), moved: Object.fromEntries(moved), removed: replaced ? Object.fromEntries(removed) : undefined, kept };
}

/** Redraws each screen with nothing changed, then hides and shows the left column: nothing may move, nor the screen be drawn again. */
async function flickerScreens() {
  const out = {};
  for (const view of ['tests', 'quick', 'now', 'archive', 'ai', 'journal', 'settings', 'help']) {
    await showView(view);
    const draw = await flickerTest('body', () => render(), { replaced: false, times: 3, still: true });
    const side = await flickerTest('body', () => document.querySelector('.side-btn').click(), { replaced: false, times: 4, gap: 250, still: true });
    const screen = document.querySelector('#main .view');
    document.querySelector('.side-btn').click(); await flickerWait(250);
    document.querySelector('.side-btn').click(); await flickerWait(250);
    const same = document.querySelector('#main .view') === screen;
    out[view] = { ok: draw.ok && side.ok && same, ...(draw.ok ? {} : { draw }), ...(side.ok ? {} : { side }), ...(same ? {} : { redrawn: true }) };
  }
  return out;
}

/** Opens each floating part, then redraws the window behind it: the part must stay as it is. Needs an open project with a line. */
async function flickerWindows() {
  const out = {}, behind = async () => { render(); await refreshBadges(); };
  await showView('tests');
  modal({ title: 'Flicker', fields: [{ key: 'a', label: 'A', value: '' }], ok: 'OK' });
  out.modal = await flickerTest('.veil', behind, { still: true });
  document.querySelectorAll('#modal-root .veil').forEach((el) => el.remove());
  showMenu(200, 200, [{ label: 'A', fn() {} }]);
  out.menu = await flickerTest('#menu', () => fillMenu([{ label: 'B', fn() {} }]), { replaced: false, still: true });
  hideMenu();
  await showView('ai');
  compareInboxes();
  out.lists = await flickerTest('.ib-modal', behind, { still: true });
  document.querySelectorAll('#modal-root .veil').forEach((el) => el.remove());
  editInbox();
  await flickerWait(700);
  out.custom = await flickerTest('.ibc-modal', () => document.querySelector('.ibc-modal [data-part="steps"]').click(), { times: 4 });
  document.querySelectorAll('#modal-root .veil').forEach((el) => el.remove());
  await showView('tests');
  toast('Flicker', { type: 'info', id: 'flicker' });
  out.toast = await flickerTest('#toasts', behind, { times: 3, still: true });
  document.querySelector('[data-act="sel-mode"]').click();
  out.selection = await flickerTest('#selbar', behind, { replaced: false, still: true });
  document.querySelector('[data-act="sel-mode"]').click();
  return out;
}
