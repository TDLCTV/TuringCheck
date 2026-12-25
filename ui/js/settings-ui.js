// TuringCheck — the Settings screen made easy to use: big categories, a search over every setting,
// a short plain explanation under each setting, an "on / off" word beside each switch and a way back to the default.
'use strict';

Object.assign(window.I18N.en, {
  set_search: 'Search a setting… (for example: sound, colour, notification)', set_all: 'Show everything', set_all_d: 'Every setting on one page',
  set_changed: 'Changed', set_changed_d: '{n} setting(s) different from the normal value', set_changed_none: 'Every setting has its normal value.',
  set_none: 'No setting matches these words.', set_on: 'On', set_off: 'Off', set_reset: 'Back to the normal value', set_found: '{n} setting(s) found',
  cat_appearance_d: 'Language, colours, size of the text', cat_modules_d: 'Extra tools you can turn off', cat_tests_d: 'What happens when you validate a line',
  cat_files_d: 'Data folder, export, files of the notes', cat_ai_d: 'How the AI finds its instructions', cat_advanced_d: 'For experts: speed and start-up',
  cat_notify_d: 'Messages and sounds when the AI answers', cat_shortcuts_d: 'Keyboard keys and the small pinned window', cat_templates_d: 'Ready-made checklists',
  h_language: 'The language of every text in TuringCheck.', h_theme: 'Dark is restful at night, light is clearer by day.', h_accent: 'The colour of the buttons and of the important things.',
  h_ui_scale: 'Makes everything bigger or smaller.', h_animations: 'Small movements when something changes. Turn off if they bother you.', h_zebra: 'One line out of two is a bit darker, to read more easily.',
  h_archive_on_pass: 'A validated line goes to the Archive and leaves the list.', h_archive_on_resolved: 'A line the AI says it fixed goes to the Archive.',
  h_resolved_action: 'When the AI says "fixed": put it away, or ask you to test again.', h_group_by: 'Puts the checklists of the same version or branch together.',
  h_remove_empty_checklists: 'A checklist with no line left disappears by itself.', h_confirm_delete: 'Asks "are you sure?" before deleting.', confirm_no_note: 'Ask before sending a problem without a note', h_confirm_no_note: 'In the quick tests and the pinned window: the AI will not know what is wrong.', nn_btn: 'Without a note', nn_ask: 'Send it back without a note?', nn_yes: 'Yes, without a note', nn_never: 'Yes, and do not ask again', mod_fold: 'Show or hide the settings of this module',
  h_files_location: 'Where the pictures and files of the notes are stored.', h_attachment_policy: 'What happens to the files of a line once it is finished.',
  h_max_attachment_mb: 'A bigger file is refused.', h_quote_extension: 'The kind of file made when you paste a text as a file.',
  h_guide_style: 'The light one saves tokens. Each project can have its own choice, on its "AI instruction" screen.', h_pointer_mode: 'TuringCheck can write one line in the AI files so the AI knows where to look.', h_custom_instructions: 'Your own rules, added to what the AI reads.',
  h_auto_instructions: 'Every project found in a workspace gets its turingcheck folder and its AI instruction files, without being opened.', h_places_seconds: 'How often TuringCheck looks for new, renamed or copied projects.', h_performance: 'Light: no blur, no animation, fewer checks. Automatic chooses it on a Raspberry Pi.',
  h_refresh_seconds: 'How often TuringCheck looks for changes made by the AI.', h_workspace_scan_depth: 'How deep TuringCheck looks for projects inside a folder.',
  drag_scroll: 'Scrolling while dragging', h_drag_scroll: 'Speed of the page when you hold a line, a section or a checklist near the top or the bottom. 0 turns it off.',
  undo_limit: 'Actions that can be undone', h_undo_limit: 'How many actions Ctrl+Z can take back, until TuringCheck closes. 0 turns it off.',
  h_restore_session: 'Reopens TuringCheck exactly where you left it.', h_notify_enabled: 'A message tells you when the AI adds or answers something.',
  h_notify_style: 'Use "TuringCheck" if Windows shows nothing.', h_notify_style_unix: 'Use "TuringCheck" if the system shows nothing.', h_notify_seconds: 'How long the TuringCheck message stays on screen.', h_notify_sound: 'A short sound with each message.',
  h_notify_volume: 'How loud that sound is.', h_taskbar_badge: 'A small number on the TuringCheck icon: the lines waiting for you.',
  h_hover_keys: 'Press a key while the mouse is on a line to validate it, report a problem…', h_global_shortcuts: 'Keys that work even when TuringCheck is behind another window.',
  h_widget_opacity: 'Lower: you see more of what is behind the small window.', h_overlay_width: 'The width of the small pinned window.',
  h_instruction_claude_md: 'For Claude.', h_instruction_agents_md: 'For Codex and ChatGPT.', h_instruction_gemini_md: 'For Gemini.', h_instruction_copilot: 'For GitHub Copilot.', h_instruction_cursor: 'For Cursor.',
});
Object.assign(window.I18N.fr, {
  set_search: 'Chercher un réglage… (par exemple : son, couleur, notification)', set_all: 'Tout afficher', set_all_d: 'Tous les réglages sur une seule page',
  set_changed: 'Modifiés', set_changed_d: '{n} réglage(s) différent(s) de la valeur normale', set_changed_none: 'Tous les réglages ont leur valeur normale.',
  set_none: 'Aucun réglage ne correspond à ces mots.', set_on: 'Activé', set_off: 'Désactivé', set_reset: 'Revenir à la valeur normale', set_found: '{n} réglage(s) trouvé(s)',
  cat_appearance_d: 'Langue, couleurs, taille du texte', cat_modules_d: 'Outils en plus, que l\'on peut couper', cat_tests_d: 'Ce qui se passe quand on valide une ligne',
  cat_files_d: 'Dossier des données, export, fichiers des notes', cat_ai_d: 'Comment l\'IA trouve ses consignes', cat_advanced_d: 'Pour les experts : vitesse et démarrage',
  cat_notify_d: 'Messages et sons quand l\'IA répond', cat_shortcuts_d: 'Touches du clavier et petite fenêtre épinglée', cat_templates_d: 'Checklists toutes prêtes',
  h_language: 'La langue de tous les textes de TuringCheck.', h_theme: 'Sombre repose les yeux le soir, clair se lit mieux le jour.', h_accent: 'La couleur des boutons et des choses importantes.',
  h_ui_scale: 'Rend tout plus grand ou plus petit.', h_animations: 'Petits mouvements quand quelque chose change. À couper s\'ils gênent.', h_zebra: 'Une ligne sur deux est un peu plus foncée, pour lire plus facilement.',
  h_archive_on_pass: 'Une ligne validée part dans l\'Archive et quitte la liste.', h_archive_on_resolved: 'Une ligne que l\'IA dit avoir corrigée part dans l\'Archive.',
  h_resolved_action: 'Quand l\'IA dit « corrigé » : ranger la ligne, ou vous demander de retester.', h_group_by: 'Met ensemble les checklists de la même version ou de la même branche.',
  h_remove_empty_checklists: 'Une checklist qui n\'a plus de ligne disparaît toute seule.', h_confirm_delete: 'Demande « êtes-vous sûr ? » avant de supprimer.', confirm_no_note: 'Demander avant d\'envoyer un problème sans note', h_confirm_no_note: 'Dans les tests rapides et la fenêtre épinglée : l\'IA ne saura pas ce qui ne va pas.', nn_btn: 'Sans note', nn_ask: 'Envoyer à retravailler sans note ?', nn_yes: 'Oui, sans note', nn_never: 'Oui, ne plus demander', mod_fold: 'Afficher ou cacher les réglages de ce module',
  h_files_location: 'L\'endroit où sont rangés les images et fichiers des notes.', h_attachment_policy: 'Ce que deviennent les fichiers d\'une ligne une fois terminée.',
  h_max_attachment_mb: 'Un fichier plus gros est refusé.', h_quote_extension: 'Le type de fichier créé quand on colle un texte comme fichier.',
  h_guide_style: 'L\'allégé économise des tokens. Chaque projet peut avoir son propre choix, dans son écran « Instruction IA ».', h_pointer_mode: 'TuringCheck peut écrire une ligne dans les fichiers de l\'IA pour qu\'elle sache où regarder.', h_custom_instructions: 'Vos propres règles, ajoutées à ce que lit l\'IA.',
  h_auto_instructions: 'Chaque projet trouvé dans un environnement reçoit son dossier turingcheck et ses fichiers d\'instruction IA, sans être ouvert.', h_places_seconds: 'Tous les combien TuringCheck cherche les projets nouveaux, renommés ou copiés.', h_performance: 'Allégé : ni flou ni animation, moins de vérifications. Automatique le choisit sur un Raspberry Pi.',
  h_refresh_seconds: 'Tous les combien TuringCheck regarde si l\'IA a changé quelque chose.', h_workspace_scan_depth: 'Jusqu\'où TuringCheck cherche des projets dans un dossier.',
  drag_scroll: 'Défilement pendant un déplacement', h_drag_scroll: 'Vitesse de la page quand vous tenez une ligne, une catégorie ou une checklist près du haut ou du bas. 0 : désactivé.',
  undo_limit: 'Actions que l\'on peut annuler', h_undo_limit: 'Combien d\'actions Ctrl+Z peut reprendre, jusqu\'à la fermeture de TuringCheck. 0 : désactivé.',
  h_restore_session: 'Rouvre TuringCheck exactement là où vous l\'avez laissé.', h_notify_enabled: 'Un message vous prévient quand l\'IA ajoute ou répond quelque chose.',
  h_notify_style: 'Choisir « TuringCheck » si Windows n\'affiche rien.', h_notify_style_unix: 'Choisir « TuringCheck » si le système n\'affiche rien.', h_notify_seconds: 'Le temps pendant lequel le message TuringCheck reste à l\'écran.', h_notify_sound: 'Un petit son à chaque message.',
  h_notify_volume: 'La force de ce son.', h_taskbar_badge: 'Un petit nombre sur l\'icône de TuringCheck : les lignes qui vous attendent.',
  h_hover_keys: 'Appuyer sur une touche quand la souris est sur une ligne pour la valider, signaler un problème…', h_global_shortcuts: 'Des touches qui marchent même quand TuringCheck est derrière une autre fenêtre.',
  h_widget_opacity: 'Plus bas : on voit mieux ce qui est derrière la petite fenêtre.', h_overlay_width: 'La largeur de la petite fenêtre épinglée.',
  h_instruction_claude_md: 'Pour Claude.', h_instruction_agents_md: 'Pour Codex et ChatGPT.', h_instruction_gemini_md: 'Pour Gemini.', h_instruction_copilot: 'Pour GitHub Copilot.', h_instruction_cursor: 'Pour Cursor.',
});

/** State of the Settings screen: the category shown and the words searched. */
const SET = { cat: 'appearance', search: '' };

/** Icon of each category of settings. */
const SET_ICONS = { appearance: 'eye', layout: 'side', tags: 'tag', modules: 'layers', updates: 'download', tests: 'check', files: 'paste', ai: 'bot', advanced: 'gear', notify: 'bell', shortcuts: 'bolt', templates: 'list' };

/** Returns a text in lower case without accents, so a search finds "reglage" as well as "réglage". */
function plain(text) {
  return String(text).toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
}

/** Returns true when two setting values are the same (numbers are compared as numbers). */
function sameValue(a, b) {
  return typeof a === 'number' || typeof b === 'number' ? Math.abs(Number(a) - Number(b)) < 1e-9 : String(a) === String(b);
}

/** Returns the names of the settings of a row that differ from their default. */
function changedKeys(row) {
  const s = S.config.settings, d = S.config.defaults || {};
  return $$('[data-set]', row).map((f) => f.dataset.set).filter((k) => k in d && k in s && typeof d[k] !== 'object' && !sameValue(s[k], d[k]));
}

/** Returns true when the list of labels is no longer the one TuringCheck comes with. */
function tagsChanged() {
  const d = (S.config.defaults || {}).tag_catalog;
  const now = S.config.settings.tag_catalog, details = detailsTag();
  // The label "Details wanted" as TuringCheck proposes it is not a change.
  const own = now.filter((x) => !(x.name === details.name && x.rule === details.rule && x.color === details.color && x.quick && x.rule_on && x.rule_ask));
  return !!d && JSON.stringify(d) !== JSON.stringify(own);
}

/** Returns true when a row belongs to the category "Changed"; the list of labels counts as one setting. */
function rowChanged(row) {
  return row.closest('.card').dataset.cat === 'tags' ? tagsChanged() : changedKeys(row).length > 0;
}

/** Counts the settings of the page that differ from their default. */
function countChanged(root) {
  return $$('.card[data-cat]:not([data-cat="tags"]) .set', root).filter(rowChanged).length + (tagsChanged() ? 1 : 0);
}

/** Adds to each setting its plain explanation, the "on / off" word of a switch and the button back to the default. */
function dressRows(root) {
  $$('.set', root).forEach((row) => {
    const field = $('[data-set]', row);
    if (!field) return;
    const key = field.dataset.set;
    const txt = $('.txt', row);
    const hint = t(`h_${key}`);
    if (txt && hint !== `h_${key}` && !$('.help', txt)) txt.insertAdjacentHTML('beforeend', `<small class="help">${esc(hint)}</small>`);
    if (field.type === 'checkbox' && !$('.sw-state', row)) field.closest('label').insertAdjacentHTML('beforebegin', `<span class="sw-state ${field.checked ? 'on' : ''}">${esc(t(field.checked ? 'set_on' : 'set_off'))}</span>`);
    if (changedKeys(row).length && !$('.set-reset', row)) {
      row.insertAdjacentHTML('beforeend', `<button class="icon-btn set-reset" data-reset="${esc(key)}" title="${esc(t('set_reset'))}">${ICON.undo}</button>`);
    }
  });
}

/** Shows the new value of a switch changed outside the Settings screen, without drawing the screen again. */
function syncSetting(key) {
  const root = $('.settings'), field = root && $(`[data-set="${key}"]`, root);
  if (!field) return;
  const row = field.closest('.set');
  field.checked = !!S.config.settings[key];
  $$('.sw-state, .set-reset', row).forEach((el) => el.remove());
  dressRows(root);
  const count = $('.set-cat[data-cat="changed"] small', root);
  if (count) setText(count, t('set_changed_d', { n: countChanged(root) }));
  if (SET.cat === 'changed') filterSettings();
}

/** Shows the category chosen, or every setting that matches the words searched. */
function filterSettings() {
  const root = $('.settings');
  if (!root) return;
  const words = plain(SET.search).split(/\s+/).filter(Boolean);
  const changed = !words.length && SET.cat === 'changed';
  let found = 0;
  $$('.card[data-cat]', root).forEach((card) => {
    const rows = $$('.set', card);
    if (!words.length && !changed) {
      rows.forEach((r) => { r.hidden = false; });
      card.hidden = SET.cat !== 'all' && SET.cat !== card.dataset.cat;
      return;
    }
    const title = plain($('h2', card).textContent);
    let shown = 0;
    rows.forEach((r) => {
      const text = `${title} ${plain(r.textContent)}`;
      r.hidden = changed ? !rowChanged(r) : !words.every((w) => text.includes(w));
      if (!r.hidden) shown++;
    });
    card.hidden = shown === 0;
    found += shown;
  });
  // A search or "Changed" shows the settings it finds inside a folded module, and hides the modules and groups left empty.
  const narrow = words.length > 0 || changed;
  root.classList.toggle('narrow', narrow);
  $$('.mod-card', root).forEach((m) => { m.hidden = narrow && $$('.set', m).every((r) => r.hidden); });
  $$('.mod-group', root).forEach((g) => { g.hidden = narrow && $$('.mod-card', g.nextElementSibling).every((m) => m.hidden); });
  $$('.set-cat', root).forEach((b) => b.classList.toggle('on', !words.length && b.dataset.cat === SET.cat));
  const info = $('.set-info', root);
  if (info) { info.hidden = changed ? found > 0 : !words.length; info.textContent = changed ? t('set_changed_none') : found ? t('set_found', { n: found }) : t('set_none'); }
}

/** Builds the top of the Settings screen: the search field and one big button per category. */
function dressSettings() {
  const root = $('.settings');
  if (!root || $('.set-top', root)) return;
  const cards = $$('.card[data-cat]', root);
  if (!cards.length) return;
  if (!['all', 'changed'].includes(SET.cat) && !cards.some((c) => c.dataset.cat === SET.cat)) SET.cat = cards[0].dataset.cat;
  const tile = (cat, icon, name, desc) => `<button class="set-cat" data-cat="${esc(cat)}"><span class="ic">${ICON[icon] || ICON.gear}</span><span><b>${esc(name)}</b><small>${esc(desc)}</small></span></button>`;
  root.insertAdjacentHTML('afterbegin', `<div class="set-top">
    <label class="search set-search">${ICON.search}<input class="field" data-set-search placeholder="${esc(t('set_search'))}" spellcheck="false" value="${esc(SET.search)}"></label>
    <div class="set-cats">${cards.map((c) => tile(c.dataset.cat, SET_ICONS[c.dataset.cat], $('h2', c).textContent, t(`cat_${c.dataset.cat}_d`))).join('')}${tile('changed', 'edit', t('set_changed'), t('set_changed_d', { n: countChanged(root) }))}${tile('all', 'list', t('set_all'), t('set_all_d'))}</div>
    <div class="hint set-info" hidden></div></div>`);
  dressRows(root);
  filterSettings();
}

// The screen is dressed after each drawing.
const drawScreen = render;
render = function (options) {
  drawScreen(options);
  if (S.view === 'settings') { dressSettings(); if (['tags', 'all', 'changed'].includes(SET.cat)) loadTagUsage(); }
};

document.addEventListener('input', (e) => {
  if (!e.target.matches || !e.target.matches('[data-set-search]')) return;
  SET.search = e.target.value;
  filterSettings();
});

document.addEventListener('click', (e) => {
  const cat = e.target.closest && e.target.closest('.set-cat');
  if (cat) {
    SET.cat = cat.dataset.cat;
    SET.search = '';
    const field = $('[data-set-search]');
    if (field) field.value = '';
    filterSettings();
    if (SET.cat === 'tags') loadTagUsage();
    return;
  }
  const reset = e.target.closest && e.target.closest('[data-reset]');
  if (!reset) return;
  // Back to the default: the field takes the value and saves it like a change made by hand.
  const row = reset.closest('.set');
  if ($$('[data-set]', row).length > 1) {
    // A number and its unit go back together.
    quietSettings(Object.fromEntries(changedKeys(row).map((k) => [k, S.config.defaults[k]]))).then(() => { toast(t('saved'), { id: 'set' }); render(); });
    return;
  }
  const field = $('[data-set]', row);
  const value = (S.config.defaults || {})[reset.dataset.reset];
  if (!field || value === undefined) return;
  if (field.type === 'checkbox') field.checked = !!value; else field.value = value;
  field.dispatchEvent(new Event('change', { bubbles: true }));
}, true);

document.addEventListener('change', (e) => {
  // The word beside a switch follows it at once.
  if (!e.target.matches || !e.target.matches('.set input[type="checkbox"][data-set]')) return;
  const word = $('.sw-state', e.target.closest('.set'));
  if (word) { word.textContent = t(e.target.checked ? 'set_on' : 'set_off'); word.classList.toggle('on', e.target.checked); }
});
