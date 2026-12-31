/* TuringCheck — archive, AI instruction, settings, welcome, drawing */

'use strict';

/** Returns the HTML of one archived line. */
function entryHtml(e, i) {
  return `<div class="card entry ${S.openEntries.has(e.id) ? 'open' : ''}" data-entry="${esc(e.id)}" style="--i:${Math.min(i, 14) + 1}">
    <div class="entry-head" data-act="entry-toggle"><span class="badge ${e.reason === 'ai_resolved' ? 'ai' : e.reason === 'ignored' || e.reason === 'abandoned' ? '' : 'ok'}">${esc(t(`reason_${e.reason}`))}</span>
      <span class="t">${esc(e.item.text)}</span>${tagsHtml(e.item.tags)}
      ${e.item.notes.length ? `<span class="chip">${ICON.note}${e.item.notes.length}</span>` : ''}<span class="from">${esc(e.checklist_title)}${e.version ? ` · v${esc(e.version)}` : ''}</span><time>${esc(when(e.archived_at))}</time>
      <button class="icon-btn" data-act="copy-text" data-text="#${esc(e.item.id)}" title="${esc(t('copy_mention'))}">${ICON.copy}</button><button class="icon-btn" data-act="restore" title="${esc(t('restore'))}">${ICON.undo}</button><button class="icon-btn" data-act="delete-entry" title="${esc(t('delete'))}">${ICON.trash}</button></div>
    <div class="fold"><div><div class="inner">
      ${e.item.steps ? `<div><div class="label">${esc(t('steps'))}</div><div class="pre">${esc(e.item.steps)}</div></div>` : ''}
      ${e.item.expected ? `<div><div class="label">${esc(t('expected'))}</div><div class="pre">${esc(e.item.expected)}</div></div>` : ''}
      ${e.item.notes.map((n) => noteHtml(n, true)).join('') || `<span class="hint">${esc(t('no_notes'))}</span>`}
    </div></div></div></div>`;
}

/** Returns the HTML of the Archive screen. */
function viewArchive() {
  const p = S.project, s = S.config.settings;
  const limit = s.keep_limit_value * (s.keep_limit_unit === 'GB' ? 1073741824 : 1048576);
  const rule = s.attachment_policy === 'delete' ? t('policy_delete_now')
    : s.attachment_policy === 'keep_all' ? `${bytes(p.archive_bytes)} · ${t('no_limit')}` : s.attachment_policy === 'keep_session' ? `${bytes(p.archive_bytes)} · ${t('until_close')}` : `${bytes(p.archive_bytes)} / ${bytes(limit)}`;
  const pct = s.attachment_policy === 'keep_limited' && limit > 0 ? Math.min(100, (p.archive_bytes / limit) * 100) : (p.archive_bytes ? 100 : 0);
  let html = `<div class="toolbar stick"><div class="stats"><div class="stat arch"><b>${S.archive.length}</b><span>${esc(t('entries'))}</span></div></div>
    <div class="quota"><small>${esc(t('kept_files'))} — ${esc(rule)}</small><div class="bar"><i style="width:${pct}%"></i></div></div><span class="spacer"></span>
    <div class="seg">${ARCH_TABS.map((f) => `<button class="${X.archTab === f ? 'on' : ''}" data-act="arch-tab" data-f="${f}">${esc(t(`af_${f}`))}</button>`).join('')}</div>
    ${searchHtml()}
    ${zoomHtml()}${selButtonHtml()}<button class="btn" data-act="export-report">${ICON.report}${esc(t('export_report'))}</button>
    ${S.archive.length ? `<button class="btn danger" data-act="clear-archive">${ICON.trash}${esc(t('clear_archive'))}</button>` : ''}</div>`;
  if (!S.archive.length) return `${html}<div class="empty"><div class="orb">${ICON.archive}</div><h2>${esc(t('archive_empty_t'))}</h2><p>${esc(t('archive_empty_d'))}</p></div>`;
  const rows = S.archive.filter(archTabMatch);
  html += rows.map(entryHtml).join('') || `<div class="empty"><div class="orb">${ICON.search}</div><p>${esc(t('empty_filter'))}</p></div>`;
  return html;
}

/** Returns the HTML of the AI instruction screen. */
function viewAi() {
  const a = S.ai || { text: '', file: '', pointers: [] };
  const any = a.pointers.some((p) => p.present);
  const pointer = (on) => `<span class="badge ${on ? 'ok' : ''}">${esc(t(on ? 'pointer_on' : 'pointer_off'))}</span>`;
  return `<div class="ai-grid"><div class="card ai-doc">${esc(a.text)}</div>
    <div class="card side-card"><b>${esc(t('ai_title'))}</b><span class="hint">${esc(t('ai_intro'))}</span>
      <div><div class="label">${esc(t('instruction_file'))}</div><div class="mono">${esc(a.file)}</div></div>
      ${a.pointers.filter((p) => p.wanted || p.present).map((p) => `<div class="line"><span class="mono">${esc(p.file)}</span>${pointer(p.present)}</div>`).join('')}
      <div><div class="label">${esc(t('guide_project'))}</div><select class="field guide-sel" data-guide>${[['', t('guide_general', { name: t(`guide_${S.config.settings.guide_style}`) })], ['full', t('guide_full')], ['light', t('guide_light')]].map(([v, l]) => `<option value="${v}" ${(a.guide || '') === v ? 'selected' : ''}>${esc(l)}</option>`).join('')}</select>
        <span class="hint">${esc(t(a.light ? 'guide_light_d' : 'guide_full_d'))} ${a.first ? esc(t('guide_size', { n: roundTokens(a.first) })) : ''}</span></div>
      ${inboxCard(a)}
      <button class="btn" data-act="pointers" data-allow="${any ? '0' : '1'}">${esc(t(any ? 'ptr_remove' : 'ptr_add'))}</button>
      <button class="btn primary" data-act="copy-instruction">${ICON.copy}${esc(t('copy'))}</button>
      ${T ? `<button class="btn" data-act="reveal-data">${ICON.folder}${esc(t('open_data_folder'))}</button>` : ''}
      <button class="btn ghost" data-act="view" data-view="settings">${ICON.gear}${esc(t('settings'))}</button>
      <div class="chat-box"><b>${esc(t('chat_title'))}</b><span class="hint">${esc(t('chat_intro'))}</span>
        <button class="btn primary" data-act="chat-copy">${ICON.copy}${esc(t('chat_copy'))}</button>
        <button class="btn" data-act="chat-paste">${ICON.paste}${esc(t('chat_paste'))}</button></div></div></div>`;
}

/** Optional modules, by group: what they rely on. A new module only needs a line here. */
const MODULE_GROUPS = [
  { name: 'code', icon: 'branch', modules: [{ key: 'module_git', access: 'read', options: ['git_stamp', 'git_stale'] }] },
];

/** Returns the badge that tells what a module reaches. */
function accessBadge(access) {
  return `<span class="badge ${access === 'net' ? 'ai' : 'ok'}">${esc(t(`ma_${access}`))}</span>`;
}

/** Modules whose tile is unfolded, kept from one start to the next. */
const MODS_OPEN = new Set((localStorage.getItem('turingcheck.modules') || '').split(',').filter(Boolean));

/** Folds or unfolds the tile of a module in place, and remembers it. */
function foldModule(key, open = !MODS_OPEN.has(key)) {
  if (open) MODS_OPEN.add(key); else MODS_OPEN.delete(key);
  localStorage.setItem('turingcheck.modules', [...MODS_OPEN].join(','));
  const card = $(`.mod-card[data-mod="${key}"]`);
  if (!card) return;
  card.classList.toggle('open', open);
  $('.mod-fold', card).setAttribute('aria-expanded', open);
}

/** Returns the tile of a module: its switch and what it reaches, then its explanation and its settings once unfolded. */
function moduleCard(key, { icon, on, head, badges, options }) {
  const open = MODS_OPEN.has(key);
  return `<div class="mod-card ${open ? 'open' : ''} ${on ? 'on' : ''}" data-mod="${key}">
    <div class="mod-head"><span class="ic">${ICON[icon] || ICON.gear}</span>${head}<button class="icon-btn mod-fold" aria-expanded="${open}" title="${esc(t('mod_fold'))}" aria-label="${esc(t('mod_fold'))}"><span class="chev">${ICON.chev}</span></button></div>
    <div class="mod-badges">${badges}</div>
    <div class="mod-body"><div class="hint">${esc(t(`${key}_hint`))}</div>${on ? options : ''}</div></div>`;
}

document.addEventListener('click', (e) => {
  const head = e.target.closest && e.target.closest('.mod-head, .mod-badges');
  if (!head || e.target.closest('.switch, .set-reset')) return;
  foldModule(head.closest('.mod-card').dataset.mod);
});

// Turning a module on shows its settings at once; before the change is saved and the screen drawn again.
document.addEventListener('change', (e) => {
  const head = e.target.closest && e.target.closest('.mod-head');
  if (head && e.target.type === 'checkbox' && e.target.checked) foldModule(head.closest('.mod-card').dataset.mod, true);
}, true);

/** Returns the optional modules under the title of their group, each with what it reaches and its own settings. */
function modulesHtml(sw) {
  const s = S.config.settings;
  return MODULE_GROUPS.map((g) => `<div class="mod-group"><h3>${ICON[g.icon]}${esc(t(`mg_${g.name}`))}</h3><span class="hint">${esc(t(`mg_${g.name}_d`))}</span></div>
    <div class="mod-grid">${g.modules.map((m) => moduleCard(m.key, { icon: g.icon, on: s[m.key], head: sw(m.key), badges: accessBadge(m.access), options: m.options.map(sw).join('') })).join('')}</div>`).join('');
}

/** Returns the HTML of the Settings screen. */
function viewSettings() {
  const s = S.config.settings, b = S.config.bounds;
  const sw = (key) => `<div class="set"><div class="txt">${esc(t(key))}</div><label class="switch"><input type="checkbox" data-set="${key}" ${s[key] ? 'checked' : ''}><i></i></label></div>`;
  const sel = (key, options, label = key) => `<div class="set"><div class="txt">${esc(t(label))}</div><select class="field" data-set="${key}">${options.map(([v, l]) => `<option value="${v}" ${s[key] === v ? 'selected' : ''}>${esc(l)}</option>`).join('')}</select></div>`;
  const num = (key, extra = '', cls = '') => `<div class="set ${cls}"><div class="txt">${esc(t(key))}<small>${esc(t('range', { min: b[key][0], max: b[key][1] }))}</small></div>
    <input class="field num" data-set="${key}" data-type="num" value="${esc(s[key])}" inputmode="decimal" spellcheck="false">${extra}</div>`;
  const limited = s.attachment_policy === 'keep_limited';
  return `<div class="settings">
    <div class="card" data-cat="appearance"><h2>${esc(t('s_appearance'))}</h2>
      ${sel('language', [['auto', t('lang_auto')], ['en', 'English'], ['fr', 'Français']])}
      ${sel('theme', [['dark', t('theme_dark')], ['light', t('theme_light')], ['auto', t('theme_auto')]])}
      <div class="set"><div class="txt">${esc(t('accent'))}</div><input type="color" data-set="accent" value="${esc(s.accent)}"></div>
      <div class="set"><div class="txt">${esc(t('ui_scale'))}<small>${Math.round(s.ui_scale * 100)} %</small></div><input type="range" data-set="ui_scale" data-type="num" min="${b.ui_scale[0]}" max="${b.ui_scale[1]}" step="0.05" value="${s.ui_scale}"></div>
      ${sw('animations')}${sel('performance', [['auto', t('perf_auto')], ['full', t('perf_full')], ['light', t('perf_light')]])}${sw('zebra')}${sw('markdown')}</div>
    ${layoutSettings(sw, num)}${tagSettings()}
    <div class="card" data-cat="modules"><h2>${esc(t('s_modules'))}</h2><div class="hint" style="margin:-2px 0 10px">${esc(t('modules_hint'))}</div>
      ${modulesHtml(sw)}</div>
    <div class="card" data-cat="tests"><h2>${esc(t('s_tests'))}</h2>${sw('archive_on_pass')}${sw('archive_on_resolved')}
      ${sel('resolved_action', [['archive', t('ra_archive')], ['retest', t('ra_retest')]])}${sel('group_by', [['version_branch', t('gb_version_branch')], ['version', t('gb_version')], ['branch', t('gb_branch')], ['none', t('gb_none')]])}${sw('checks_aside')}${sw('checks_count')}
      ${sw('remove_empty_checklists')}${sw('confirm_delete')}${sw('confirm_no_note')}${num('undo_limit')}${num('drag_scroll')}</div>
    <div class="card" data-cat="files"><h2>${esc(t('s_files'))}</h2>
      ${dataFolderHtml()}
      ${sel('files_location', [['app', t('fl_app')], ['appdata', t('fl_appdata')], ['temp', t('fl_temp')], ['project', t('fl_project')]])}
      ${S.project ? `<div class="set"><div class="txt"><small>${esc(t('files_now'))} <span class="mono">${esc(S.project.files_dir)}</span></small></div></div>` : ''}
      ${sel('attachment_policy', [['delete', t('policy_delete')], ['keep_session', t('policy_keep_session')], ['keep_limited', t('policy_keep_limited')], ['keep_all', t('policy_keep_all')]])}
      <div class="set ${limited ? '' : 'dim'}"><div class="txt">${esc(t('keep_limit'))}<small>${esc(t('keep_limit_d'))} ${esc(t('range', { min: b.keep_limit_value[0], max: b.keep_limit_value[1] }))}</small></div>
        <input class="field num" data-set="keep_limit_value" data-type="num" value="${esc(s.keep_limit_value)}" inputmode="decimal">
        <select class="field" style="width:86px" data-set="keep_limit_unit"><option value="MB" ${s.keep_limit_unit === 'MB' ? 'selected' : ''}>${S.lang === 'fr' ? 'Mo' : 'MB'}</option><option value="GB" ${s.keep_limit_unit === 'GB' ? 'selected' : ''}>${S.lang === 'fr' ? 'Go' : 'GB'}</option></select></div>
      <div class="set ${s.attachment_policy === 'delete' ? 'dim' : ''}"><div class="txt">${esc(t('archive_expire'))}<small>${esc(t('archive_expire_d'))} ${esc(t('range', { min: b.archive_expire_value[0], max: b.archive_expire_value[1] }))}</small></div>
        <input class="field num" data-set="archive_expire_value" data-type="num" value="${esc(s.archive_expire_value)}" inputmode="decimal">
        <select class="field" style="width:110px" data-set="archive_expire_unit"><option value="hours" ${s.archive_expire_unit === 'hours' ? 'selected' : ''}>${esc(t('unit_hours'))}</option><option value="days" ${s.archive_expire_unit === 'days' ? 'selected' : ''}>${esc(t('unit_days'))}</option></select></div>
      ${num('max_attachment_mb')}
      ${sel('quote_extension', [['md', 'Markdown (.md)'], ['txt', 'Text (.txt)']])}</div>
    <div class="card" data-cat="ai"><h2>${esc(t('s_ai'))}</h2>${sel('pointer_mode', [['ask', t('pm_ask')], ['auto', t('pm_auto')], ['never', t('pm_never')]])}${sw('auto_instructions')}${sel('guide_style', [['full', t('guide_full')], ['light', t('guide_light')]])}${sel('inbox_style', inboxChoices())}${num('inbox_cut')}${sw('instruction_claude_md')}${sw('instruction_agents_md')}${sw('instruction_gemini_md')}${sw('instruction_copilot')}${sw('instruction_cursor')}
      <div class="set col"><div class="txt">${esc(t('custom_instructions'))}</div><textarea class="field" rows="3" data-set="custom_instructions" placeholder="${esc(t('custom_ph'))}">${esc(s.custom_instructions)}</textarea></div></div>
    ${extraSettings(sw, sel)}
    ${updateSettings(sw, num)}
    <div class="card" data-cat="advanced"><h2>${esc(t('s_advanced'))}</h2>${num('refresh_seconds')}${num('workspace_scan_depth')}${num('places_seconds')}${sw('restore_session')}</div>
    <div><button class="btn danger" data-act="reset-settings">${ICON.undo}${esc(t('reset_defaults'))}</button></div></div>`;
}

/** Returns the HTML of the welcome screen shown before any project is open. */
function viewWelcome() {
  const step = (n, icon) => `<div class="card" style="--i:${n + 2}"><div class="num">${ICON[icon]}</div><b>${esc(t(`step${n}_t`))}</b><span>${esc(t(`step${n}_d`))}</span></div>`;
  return `<div class="welcome"><div class="empty" style="padding:0"><div class="orb">${ICON.check}</div></div>
    <h2>${esc(t('welcome_title'))}</h2><p class="lead">${esc(t('welcome_text'))}</p>
    <div class="row"><button class="btn primary" data-act="open-project">${ICON.folder}${esc(t('open_project'))}</button><button class="btn" data-act="open-workspace">${ICON.layers}${esc(t('open_workspace'))}</button><button class="btn ghost" data-act="view" data-view="help">${ICON.eye}${esc(t('help'))}</button></div>
    <p class="hint" style="max-width:560px;text-align:center">${esc(t('welcome_which'))}</p>
    <div class="flow view swap" style="overflow:visible;padding:0">${step(1, 'bot')}${step(2, 'list')}${step(3, 'eye')}${step(4, 'archive')}</div></div>`;
}

/** Last known height of each line of the lists, by identifier. */
const SIZES = new Map();

/** Returns the identifier under which the height of a line is kept. */
function sizeKey(el) {
  return el.dataset.item || el.dataset.entry;
}

/** Keeps the height of the lines before a redraw: the ones far from the screen are not measured again by the browser. */
function keepSizes(main) {
  // Exact heights: rounding hundreds of lines would move the page.
  for (const kind of ['.item', '.entry']) {
    let edge = null;
    $$(kind, main).forEach((el) => {
      const css = getComputedStyle(el);
      if (edge === null) edge = ['paddingTop', 'paddingBottom', 'borderTopWidth', 'borderBottomWidth'].reduce((n, k) => n + parseFloat(css[k]), 0);
      const size = parseFloat(css.height) - edge;
      if (size > 0) SIZES.set(sizeKey(el), size);
    });
  }
}

/** Gives the redrawn lines their last known height, so the page stays at the same place. */
function restoreSizes(main) {
  $$('.item, .entry', main).forEach((el) => {
    const size = SIZES.get(sizeKey(el));
    if (size) el.style.containIntrinsicHeight = `auto ${size}px`;
  });
}

/** Last screen that made its entrance, and when: a redraw during the entrance goes on with it instead of cutting it. */
const ENTRANCE = { view: '', at: -1e9, ms: 700 };

/** Redraws the whole window; `swap` plays the entrance animation of a new screen. */
function render({ swap = false } = {}) {
  const now = performance.now(), going = !swap && ENTRANCE.view === S.view && now - ENTRANCE.at < ENTRANCE.ms;
  if (swap) Object.assign(ENTRANCE, { view: S.view, at: now });
  document.documentElement.style.setProperty('--in', `${going ? Math.round(now - ENTRANCE.at) : 0}ms`);
  const main = $('#main');
  const focus = document.activeElement && document.activeElement.dataset ? document.activeElement.dataset.draft : null;
  const caret = focus ? [document.activeElement.selectionStart, document.activeElement.selectionEnd] : null;
  const scroll = $('.view', main) ? $('.view', main).scrollTop : 0;
  const sideScroll = $('.checks-list', main) ? $('.checks-list', main).scrollTop : 0;
  renderSidebar();
  const settings = S.view === 'settings' || S.view === 'help';
  let body;
  if (S.view === 'help') body = viewHelp();
  else if (settings) body = viewSettings();
  else if (!S.project) body = viewWelcome();
  else body = S.view === 'quick' ? viewQuick() : S.view === 'archive' ? viewArchive() : S.view === 'ai' ? viewAi() : viewTests(swap || going);
  const tab = (view, icon, label, count) => `<button class="tab ${S.view === view ? 'on' : ''}" data-act="view" data-view="${view}">${ICON[icon]}${esc(t(label))}${count ? `<span class="count">${count}</span>` : ''}</button>`;
  const p = S.project;
  keepSizes(main);
  main.innerHTML = `<div class="topbar"><button class="icon-btn side-btn" data-act="side-toggle" title="${esc(t(S.config.settings.sidebar_hidden ? 'side_show' : 'side_hide'))} (Ctrl+B)">${ICON.side}</button><div class="who" style="min-width:0"><h1>${esc(settings && !p ? t(S.view === 'help' ? 'help' : 'settings') : p ? p.name : 'TuringCheck')}</h1>${p ? `<div class="path">${esc(p.path)}</div>` : ''}</div>
    ${p ? `${historyHtml()}<div class="tabs"><i class="tab-pill"></i>${tab('tests', 'list', 'tab_tests', p.waiting + p.counts.failed)}${tab('archive', 'archive', 'tab_archive', p.archive_count)}${tab('ai', 'bot', 'tab_ai')}${tab('settings', 'gear', 'settings')}</div>` : ''}</div>
    <div class="stage"><div class="view ${swap || going ? 'swap' : ''}">${body}</div>${checksHtml()}</div>`;
  if ($('.checks-list', main)) $('.checks-list', main).scrollTop = sideScroll;
  $$('[data-draft]', main).forEach((el) => { el.value = el.dataset.draft === 'search' ? S.search : (S.drafts[el.dataset.draft] || ''); });
  restoreSizes(main);
  if (!swap) $('.view', main).scrollTop = scroll;
  if (focus) {
    const el = $$('[data-draft]', main).find((x) => x.dataset.draft === focus);
    if (el) { el.focus(); try { el.setSelectionRange(caret[0], caret[1]); } catch { /* not a text field */ } }
  }
  movePill();
  hydrate();
}

/** Slides the highlighted pill under the active tab. */
function movePill() {
  const pill = $('.tab-pill'), on = $('.tab.on');
  // While the screen is being drawn, the tab of the journal is still missing: the pill would slide at each redraw.
  if (!pill || !on || DRAWING) return;
  const next = { x: on.offsetLeft, w: on.offsetWidth };
  const from = S.pill || next;
  pill.style.transition = 'none';
  pill.style.transform = `translateX(${from.x}px)`;
  pill.style.width = `${from.w}px`;
  pill.getBoundingClientRect();
  pill.style.transition = '';
  pill.style.transform = `translateX(${next.x}px)`;
  pill.style.width = `${next.w}px`;
  S.pill = next;
}
