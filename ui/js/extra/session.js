/* TuringCheck — session, models, report, badges, notifications */

'use strict';

/** Returns what must be found again at the next launch: screen, filters, open lines, scroll and the notes being written. */
function sessionData() {
  const view = $('.view'), field = document.activeElement;
  const key = field && field.dataset ? field.dataset.draft || '' : '';
  return {
    path: S.project ? S.project.path : '', view: S.view, filter: S.filter, search: S.search, origin: S.origin || '', tag: S.tag || '', archTab: X.archTab, journal: J.filter, projView: X.projView, open: [...S.open], closed: [...S.closed], closedSecs: [...S.closedSecs], openEntries: [...S.openEntries],
    drafts: { ...S.drafts, ...S.sending }, pending: S.pending, active: S.active, scroll: view ? view.scrollTop : 0, focus: key, caret: key ? [field.selectionStart, field.selectionEnd] : null,
    quick: { id: X.quick.id, note: X.quick.note, pin: X.quick.pin },
  };
}

/** Writes the session now. */
async function saveSession() {
  clearTimeout(X.sessTimer);
  if (X.overlay || !X.sessionReady || !S.config.settings.restore_session) return;
  try { await api('set_session', { session: sessionData() }); } catch { /* tried again at the next change */ }
}

/** Writes the session shortly after a change, so a sudden stop loses nothing. */
function sessionSoon() {
  if (X.overlay || !X.sessionReady) return;
  clearTimeout(X.sessTimer);
  X.sessTimer = setTimeout(saveSession, 300);
}

/** Puts the window back where it was when it closed; every value read is checked. */
async function restoreSession() {
  const ready = () => { X.sessionReady = true; };
  if (X.overlay || !S.project || !S.config.settings.restore_session) return ready();
  let s = null;
  try { s = await api('get_session'); } catch { /* no session */ }
  if (!s || typeof s.path !== 'string') return ready();
  const list = (v) => new Set(Array.isArray(v) ? v.filter((x) => typeof x === 'string') : []);
  const texts = (v) => Object.fromEntries(Object.entries(v && typeof v === 'object' ? v : {}).filter(([, x]) => typeof x === 'string'));
  /** Reads what one project had on its screen: every value is checked. */
  const viewOf = (v) => ({ filter: validFilter(v.filter), search: typeof v.search === 'string' ? v.search.slice(0, 200) : '', origin: typeof v.origin === 'string' ? v.origin.slice(0, 200) : '', tag: typeof v.tag === 'string' ? v.tag.slice(0, 40) : '', archTab: ARCH_TABS.includes(v.archTab) ? v.archTab : 'all', journal: J_FILTERS.includes(v.journal) ? v.journal : 'all', closed: [...list(v.closed)], closedSecs: [...list(v.closedSecs)], lines: texts(v.lines) });
  if (s.projView && typeof s.projView === 'object') Object.entries(s.projView).slice(0, 200).forEach(([path, v]) => { if (v && typeof v === 'object') X.projView[path] = viewOf(v); });
  if (s.path.toLowerCase() !== S.project.path.toLowerCase()) {
    // Another project reopens than the one last written: each one still finds its own filters again.
    if (s.path) X.projView[s.path] = { ...viewOf(s), lines: Object.fromEntries(Object.entries(texts(s.drafts)).filter(([k]) => k.startsWith('line:'))) };
    const path = Object.keys(X.projView).find((k) => k.toLowerCase() === S.project.path.toLowerCase());
    const v = path && X.projView[path];
    if (v) {
      Object.assign(S, { filter: v.filter, search: v.search, origin: v.origin, tag: v.tag, closed: new Set(v.closed), closedSecs: new Set(v.closedSecs) });
      Object.assign(S.drafts, v.lines);
      X.archTab = v.archTab; J.filter = v.journal;
    }
    // The notes being written stay with their lines, whose identifiers belong to one project only.
    Object.entries(texts(s.drafts)).filter(([k]) => k.startsWith('note:')).forEach(([k, x]) => { S.drafts[k] = x; });
    S.pending = texts(s.pending);
    if (archFilter()) await loadArchive();
    render();
    return ready();
  }
  S.filter = validFilter(s.filter);
  X.archTab = ARCH_TABS.includes(s.archTab) ? s.archTab : 'all';
  J.filter = J_FILTERS.includes(s.journal) ? s.journal : 'all';
  S.origin = typeof s.origin === 'string' ? s.origin.slice(0, 200) : '';
  S.tag = typeof s.tag === 'string' ? s.tag.slice(0, 40) : '';
  S.search = typeof s.search === 'string' ? s.search : '';
  S.open = list(s.open); S.closed = list(s.closed); S.closedSecs = list(s.closedSecs); S.openEntries = list(s.openEntries);
  S.drafts = texts(s.drafts); S.pending = texts(s.pending);
  if (s.active && typeof s.active.item === 'string' && typeof s.active.checklist === 'string') S.active = { checklist: s.active.checklist, item: s.active.item };
  if (s.quick && typeof s.quick.id === 'string') X.quick = { ...X.quick, id: s.quick.id, note: !!s.quick.note, pin: typeof s.quick.pin === 'string' ? s.quick.pin : '' };
  S.view = ['tests', 'archive', 'ai', 'journal', 'settings', 'help', 'quick'].includes(s.view) ? s.view : 'tests';
  if (archFilter()) await loadArchive();
  await showView(S.view);
  const view = $('.view');
  if (view && Number.isFinite(s.scroll)) view.scrollTop = s.scroll;
  const field = typeof s.focus === 'string' && s.focus ? $$('[data-draft]').find((x) => x.dataset.draft === s.focus) : null;
  if (field) { field.focus(); try { field.setSelectionRange(s.caret[0], s.caret[1]); } catch { /* no caret saved */ } }
  ready();
}

/* ---------- Models and report ---------- */

/** Opens the "new checklist" dialog, with the choice of a model. */
async function newChecklist() {
  const models = S.config.templates || [];
  const fields = [{ key: 'title', label: t('title') }, { key: 'context', label: t('context'), area: true, rows: 2 }, modeField('simple'), { key: 'category', label: t('cat_optional'), placeholder: catNames().map(catName).join(', ') }];
  if (models.length) fields.push({ key: 'template', label: t('template'), value: '', options: [['', t('tpl_none')], ...models.map((m) => [m.id, `${m.title} — ${t('tpl_lines', { n: m.lines })}`])] });
  const out = await modal({ title: t('new_checklist'), ok: t('create'), fields });
  if (!out) return;
  const done = out.template ? await act('create_from_template', { template: out.template, title: out.title, category: out.category }) : await act('create_checklist', out);
  if (!done) return;
  // The filters stay as they are: the new checklist is shown on top, whatever they hide, until it is used.
  if (typeof done.result === 'string') markFresh(done.result);
  if (out.category) S.closedSecs.delete(catKey(out.category.trim()));
  render();
  const first = $$('[data-draft]').find((x) => x.dataset.draft === `line:${done.result}`);
  if (first) { $('#main .view').scrollTop = 0; first.focus(); }
}

/** Saves a checklist as a reusable model; saving under the same name updates the model. */
async function saveTemplate(c) {
  const out = await modal({ title: t('save_template'), fields: [{ key: 'title', label: t('tpl_name'), value: c.title }] });
  if (!out) return;
  const done = await act('save_template', { checklist: c.id, title: out.title });
  if (done) { S.config.templates = done.result.templates; toast(t('tpl_saved')); }
}

/** Writes the Markdown test report of the project and says where it is. */
async function exportReport() {
  const out = await act('export_report', { version: '', lang: S.lang });
  if (!out) return;
  toast(t('report_done', { file: out.result.file }), T ? { action: { label: t('open_folder'), fn: () => T.core.invoke('reveal_path', { file: out.result.file }) } } : {});
}

/* ---------- Badges and notifications ---------- */

/** Returns the counter shown next to a project in the left column. */
function badgeHtml(path) {
  const b = X.badges.projects[path] || X.badges.projects[Object.keys(X.badges.projects).find((k) => k.toLowerCase() === path.toLowerCase())];
  if (!b || (!b.waiting && !b.failed)) return '';
  const now = `${b.waiting}|${b.failed}`, fresh = SIDE.badges.get(path) !== now;
  SIDE.badges.set(path, now);
  return `<span class="pb ${fresh ? 'fresh' : ''}">${b.waiting ? `<b title="${esc(t('stat_todo'))}">${b.waiting}</b>` : ''}${b.failed ? `<b class="f" title="${esc(t('stat_failed'))}">${b.failed}</b>` : ''}</span>`;
}

/** Returns the counter of a folded workspace: the sum of the projects it would show. */
function foldedBadge(w) {
  const known = Object.fromEntries(Object.entries(X.badges.projects).map(([k, b]) => [k.toLowerCase(), b]));
  const sum = { waiting: 0, failed: 0 };
  w.projects.filter((p) => !p.hidden || w.show_hidden).forEach((p) => { const b = known[p.path.toLowerCase()]; if (b) { sum.waiting += b.waiting || 0; sum.failed += b.failed || 0; } });
  return `${sum.waiting || sum.failed ? `<span class="pb">${sum.waiting ? `<b title="${esc(t('stat_todo'))}">${sum.waiting}</b>` : ''}${sum.failed ? `<b class="f" title="${esc(t('stat_failed'))}">${sum.failed}</b>` : ''}</span>` : ''}`;
}

/** Counts the lines to test in every project, then updates the left column, the title and the taskbar icon. */
async function refreshBadges() {
  // Asked again while counting: one more count at the end is enough, however many were asked.
  if (refreshBadges.busy) { refreshBadges.again = true; return; }
  refreshBadges.busy = true;
  try { X.badges = await api('get_counts'); } catch { return; } finally {
    refreshBadges.busy = false;
    if (refreshBadges.again) { refreshBadges.again = false; setTimeout(refreshBadges, 500); }
  }
  if (X.overlay) return;
  renderSidebar();
  // The number counts the open project only, unless the settings ask for every project.
  let total = X.badges.total;
  if (S.config.settings.badge_scope !== 'all') {
    const path = S.project ? S.project.path : '';
    const b = X.badges.projects[path] || X.badges.projects[Object.keys(X.badges.projects).find((k) => k.toLowerCase() === path.toLowerCase())];
    total = b ? (b.waiting || 0) + (b.failed || 0) : 0;
  }
  document.title = total ? `(${total}) TuringCheck` : 'TuringCheck';
  if (T) T.core.invoke('set_badge', { count: S.config.settings.taskbar_badge ? total : 0 }).catch(() => {});
}

/** Plays a short two-note sound at the chosen volume. */
function beep() {
  try {
    const ac = new (window.AudioContext || window.webkitAudioContext)();
    const gain = ac.createGain();
    gain.gain.value = Math.max(0, Math.min(1, S.config.settings.notify_volume)) * 0.25;
    gain.connect(ac.destination);
    [[660, 0], [880, 0.13]].forEach(([freq, at]) => {
      const osc = ac.createOscillator();
      osc.type = 'sine';
      osc.frequency.value = freq;
      osc.connect(gain);
      osc.start(ac.currentTime + at);
      osc.stop(ac.currentTime + at + 0.12);
    });
    setTimeout(() => ac.close(), 600);
  } catch { /* no sound device */ }
}

/** Shows a system notification (and plays the sound) when the settings allow it. */
function notify(title, body) {
  const s = S.config.settings;
  if (!s.notify_enabled || X.overlay) return;
  toast(body.split('\n')[0], { type: 'info', id: 'notif' });
  if (T) T.core.invoke('notify', { title, body }).catch(() => {});
  else if (window.Notification && Notification.permission === 'granted') new Notification(title, { body });
  if (s.notify_sound) beep();
}

/** Returns the messages about what the AI did in one project since the previous look. */
function aiChanges(prev, next) {
  const msgs = [];
  const before = new Map();
  (prev ? prev.checklists : []).forEach((c) => c.items.forEach((i) => before.set(i.id, i)));
  const lists = new Set((prev ? prev.checklists : []).map((c) => c.id));
  for (const c of next.checklists) {
    const quiet = isQuiet(c, next);
    if (!lists.has(c.id)) {
      // A project seen for the first time only announces the checklists made after the window opened.
      if (!quiet && c.source === 'ai' && (prev || Date.parse(c.created) >= X.watch.since)) msgs.push(t('n_new', { t: `${c.title} (${c.items.length})` }));
      continue;
    }
    for (const i of c.items) {
      const old = before.get(i.id);
      // An optional check stays silent, unless the user reported a problem on it.
      if (!old || (quiet && old.status !== 'failed')) continue;
      const ai = (x) => x.notes.filter((n) => n.author === 'ai').length;
      if (i.status === 'resolved' && old.status !== 'resolved') msgs.push(t('n_closed', { t: i.text }));
      else if (i.status === 'review' && old.status !== 'review') msgs.push(t('n_review', { t: i.text }));
      else if (i.retest > (old.retest || 0)) msgs.push(t('n_retest', { t: i.text }));
      else if (ai(i) > ai(old)) msgs.push(t('n_answer', { t: i.text }));
    }
  }
  if (prev) {
    const known = new Set(prev.closed.map((x) => x.id));
    next.closed.forEach((x) => {
      const old = before.get(x.id);
      if (x.aside && !S.config.settings.checks_count && !(old && old.status === 'failed')) return;
      if (!known.has(x.id) && !(old && old.status === 'resolved')) msgs.push(t('n_closed', { t: x.text }));
    });
  }
  return msgs;
}

/** Looks at every known project, even with the window minimized, and announces what the AI did. */
async function watchProjects() {
  const w = X.watch;
  if (w.busy || Date.now() - w.last < S.config.settings.refresh_seconds * 1000 - 500) return;
  w.busy = true;
  w.last = Date.now();
  try {
    const { projects } = await api('watch');
    const next = new Map();
    for (const p of projects) {
      next.set(p.path, p);
      if (!w.seen) continue;
      // What the user just did in this window is not news.
      if (Date.now() - (X.userAct.get(p.path) || 0) < S.config.settings.refresh_seconds * 2000 + 1500) continue;
      const msgs = aiChanges(w.seen.get(p.path), p);
      if (msgs.length) notify(t('n_title', { name: p.name }), msgs.slice(0, 4).join('\n'));
    }
    // A folder that is unavailable for a moment keeps its previous picture.
    if (w.seen) w.seen.forEach((p, path) => { if (!next.has(path)) next.set(path, p); });
    w.seen = next;
  } catch { /* tried again at the next tick */ }
  w.busy = false;
}
