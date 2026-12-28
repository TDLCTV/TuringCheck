/* TuringCheck — quick test mode */

'use strict';

/* ---------- Quick test mode (also the content of the pinned window) ---------- */

/** Returns the lines waiting for the user, in display order; the line being annotated stays in the list. */
function quickQueue() {
  const out = [];
  for (const { c } of groupedLists(S.project.checklists)) {
    for (const item of c.items) {
      const waits = (item.status === 'todo' && !doubleKind(c.mode)) || (item.status === 'review' && !item.human_ok);
      if (waits || item.id === X.quick.pin) out.push({ c, item });
    }
  }
  return out;
}

/** Returns the line shown in quick mode, keeping the same line when the list changes around it. */
function quickCurrent() {
  const queue = quickQueue();
  if (!queue.length) return { queue, cur: null };
  let i = queue.findIndex((q) => q.item.id === X.quick.id);
  if (i < 0) i = Math.min(X.quick.i, queue.length - 1);
  X.quick.i = i;
  X.quick.id = queue[i].item.id;
  return { queue, cur: queue[i] };
}

/** Returns the line the keyboard and capture actions apply to. */
function currentLine() {
  if (S.view === 'quick') {
    const { cur } = quickCurrent();
    return cur ? { checklist: cur.c.id, item: cur.item.id, note: '' } : null;
  }
  return S.active ? { ...S.active, note: '' } : null;
}

/** Returns the HTML of the quick test screen: one line at a time, with its keys. */
function viewQuick() {
  const { queue, cur } = quickCurrent();
  const key = (k, label, act, cls = '') => `<button class="qk ${cls}" data-act="quick" data-q="${act}"><kbd>${k}</kbd>${esc(kindText(c.mode, label))}</button>`;
  const exit = `<button class="btn small ghost" data-act="quick" data-q="exit">${ICON.x}${esc(t('quick_exit'))}</button>`;
  if (!cur) return `<div class="quick"><div class="empty"><div class="orb">${ICON.check}</div><h2>${esc(t('quick_done_t'))}</h2><p>${esc(t('quick_done_d'))}</p>${exit}</div></div>`;
  const { c, item } = cur;
  const lastAi = [...item.notes].reverse().find((n) => n.author === 'ai');
  const mine = item.notes.filter((n) => n.author !== 'ai');
  const pend = pendingNote(c.id, item.id);
  // The card only enters for another line, not when the same line is drawn again.
  const fresh = X.quick.drawn !== item.id;
  X.quick.drawn = item.id;
  const pinned = item.id === X.quick.pin && !pend, asking = pinned && X.quick.ask;
  const noting = X.quick.note || item.id === X.quick.pin || !!pend;
  return `<div class="quick"><div class="quick-top"><span class="badge">${esc(t('quick_of', { i: X.quick.i + 1, n: queue.length }))}</span><span class="from">${esc(c.title)}</span>${originHtml(c)}<span class="spacer"></span>${exit}</div>
    <div class="card quick-card ${fresh ? 'fresh' : ''} s-${item.status}" data-cl="${esc(c.id)}" data-item="${esc(item.id)}">
      <div class="item-sub">${item.status === 'review' ? `<span class="badge warn">${esc(t('to_confirm'))}</span>` : ''}${item.status === 'failed' ? `<span class="badge bad">${esc(t('waiting_ai'))}</span>` : ''}${metaHtml(item)}${tagAddHtml()}</div>
      <h2>${rich(item.text)}</h2>
      ${item.steps || item.expected ? `<div class="kv">${item.steps ? `<div><div class="label">${esc(t('steps'))}</div><div class="pre">${esc(item.steps)}</div></div>` : ''}${item.expected ? `<div><div class="label">${esc(t('expected'))}</div><div class="pre">${esc(item.expected)}</div></div>` : ''}</div>` : ''}
      ${lastAi ? `<div><div class="label">${esc(t('last_ai'))}</div>${noteHtml(lastAi, true)}</div>` : ''}
      ${noting ? `${mine.length ? `<div class="notes">${mine.map((n) => noteHtml(n, false, pend && pend.id === n.id)).join('')}</div>` : ''}${item.status === 'failed' ? severityHtml(item) : ''}
        <div class="composer"><textarea class="field" rows="2" data-draft="note:${esc(item.id)}" data-enter="add-note" placeholder="${esc(t('note_placeholder'))}"></textarea>
        <div class="row"><button class="btn small primary" data-act="add-note">${ICON.note}${esc(t('add_note'))}</button><button class="btn small" data-act="paste">${ICON.paste}${esc(t('paste_file'))}</button>
        ${pinned && !asking ? `<button class="btn small" data-act="quick" data-q="nonote">${ICON.check}${esc(t('nn_btn'))}</button>` : ''}${pend ? citeHtml(item.id, pend) : ''}</div>
        ${asking ? `<div class="row nn-ask" role="alert"><b>${esc(t('nn_ask'))}</b><button class="btn small danger solid" data-act="quick" data-q="nonote-yes">${esc(t('nn_yes'))}</button><button class="btn small" data-act="quick" data-q="nonote-never">${esc(t('nn_never'))}</button><button class="btn small ghost" data-act="quick" data-q="nonote-no">${esc(t('cancel'))}</button></div>` : ''}</div>` : (mine.length ? `<span class="chip">${ICON.note}${mine.length}</span>` : '')}
    </div>
    <div class="quick-keys">${key('V', item.status === 'review' ? 'confirm' : answerKind(c.mode) ? 'idea_yes' : 'k_validate', 'validate', 'ok')}${key('P', doubleKind(c.mode) ? 'rework' : answerKind(c.mode) ? 'idea_no' : 'k_fail', 'fail', 'bad')}${key('S', 'k_skip', 'skip')}${key('B', 'k_back', 'back')}${key('I', 'k_ignore', 'ignore')}${key('N', 'k_note', 'note')}${T ? key('C', 'k_capture', 'capture') : ''}</div></div>`;
}

/** Puts the cursor in the note field of the quick screen. */
function focusQuickNote() {
  setTimeout(() => { const f = $('.quick-card textarea'); if (f) f.focus(); }, 60);
}

/** Gives the keyboard back to the program the user came from, after a note or a capture started by a global shortcut. */
function giveFocusBack() {
  if (X.returnFocus && T) T.core.invoke('restore_focus').catch(() => {});
  X.returnFocus = false;
}

/** Closes the note of the quick screen and moves on. */
function quickAfterNote() {
  X.quick.note = false;
  X.quick.ask = false;
  X.quick.pin = '';
  render();
  giveFocusBack();
}

/** Leaves a line marked as a problem without a note: asks first, in the card itself, unless the user turned the question off. */
async function quickNoNote(name, ctx) {
  // Something is written after all: it becomes the note.
  if ((S.drafts[`note:${ctx.item}`] || '').trim()) return addNote(ctx);
  if (name === 'nonote' && S.config.settings.confirm_no_note && !X.quick.ask) { X.quick.ask = true; return render(); }
  if (name === 'nonote-no') { X.quick.ask = false; render(); return focusQuickNote(); }
  if (name === 'nonote-never') await quietSettings({ confirm_no_note: false });
  return quickAfterNote();
}

/** Runs one action of the quick screen; `silent` is true for a global shortcut pressed from another program. */
async function quickDo(name, silent = false) {
  if (name === 'exit') {
    if (X.overlay && T) return T.core.invoke('toggle_overlay');
    X.quick.note = false; X.quick.pin = '';
    return showView('tests');
  }
  const { queue, cur } = quickCurrent();
  if (!cur) return;
  const ctx = { checklist: cur.c.id, item: cur.item.id, note: '', el: null };
  if (name.startsWith('nonote')) return quickNoNote(name, ctx);
  X.quick.ask = false;
  const step = (d) => { X.quick.note = false; X.quick.pin = ''; X.quick.i = (X.quick.i + d + queue.length) % queue.length; X.quick.id = queue[X.quick.i].item.id; render(); };
  if (name === 'skip') return step(1);
  if (name === 'back') return step(-1);
  if (name === 'validate') { X.quick.note = false; X.quick.pin = ''; const card = $('.quick-card'); if (card) card.classList.add('done'); await sleep(S.config.settings.animations ? 220 : 0); return passItem(ctx); }
  if (name === 'ignore') { X.quick.pin = ''; return ignoreItem(ctx); }
  if (name === 'capture') return startCapture(silent);
  if (name === 'fail' && isIdeas(ctx.checklist)) { X.quick.pin = ''; return failItem(ctx); }
  if (name === 'fail') {
    await flushNote(ctx);
    if (!(await act('set_status', { checklist: ctx.checklist, item: ctx.item, status: 'failed' }))) return;
    if (silent) return render();
    X.quick.pin = ctx.item;
    name = 'note';
  }
  if (name === 'note') { X.quick.note = true; render(); focusQuickNote(); }
}

/** Handles the keys of the quick screen and of the annotation tools; returns true when the key was used. */
function extraKey(e) {
  if (X.editor) return X.editor.key(e);
  if (e.key === 'Escape' && !$('#menu').hidden) { hideMenu(); return true; }
  if (hoverKey(e)) return true;
  if ($('.veil') || S.view !== 'quick' || e.ctrlKey || e.altKey || e.metaKey) return false;
  const typing = e.target.closest && e.target.closest('input, textarea, select');
  if (typing) {
    if (e.key === 'Escape') { e.target.blur(); X.quick.note = false; if (!X.quick.pin) render(); giveFocusBack(); return true; }
    return false;
  }
  const map = { v: 'validate', p: 'fail', s: 'skip', arrowright: 'skip', b: 'back', arrowleft: 'back', i: 'ignore', n: 'note', c: 'capture', escape: 'exit' };
  const k = e.key.toLowerCase();
  const { cur } = quickCurrent();
  if (cur && cur.item.status === 'failed' && ['1', '2', '3'].includes(k)) {
    act('set_severity', { checklist: cur.c.id, item: cur.item.id, severity: ['blocking', 'annoying', 'cosmetic'][k - 1] }).then(() => render());
    return true;
  }
  if (!map[k] || (map[k] === 'capture' && !T)) return false;
  e.preventDefault();
  quickDo(map[k]);
  return true;
}

/** Reacts to a global shortcut sent by the window (pressed while another program is in front). */
function onShortcut(name) {
  if (name === 'capture') return startCapture(true);
  if (S.view !== 'quick' || !S.project) return;
  if (name === 'note') X.returnFocus = true;
  quickDo(name, name !== 'note');
}
