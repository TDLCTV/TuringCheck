/* TuringCheck — moving with the mouse */

'use strict';

/* ---------- Moving with the mouse ---------- */

/** What is being dragged: a line (`item`), a section (`sec`) or a checklist (`list`). */
let DRAG = null;

/** Makes the lines and the checklist titles of the Tests screen draggable. */
function dressDrag() {
  if (S.view !== 'tests') return;
  $$('#main .item:not(.arch) > .item-row').forEach((row) => { row.draggable = !$('.note-edit', row); });
  $$('#main .sec[data-sec] > .sec-head').forEach((head) => { head.draggable = true; head.title = t('dnd_hint'); });
  $$('#main section.cl[data-cl] > .cl-head').forEach((head) => { head.draggable = !$('.note-edit', head); head.title = t('dnd_hint'); });
}

/** Removes the marks that show where the dragged thing would land. */
function clearDrop() {
  $$('.drop-before, .drop-after, .drop-in, .drop-text').forEach((x) => x.classList.remove('drop-before', 'drop-after', 'drop-in', 'drop-text'));
}

/** Returns the text field under the mouse when lines are being dragged over it: they become mentions there. */
function mentionField(target) {
  return DRAG && DRAG.kind === 'item' && target.closest ? target.closest('textarea, input[data-draft]:not([data-draft="search"])') : null;
}

/** Writes the mentions of some lines in a text field, at the caret. */
function insertMentions(field, ids) {
  const from = field.selectionStart, to = field.selectionEnd;
  const before = from > 0 && !/\s/.test(field.value[from - 1]) ? ' ' : '';
  field.setRangeText(`${before}${ids.map((id) => `#${id}`).join(' ')} `, from, to, 'end');
  field.focus();
  field.dispatchEvent(new Event('input', { bubbles: true }));
}

document.addEventListener('dragover', (e) => {
  const field = mentionField(e.target);
  if (!field) { $$('.drop-text').forEach((x) => x.classList.remove('drop-text')); return; }
  e.preventDefault();
  e.dataTransfer.dropEffect = 'copy';
  if (!field.classList.contains('drop-text')) { clearDrop(); field.classList.add('drop-text'); }
});

document.addEventListener('drop', (e) => {
  const field = mentionField(e.target);
  if (!field) return;
  e.preventDefault();
  e.stopImmediatePropagation();
  const ids = DRAG.group ? DRAG.group.map((x) => x.item) : [DRAG.id];
  DRAG = null;
  clearDrop();
  insertMentions(field, ids);
}, true);

/** Returns where a drop would land for the thing being dragged: the element to mark and what it means. */
function dropTarget(target) {
  if (!DRAG || mentionField(target)) return null;
  const cat = DRAG.kind === 'list' && target.closest('.cat-head');
  if (cat) return { el: cat, mark: 'drop-in', category: cat.dataset.group, before: '' };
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
  if (row) { const it = row.closest('.item'); DRAG = { kind: 'item', id: it.dataset.item, list: it.closest('section.cl').dataset.cl }; DRAG.group = draggedGroup(it.dataset.item); (DRAG.group ? $$('#main .item.sel') : [it]).forEach((x) => x.classList.add('dragging')); }
  else if (sec) { const el = sec.closest('.sec'); DRAG = { kind: 'sec', id: el.dataset.sec, list: el.closest('section.cl').dataset.cl }; el.classList.add('dragging'); }
  else if (head) { const s = head.closest('section.cl'); DRAG = { kind: 'list', id: s.dataset.cl }; s.classList.add('dragging'); }
  else return;
  e.dataTransfer.effectAllowed = 'copyMove';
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
    if (where.category !== undefined) { if (where.category !== catOf({ id: drag.id })) await setCategory([drag.id], where.category); return; }
    const ids = $$('#main section.cl[data-cl]').map((s) => s.dataset.cl).filter((id) => id !== drag.id);
    ids.splice(where.before ? ids.indexOf(where.before) : ids.length, 0, drag.id);
    // Dropped among the checklists of another category: it joins them.
    const from = catOf({ id: drag.id }), to = catOf({ id: where.list });
    if (await act('reorder_checklists', from === to ? { ids } : { ids, checklist: drag.id, category: to || 'none' })) render();
    return;
  }
  if (drag.kind === 'sec') {
    if (await act('move_section', { checklist: drag.list, section: drag.id, to: where.list, before: where.before })) render();
    return;
  }
  const args = { checklist: drag.list, item: drag.id, to: where.list, before: where.before || '' };
  if (where.section !== undefined) args.section = where.section;
  if (drag.group) { await dropGroup(drag.group, where); return; }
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
  const hold = heldBoxOf(document.elementFromPoint(e.clientX, e.clientY));
  if (hold && S.project) { holdFiles(hold.dataset.held, [...e.dataTransfer.files]); return; }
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
