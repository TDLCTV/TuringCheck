/* TuringCheck — right-click menus and clicks */

'use strict';

/** Returns the menu of a line. */
function itemMenu(ctx) {
  const item = findItem(ctx.checklist, ctx.item);
  if (!item) return [];
  return [
    { label: t('paste_file'), icon: 'paste', cls: 'strong', fn: () => pasteInto({ ...ctx, note: '' }) },
    { label: t('add_note'), icon: 'note', fn: () => openItem(ctx) },
    ...(T ? [{ label: t('capture'), icon: 'camera', fn: () => { S.active = { checklist: ctx.checklist, item: ctx.item }; startCapture(false); } }] : []),
    '-',
    ...(kindOf(ctx.checklist) === 'discussion' ? [{ label: t('talk_close'), icon: 'check', fn: () => closeTalk(ctx) }] : [
    { label: kindText(kindOf(ctx.checklist), isIdeas(ctx.checklist) ? 'idea_yes' : 'validate'), icon: 'check', fn: () => passItem({ ...ctx, el: $$('[data-item]').find((e) => e.dataset.item === ctx.item) }) },
    ...(item.status !== 'failed' ? [{ label: kindText(kindOf(ctx.checklist), isIdeas(ctx.checklist) ? 'idea_no' : 'problem'), icon: isIdeas(ctx.checklist) ? 'x' : 'alert', fn: () => failItem(ctx) }] : []),
    ...(item.status !== 'todo' ? [{ label: t('reset'), icon: 'undo', fn: async () => { await act('set_status', { checklist: ctx.checklist, item: ctx.item, status: 'todo' }); render(); } }] : []),
    ...(isDouble(ctx.checklist) && item.status !== 'review' ? [{ label: t('back_review'), icon: 'bot', fn: async () => { if (await act('set_status', { checklist: ctx.checklist, item: ctx.item, status: 'review' })) render(); } }] : []),
    { label: t('ignore'), icon: 'skip', fn: () => ignoreItem(ctx) },
    { label: t('abandon'), icon: 'x', fn: () => abandonItem(ctx) },
    ]),
    '-',
    tagEntry({ kind: 'item', checklist: ctx.checklist, item: ctx.item }),
    { label: t('section_edit'), icon: 'layers', fn: () => editSection(ctx) },
    { label: t('move_line'), icon: 'arrow', fn: () => setTimeout(() => { const row = document.querySelector(`.item[data-item="${ctx.item}"] .item-tools`); const r = row ? row.getBoundingClientRect() : { left: 300, bottom: 200 }; showMenu(r.left, r.bottom + 4, moveMenu(ctx)); }, 0) },
    ...clipEntries({ items: [{ checklist: ctx.checklist, item: ctx.item }] }, ctx.checklist),
    { label: t('copy_mention'), icon: 'copy', fn: () => copyText(`#${ctx.item}`) },
    { label: t('edit'), icon: 'edit', fn: () => editItem(ctx) },
    { label: t('delete'), icon: 'trash', cls: 'danger', fn: async () => { if (await confirmDelete(t('del_item_q')) && (await act('delete_item', { checklist: ctx.checklist, item: ctx.item }))) render(); } },
  ];
}

/** Returns the menu of a note. */
function noteMenu(ctx) {
  const item = findItem(ctx.checklist, ctx.item);
  const note = item && item.notes.find((n) => n.id === ctx.note);
  if (!note) return [];
  return [
    { label: t('paste_in_note'), icon: 'paste', cls: 'strong', fn: () => pasteInto(ctx) },
    { label: t(note.text ? 'edit_note' : 'add_caption'), icon: 'edit', fn: async () => {
      const out = await modal({ title: t(note.text ? 'edit_note' : 'add_caption'), fields: [{ key: 'text', label: t('notes'), value: note.text, area: true }] });
      if (out && (await act('update_note', { checklist: ctx.checklist, item: ctx.item, note: ctx.note, text: out.text }))) render();
    } },
    tagEntry({ kind: 'note', checklist: ctx.checklist, item: ctx.item, note: ctx.note }),
    { label: t('copy_mention'), icon: 'copy', fn: () => copyText(`#${ctx.item}.${ctx.note}`) },
    { label: t('delete_note'), icon: 'trash', cls: 'danger', fn: async () => { if (await confirmDelete(t('del_note_q')) && (await act('delete_note', { checklist: ctx.checklist, item: ctx.item, note: ctx.note }))) render(); } },
  ];
}

/** Returns the menu of an embedded file. */
function fileMenu(ctx) {
  const kept = $$('.att[data-file]').some((x) => x.dataset.file === ctx.file);
  return [
    ...(kept ? [{ label: t(/\.(png|jpe?g|gif|webp|bmp)$/i.test(ctx.file) ? 'annotate' : 'annotate_text'), icon: 'pen', cls: 'strong', fn: () => annotateFile(ctx) }] : []),
    ...(T ? [{ label: t('show_in_folder'), icon: 'folder', fn: () => T.core.invoke('reveal', { path: S.project.path, file: ctx.file }).catch((e) => toast(errText(e), { type: 'bad' })) }] : []),
    tagEntry({ kind: 'file', checklist: ctx.checklist, item: ctx.item, file: ctx.file }),
    { label: t('delete_file'), icon: 'trash', cls: 'danger', fn: async () => { if (await act('delete_attachment', { checklist: ctx.checklist, item: ctx.item, note: ctx.note, file: ctx.file })) { S.files.delete(ctx.file); render(); } } },
  ];
}

/** Returns the entries that validate, ignore, abandon or reset every line of some checklists, as one step that can be undone. */
function wholeActions(lists) {
  const talks = lists.filter((c) => c.mode === 'discussion');
  lists = lists.filter((c) => c.mode !== 'discussion');
  if (!lists.length && talks.length) return talks.some((c) => c.items.length) ? [{ label: t('whole_talk'), icon: 'check', fn: async () => {
    for (const c of talks) for (const i of c.items) await flushNote({ checklist: c.id, item: i.id });
    if (await act('batch', { action: 'talk_close', targets: talks.flatMap((c) => c.items.map((i) => ({ checklist: c.id, item: i.id }))) })) { if (archFilter()) await loadArchive(); render(); }
  } }] : [];
  const lines = lists.flatMap((c) => c.items.map((i) => ({ checklist: c.id, item: i.id, status: i.status })));
  if (!lines.length) return [];
  const ideas = lists.every((c) => answerKind(c.mode));
  const entry = (label, icon, action, args = {}) => ({ label: t(label), icon, fn: async () => {
    // Without the history there is no way back: the user confirms first.
    if (!S.config.settings.undo_limit && !(await modal({ title: t('whole_q', { what: t(label), n: lines.length }), ok: 'OK' }))) return;
    for (const line of lines) await flushNote(line);
    const out = await act('batch', { action, targets: lines.map(({ checklist, item }) => ({ checklist, item })), ...args });
    if (!out) return;
    if (SEL.on) selStop();
    S.seen.clear();
    render();
    const { done, skipped } = out.result;
    toast(t(skipped ? 'sel_some' : 'sel_done', { n: done, s: skipped }), { id: 'sel', ...(S.config.settings.undo_limit ? { action: { label: t('undo'), fn: () => goHistory('undo') } } : {}) });
  } });
  return [
    entry(ideas ? 'whole_yes' : 'whole_pass', 'check', 'status', { status: 'passed' }),
    ...(ideas ? [] : [entry('whole_fail', 'alert', 'status', { status: 'failed' })]),
    ...(lists.some((c) => c.items.some((i) => i.unseen)) ? [entry('whole_seen', 'eye', 'seen')] : []),
    entry('whole_ignore', 'skip', 'ignore'),
    entry(ideas ? 'whole_no' : 'whole_abandon', 'x', 'abandon'),
    ...(lines.some((l) => l.status !== 'todo') ? [entry('whole_reset', 'undo', 'status', { status: 'todo' })] : []),
  ];
}

/** Returns the menu of a checklist (its button, or a right-click on it). */
function checklistMenu(ctx) {
  const c = S.project.checklists.find((x) => x.id === ctx.checklist);
  if (!c) return [];
  const closed = S.closed.has(c.id);
  const change = async (cmd, args) => {
    const out = await act(cmd, { checklist: c.id, ...args });
    if (!out) return;
    render();
    // A checklist turned into a list of ideas: say how many validated lines came back for the AI.
    const n = out.result && out.result.revived;
    if (n) toast(t('ideas_back', { n }), { type: 'info' });
  };
  return [
    { label: t(closed ? 'cl_open' : 'cl_close'), icon: 'chev', cls: 'strong', fn: () => { closed ? S.closed.delete(c.id) : S.closed.add(c.id); render(); } },
    { label: t('rename'), icon: 'edit', fn: async () => {
      const out = await modal({ title: t('rename'), fields: [{ key: 'title', label: t('title'), value: c.title }, { key: 'context', label: t('context'), value: c.context, area: true, rows: 2 }, modeField(c.mode),
        { key: 'version', label: t('version'), value: c.version }, { key: 'branch', label: t('branch'), value: c.branch }] });
      if (out) change('update_checklist', out);
    } },
    { label: t('mode'), icon: 'layers', stay: true, fn: () => subMenu(KINDS.filter((m) => m !== c.mode).map((m) => ({ label: t(`to_${m}`), icon: 'layers', fn: () => change('update_checklist', { title: c.title, context: c.context, mode: m }) }))) },
    { label: t('cat_menu'), icon: 'folder', stay: true, fn: () => subMenu(categoryEntries([c.id])) },
    { label: t(c.pinned ? 'unpin_cl' : 'pin_cl'), icon: 'pin', fn: () => change('set_pinned', { pinned: !c.pinned }) },
    tagEntry({ kind: 'checklist', checklist: c.id }),
    { label: t('sec_new'), icon: 'plus', fn: () => newSection(c.id) },
    ...clipEntries({ lists: [c.id] }, c.id), sendEntry({ lists: [c.id] }),
    { label: t('save_template'), icon: 'copy', fn: () => saveTemplate(c) },
    '-',
    ...(T ? [{ label: t('show_file'), icon: 'file', fn: () => T.core.invoke('reveal_path', { file: joinPath(S.project.data_dir, 'checklists', `${c.id}.json`) }).catch((e) => toast(errText(e), { type: 'bad' })) },
      { label: t('open_data_folder'), icon: 'folder', fn: () => T.core.invoke('reveal', { path: S.project.path, file: '' }) }] : []),
    { label: t('copy_path'), icon: 'copy', fn: () => copyText(joinPath(S.project.data_dir, 'checklists', `${c.id}.json`)) },
    '-',
    ...wholeActions([c]), ...(c.items.length ? ['-'] : []),
    { label: t('delete'), icon: 'trash', cls: 'danger', fn: async () => { if (await confirmDelete(t('del_cl_q')) && (await act('delete_checklist', { checklist: c.id }))) render(); } },
  ];
}

/** Saves one changed setting; the engine validates it and returns the value really kept. */
async function saveSetting(el) {
  const key = el.dataset.set;
  const next = { ...S.config.settings };
  let value = el.type === 'checkbox' ? el.checked : el.value;
  if (el.dataset.type === 'num') {
    value = parseFloat(String(el.value).replace(',', '.'));
    if (!Number.isFinite(value)) { toast(t('invalid_number'), { type: 'bad', id: 'set' }); return render(); }
  }
  next[key] = value;
  try {
    S.config = await api('set_settings', { settings: next });
  } catch (e) { return toast(errText(e), { type: 'bad' }); }
  applyAppearance();
  const bound = S.config.bounds[key];
  if (el.dataset.type === 'num' && S.config.settings[key] !== value) toast(t('adjusted', { min: bound[0], max: bound[1] }), { type: 'info', id: 'set' });
  else if (el.dataset.type === 'shortcut' && S.config.settings[key] !== value.trim()) toast(t('shortcut_invalid'), { type: 'info', id: 'set' });
  else toast(t('saved'), { id: 'set' });
  if (T) T.core.invoke('apply_shortcuts').catch(() => {});
  if (S.project) { await act('open_project', {}); S.ai = null; }
  render();
  schedulePoll();
}

/** Runs the action named by a clicked element. */
async function onAction(el, event) {
  const ctx = contextOf(el);
  const name = el.dataset.act;
  const menuAt = (entries) => { const r = el.getBoundingClientRect(); event.stopPropagation(); showMenu(r.left, r.bottom + 4, entries); };
  switch (name) {
    case 'open-project': { const path = await pickFolder('pick_title_project'); if (path) openProject(path); break; }
    case 'refresh-places': await refreshPlaces(); refreshBadges(); toast(t('places_refreshed'), { type: 'info' }); break;
    case 'open-workspace': {
      const path = await pickFolder('pick_title_workspace');
      if (!path) break;
      try { S.config = await api('add_workspace', { path }); render(); } catch (e) { toast(errText(e), { type: 'bad' }); }
      break;
    }
    case 'select-project': openProject(el.dataset.path); break;
    case 'remove-project': {
      await removeProjects([el.closest('[data-path]').dataset.path]);
      break;
    }
    case 'remove-workspace': removeWorkspace(el.closest('[data-path]').dataset.path); break;
    case 'view': showView(el.dataset.view); break;
    case 'filter': toggleFilter(el.dataset.f); if (archFilter()) await loadArchive(); render(); break;
    case 'search-clear': S.search = ''; render(); $('#main [data-draft="search"]').focus(); break;
    case 'new-checklist': newChecklist(); break;
    case 'toggle-cl': { const id = ctx.checklist; S.closed.has(id) ? S.closed.delete(id) : S.closed.add(id); el.closest('.cl').classList.toggle('closed'); break; }
    case 'cl-menu': menuAt(checklistMenu(ctx)); break;
    case 'ack-hl': { const read = !el.classList.contains('on'); if (await act('ack_highlight', { checklist: ctx.checklist, item: ctx.item, read })) { toast(t(read ? 'hl_done' : 'hl_undone')); render(); } break; }
    case 'seen': if (await act('mark_seen', { checklist: ctx.checklist, items: [ctx.item] })) render(); break;
    case 'abandon': abandonItem(ctx); break;
    case 'toggle-item': {
      if (ctx.el.classList.contains('new')) { ctx.el.classList.remove('new'); const b = $('.badge.new', ctx.el); if (b) b.remove(); act('mark_seen', { checklist: ctx.checklist, items: [ctx.item] }); }
      S.open.has(ctx.item) ? S.open.delete(ctx.item) : S.open.add(ctx.item);
      S.active = { checklist: ctx.checklist, item: ctx.item };
      $$('.item.active').forEach((x) => x.classList.remove('active'));
      if (S.open.has(ctx.item)) fillItem(ctx.el, ctx);
      ctx.el.classList.toggle('open', S.open.has(ctx.item));
      ctx.el.classList.add('active', 'opening');
      setTimeout(() => ctx.el.classList.remove('opening'), 600);
      hydrate();
      break;
    }
    case 'pass': passItem(ctx); break;
    case 'fail': failItem(ctx); break;
    case 'paste': pasteInto({ ...ctx, note: '' }); break;
    case 'add-note': addNote(ctx); break;
    case 'item-menu': menuAt(itemMenu(ctx)); break;
    case 'note-menu': menuAt(noteMenu(ctx)); break;
    case 'zoom': $('#lightbox').innerHTML = `<img src="${el.src}" alt="">`; $('#lightbox').hidden = false; break;
    case 'entry-toggle': S.openEntries.has(ctx.entry) ? S.openEntries.delete(ctx.entry) : S.openEntries.add(ctx.entry); el.closest('[data-entry]').classList.toggle('open'); hydrate(); break;
    case 'restore': if (await act('restore_entry', { entry: ctx.entry })) { S.seen.clear(); toast(t('restored')); reloadArchive(); } break;
    case 'delete-entry': if (await confirmDelete(t('del_entry_q')) && (await act('delete_entry', { entry: ctx.entry }))) reloadArchive(); break;
    case 'clear-archive': if ((await modal({ title: t('clear_archive_q'), ok: t('clear_archive'), danger: true })) && (await act('clear_archive'))) showView('archive'); break;
    case 'copy-instruction':
      try { await navigator.clipboard.writeText(S.ai.text); toast(t('copied')); } catch { toast(t('copy_failed'), { type: 'bad' }); }
      break;
    case 'reveal-data': T.core.invoke('reveal', { path: S.project.path, file: '' }); break;
    case 'reset-settings':
      S.config = await api('set_settings', { settings: { ...S.config.defaults, tag_catalog: S.config.settings.tag_catalog, details_tag_added: S.config.settings.details_tag_added, update_asked: S.config.settings.update_asked } });
      applyAppearance();
      if (S.project) await act('open_project', {});
      render();
      toast(t('saved'), { id: 'set' });
      break;
    default: await extraAction(name, el, ctx); break;
  }
}
