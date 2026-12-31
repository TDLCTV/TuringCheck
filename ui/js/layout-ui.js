/* TuringCheck — size of each part of the window, left column, and projects hidden in a workspace. */

'use strict';

Object.assign(ICON, {
  side: P('<rect x="3.5" y="5" width="17" height="14" rx="2.5"/><path d="M9.5 5v14"/>'), select: P('<rect x="4" y="4" width="11" height="11" rx="2.5" stroke-dasharray="3 2.2"/><path d="M12 18l2.8 2.8L20.5 14"/>'),
  eyeoff: P('<path d="M4 4l16 16"/><path d="M9.5 5.9A9.6 9.6 0 0 1 12 5.5c6 0 9.5 6.5 9.5 6.5a17 17 0 0 1-3 3.7M6 7.8A16.5 16.5 0 0 0 2.5 12S6 18.5 12 18.5a9 9 0 0 0 4-.9"/>'), minus: P('<path d="M5 12h14"/>'), download: P('<path d="M12 4v11M7 10.5l5 5 5-5M5 20h14"/>'),
});
Object.assign(window.I18N.en, {
  s_layout: 'Sizes and areas', cat_layout_d: 'Zoom of the lists, width of the columns', lists_scale: 'Size of the lists', top_scale: 'Size of the bars on top', sidebar_width: 'Width of the left column', sidebar_hidden: 'Hide the left column', ai_side_width: 'Width of the right column (AI instruction)', zoom_wheel: 'Ctrl + mouse wheel changes the size of the lists', zoom_step: 'Step of this zoom', pinch_zoom: 'Pinching with two fingers changes the size of the lists', pinch_speed: 'Speed of the pinch', sticky_add: 'Keep the "add a line" field on the screen', hidden_silent: 'Hidden projects stay silent',
  h_lists_scale: 'Only the checklists, their lines and notes; the buttons on top keep their size.', h_top_scale: 'The tabs, filters and buttons above the lists.', h_sidebar_width: 'In pixels. You can also drag its edge with the mouse; a double click gives the normal width back.', h_sidebar_hidden: 'The button on the top left, or Ctrl+B, does the same.', h_ai_side_width: 'In pixels. You can also drag its edge.', h_zoom_wheel: 'Hold Ctrl and turn the wheel above the lists.', h_pinch_zoom: 'On a touchpad or a touch screen, above the lists. Some touchpads (many keyboards with a touchpad) act as a simple mouse and send no pinch: hold Ctrl and scroll with two fingers instead.', h_pinch_speed: '1 follows your fingers; 2 goes twice as fast.', h_sticky_add: 'The field stays at the bottom of the window while its checklist is on the screen.', h_zoom_step: '0.05 changes the size by 5 % at each notch.', h_hidden_silent: 'A project you hid is left out of the counters, the notifications and "To do now".',
  zoom_out: 'Smaller lists (Ctrl + wheel)', zoom_in: 'Bigger lists (Ctrl + wheel)', zoom_reset: 'Back to 100 %', side_hide: 'Hide the left column', side_show: 'Show the left column', grip_hint: 'Drag to resize; double click for the normal size', hk_side: 'Show or hide the left column', hk_zoom: 'Size of the lists', hk_edit: 'Edit a line, a title or a note', key_wheel: 'wheel', key_double: 'Double click',
  proj_hide: 'Hide in this workspace', proj_unhide: 'Show again', proj_hidden: '{n} project(s) hidden. Right-click the workspace to find them.', proj_shown: '{n} project(s) shown again', ws_show: 'Show everything ({n} hidden)', ws_filter: 'Hide the masked projects again', ws_unhide_all: 'Remove all from the mask', ws_masked: '{n} hidden', copy_folder: 'Copy the path', ws_removed: 'Workspace removed from the list',
});
Object.assign(window.I18N.fr, {
  s_layout: 'Tailles et zones', cat_layout_d: 'Zoom des listes, largeur des colonnes', lists_scale: 'Taille des listes', top_scale: 'Taille des barres du haut', sidebar_width: 'Largeur de la colonne de gauche', sidebar_hidden: 'Cacher la colonne de gauche', ai_side_width: 'Largeur de la colonne de droite (Consigne IA)', zoom_wheel: 'Ctrl + molette change la taille des listes', zoom_step: 'Pas de ce zoom', pinch_zoom: 'Pincer avec deux doigts change la taille des listes', pinch_speed: 'Vitesse du pincement', sticky_add: 'Garder le champ d\'ajout de ligne à l\'écran', hidden_silent: 'Les projets cachés restent silencieux',
  h_lists_scale: 'Seulement les checklists, leurs lignes et leurs notes ; les boutons du haut gardent leur taille.', h_top_scale: 'Les onglets, les filtres et les boutons au-dessus des listes.', h_sidebar_width: 'En pixels. On peut aussi tirer son bord à la souris ; un double-clic redonne la largeur normale.', h_sidebar_hidden: 'Le bouton en haut à gauche, ou Ctrl+B, fait la même chose.', h_ai_side_width: 'En pixels. On peut aussi tirer son bord.', h_zoom_wheel: 'Tenez Ctrl et tournez la molette au-dessus des listes.', h_pinch_zoom: 'Sur un pavé tactile ou un écran tactile, au-dessus des listes. Certains pavés (souvent ceux des claviers) se comportent comme une simple souris et n\'envoient aucun pincement : maintenez alors Ctrl et faites défiler à deux doigts.', h_pinch_speed: '1 suit vos doigts ; 2 va deux fois plus vite.', h_sticky_add: 'Le champ reste en bas de la fenêtre tant que sa checklist est à l\'écran.', h_zoom_step: '0,05 change la taille de 5 % à chaque cran.', h_hidden_silent: 'Un projet caché ne compte plus dans les compteurs, les notifications et « À faire maintenant ».',
  zoom_out: 'Listes plus petites (Ctrl + molette)', zoom_in: 'Listes plus grandes (Ctrl + molette)', zoom_reset: 'Revenir à 100 %', side_hide: 'Cacher la colonne de gauche', side_show: 'Afficher la colonne de gauche', grip_hint: 'Tirer pour redimensionner ; double-clic pour la taille normale', hk_side: 'Afficher ou cacher la colonne de gauche', hk_zoom: 'Taille des listes', hk_edit: 'Modifier une ligne, un titre ou une note', key_wheel: 'molette', key_double: 'Double-clic',
  proj_hide: 'Cacher dans cet environnement', proj_unhide: 'Réafficher', proj_hidden: '{n} projet(s) caché(s). Clic droit sur l\'environnement pour les retrouver.', proj_shown: '{n} projet(s) réaffiché(s)', ws_show: 'Afficher tout ({n} caché(s))', ws_filter: 'Recacher les projets masqués', ws_unhide_all: 'Tout retirer du masque', ws_masked: '{n} caché(s)', copy_folder: 'Copier le chemin', ws_removed: 'Environnement retiré de la liste',
});

/** Screens whose lists follow their own zoom. */
const ZOOMED = ['tests', 'archive', 'journal', 'now'];

/** Applies the sizes chosen in the settings to the page. */
function applyLayout() {
  const s = S.config.settings, root = document.documentElement.style;
  root.setProperty('--lists', s.lists_scale);
  root.setProperty('--top', s.top_scale);
  root.setProperty('--side', `${s.sidebar_width}px`);
  root.setProperty('--ai-side', `${s.ai_side_width}px`);
  root.setProperty('--checks', `${s.checks_width}px`);
  document.body.classList.toggle('side-hidden', s.sidebar_hidden);
  document.body.classList.toggle('sticky-add', s.sticky_add);
  $$('[data-act="zoom-reset"]').forEach((b) => { b.textContent = `${Math.round(s.lists_scale * 100)} %`; });
}

/** Saves settings changed by a gesture, without any message; the engine still checks every value. */
async function quietSettings(changes) {
  Object.assign(S.config.settings, changes);
  applyLayout();
  try { S.config = await api('set_settings', { settings: { ...S.config.settings, ...changes } }); } catch (e) { toast(errText(e), { type: 'bad' }); }
  applyLayout();
}

/** Prepares the screen just drawn: its own zoom and the handles that resize it. */
function dressLayout() {
  const view = $('#main .view');
  if (!view) return;
  view.classList.toggle('zoomed', ZOOMED.includes(S.view));
  $$('.grip').forEach((g) => { g.title = t('grip_hint'); });
  const top = $('#main .topbar');
  if (top && !$('.grip', top)) top.insertAdjacentHTML('beforeend', `<div class="grip grip-top" data-grip="top_scale" title="${esc(t('grip_hint'))}"></div>`);
  const grid = $('.ai-grid', view);
  if (grid && !$('.grip', grid)) grid.insertAdjacentHTML('beforeend', `<div class="grip grip-ai" data-grip="ai_side_width" title="${esc(t('grip_hint'))}"></div>`);
}

/** Returns the buttons that make the lists smaller or bigger. */
function zoomHtml() {
  return `<div class="seg zoom-seg"><button data-act="zoom-out" title="${esc(t('zoom_out'))}">${ICON.minus}</button><button data-act="zoom-reset" title="${esc(t('zoom_reset'))}">${Math.round(S.config.settings.lists_scale * 100)} %</button><button data-act="zoom-in" title="${esc(t('zoom_in'))}">${ICON.plus}</button></div>`;
}

/** Changes the size of the lists; the line at the height `y` of the window stays under the mouse. */
function setListScale(value, y) {
  const s = S.config.settings, [min, max] = S.config.bounds.lists_scale;
  const next = Math.round(Math.min(max, Math.max(min, value)) * 1000) / 1000;
  const view = $('#main .view');
  if (next === s.lists_scale || !view) return;
  const box = view.getBoundingClientRect(), bar = $('.toolbar', view);
  const zoom = s.ui_scale, above = bar ? bar.getBoundingClientRect().height / zoom : 0;
  const mouse = (y === undefined ? 0 : (y - box.top) / zoom) - above;
  const place = view.scrollTop + mouse;
  const ratio = next / s.lists_scale;
  s.lists_scale = next;
  applyLayout();
  view.scrollTop = Math.max(0, place * ratio - mouse);
  clearTimeout(setListScale.timer);
  setListScale.timer = setTimeout(() => quietSettings({ lists_scale: S.config.settings.lists_scale }), 400);
}

/** A pinch being made: the size it asks for (0: none), its height in the window, the distance between two fingers. */
const PINCH = { value: 0, y: 0, gap: 0, frame: 0, timer: 0 };

/** Multiplies the size of the lists during a pinch; the page is drawn once per frame. */
function pinchBy(factor, y) {
  const [min, max] = S.config.bounds.lists_scale;
  // The exact size is kept aside: the smallest moves would be lost in the rounding.
  PINCH.value = Math.min(max, Math.max(min, (PINCH.value || S.config.settings.lists_scale) * factor));
  PINCH.y = y;
  clearTimeout(PINCH.timer);
  const draw = () => { PINCH.frame = 0; if (PINCH.value) setListScale(PINCH.value, PINCH.y); };
  PINCH.timer = setTimeout(() => { cancelAnimationFrame(PINCH.frame); draw(); PINCH.value = 0; }, 300);
  if (!PINCH.frame) PINCH.frame = requestAnimationFrame(draw);
}

/** Returns true when a gesture on this element may change the size of the lists. */
function canZoom(target) {
  return !X.overlay && !X.editor && !!S.config && !!target.closest && !!target.closest('#main .view.zoomed');
}

/** Returns the distance between two fingers and the height of their middle. */
function fingers(e) {
  const [a, b] = e.touches;
  return { gap: Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY), y: (a.clientY + b.clientY) / 2 };
}

document.addEventListener('touchstart', (e) => {
  PINCH.gap = e.touches.length === 2 && canZoom(e.target) && S.config.settings.pinch_zoom ? fingers(e).gap : 0;
}, { passive: true });
document.addEventListener('touchmove', (e) => {
  if (!PINCH.gap || e.touches.length !== 2) return;
  if (e.cancelable) e.preventDefault();
  const now = fingers(e);
  pinchBy((now.gap / PINCH.gap) ** S.config.settings.pinch_speed, now.y);
  PINCH.gap = now.gap || PINCH.gap;
}, { passive: false });
document.addEventListener('touchend', () => { PINCH.gap = 0; });

document.addEventListener('wheel', (e) => {
  if (!e.ctrlKey || !canZoom(e.target)) return;
  // A touchpad sends its pinch as a wheel with Ctrl, without the whole notches (120) of a mouse.
  const notch = Math.abs(e.wheelDeltaY) >= 120 && e.wheelDeltaY % 120 === 0;
  if (!S.config.settings[notch ? 'zoom_wheel' : 'pinch_zoom']) return;
  e.preventDefault();
  if (!notch) pinchBy(Math.exp((-e.deltaY / 100) * S.config.settings.pinch_speed), e.clientY);
  else if (e.deltaY) setListScale(S.config.settings.lists_scale - Math.sign(e.deltaY) * S.config.settings.zoom_step, e.clientY);
}, { passive: false });

/* ---------- Handles ---------- */

/** Returns the value a handle gives for a move of the mouse, inside the limits of the setting. */
function gripValue(key, start, dx, dy) {
  const [min, max] = S.config.bounds[key], zoom = S.config.settings.ui_scale;
  // The columns never take the whole window.
  const room = key === 'sidebar_width' ? Math.max(min, innerWidth / zoom - 420) : ['ai_side_width', 'checks_width'].includes(key) ? Math.max(min, innerWidth / zoom - 620) : max;
  const raw = key === 'top_scale' ? start + dy / 160 : start + (['ai_side_width', 'checks_width'].includes(key) ? -dx : dx) / zoom;
  return Math.min(max, room, Math.max(min, key === 'top_scale' ? Math.round(raw * 100) / 100 : Math.round(raw)));
}

document.addEventListener('pointerdown', (e) => {
  const grip = e.target.closest && e.target.closest('[data-grip]');
  if (!grip || e.button !== 0) return;
  e.preventDefault();
  const key = grip.dataset.grip, start = S.config.settings[key], x = e.clientX, y = e.clientY;
  let moved = false;
  document.body.classList.add('resizing');
  const move = (m) => {
    if (!moved && Math.abs(m.clientX - x) + Math.abs(m.clientY - y) < 3) return;
    moved = true;
    S.config.settings[key] = gripValue(key, start, m.clientX - x, m.clientY - y);
    applyLayout();
    movePill();
  };
  const end = () => {
    document.removeEventListener('pointermove', move);
    document.removeEventListener('pointerup', end);
    document.removeEventListener('pointercancel', end);
    document.body.classList.remove('resizing');
    if (moved) quietSettings({ [key]: S.config.settings[key] });
  };
  document.addEventListener('pointermove', move);
  document.addEventListener('pointerup', end);
  document.addEventListener('pointercancel', end);
});

document.addEventListener('dblclick', async (e) => {
  const grip = e.target.closest && e.target.closest('[data-grip]');
  if (!grip) return;
  await quietSettings({ [grip.dataset.grip]: S.config.defaults[grip.dataset.grip] });
  movePill();
});

/** Shows or hides the left column. The rest of the window stays as it is: nothing is drawn again. */
async function toggleSide() {
  $$('#sidebar .fresh').forEach((el) => el.classList.remove('fresh'));
  // What comes under a mouse that did not move plays no hover effect.
  calmRedraw();
  await quietSettings({ sidebar_hidden: !S.config.settings.sidebar_hidden });
  calmRedraw();
  const button = $('#main .side-btn');
  if (button) button.title = `${t(S.config.settings.sidebar_hidden ? 'side_show' : 'side_hide')} (Ctrl+B)`;
  syncSetting('sidebar_hidden');
  S.pill = null;
  movePill();
}

document.addEventListener('keydown', (e) => {
  if (!(e.ctrlKey || e.metaKey) || e.shiftKey || e.altKey || e.key.toLowerCase() !== 'b' || X.overlay || X.editor || $('.veil')) return;
  e.preventDefault();
  toggleSide();
});

/** Returns the settings card of the sizes. */
function layoutSettings(sw, num) {
  const s = S.config.settings, b = S.config.bounds;
  const scale = (key) => `<div class="set"><div class="txt">${esc(t(key))}<small>${Math.round(s[key] * 100)} %</small></div><input type="range" data-set="${key}" data-type="num" min="${b[key][0]}" max="${b[key][1]}" step="0.05" value="${s[key]}"></div>`;
  return `<div class="card" data-cat="layout"><h2>${esc(t('s_layout'))}</h2>${scale('lists_scale')}${sw('zoom_wheel')}${num('zoom_step')}${sw('pinch_zoom')}${num('pinch_speed')}${sw('sticky_add')}${scale('top_scale')}${num('sidebar_width')}${sw('sidebar_hidden')}${num('ai_side_width')}${num('checks_width')}${sw('hidden_silent')}</div>`;
}

/* ---------- Projects hidden in a workspace ---------- */

/** Returns the small button that tells how many projects a workspace hides, and shows them. */
function hiddenHtml(w) {
  const n = w.projects.filter((p) => p.hidden).length;
  return n ? `<button class="side-masked" data-act="ws-mask" title="${esc(t(w.show_hidden ? 'ws_filter' : 'ws_show', { n }))}">${w.show_hidden ? ICON.eye : ICON.eyeoff}${esc(t('ws_masked', { n }))}</button>` : '';
}

/** Hides projects in a workspace, or shows them again, with a way back. */
async function hideProjects(workspace, paths, hidden) {
  const send = async (on) => { try { S.config = await api('hide_projects', { workspace, paths, hidden: on }); } catch (e) { toast(errText(e), { type: 'bad' }); return false; } render(); refreshBadges(); return true; };
  if (await send(hidden)) toast(t(hidden ? 'proj_hidden' : 'proj_shown', { n: paths.length }), { id: 'mask', action: { label: t('undo'), fn: () => send(!hidden) } });
}

/** Folds or unfolds a workspace of the left column; the choice is kept between two starts. */
async function foldWorkspace(w) {
  X.foldSeq = (X.foldSeq || 0) + 1;
  w.folded = !w.folded;
  renderSidebar();
  try { await api('fold_workspace', { path: w.path, on: w.folded }); } catch (e) { toast(errText(e), { type: 'bad' }); }
}

/** Shows the hidden projects of a workspace for now, or filters them again. */
async function showHidden(w) {
  try { S.config = await api('show_hidden', { path: w.path, on: !w.show_hidden }); } catch (e) { toast(errText(e), { type: 'bad' }); return; }
  render();
}

/** Returns the menu of a project of the left column. */
function projectMenu(path, w) {
  const p = placeOf(path) || {};
  const inside = w && w.projects.find((x) => x.path === path);
  return [
    { label: t('open'), icon: 'folder', cls: 'strong', fn: () => openProject(path) },
    tagEntry({ paths: [path] }),
    ...(inside ? [{ label: t(inside.hidden ? 'proj_unhide' : 'proj_hide'), icon: inside.hidden ? 'eye' : 'eyeoff', fn: () => hideProjects(w.path, [path], !inside.hidden) }] : []),
    '-',
    markEntry(path, p.name || path),
    { label: t('copy_folder'), icon: 'copy', fn: () => copyText(p.path || path) },
    ...(T ? [{ label: t('show_in_folder'), icon: 'folder', fn: () => T.core.invoke('reveal_path', { file: path }).catch((e) => toast(errText(e), { type: 'bad' })) }] : []),
    ...(w ? [] : [{ label: t('remove_from_list'), icon: 'x', cls: 'danger', fn: () => removeProjects([path]) }]),
  ];
}

/** Returns the menu of a workspace. */
function workspaceMenu(w) {
  const masked = w.projects.filter((p) => p.hidden).map((p) => p.path);
  return [
    { label: t(w.folded ? 'ws_unfold' : 'ws_fold'), icon: 'chev', cls: 'strong', fn: () => foldWorkspace(w) },
    ...(masked.length ? [{ label: t(w.show_hidden ? 'ws_filter' : 'ws_show', { n: masked.length }), icon: w.show_hidden ? 'eyeoff' : 'eye', fn: () => showHidden(w) }, { label: t('ws_unhide_all'), icon: 'undo', fn: () => hideProjects(w.path, masked, false) }, '-'] : []),
    tagEntry({ paths: [w.path] }),
    { label: t('copy_folder'), icon: 'copy', fn: () => copyText(w.path) },
    { label: t('remove_from_list'), icon: 'x', cls: 'danger', fn: () => removeWorkspace(w.path) },
  ];
}

/** Removes a workspace from the list (never from the disk), with a way back. */
async function removeWorkspace(path) {
  S.config = await api('remove_workspace', { path });
  render();
  toast(t('ws_removed'), { action: { label: t('undo'), fn: async () => { S.config = await api('add_workspace', { path }); render(); } } });
}

document.addEventListener('contextmenu', (e) => {
  const side = e.target.closest && e.target.closest('#sidebar');
  if (!side) return;
  const el = e.target.closest('.ws'), w = el && S.config.workspaces.find((x) => x.path === el.dataset.path);
  const proj = e.target.closest('.proj[data-path]');
  if (!proj && !w) return;
  e.preventDefault();
  e.stopPropagation();
  showMenu(e.clientX, e.clientY, proj ? projectMenu(proj.dataset.path, w) : workspaceMenu(w));
}, true);

/** Runs the actions of the labels, of the selection, of the sizes and of the updates; returns true when one was handled. */
async function toolAction(name, el, ctx) {
  const step = S.config.settings.zoom_step;
  const w = el.closest('.ws') && S.config.workspaces.find((x) => x.path === el.closest('.ws').dataset.path);
  switch (name) {
    case 'zoom-in': setListScale(S.config.settings.lists_scale + step); return true;
    case 'zoom-out': setListScale(S.config.settings.lists_scale - step); return true;
    case 'zoom-reset': setListScale(1); return true;
    case 'side-toggle': toggleSide(); return true;
    case 'ws-mask': showHidden(w); return true;
    case 'ws-fold': foldWorkspace(w); return true;
    case 'unhide-project': hideProjects(w.path, [el.closest('[data-path]').dataset.path], false); return true;
    case 'tag-menu': {
      const r = el.getBoundingClientRect(), target = tagTarget(el);
      if (target) showMenu(r.left, r.bottom + 4, tagMenu(target));
      return true;
    }
    case 'untag': {
      const target = tagTarget(el);
      if (target) changeTags(target, { remove: [el.closest('[data-tag]').dataset.tag] });
      return true;
    }
    default: return selAction(name, el) || (await tagAction(name, el)) || updateAction(name);
  }
}
