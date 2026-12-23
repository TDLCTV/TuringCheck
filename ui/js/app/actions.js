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
  return { filter: S.filter, search: S.search, origin: S.origin || '', tag: S.tag || '', closed: [...S.closed], closedSecs: [...S.closedSecs], lines: Object.fromEntries(Object.entries(S.drafts).filter(([k, v]) => k.startsWith('line:') && v)) };
}

/** Opens a project: its files are created if needed, then its checklists are shown. */
async function openProject(path, force = false) {
  const turn = X.openSeq = (X.openSeq || 0) + 1;
  try {
    const out = await api('open_project', { path, remember: true, force });
    // Another project was chosen in the meantime: only the last choice is shown.
    if (turn !== X.openSeq) return;
    if (!S.project || S.project.path !== out.state.path) {
      // Each project keeps its own filters, search, folded parts and lines being typed: two projects can have checklists of the same name.
      if (S.project) X.projView[S.project.path] = projectView();
      const kept = X.projView[out.state.path] || {};
      S.files.clear(); S.open.clear(); S.seen.clear(); S.active = null; S.counts = {};
      S.archive = []; X.archAsked.clear();
      S.closed = new Set(kept.closed || []); S.closedSecs = new Set(kept.closedSecs || []);
      Object.keys(S.drafts).filter((k) => k.startsWith('line:')).forEach((k) => delete S.drafts[k]);
      Object.assign(S.drafts, kept.lines || {});
      S.search = typeof kept.search === 'string' ? kept.search : '';
      S.filter = validFilter(kept.filter);
      S.origin = typeof kept.origin === 'string' ? kept.origin : '';
      S.tag = typeof kept.tag === 'string' ? kept.tag : '';
    }
    S.project = out.state;
    S.view = 'tests';
    S.ai = null;
    S.config = await api('get_config');
    if (X.overlay) S.view = 'quick';
    // The filter "All" also lists the archived lines: they are loaded with the project.
    if (archFilter()) await loadArchive();
    if (turn !== X.openSeq) return;
    render({ swap: true });
    if (out.result.archived.length) toast(t('ai_archived', { n: out.result.archived.length }), { type: 'info' });
    if (out.result.ask_pointers && !X.overlay) await askPointers();
    refreshBadges();
  } catch (e) {
    if (String(e).startsWith('holds_projects')) return offerWorkspace(path);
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
  const double = !!list && list.mode === 'double';
  const ideas = !!list && list.mode === 'ideas';
  if (item.status === 'passed' || (!double && item.status === 'resolved')) {
    await act('set_status', { checklist: ctx.checklist, item: ctx.item, status: 'todo' });
    return render();
  }
  const leaves = !ideas && S.config.settings.archive_on_pass && (!double || item.status === 'review');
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
  if (ideas && out) toast(t('idea_toast'), { type: 'info', id: 'hint' });
  const entry = out && out.result && out.result.archived;
  if (entry) {
    toast(t('archived_toast'), { action: { label: t('undo'), fn: async () => { if (await act('restore_entry', { entry: entry.id })) { S.seen.delete(ctx.item); render(); toast(t('restored')); } } } });
  }
}

/** Marks a line as a problem and opens it so the user can describe what happened; an idea is declined and archived, with a way back. */
async function failItem(ctx) {
  await flushNote(ctx);
  const out = await act('set_status', { checklist: ctx.checklist, item: ctx.item, status: 'failed' });
  if (!out) return;
  if (isIdeas(ctx.checklist)) {
    const entry = out.result && out.result.archived;
    render();
    return toast(t('idea_declined_toast'), entry ? { action: { label: t('undo'), fn: async () => { if (await act('restore_entry', { entry: entry.id })) { S.seen.delete(ctx.item); if (archFilter()) await loadArchive(); render(); } } } } : {});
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
  // The files pasted while writing and the text become one single note.
  if (text && pend && !(await act('update_note', { checklist: ctx.checklist, item: ctx.item, note: pend.id, text }))) return;
  if (text && !pend && !(await act('add_note', { checklist: ctx.checklist, item: ctx.item, text }))) return;
  delete S.pending[ctx.item];
  if (S.view === 'quick') { S.drafts[key] = ''; toast(t('note_added'), { id: 'note' }); return quickAfterNote(); }
  S.drafts[key] = '';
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
