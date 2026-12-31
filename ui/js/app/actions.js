/* TuringCheck — actions on lines, notes and projects */

'use strict';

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
  return { filter: S.filter, search: S.search, origin: S.origin || '', tag: S.tag || '', archTab: X.archTab, journal: J.filter, closed: [...S.closed], closedSecs: [...S.closedSecs], lines: Object.fromEntries(Object.entries(S.drafts).filter(([k, v]) => k.startsWith('line:') && v)) };
}

/** Puts a project on the screen in place of the previous one, which keeps its filters, its folded parts and what was read of it. */
function switchProject(state, archive) {
  if (!S.project || S.project.path !== state.path) {
    // Each project keeps its own filters, search, folded parts and lines being typed: two projects can have checklists of the same name.
    if (S.project) {
      X.projView[S.project.path] = projectView();
      X.known.set(S.project.path.toLowerCase(), { state: S.project, archive: S.archive });
    }
    const kept = X.projView[state.path] || {};
    S.files.clear(); S.open.clear(); S.seen.clear(); S.active = null; S.counts = {};
    S.archive = archive || []; X.archAsked.clear();
    S.closed = new Set(kept.closed || []); S.closedSecs = new Set(kept.closedSecs || []);
    Object.keys(S.drafts).filter((k) => k.startsWith('line:')).forEach((k) => delete S.drafts[k]);
    Object.assign(S.drafts, kept.lines || {});
    S.search = typeof kept.search === 'string' ? kept.search : '';
    S.filter = validFilter(kept.filter);
    S.origin = typeof kept.origin === 'string' ? kept.origin : '';
    S.tag = typeof kept.tag === 'string' ? kept.tag : '';
    X.archTab = ARCH_TABS.includes(kept.archTab) ? kept.archTab : 'all';
    J.filter = J_FILTERS.includes(kept.journal) ? kept.journal : 'all'; J.search = '';
  }
  S.project = state;
  // The session names the project on the screen: written now, it never lags behind the one that reopens.
  sessionSoon();
  S.view = X.overlay ? 'quick' : 'tests';
  S.ai = null;
}

/** Reads the projects and the workspaces of the left column again, without holding the screen; the settings being changed are left alone. */
async function refreshPlaces() {
  const folds = X.foldSeq || 0;
  const next = await api('refresh_places').catch(() => null);
  if (!next || folds !== (X.foldSeq || 0)) return;
  const places = (c) => JSON.stringify([c.projects, c.workspaces]);
  const changed = places(next) !== places(S.config);
  Object.assign(S.config, { projects: next.projects, workspaces: next.workspaces, last_project: next.last_project });
  if (changed) renderSidebar();
  // The project on the screen was renamed: it is followed to its new folder.
  const move = S.project && next.moved.find(([from]) => from.toLowerCase() === S.project.path.toLowerCase());
  if (move) await openProject(move[1]);
}

/**
 * Opens a project: its files are created if needed, then its checklists are shown. A project already seen is shown at once
 * as it was, then drawn again only if its files changed in the meantime.
 */
async function openProject(path, force = false) {
  const turn = X.openSeq = (X.openSeq || 0) + 1;
  const known = X.known.get(path.toLowerCase());
  const early = !!known && !force && (!S.project || S.project.path !== known.state.path);
  if (early) {
    switchProject(known.state, known.archive);
    render({ swap: true });
  }
  const seq = X.actSeq || 0;
  try {
    const out = await api('open_project', { path, remember: true, force });
    // Another project was chosen in the meantime: only the last choice is shown.
    if (turn !== X.openSeq) return;
    if (!early) {
      switchProject(out.state);
      // The filter "All" also lists the archived lines: they are loaded with the project.
      if (archFilter()) await loadArchive();
      if (turn !== X.openSeq) return;
      render({ swap: true });
    } else if (seq === (X.actSeq || 0) && out.state.fingerprint !== S.project.fingerprint) {
      S.project = out.state;
      if (S.view === 'archive' || archFilter()) await loadArchive();
      if (turn !== X.openSeq) return;
      if (S.view !== 'settings' && S.view !== 'ai') render();
    }
    if (out.result.archived.length) toast(t('ai_archived', { n: out.result.archived.length }), { type: 'info' });
    if (out.result.ask_pointers && !X.overlay) await askPointers();
    await refreshPlaces();
    refreshBadges();
  } catch (e) {
    if (String(e).startsWith('holds_projects')) return offerWorkspace(path);
    if (early) X.known.delete(path.toLowerCase());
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
  if (list && list.mode === 'discussion') return openItem(ctx);
  const double = !!list && doubleKind(list.mode);
  const ideas = !!list && answerKind(list.mode), mode = list ? list.mode : 'simple';
  if (item.status === 'passed' || (!double && item.status === 'resolved')) {
    await act('set_status', { checklist: ctx.checklist, item: ctx.item, status: 'todo' });
    return render();
  }
  if (mode === 'questions' && !findItem(ctx.checklist, ctx.item).notes.some((n) => n.author !== 'ai')) {
    // An answer without text would tell nothing to the AI.
    toast(t('question_empty'), { type: 'info', id: 'hint' });
    if (S.view !== 'quick') return openItem(ctx);
    X.quick.pin = ctx.item; X.quick.note = true;
    render();
    return focusQuickNote();
  }
  const leaves = !ideas && mode !== 'release' && S.config.settings.archive_on_pass && (!double || item.status === 'review');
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
  if (ideas && out) toast(kindText(mode, 'idea_toast'), { type: 'info', id: 'hint' });
  const entry = out && out.result && out.result.archived;
  if (entry) {
    toast(t('archived_toast'), { action: { label: t('undo'), fn: async () => { if (await act('restore_entry', { entry: entry.id })) { S.seen.delete(ctx.item); render(); toast(t('restored')); } } } });
  }
}

/** Marks a line as a problem and opens it so the user can describe what happened; an idea is declined and archived, with a way back. */
async function failItem(ctx) {
  if (kindOf(ctx.checklist) === 'discussion') return openItem(ctx);
  await flushNote(ctx);
  const out = await act('set_status', { checklist: ctx.checklist, item: ctx.item, status: 'failed' });
  if (!out) return;
  if (isIdeas(ctx.checklist)) {
    const entry = out.result && out.result.archived;
    render();
    return toast(kindText(kindOf(ctx.checklist), 'idea_declined_toast'), entry ? { action: { label: t('undo'), fn: async () => { if (await act('restore_entry', { entry: entry.id })) { S.seen.delete(ctx.item); if (archFilter()) await loadArchive(); render(); } } } } : {});
  }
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
  if (!text && !pend && S.view === 'quick' && X.quick.pin === ctx.item) return quickNoNote('nonote', ctx);
  if (!text && !pend) return openItem(ctx);
  // The field is emptied at once, and the note shown as being saved: the user goes on without waiting. The session keeps
  // the text until it is really written.
  S.drafts[key] = '';
  if (text) {
    S.sending[key] = text;
    $$('[data-draft]').filter((x) => x.dataset.draft === key).forEach((x) => { x.value = ''; });
    const row = $$('#main .item[data-item]').find((x) => x.dataset.item === ctx.item), notes = row && $('.notes', row);
    if (notes && !pend) notes.insertAdjacentHTML('beforeend', `<div class="note sending"><div class="note-head">${ICON.note}<b>${esc(t('by_user'))}</b><time>${esc(t('saving'))}</time></div><div class="pre">${esc(text)}</div></div>`);
  }
  // The files pasted while writing and the text become one single note.
  const saved = !text || (pend ? await act('update_note', { checklist: ctx.checklist, item: ctx.item, note: pend.id, text }) : await act('add_note', { checklist: ctx.checklist, item: ctx.item, text }));
  delete S.sending[key];
  if (!saved) {
    // A refused note comes back in its field, before what was typed since.
    S.drafts[key] = [text, S.drafts[key]].filter(Boolean).join('\n');
    render();
    return;
  }
  delete S.pending[ctx.item];
  if (S.view === 'quick') { toast(t('note_added'), { id: 'note' }); return quickAfterNote(); }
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
