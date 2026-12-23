/* TuringCheck — order of the labels: dragged with the mouse beside the element that carries them, or in the manager */

'use strict';

Object.assign(window.I18N.en, { tag_drag: 'Drag to change the order' });
Object.assign(window.I18N.fr, { tag_drag: 'Glisser pour changer l\'ordre' });

/** What is being moved: a chip or a row of the manager, its container, and the mark of the place (`null`: nothing). */
let TAG_DRAG = null;

/** Returns the elements that can change places with the one being moved. */
function tagPeers() {
  return $$(TAG_DRAG.row ? '[data-tm]' : '.tag[data-tag]', TAG_DRAG.host).filter((x) => x.parentElement === TAG_DRAG.host);
}

/** Returns the element before which a drop would land, or `null` for the end. */
function tagPlace(peers, x, y) {
  return peers.find((el) => {
    const r = el.getBoundingClientRect();
    if (TAG_DRAG.row) return y < r.top + r.height / 2;
    return y < r.top || (y < r.bottom && x < r.left + r.width / 2);
  }) || null;
}

document.addEventListener('dragstart', (e) => {
  TAG_DRAG = null;
  const from = e.target.closest ? e.target.closest('.tm-grip, .tag[data-tag]') : null;
  if (!from) return;
  // The line, the section or the checklist around the label stays in place.
  e.stopImmediatePropagation();
  const row = from.matches('.tm-grip');
  const el = row ? from.closest('[data-tm]') : from;
  const target = row ? null : tagTarget(el);
  if (!row && !target) { e.preventDefault(); return; }
  TAG_DRAG = { el, row, target, host: el.parentElement };
  el.classList.add('dragging');
  if (row) e.dataTransfer.setDragImage(el, 10, 10);
  e.dataTransfer.effectAllowed = 'move';
  // A type of its own: a text field never receives it.
  e.dataTransfer.setData('application/x-turingcheck-tag', '1');
}, true);

document.addEventListener('dragover', (e) => {
  if (!TAG_DRAG) return;
  e.stopImmediatePropagation();
  clearDrop();
  if (!TAG_DRAG.host.contains(e.target)) return;
  e.preventDefault();
  e.dataTransfer.dropEffect = 'move';
  const peers = tagPeers(), next = tagPlace(peers, e.clientX, e.clientY);
  (next || peers[peers.length - 1]).classList.add(next ? 'drop-before' : 'drop-after');
}, true);

document.addEventListener('drop', async (e) => {
  if (!TAG_DRAG) return;
  e.preventDefault();
  e.stopImmediatePropagation();
  const { el, row, target, host } = TAG_DRAG;
  const peers = tagPeers(), next = tagPlace(peers, e.clientX, e.clientY);
  TAG_DRAG = null;
  clearDrop();
  el.classList.remove('dragging');
  if (!host.contains(e.target) || next === el) return;
  const order = peers.filter((x) => x !== el);
  order.splice(next ? order.indexOf(next) : order.length, 0, el);
  if (order.every((x, i) => x === peers[i])) return;
  if (row) {
    const list = S.config.settings.tag_catalog;
    await saveCatalog(order.map((x) => ({ ...list[Number(x.dataset.tm)] })));
  } else await changeTags(target, { tags: order.map((x) => x.dataset.tag) });
}, true);

document.addEventListener('dragend', () => { TAG_DRAG = null; }, true);

// A project of the left column is not a real button, so that its labels can be dragged: the keyboard opens it all the same.
document.addEventListener('keydown', (e) => {
  if ((e.key !== 'Enter' && e.key !== ' ') || !e.target.matches || !e.target.matches('.proj[role="button"]')) return;
  e.preventDefault();
  e.target.click();
});
