/* TuringCheck — choosing several elements by drawing a box with the mouse from an empty place, as on the Windows desktop */

'use strict';

/** Distance, in pixels, under which a press is a click and not a box. */
const BOX_MIN = 5;

/** Height, in pixels, of the zones at the top and the bottom of the list that make it scroll while a box is drawn. */
const BOX_EDGE = 50;

/** The box being drawn, or `null`. */
let BOX = null;

/** Returns the kinds a box can choose from where it starts, the preferred one first; none when the place is not empty. */
function boxKinds(target) {
  if (X.overlay || X.pick || X.editor || !S.project && !target.closest('#sidebar')) return [];
  if (target.closest('button, a, input, textarea, select, label, [draggable="true"], [data-act], .item, .entry, .jr, .proj, .toolbar, .topbar, .alert, .grip, .note, .att, #menu, .veil, #selbar, #toasts')) return [];
  if (target.closest('#sidebar')) return ['proj'];
  if (!target.closest('#main .view')) return [];
  return { tests: ['item', 'list'], archive: ['entry'], journal: ['jr'] }[S.view] || [];
}

/** Returns the element that scrolls around the box: it is looked for again each time, as a redraw replaces it. */
function boxScroller(side) {
  if (!side) return $('#main .view');
  for (let el = $('#sidebar .proj[data-path]'); el && el.id !== 'app'; el = el.parentElement) {
    if (/auto|scroll/.test(getComputedStyle(el).overflowY)) return el;
  }
  return $('#sidebar');
}

/** Returns how many pixels of the screen an element has scrolled, whatever the size of the interface. */
function boxScrolled(el) {
  return el.scrollTop * (el.offsetHeight ? el.getBoundingClientRect().height / el.offsetHeight : 1);
}

/** Returns the keys of the elements of a kind that the box touches. */
function boxHits(kind, box) {
  const { key } = SEL_KINDS[kind];
  return selAll(kind).filter((el) => {
    // The lines of a folded checklist keep a size although they are hidden.
    if (kind === 'item' && el.closest('section.cl.closed')) return false;
    const r = el.getBoundingClientRect();
    return r.height > 0 && r.left < box.right && r.right > box.left && r.top < box.bottom && r.bottom > box.top;
  }).map(key);
}

/** Draws the box at the place of the mouse, and selects what it touches. */
function boxUpdate() {
  const view = boxScroller(BOX.side);
  if (!view) return;
  // The starting corner follows the page when it scrolls.
  const y0 = BOX.y0 - (boxScrolled(view) - BOX.scroll);
  const box = { left: Math.min(BOX.x0, BOX.x), right: Math.max(BOX.x0, BOX.x), top: Math.min(y0, BOX.y), bottom: Math.max(y0, BOX.y) };
  const area = view.getBoundingClientRect();
  const top = Math.max(box.top, area.top), bottom = Math.min(box.bottom, area.bottom);
  const left = Math.max(box.left, area.left), right = Math.min(box.right, area.right);
  Object.assign(BOX.el.style, { left: `${left}px`, top: `${top}px`, width: `${Math.max(0, right - left)}px`, height: `${Math.max(0, bottom - top)}px` });
  let kind = BOX.kinds[0], hits = boxHits(kind, box);
  // Folded checklists have no line to choose: the checklists themselves are chosen.
  if (!hits.length && BOX.kinds[1]) {
    const lists = boxHits(BOX.kinds[1], box).filter((id) => S.closed.has(id));
    if (lists.length) { kind = BOX.kinds[1]; hits = lists; }
  }
  if (!hits.length && BOX.base.keys.length) kind = BOX.base.kind;
  const keys = new Set([...(BOX.base.kind === kind ? BOX.base.keys : []), ...hits]);
  const mark = `${kind}|${[...keys].join('|')}`;
  if (mark === BOX.mark) return;
  BOX.mark = mark;
  SEL.kind = keys.size ? kind : ''; SEL.keys = keys; SEL.on = keys.size > 0; SEL.last = hits[hits.length - 1] || '';
  dressSelection();
}

/** Scrolls the list while the mouse stays near its top or its bottom, or beyond. */
function boxScroll() {
  if (!BOX || !BOX.el) return;
  const view = boxScroller(BOX.side);
  if (view) {
    const r = view.getBoundingClientRect();
    const over = BOX.y < r.top + BOX_EDGE ? BOX.y - r.top - BOX_EDGE : BOX.y > r.bottom - BOX_EDGE ? BOX.y - r.bottom + BOX_EDGE : 0;
    const before = view.scrollTop;
    if (over) view.scrollTop += Math.max(-24, Math.min(24, over / 3));
    if (view.scrollTop !== before) boxUpdate();
  }
  BOX.frame = requestAnimationFrame(boxScroll);
}

/** Ends the box; `cancel` gives back the selection there was before it. */
function boxEnd(cancel) {
  if (!BOX) return;
  const { el, frame } = BOX, base = BOX.before || BOX.base;
  BOX = null;
  if (!el) return;
  cancelAnimationFrame(frame);
  el.remove();
  document.body.classList.remove('boxing');
  if (cancel) { SEL.kind = base.kind; SEL.keys = new Set(base.keys); SEL.on = base.on; SEL.last = ''; dressSelection(); }
}

document.addEventListener('pointerdown', (e) => {
  boxEnd(true);
  if (e.button !== 0 || e.pointerType === 'touch' || !e.target.closest) return;
  const kinds = boxKinds(e.target);
  if (!kinds.length) return;
  const side = kinds[0] === 'proj', view = boxScroller(side);
  if (!view) return;
  // A press on the scroll bar moves the page.
  const r = view.getBoundingClientRect(), scale = view.offsetWidth ? r.width / view.offsetWidth : 1;
  if (view.scrollHeight > view.clientHeight && e.clientX >= r.left + (view.clientLeft + view.clientWidth) * scale && e.clientX <= r.right) return;
  const keep = e.ctrlKey || e.metaKey || e.shiftKey;
  BOX = { side, kinds, keep, x0: e.clientX, y0: e.clientY, x: e.clientX, y: e.clientY, scroll: boxScrolled(view), el: null, frame: 0, mark: '', base: { on: SEL.on, kind: SEL.kind, keys: [...SEL.keys] } };
});

document.addEventListener('mousedown', (e) => {
  // The box would otherwise select the text it crosses; the field being written still loses the cursor, as for any click.
  if (!BOX || e.button !== 0) return;
  e.preventDefault();
  if (document.activeElement && document.activeElement !== document.body) document.activeElement.blur();
});

document.addEventListener('pointermove', (e) => {
  if (!BOX) return;
  // The button was released outside of the window.
  if (!(e.buttons & 1)) { boxEnd(false); return; }
  BOX.x = e.clientX; BOX.y = e.clientY;
  if (!BOX.el) {
    if (Math.hypot(BOX.x - BOX.x0, BOX.y - BOX.y0) < BOX_MIN) return;
    BOX.before = BOX.base;
    if (!BOX.keep) BOX.base = { ...BOX.base, keys: [] };
    BOX.el = document.body.appendChild(Object.assign(document.createElement('div'), { id: 'selbox' }));
    document.body.classList.add('boxing');
    hideMenu();
    BOX.frame = requestAnimationFrame(boxScroll);
  }
  boxUpdate();
});

document.addEventListener('pointerup', (e) => {
  if (!BOX || e.button !== 0) return;
  const click = !BOX.el && !BOX.keep;
  boxEnd(false);
  // A simple click on an empty place forgets the selection, as on the desktop.
  if (click && SEL.keys.size) selStop();
});

document.addEventListener('pointercancel', () => boxEnd(true));

document.addEventListener('keydown', (e) => {
  if (e.key !== 'Escape' || !BOX || !BOX.el) return;
  e.preventDefault();
  e.stopImmediatePropagation();
  boxEnd(true);
}, true);
