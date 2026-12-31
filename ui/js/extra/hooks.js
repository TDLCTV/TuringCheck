/* TuringCheck — hooks called by the first part, help, pinned window */

'use strict';

/* ---------- Hooks called by the first part of the interface ---------- */

/** Returns the settings cards of the features of this file. */
function extraSettings(sw, sel) {
  const s = S.config.settings;
  const key = (k) => `<div class="set"><div class="txt">${esc(t(k))}</div><input class="field num" style="width:170px;text-align:left" data-set="${k}" data-type="shortcut" value="${esc(s[k])}" spellcheck="false" autocomplete="off"></div>`;
  const models = S.config.templates || [];
  return `<div class="card" data-cat="notify"><h2>${esc(t('s_notify'))}</h2>${sw('notify_enabled')}${sel('notify_style', [['both', t('ns_both')], ['windows', t('ns_windows')], ['turingcheck', t('ns_turingcheck')]])}
      <div class="set"><div class="txt">${esc(t('notify_seconds'))}<small>${Math.round(s.notify_seconds)} s</small></div><input type="range" data-set="notify_seconds" data-type="num" min="1" max="120" step="1" value="${s.notify_seconds}"></div>${sw('notify_sound')}
      <div class="set"><div class="txt">${esc(t('notify_volume'))}<small>${Math.round(s.notify_volume * 100)} %</small></div><input type="range" data-set="notify_volume" data-type="num" min="0" max="1" step="0.05" value="${s.notify_volume}">
        <button class="btn small" data-act="notify-test">${ICON.bell}${esc(t('notify_test'))}</button></div>${sw('taskbar_badge')}${sel('badge_scope', [['project', t('bs_project')], ['all', t('bs_all')]])}</div>
    <div class="card" data-cat="shortcuts"><h2>${esc(t('s_shortcuts'))}</h2>${sel('hover_keys', [['plain', t('hk_plain')], ['shift', t('hk_shift')], ['alt', t('hk_alt')], ['ctrl', t('hk_ctrl')], ['off', t('hk_off')]])}${sw('global_shortcuts')}${onWindows() ? `${sel('widget_effect', [['none', t('we_none')], ['blur', t('we_blur')], ['acrylic', t('we_acrylic')], ['system', t('we_system')]])}<div class="hint" style="margin:-4px 0 10px">${esc(t('we_hint2'))}</div>` : ''}
      <div class="set"><div class="txt">${esc(t('widget_opacity'))}<small>${Math.round(s.widget_opacity * 100)} % · ${esc(t('overlay_hint'))}</small></div><input type="range" data-set="widget_opacity" data-type="num" min="0.15" max="1" step="0.05" value="${s.widget_opacity}"></div>
      <div class="set"><div class="txt">${esc(t('overlay_width'))}<small>260 – 1200</small></div><input class="field num" data-set="overlay_width" data-type="num" value="${s.overlay_width}" inputmode="numeric"></div>
      <div class="set"><div class="txt"><small>${esc(t('sc_hint'))}</small></div></div>
      ${['shortcut_overlay', 'shortcut_capture', 'shortcut_validate', 'shortcut_fail', 'shortcut_skip', 'shortcut_ignore', 'shortcut_note'].map(key).join('')}</div>
    <div class="card" data-cat="templates"><h2>${esc(t('s_templates'))}</h2>${models.map((m) => `<div class="set" data-template="${esc(m.id)}"><div class="txt">${esc(m.title)}<small>${esc(t('tpl_lines', { n: m.lines }))}${m.mode !== 'simple' && KINDS.includes(m.mode) ? ` · ${esc(t(`${m.mode}_badge`))}` : ''}</small></div>
      <button class="icon-btn" data-act="del-template" title="${esc(t('delete'))}">${ICON.trash}</button></div>`).join('') || `<div class="set"><div class="txt"><small>${esc(t('tpl_empty'))}</small></div></div>`}</div>`;
}

/** Returns the HTML of the help screen: first steps, keys, the MCP tool and where the data lives. */
function viewHelp() {
  const c = S.config, s = c.settings;
  const steps = [1, 2, 3, 4, 5].map((n) => `<div class="set"><div class="txt"><b>${n}. ${esc(t(`help_s${n}_t`))}</b><small>${esc(t(`help_s${n}_d`))}</small></div></div>`).join('');
  const key = (k, label) => `<div class="set"><div class="txt">${esc(t(label))}</div><span class="kbd">${esc(k)}</span></div>`;
  const cmd = c.mcp_path ? `claude mcp add --scope user turingcheck -- "${c.mcp_path}"` : '';
  const codex = c.mcp_path ? `codex mcp add turingcheck -- "${c.mcp_path}"` : '';
  const line = (label, text) => `<div class="label">${esc(label)}</div><div class="mono" style="user-select:all;word-break:break-all">${esc(text)}</div><div><button class="btn small" data-act="copy-text" data-text="${esc(text)}">${ICON.copy}${esc(t('copy'))}</button></div>`;
  return `<div class="settings">
    <div class="card"><h2>${esc(t('help_start'))}</h2>${steps}</div>
    <div class="card"><h2>${esc(t('help_keys'))}</h2>${key('Ctrl+V', 'hk_paste')}${key('Ctrl+Enter', 'hk_send')}${s.hover_keys === 'off' ? '' : key(`${{ plain: '', shift: 'Shift + ', alt: 'Alt + ', ctrl: 'Ctrl + ' }[s.hover_keys]}V  P  I  N`, 'hk_hover')}${key('#  @', 'pick_hint')}${key(t('key_double'), 'hk_edit')}${key('Ctrl / Shift + click', 'hk_select')}${key('Ctrl+C  Ctrl+X  Ctrl+V', 'hk_copy')}${key(`Ctrl + ${t('key_wheel')}`, 'hk_zoom')}${key('Ctrl+B', 'hk_side')}${key('V  P  S  B  I  N  C', 'hk_quick')}${key('1  2  3', 'hk_sev')}
      ${T ? key(s.shortcut_overlay, 'shortcut_overlay') + key(s.shortcut_capture, 'shortcut_capture') + key([s.shortcut_validate, s.shortcut_fail, s.shortcut_skip, s.shortcut_ignore, s.shortcut_note].join('  '), 'hk_global') : ''}</div>
    ${speedCard()}
    <div class="card"><h2>${esc(t('help_mcp'))}</h2><div class="set col"><div class="txt"><small>${esc(t(cmd ? 'help_mcp_d' : 'help_mcp_none'))}</small></div>
      ${cmd ? `${line('Claude Code', cmd)}${line('ChatGPT Codex', codex)}<div class="txt"><small>${esc(t('help_mcp_chatgpt'))}</small></div>` : ''}</div></div>
    <div class="card"><h2>${esc(t('help_rm'))}</h2><div class="set col"><div class="txt"><small>${esc(t('help_rm_d'))}</small></div>
      <div class="txt"><small>${esc(t('help_rm_1'))}</small></div>${line('Claude Code', 'claude mcp list')}${line('ChatGPT Codex', 'codex mcp list')}
      <div class="txt"><small>${esc(t('help_rm_2'))}</small></div>${line('Claude Code', 'claude mcp remove --scope user turingcheck')}${line('ChatGPT Codex', 'codex mcp remove turingcheck')}
      <div class="txt"><small>${esc(t('help_rm_3'))}</small></div></div></div>
    <div class="card"><h2>${esc(t('help_data'))}</h2><div class="set col"><div class="txt"><small>${esc(t('help_data_d'))}</small></div><div class="mono" style="word-break:break-all">${esc(c.data_dir || '')}</div>
      ${T ? `<div><button class="btn small" data-act="open-path" data-text="${esc(c.data_dir || '')}">${ICON.folder}${esc(t('open_data_folder'))}</button></div>` : ''}</div>
      <div class="set"><div class="txt">TuringCheck ${esc(c.version)}<small>${esc(t(s.module_update ? 'help_private_upd' : 'help_private'))}</small><small>${esc(t('help_license'))}</small></div></div></div></div>`;
}

/** Runs the actions of this file; returns true when the action was handled. */
async function extraAction(name, el, ctx) {
  switch (name) {
    case 'quick': quickDo(el.dataset.q); break;
    case 'quick-start': X.quick.checks = false; X.quick.note = false; X.quick.pin = ''; if (S.active) X.quick.id = S.active.item; showView('quick'); break;
    case 'overlay': if (T) T.core.invoke('toggle_overlay'); break;
    case 'sev': { const item = findItem(ctx.checklist, ctx.item); if (item && (await act('set_severity', { checklist: ctx.checklist, item: ctx.item, severity: item.severity === el.dataset.sev ? '' : el.dataset.sev }))) render(); break; }
    case 'toggle-sec': { const key = `${ctx.checklist}|${el.closest('[data-sec]').dataset.sec}`; S.closedSecs.has(key) ? S.closedSecs.delete(key) : S.closedSecs.add(key); render(); break; }
    case 'sec-add': {
      HELD.delete(heldKey('dialog'));
      const out = await modal({ title: t('add_line'), text: t('held_hint'), ok: t('create'), fields: [{ key: 'text', label: t('line_text'), area: true, rows: 2 }], after: heldBox('dialog') });
      if (!out || !out.text.trim()) break;
      if (await addLineWithFiles('dialog', { checklist: ctx.checklist, text: out.text, section: el.closest('[data-sec]').dataset.sec })) render();
      break;
    }
    case 'goto-journal': await gotoJournal(el.dataset.goto); break;
    case 'goto': gotoLine(el.dataset.goto, el.dataset.gnote); break;
    case 'arch-tab': X.archTab = el.dataset.f; sessionSoon(); render(); break;
    case 'speed-test': await speedTest(); break;
    case 'capture': S.active = { checklist: ctx.checklist, item: ctx.item }; startCapture(false); break;
    case 'export-report': exportReport(); break;
    case 'notify-test': { const was = S.config.settings.notify_enabled; S.config.settings.notify_enabled = true; notify('TuringCheck', t('n_test')); S.config.settings.notify_enabled = was; break; }
    case 'del-template': S.config = await api('delete_template', { template: el.closest('[data-template]').dataset.template }); render(); break;
    case 'chat-copy':
      try {
        const text = await api('chat_export', { path: S.project.path, lang: S.lang });
        await navigator.clipboard.writeText(text);
        toast(t('chat_copied'), { type: 'info' });
      } catch (e) { toast(errText(e), { type: 'bad' }); }
      break;
    case 'chat-paste': {
      const out = await modal({ title: t('chat_paste'), text: t('chat_paste_d'), ok: t('chat_apply'), fields: [{ key: 'text', label: t('chat_answer'), area: true, rows: 9, placeholder: '{ "turingcheck": 1, … }' }] });
      if (!out || !out.text.trim()) break;
      try {
        const r = await api('chat_import', { path: S.project.path, text: out.text });
        toast(t('chat_done', { closed: r.closed, notes: r.notes, lists: r.checklists, lines: r.lines }), { type: 'info' });
        if (r.errors.length) toast(`${t('chat_errors')} ${r.errors.join(' · ')}`, { type: 'bad' });
        await poll();
      } catch (e) { toast(String(e).startsWith('chat_no_json') ? t('chat_no_json') : errText(e), { type: 'bad' }); }
      break;
    }
    case 'copy-text':
      try { await navigator.clipboard.writeText(el.dataset.text); toast(t('copied')); } catch { toast(t('copy_failed'), { type: 'bad' }); }
      break;
    case 'open-path': if (T) T.core.invoke('reveal_path', { file: el.dataset.text }); break;
    case 'pointers': if (await act('set_pointer_choice', { allow: el.dataset.allow === '1' })) showView('ai'); break;
    default: return (await groupAction(name, el, ctx)) || dataAction(name, el, ctx);
  }
  return true;
}

document.addEventListener('change', async (e) => {
  if (!e.target.matches || !e.target.matches('[data-guide]')) return;
  if (await act('set_guide', { style: e.target.value })) toast(t('guide_done'), { id: 'set' });
  showView('ai');
});

/** Gives the pinned widget the height of its content; the window never grows past the screen, the view scrolls instead. */
function fitOverlay() {
  document.documentElement.style.setProperty('--ov', `${Math.round((S.config ? S.config.settings.widget_opacity : 0.45) * 100)}%`);
  const q = $('.quick');
  if (!q || !T) return;
  const h = Math.ceil(q.getBoundingClientRect().height) + 26;
  if (h === X.fitH) return;
  X.fitH = h;
  T.core.invoke('overlay_fit', { height: h }).catch(() => {});
}

/** Turns the pinned window into a widget: see-through, sized by its content, more opaque while it has the keyboard, moved with the mouse. */
function initOverlay() {
  document.documentElement.classList.add('overlay');
  document.body.classList.add('overlay');
  S.view = 'quick';
  const focus = (on) => document.body.classList.toggle('focus', on);
  window.addEventListener('focus', () => focus(true));
  window.addEventListener('blur', () => focus(false));
  focus(document.hasFocus());
  let wait = 0;
  const later = () => { clearTimeout(wait); wait = setTimeout(fitOverlay, 30); };
  later();
  new MutationObserver(later).observe($('#main'), { childList: true, subtree: true });
  document.addEventListener('load', later, true);
  document.addEventListener('mousedown', (e) => {
    if (e.button !== 0 || !T || e.target.closest('button, textarea, input, select, a, img, [data-act], .att, .note')) return;
    T.core.invoke('overlay_drag').catch(() => {});
  });
}

/** Starts the features of this file once the interface is ready. */
function initExtras() {
  if (X.overlay) initOverlay();
  if (T && T.event) {
    T.event.listen('shortcut', (e) => onShortcut(e.payload));
    T.event.listen('refresh', () => poll());
  }
  if (T) T.core.invoke('apply_shortcuts').catch(() => {});
  refreshBadges();
  if (!X.overlay) {
    document.addEventListener('mouseover', (e) => { const line = e.target.closest && e.target.closest('.item[data-item]'); X.hover = line ? line.dataset.item : ''; });
    document.addEventListener('mouseleave', () => { X.hover = ''; });
    document.addEventListener('scroll', sessionSoon, true);
    document.addEventListener('keyup', sessionSoon);
    if (T && T.event) T.event.listen('capture-line', async (e) => {
      const l = e.payload || {};
      if (typeof l.path !== 'string' || typeof l.checklist !== 'string' || typeof l.item !== 'string') return;
      if (!S.project || S.project.path.toLowerCase() !== l.path.toLowerCase()) await openProject(l.path);
      if (S.view === 'quick') S.view = 'tests';
      S.active = { checklist: l.checklist, item: l.item };
      startCapture(!!l.back, { checklist: l.checklist, item: l.item, note: '' });
    });
    // The window asks before it closes: what is being written is saved first.
    if (T && T.event) T.event.listen('closing', async () => { await saveSession(); T.core.invoke('quit').catch(() => {}); });
    // In the program the tick comes from the engine; in a browser a timer is enough.
    if (T && T.event) T.event.listen('watch', () => background('watch', watchProjects));
    else setInterval(() => background('watch', watchProjects), 1000);
    watchProjects();
  }
}
