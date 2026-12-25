// TuringCheck — undo and redo, the sections of a checklist (order, pins, moves), and the data of the program:
// where it is kept, export and import.
'use strict';

Object.assign(window.I18N.en, {
  undo_tip: 'Undo: {what} (Ctrl+Z)', redo_tip: 'Redo: {what} (Ctrl+Y)', undo_none: 'Nothing to undo', redo_none: 'Nothing to redo', undone: 'Undone: {what}', redone: 'Redone: {what}',
  err_nothing_undo: 'Nothing to undo.', err_nothing_redo: 'Nothing to redo.', err_undo_conflict: 'This action cannot be taken back: the line changed since. The actions before it still can.',
  u_other: 'last action', u_create_checklist: 'new checklist', u_update_checklist: 'checklist changed', u_delete_checklist: 'checklist deleted', u_set_pinned: 'checklist pin', u_archive_checklist: 'checklist archived', u_set_section: 'section of a line', u_set_zone: 'zone of a line',
  u_journal_add: 'journal entry added', u_journal_update: 'journal entry changed', u_journal_delete: 'journal entry deleted', u_idea_to_line: 'idea made a line', u_place_item: 'line moved', u_move_item: 'line moved', u_reorder_checklists: 'order of the checklists',
  u_add_item: 'line added', u_update_item: 'line changed', u_delete_item: 'line deleted', u_set_status: 'answer given to a line', u_set_severity: 'severity', u_set_tags: 'labels', u_ignore_item: 'line ignored', u_abandon_item: 'line abandoned', u_ack_highlight: 'message read',
  u_attach_png: 'file added', u_attach_quote: 'file added', u_attach_files: 'file added', u_attach_data: 'file added', u_paste: 'file added', u_delete_attachment: 'file deleted', u_add_note: 'note added', u_update_note: 'note changed', u_delete_note: 'note deleted',
  u_restore_entry: 'line restored', u_delete_entry: 'archived line deleted', u_clear_archive: 'archive emptied', u_create_from_template: 'new checklist', u_pin_section: 'section pin', u_move_section: 'section moved', u_import_data: 'import',
  sec_new: 'New section', sec_name: 'Name of the section', sec_pin: 'Pin (keep it when empty)', sec_unpin: 'Unpin', sec_pinned: 'Pinned: stays when it is empty', sec_menu: 'Section', sec_up: 'Move up', sec_down: 'Move down', sec_to: 'Move to "{name}"', err_section_missing: 'This section no longer exists.',
  data_where: 'Folder of the TuringCheck data', data_where_d: 'Settings, models and, by default, the files of the notes. The checklists stay in each project.', data_change: 'Change…', data_beside: 'Next to the program', data_user: 'In my Windows account', data_user_unix: 'In my user account', data_custom: 'In a folder I choose',
  data_old: 'The data of the present folder', data_old_keep: 'Keep a copy there', data_old_remove: 'Delete it once the new folder is in use', data_restart: 'TuringCheck copies the data, then restarts.', data_done: 'Data folder changed. Restart TuringCheck to use it.',
  data_exists_q: 'This folder already holds TuringCheck data', data_exists_d: 'TuringCheck can use it as it is. The present settings are not copied, and the present folder stays where it is.', data_exists_ok: 'Use this folder',
  err_data_folder: 'This folder cannot be used: it must exist, accept files, and not be inside the present one.', err_data_forced: 'The variable TURINGCHECK_DATA already sets the folder.', err_data_copy: 'The copy failed. Nothing was changed.',
  set_io: 'Settings of TuringCheck: save or load', set_io_d: 'Theme, sizes, shortcuts, labels, models… in one file, to find them again on another computer. No checklist inside.', set_exp_btn: 'Save my settings…', set_imp_btn: 'Load settings…', set_exp_done: 'Settings exported', set_imp_q: 'Replace the settings?', set_imp_d: 'Your present settings are replaced by those of the file. Projects and checklists do not change; the models are added.', set_imp_done: 'Settings imported', set_imp_kept: 'Not taken from the file, for safety (your own values are kept): {list}',
  data_io: 'Projects: export or import', data_io_d: 'Checklists, notes, files and archive of your projects in one .zip file: to keep a copy, or to move to another computer.', export_btn: 'Export…', import_btn: 'Import…',
  exp_scope: 'What to export', exp_project: 'This project: {name}', exp_all: 'All known projects', exp_files: 'Pictures and files of the notes', exp_settings: 'Settings, models and list of projects', yes: 'Yes', no: 'No', exp_where: 'File to write', exp_done: 'Exported: {n} project(s), {size}',
  imp_where: 'File to import', imp_text: 'Only what is missing is added: nothing is replaced or deleted.', imp_row: '{name}: {lines} line(s), {archived} archived', imp_into: 'Import into', imp_each: 'Each project into the one of the same name', imp_settings: 'Replace my settings with those of the file',
  imp_done: 'Imported: {lines} line(s), {archived} archived, {files} file(s)', imp_skipped: 'Not imported, open these projects first: {list}', err_import_file: 'This file is not a TuringCheck export.', err_import_newer: 'This file comes from a newer version of TuringCheck.', err_export: 'The file could not be written.',
});
Object.assign(window.I18N.fr, {
  undo_tip: 'Annuler : {what} (Ctrl+Z)', redo_tip: 'Rétablir : {what} (Ctrl+Y)', undo_none: 'Rien à annuler', redo_none: 'Rien à rétablir', undone: 'Annulé : {what}', redone: 'Rétabli : {what}',
  err_nothing_undo: 'Rien à annuler.', err_nothing_redo: 'Rien à rétablir.', err_undo_conflict: 'Cette action ne peut plus être reprise : la ligne a changé depuis. Celles d\'avant peuvent encore l\'être.',
  u_other: 'dernière action', u_create_checklist: 'nouvelle checklist', u_update_checklist: 'checklist modifiée', u_delete_checklist: 'checklist supprimée', u_set_pinned: 'épingle d\'une checklist', u_archive_checklist: 'checklist archivée', u_set_section: 'catégorie d\'une ligne', u_set_zone: 'zone d\'une ligne',
  u_journal_add: 'entrée de journal ajoutée', u_journal_update: 'entrée de journal modifiée', u_journal_delete: 'entrée de journal supprimée', u_idea_to_line: 'idée devenue ligne', u_place_item: 'ligne déplacée', u_move_item: 'ligne déplacée', u_reorder_checklists: 'ordre des checklists',
  u_add_item: 'ligne ajoutée', u_update_item: 'ligne modifiée', u_delete_item: 'ligne supprimée', u_set_status: 'réponse donnée à une ligne', u_set_severity: 'gravité', u_set_tags: 'étiquettes', u_ignore_item: 'ligne ignorée', u_abandon_item: 'ligne abandonnée', u_ack_highlight: 'message lu',
  u_attach_png: 'fichier ajouté', u_attach_quote: 'fichier ajouté', u_attach_files: 'fichier ajouté', u_attach_data: 'fichier ajouté', u_paste: 'fichier ajouté', u_delete_attachment: 'fichier supprimé', u_add_note: 'note ajoutée', u_update_note: 'note modifiée', u_delete_note: 'note supprimée',
  u_restore_entry: 'ligne restaurée', u_delete_entry: 'ligne archivée supprimée', u_clear_archive: 'archive vidée', u_create_from_template: 'nouvelle checklist', u_pin_section: 'épingle d\'une catégorie', u_move_section: 'catégorie déplacée', u_import_data: 'import',
  sec_new: 'Nouvelle catégorie', sec_name: 'Nom de la catégorie', sec_pin: 'Épingler (garder même vide)', sec_unpin: 'Ne plus épingler', sec_pinned: 'Épinglée : reste même vide', sec_menu: 'Catégorie', sec_up: 'Monter', sec_down: 'Descendre', sec_to: 'Déplacer vers « {name} »', err_section_missing: 'Cette catégorie n\'existe plus.',
  data_where: 'Dossier des données de TuringCheck', data_where_d: 'Les paramètres, les modèles et, par défaut, les fichiers des notes. Les checklists restent dans chaque projet.', data_change: 'Changer…', data_beside: 'À côté du programme', data_user: 'Dans mon compte Windows', data_user_unix: 'Dans mon compte utilisateur', data_custom: 'Dans un dossier que je choisis',
  data_old: 'Les données du dossier actuel', data_old_keep: 'En garder une copie sur place', data_old_remove: 'Les supprimer quand le nouveau dossier est utilisé', data_restart: 'TuringCheck copie les données, puis redémarre.', data_done: 'Dossier des données changé. Relancez TuringCheck pour l\'utiliser.',
  data_exists_q: 'Ce dossier contient déjà des données de TuringCheck', data_exists_d: 'TuringCheck peut les utiliser telles quelles. Les paramètres actuels ne sont pas copiés, et le dossier actuel reste en place.', data_exists_ok: 'Utiliser ce dossier',
  err_data_folder: 'Ce dossier ne convient pas : il doit exister, accepter des fichiers et ne pas être dans le dossier actuel.', err_data_forced: 'La variable TURINGCHECK_DATA impose déjà le dossier.', err_data_copy: 'La copie a échoué. Rien n\'a été changé.',
  set_io: 'Réglages de TuringCheck : sauvegarder ou charger', set_io_d: 'Thème, tailles, raccourcis, étiquettes, modèles… dans un fichier, pour les retrouver sur un autre ordinateur. Aucune checklist dedans.', set_exp_btn: 'Sauvegarder mes réglages…', set_imp_btn: 'Charger des réglages…', set_exp_done: 'Réglages exportés', set_imp_q: 'Remplacer les réglages ?', set_imp_d: 'Vos réglages actuels sont remplacés par ceux du fichier. Les projets et les checklists ne changent pas ; les modèles sont ajoutés.', set_imp_done: 'Réglages importés', set_imp_kept: 'Non repris du fichier, par sécurité (vos valeurs sont gardées) : {list}',
  data_io: 'Projets : exporter ou importer', data_io_d: 'Checklists, notes, fichiers et archive de vos projets dans un seul fichier .zip : pour garder une copie, ou changer d\'ordinateur.', export_btn: 'Exporter…', import_btn: 'Importer…',
  exp_scope: 'Que faut-il exporter ?', exp_project: 'Ce projet : {name}', exp_all: 'Tous les projets connus', exp_files: 'Images et fichiers des notes', exp_settings: 'Paramètres, modèles et liste des projets', yes: 'Oui', no: 'Non', exp_where: 'Fichier à écrire', exp_done: 'Exporté : {n} projet(s), {size}',
  imp_where: 'Fichier à importer', imp_text: 'Seul ce qui manque est ajouté : rien n\'est remplacé ni supprimé.', imp_row: '{name} : {lines} ligne(s), {archived} archivée(s)', imp_into: 'Importer dans', imp_each: 'Chaque projet dans celui du même nom', imp_settings: 'Remplacer mes paramètres par ceux du fichier',
  imp_done: 'Importé : {lines} ligne(s), {archived} archivée(s), {files} fichier(s)', imp_skipped: 'Non importés, ouvrez d\'abord ces projets : {list}', err_import_file: 'Ce fichier n\'est pas un export de TuringCheck.', err_import_newer: 'Ce fichier vient d\'une version plus récente de TuringCheck.', err_export: 'Le fichier n\'a pas pu être écrit.',
});

/* ---------- Undo and redo ---------- */

/** Returns the readable name of a command that can be undone. */
function actionName(cmd) {
  return window.I18N.en[`u_${cmd}`] ? t(`u_${cmd}`) : t('u_other');
}

/** Returns the two buttons that undo and redo, greyed when there is nothing to take back. */
function historyHtml() {
  if (!S.config.settings.undo_limit) return '';
  const h = S.project.history || {};
  const button = (name) => `<button class="icon-btn ${name}" data-act="${name}" ${h[name] ? '' : 'disabled'} title="${esc(h[name] ? t(`${name}_tip`, { what: actionName(h[name]) }) : t(`${name}_none`))}">${ICON.undo}</button>`;
  return `<div class="history">${button('undo')}${button('redo')}</div>`;
}

/** Undoes or redoes the latest action of the open project, then refreshes the screen shown. */
async function goHistory(name) {
  if (!S.project || goHistory.busy) return;
  goHistory.busy = true;
  try {
    const out = await act(name);
    if (!out) {
      // The refused action is forgotten by the engine: the buttons follow.
      await act('open_project');
    } else {
      S.files.clear();
      toast(t(name === 'undo' ? 'undone' : 'redone', { what: actionName(out.result.cmd) }), { type: 'info', id: 'history' });
    }
    if (S.view === 'archive') await loadArchive();
    if (S.view === 'journal') { await loadJournal(); J.unread = S.project.journal_unread || 0; }
    render();
  } finally { goHistory.busy = false; }
}

document.addEventListener('keydown', (e) => {
  if (!(e.ctrlKey || e.metaKey) || e.altKey || X.editor || $('.veil') || !S.project || !S.config.settings.undo_limit) return;
  const key = e.key.toLowerCase();
  const name = key === 'y' || (key === 'z' && e.shiftKey) ? 'redo' : key === 'z' ? 'undo' : '';
  if (!name || !['tests', 'archive', 'journal', 'quick'].includes(S.view)) return;
  // In a field that holds text, the keys keep their usual meaning.
  const field = e.target.closest && e.target.closest('input, textarea');
  if (field && field.value) return;
  e.preventDefault();
  goHistory(name);
});

/* ---------- Sections of a checklist ---------- */

/** Returns the names of the sections of a checklist in display order: the placed ones that are pinned or used, then the others. */
function sectionNames(c) {
  const used = new Set(c.items.map((i) => i.section || '').filter(Boolean));
  return [...new Set([...(c.sections || []).filter((s) => s.pinned || used.has(s.name)).map((s) => s.name), ...used])];
}

/** Returns true when a section stays even without any line. */
function sectionPinned(c, name) {
  return (c.sections || []).some((s) => s.pinned && s.name === name);
}

/** Returns the menu of a section: pin, place, and move to another checklist. */
function sectionMenu(id, name) {
  const c = S.project.checklists.find((x) => x.id === id);
  if (!c) return [];
  const names = sectionNames(c), at = names.indexOf(name), pinned = sectionPinned(c, name);
  const change = async (cmd, args) => { if (await act(cmd, { checklist: id, section: name, ...args })) render(); };
  const others = S.project.checklists.filter((x) => x.id !== id);
  return [
    tagEntry({ kind: 'section', checklist: id, section: name }),
    { label: t(pinned ? 'sec_unpin' : 'sec_pin'), icon: 'pin', cls: 'strong', fn: () => change('pin_section', { pinned: !pinned }) },
    ...(at > 0 ? [{ label: t('sec_up'), icon: 'chev', cls: 'up', fn: () => change('move_section', { to: id, before: names[at - 1] }) }] : []),
    ...(at < names.length - 1 ? [{ label: t('sec_down'), icon: 'chev', fn: () => change('move_section', { to: id, before: names[at + 2] || '' }) }] : []),
    ...(others.length ? ['-', ...others.map((x) => ({ label: t('sec_to', { name: x.title }), icon: 'arrow', fn: () => change('move_section', { to: x.id, before: '' }) }))] : []),
  ];
}

/** The section just created, shown even during a search until another one is created: `{ id, name }`, or `null`. */
let NEW_SEC = null;

/** Returns true when this section is the one just created. */
function isNewSection(c, name) {
  return !!NEW_SEC && NEW_SEC.id === c.id && NEW_SEC.name === name;
}

/** Returns true when a checklist without any line to show stays on the screen: it is pinned, or one of its sections is. */
function staysEmpty(c) {
  return !S.search.trim() && !S.tag && (hasFilter('all') || hasFilter('todo')) && (c.pinned || (c.sections || []).some((s) => s.pinned));
}

/** Creates an empty section, pinned so that it stays, and puts the caret in the field that adds its first line. */
async function newSection(id) {
  const out = await modal({ title: t('sec_new'), ok: t('create'), fields: [{ key: 'name', label: t('sec_name') }] });
  if (!out || !out.name.trim()) return;
  const known = new Set(sectionNames(S.project.checklists.find((c) => c.id === id) || { items: [] }));
  if (!(await act('pin_section', { checklist: id, section: out.name, pinned: true }))) return;
  const list = S.project.checklists.find((c) => c.id === id);
  // The engine may have tidied the name: the new one is the one that was not there.
  const name = list && (sectionNames(list).find((n) => !known.has(n)) || out.name.trim());
  NEW_SEC = { id, name };
  S.closed.delete(id);
  S.closedSecs.delete(`${id}|${name}`);
  setAddSec(id, name);
  render();
  const field = $$('[data-draft]').find((x) => x.dataset.draft === `line:${id}`);
  if (field) { field.scrollIntoView({ block: 'nearest' }); field.focus({ preventScroll: true }); }
}

/* ---------- Data folder, export and import ---------- */

/** Returns the settings rows about the data of the program: its folder, export and import. */
function dataFolderHtml() {
  const c = S.config;
  return `<div class="set"><div class="txt">${esc(t('data_where'))}<small>${esc(t('data_where_d'))}</small><small><b>${esc(t(`data_${c.data_kind}`))}</b> <span class="mono">${esc(c.data_dir)}</span></small></div>
      <button class="btn small" data-act="data-folder">${ICON.folder}${esc(t('data_change'))}</button></div>
    <div class="set"><div class="txt">${esc(t('data_io'))}<small>${esc(t('data_io_d'))}</small></div>
      <button class="btn small" data-act="data-export">${ICON.report}${esc(t('export_btn'))}</button><button class="btn small" data-act="data-import">${ICON.paste}${esc(t('import_btn'))}</button></div>
    <div class="set"><div class="txt">${esc(t('set_io'))}<small>${esc(t('set_io_d'))}</small></div>
      <button class="btn small" data-act="settings-export">${ICON.report}${esc(t('set_exp_btn'))}</button><button class="btn small" data-act="data-import">${ICON.paste}${esc(t('set_imp_btn'))}</button></div>`;
}

/** Asks for a new data folder, copies the data there, then restarts the program. */
async function changeDataFolder() {
  const kinds = ['beside', 'user', 'custom'].filter((k) => k === 'custom' || k !== S.config.data_kind);
  const out = await modal({ title: t('data_where'), text: t('data_restart'), ok: t('data_change').replace('…', ''), fields: [
    { key: 'kind', label: t('data_where'), value: kinds[0], options: kinds.map((k) => [k, t(`data_${k}`)]) },
    { key: 'old', label: t('data_old'), value: 'keep', options: [['keep', t('data_old_keep')], ['remove', t('data_old_remove')]] }] });
  if (!out) return;
  const folder = out.kind === 'custom' ? await pickFolder('data_custom') : '';
  if (out.kind === 'custom' && !folder) return;
  const args = { kind: out.kind, folder, remove_old: out.old === 'remove' };
  await saveSession();
  try {
    await api('set_data_dir', args);
  } catch (e) {
    if (!String(e).startsWith('data_exists')) return toast(errText(e), { type: 'bad' });
    if (!(await modal({ title: t('data_exists_q'), text: t('data_exists_d'), ok: t('data_exists_ok') }))) return;
    try { await api('set_data_dir', { ...args, use_existing: true }); } catch (e2) { return toast(errText(e2), { type: 'bad' }); }
  }
  // Nothing more is written in the old folder before the restart.
  X.sessionReady = false;
  toast(t('data_done'), { type: 'info' });
  if (T) T.core.invoke('restart').catch(() => {});
}

/** Asks for a file: with the window of the system, or with a field in a browser. */
async function askFile(command, args, label) {
  if (T) return T.core.invoke(command, args);
  const out = await modal({ title: label, fields: [{ key: 'path', label: t('folder_path'), placeholder: onWindows() ? 'C:\\…\\turingcheck.zip' : '/home/…/turingcheck.zip' }], ok: 'OK' });
  return out ? out.path.trim() : '';
}

/** Writes one file with the data of a project or of all of them. */
async function exportData() {
  const yesNo = (key, label, value) => ({ key, label, value, options: [['yes', t('yes')], ['no', t('no')]] });
  const out = await modal({ title: t('export_btn'), ok: t('export_btn').replace('…', ''), fields: [
    { key: 'scope', label: t('exp_scope'), value: S.project ? 'project' : 'all', options: [...(S.project ? [['project', t('exp_project', { name: S.project.name })]] : []), ['all', t('exp_all')]] },
    yesNo('files', t('exp_files'), 'yes'), yesNo('settings', t('exp_settings'), 'no')] });
  if (!out) return;
  const name = `turingcheck-${out.scope === 'project' ? S.project.name : 'all'}-${new Date().toISOString().slice(0, 10)}.zip`;
  const file = await askFile('pick_save', { name }, t('exp_where'));
  if (!file) return;
  try {
    const done = await api('export_data', { file, scope: out.scope, path: S.project ? S.project.path : '', files: out.files === 'yes', settings: out.settings === 'yes' });
    toast(t('exp_done', { n: done.projects, size: bytes(done.bytes) }), T ? { action: { label: t('open_folder'), fn: () => T.core.invoke('reveal_path', { file: done.file }) } } : {});
  } catch (e) { toast(errText(e), { type: 'bad' }); }
}

/** Writes one file with the settings and the models of TuringCheck, without any project. */
async function exportSettings() {
  const file = await askFile('pick_save', { name: `turingcheck-settings-${new Date().toISOString().slice(0, 10)}.zip` }, t('exp_where'));
  if (!file) return;
  try {
    const done = await api('export_data', { file, scope: 'settings' });
    toast(t('set_exp_done'), T ? { action: { label: t('open_folder'), fn: () => T.core.invoke('reveal_path', { file: done.file }) } } : {});
  } catch (e) { toast(errText(e), { type: 'bad' }); }
}

/** Replaces the settings by those of a file that holds nothing else, once the user agrees, and names the ones the engine kept for safety. */
async function importSettings(file) {
  if (!(await modal({ title: t('set_imp_q'), text: t('set_imp_d'), ok: t('import_btn').replace('…', '') }))) return;
  const done = await api('import_data', { file, settings: true });
  S.config = done.config;
  applyAppearance();
  schedulePoll();
  if (T) T.core.invoke('apply_shortcuts').catch(() => {});
  if (S.project) await act('open_project');
  S.ai = null;
  render();
  toast(t('set_imp_done'));
  if ((done.kept_settings || []).length) toast(t('set_imp_kept', { list: done.kept_settings.join(', ') }));
}

/** Shows what an export file holds, then adds what is missing, and names the settings the engine kept for safety. */
async function importData() {
  const file = await askFile('pick_export', {}, t('imp_where'));
  if (!file) return;
  try {
    const info = await api('import_info', { file });
    if (info.settings && !info.projects.length) return await importSettings(file);
    const rows = info.projects.map((p) => t('imp_row', { name: p.name, lines: p.lines, archived: p.archived }));
    const into = [['', t('imp_each')], ...(S.project ? [[S.project.path, S.project.name]] : [])];
    // One project without a known one of its name goes to the open project.
    const first = S.project && info.projects.length === 1 && !info.projects[0].target ? S.project.path : '';
    const out = await modal({ title: t('import_btn'), text: `${rows.join('\n')}\n\n${t('imp_text')}`, ok: t('import_btn').replace('…', ''), fields: [
      { key: 'into', label: t('imp_into'), value: first, options: into },
      ...(info.settings ? [{ key: 'settings', label: t('imp_settings'), value: 'no', options: [['no', t('no')], ['yes', t('yes')]] }] : [])] });
    if (!out) return;
    const done = await api('import_data', { file, into: out.into, settings: out.settings === 'yes' });
    S.config = done.config;
    applyAppearance();
    schedulePoll();
    const sum = (key) => done.projects.reduce((n, p) => n + p[key], 0);
    toast(t('imp_done', { lines: sum('lines'), archived: sum('archived'), files: sum('files') }));
    if (done.skipped.length) toast(t('imp_skipped', { list: done.skipped.join(', ') }), { type: 'bad' });
    if ((done.kept_settings || []).length) toast(t('set_imp_kept', { list: done.kept_settings.join(', ') }));
    if (S.project) await act('open_project');
    refreshBadges();
    render();
  } catch (e) { toast(errText(e), { type: 'bad' }); }
}

/** Runs the actions of this file; returns true when the action was handled. */
async function dataAction(name, el, ctx) {
  switch (name) {
    case 'undo': case 'redo': goHistory(name); break;
    case 'sec-menu': {
      const r = el.getBoundingClientRect();
      const entries = sectionMenu(ctx.checklist, el.closest('[data-sec]').dataset.sec);
      showMenu(r.left, r.bottom + 4, entries);
      break;
    }
    case 'data-folder': changeDataFolder(); break;
    case 'data-export': exportData(); break;
    case 'settings-export': exportSettings(); break;
    case 'data-import': importData(); break;
    default: return toolAction(name, el, ctx);
  }
  return true;
}
