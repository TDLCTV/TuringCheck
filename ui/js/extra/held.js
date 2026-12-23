/* TuringCheck — files pasted or dropped while a new line is being written: they are kept here, then join its first note */

'use strict';

/** Files waiting for their line, by project and place (`<project>|<checklist>` or `<project>|dialog`). */
const HELD = new Map();

/** Returns the key of a place that holds files, in the open project. */
function heldKey(place) {
  return `${S.project ? S.project.path : ''}|${place}`;
}

/** Returns the small cards of the files that wait in a place. */
function heldHtml(place) {
  return (HELD.get(heldKey(place)) || []).map((f, i) => `<span class="chip held-file" title="${esc(f.name)}">${f.data.startsWith('data:image/') ? `<img src="${esc(f.data)}" alt="">` : ICON.paste}<span>${esc(f.name)}</span><button type="button" class="held-x" data-held-x="${i}" title="${esc(t('held_remove'))}">${ICON.x}</button></span>`).join('');
}

/** Returns the box that shows the waiting files of a place. */
function heldBox(place) {
  return `<div class="held" data-held="${esc(place)}">${heldHtml(place)}</div>`;
}

/** Draws the waiting files of a place again, without touching the field beside them. */
function drawHeld(place) {
  $$('[data-held]').filter((box) => box.dataset.held === place).forEach((box) => { box.innerHTML = heldHtml(place); });
}

/** Returns the box of waiting files that belongs to the field around an element, if there is one. */
function heldBoxOf(target) {
  const zone = target && target.closest && target.closest('.add-line, .modal');
  return zone ? $('[data-held]', zone) : null;
}

/** Reads a file as a data address; an unreadable file gives an empty text. */
function readFile(file) {
  return new Promise((done) => {
    const r = new FileReader();
    r.onload = () => done(String(r.result));
    r.onerror = () => done('');
    r.readAsDataURL(file);
  });
}

/** Keeps files for the line being written. */
async function holdFiles(place, files) {
  const key = heldKey(place), limit = S.config.settings.max_attachment_mb * 1048576;
  for (const file of files) {
    if (file.size > limit) { toast(t('err_too_large'), { type: 'bad' }); continue; }
    const data = await readFile(file);
    if (!data) { toast(t('held_unreadable', { name: file.name }), { type: 'bad' }); continue; }
    // A pasted capture is always called "image.png": the hour tells them apart.
    const stamp = new Date().toTimeString().slice(0, 8).replace(/:/g, '');
    const name = /^image\.png$/i.test(file.name) ? `screenshot-${stamp}.png` : file.name;
    HELD.set(key, [...(HELD.get(key) || []), { name, data }]);
  }
  drawHeld(place);
}

/** Keeps the files of a paste made in the field of a new line; returns true when the paste was used. */
function holdPaste(e) {
  const box = heldBoxOf(e.target), clip = e.clipboardData;
  // A copied text (a table also carries its picture) is pasted as text.
  if (!box || !clip || !clip.files.length || clip.getData('text/plain')) return false;
  e.preventDefault();
  holdFiles(box.dataset.held, [...clip.files]);
  return true;
}

/** Adds a line, then puts the waiting files of a place in its first note. Returns null when the line was not added. */
async function addLineWithFiles(place, args) {
  const key = heldKey(place), files = HELD.get(key) || [];
  HELD.delete(key);
  const out = await act('add_item', args);
  if (!out) {
    if (files.length) HELD.set(key, files);
    return null;
  }
  let note = '';
  for (const file of files) {
    const added = await act('attach_data', { checklist: args.checklist, item: out.result, note, name: file.name, data: file.data });
    if (added) note = added.result.id;
  }
  return out;
}

document.addEventListener('click', (e) => {
  const cross = e.target.closest && e.target.closest('[data-held-x]');
  if (!cross) return;
  e.preventDefault();
  const place = cross.closest('[data-held]').dataset.held;
  HELD.set(heldKey(place), (HELD.get(heldKey(place)) || []).filter((f, i) => i !== Number(cross.dataset.heldX)));
  drawHeld(place);
});
