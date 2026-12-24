/* TuringCheck — labels on everything: coloured chips, quick menu, filter, and the manager of the settings. */

'use strict';

Object.assign(window.I18N.en, {
  tag_bug: 'Bug', tag_critical: 'Critical', 'tag_to-test': 'To test', 'tag_in-progress': 'In progress', tag_done: 'Done', tag_cosmetic: 'Cosmetic', tag_question: 'Question',
  tag_new_t: 'New label', tag_new_d: 'Name of the label', tag_edit_t: 'Edit the label', tag_edit_ok: 'Save', tag_here: 'Here only', tag_everywhere: 'Everywhere it is used',
  tag_global: 'Set as global label', tag_unglobal: 'Remove from the global labels', tag_global_done: '"{name}" is now offered everywhere.',
  tag_remove: 'Remove this label', tag_quick: 'Put a label', tag_other: 'New label…', tag_manage: 'Manage the labels…', tag_all: 'All labels', tag_filter: 'Only show what carries this label',
  s_tags: 'Labels', cat_tags_d: 'Names and colours of your labels', tm_hint: 'Labels can be put on everything: lines, checklists, sections, notes, files, journal, projects. The AI can use them too.',
  tm_quick: 'In the quick menu', tm_uses: '{n} use(s)', tm_new: 'New label', tm_add: 'Add', tm_unlisted: 'Used but not in the list', tm_color: 'Colour', tm_up: 'Move up',
  tm_del_t: 'Delete the label "{name}"?', tm_del_where: 'Where', tm_del_list: 'From the list only (what carries it keeps it)', tm_del_all: 'From the list and from everything that carries it',
  tm_renamed: 'Label renamed on {n} element(s)', tm_deleted: 'Label deleted from {n} element(s)', tm_exists: 'This label already exists.', tm_reset: 'Put the first labels back', u_replace_tag: 'label changed everywhere', u_batch: 'action on several elements',
  err_section_missing: 'This section no longer exists.', err_entry_missing: 'This entry no longer exists.', err_note_missing: 'This note no longer exists.',
});
Object.assign(window.I18N.en, {
  tr_button: 'Rule', tr_hint: 'What the AI must do with what carries this label. A label put on a checklist counts for all its lines.', tr_place: 'For example: answer in one sentence', tr_on: 'Rule active', tr_ask: 'Give the element to the AI until it has answered',
  tr_ask_d: 'Without this second box, the rule only applies to what already waits for the AI.', tr_first: 'The labels TuringCheck comes with never carry a rule: they are too general.',
  tag_details: 'Details wanted', tag_details_rule: 'When this label is seen, always answer by detailing the element it is attached to. Write nothing if the last answer of the element comes from an AI, or if the detail was already given.',
});
Object.assign(window.I18N.fr, {
  tr_button: 'Règle', tr_hint: 'Ce que l\'IA doit faire avec ce qui porte cette étiquette. Posée sur une checklist, elle vaut pour toutes ses lignes.', tr_place: 'Par exemple : répondre en une phrase', tr_on: 'Règle active', tr_ask: 'Donner l\'élément à l\'IA tant qu\'elle n\'a pas répondu',
  tr_ask_d: 'Sans cette seconde case, la règle ne s\'applique qu\'à ce qui attend déjà l\'IA.', tr_first: 'Les étiquettes de départ ne portent jamais de règle : elles sont trop générales.',
  tag_details: 'Détails demandés', tag_details_rule: 'Quand ce tag est vu, toujours répondre en détaillant l\'élément auquel il est rattaché. Ne rien écrire si la dernière réponse de l\'élément vient d\'une IA, ou si le détail a déjà été communiqué.',
});
Object.assign(window.I18N.fr, {
  tag_bug: 'Bug', tag_critical: 'Critique', 'tag_to-test': 'À tester', 'tag_in-progress': 'En cours', tag_done: 'Terminé', tag_cosmetic: 'Cosmétique', tag_question: 'Question',
  tag_new_t: 'Nouvelle étiquette', tag_new_d: 'Nom de l\'étiquette', tag_edit_t: 'Modifier l\'étiquette', tag_edit_ok: 'Enregistrer', tag_here: 'Ici seulement', tag_everywhere: 'Partout où elle est utilisée',
  tag_global: 'Définir en tant que tag global', tag_unglobal: 'Retirer des tags globaux', tag_global_done: '« {name} » est maintenant proposé partout.',
  tag_remove: 'Retirer cette étiquette', tag_quick: 'Poser une étiquette', tag_other: 'Nouvelle étiquette…', tag_manage: 'Gérer les étiquettes…', tag_all: 'Toutes les étiquettes', tag_filter: 'Ne montrer que ce qui porte cette étiquette',
  s_tags: 'Étiquettes', cat_tags_d: 'Noms et couleurs de vos étiquettes', tm_hint: 'Une étiquette se pose partout : lignes, checklists, catégories, notes, fichiers, journal, projets. L\'IA peut aussi s\'en servir.',
  tm_quick: 'Dans le menu rapide', tm_uses: '{n} utilisation(s)', tm_new: 'Nouvelle étiquette', tm_add: 'Ajouter', tm_unlisted: 'Utilisées mais absentes de la liste', tm_color: 'Couleur', tm_up: 'Monter',
  tm_del_t: 'Supprimer l\'étiquette « {name} » ?', tm_del_where: 'Où', tm_del_list: 'De la liste seulement (ce qui la porte la garde)', tm_del_all: 'De la liste et de tout ce qui la porte',
  tm_renamed: 'Étiquette renommée sur {n} élément(s)', tm_deleted: 'Étiquette retirée de {n} élément(s)', tm_exists: 'Cette étiquette existe déjà.', tm_reset: 'Remettre les étiquettes de départ', u_replace_tag: 'étiquette changée partout', u_batch: 'action sur plusieurs éléments',
  err_section_missing: 'Cette catégorie n\'existe plus.', err_entry_missing: 'Cette entrée n\'existe plus.', err_note_missing: 'Cette note n\'existe plus.',
});

/** Number of uses of each label, read when the manager opens: `null` until then. */
const TAGS = { usage: null, busy: false, rule: '' };

/** Returns the entry of a label in the catalogue, if it is there. */
function tagDef(name) {
  return S.config.settings.tag_catalog.find((x) => x.name.toLowerCase() === String(name).toLowerCase());
}

/** Returns the name shown for a label: the ones TuringCheck comes with are translated. */
function tagName(name) {
  const own = tagDef(name)?.label;
  if (own) return own;
  const key = `tag_${String(name).toLowerCase()}`;
  return Object.hasOwn(window.I18N.en, key) && TAG_FIRST.includes(key.slice(4)) ? t(key) : name;
}

/** Labels TuringCheck comes with. */
const TAG_FIRST = ['bug', 'critical', 'to-test', 'in-progress', 'done', 'cosmetic', 'question'];

/** Returns the label a typed name stands for: the translated name of a first label gives that label. */
function tagFromText(text) {
  const clean = String(text).trim().replace(/^#+/, '').trim();
  const low = clean.toLowerCase();
  const first = TAG_FIRST.find((x) => x === low || window.I18N.en[`tag_${x}`].toLowerCase() === low || window.I18N.fr[`tag_${x}`].toLowerCase() === low);
  if (first) return first;
  const known = tagDef(clean);
  return known ? known.name : clean;
}

/** Returns the coloured chips of some labels, each with the cross that removes it. */
function tagsHtml(tags) {
  // "To do now" shows lines of other projects: nothing is changed from there.
  const cross = S.view === 'now' ? '' : `<span class="tag-x" role="button" data-act="untag" title="${esc(t('tag_remove'))}">${ICON.x}</span>`;
  const drag = S.view !== 'now' && (tags || []).length > 1 ? 'draggable="true"' : '';
  return (tags || []).map((x) => { const d = tagDef(x); return `<span class="tag" data-tag="${esc(x)}" title="${esc(tagName(x))}${drag ? ` · ${esc(t('tag_drag'))}` : ''}" ${drag} ${d ? `style="--tag:${esc(d.color)}"` : ''}><span class="tag-n">${esc(tagName(x))}</span>${cross}</span>`; }).join('');
}

/** Returns the small "+" that opens the quick menu of labels, beside the labels of an element. */
function tagAddHtml() {
  return `<button class="tag add mini" data-act="tag-menu" title="${esc(t('tag_quick'))}" aria-label="${esc(t('tag_quick'))}">${ICON.plus}</button>`;
}

/** Returns what the labels drawn around an element of the page belong to, as `changeTags` expects it, or `null`. */
function tagTarget(el) {
  if (el.closest('#sidebar')) return { paths: [el.closest('[data-path]').dataset.path] };
  const { checklist, item, note, file, entry } = contextOf(el);
  // The notes and files of an archived line only show their labels.
  if (entry) return note ? null : { kind: el.closest('.jr') ? 'journal' : 'archive', entry };
  if (!checklist) return null;
  if (file) return { kind: 'file', checklist, item, file };
  if (note) return { kind: 'note', checklist, item, note };
  if (item) return { kind: 'item', checklist, item };
  const sec = el.closest('.sec-head');
  return sec ? { kind: 'section', checklist, section: sec.closest('[data-sec]').dataset.sec } : { kind: 'checklist', checklist };
}

/** Returns the folder of the configuration a path names: a project or a workspace. */
function placeOf(path) {
  const same = (p) => p.path.toLowerCase() === path.toLowerCase();
  return S.config.projects.find(same) || S.config.workspaces.find(same) || S.config.workspaces.flatMap((w) => w.projects).find(same);
}

/** Returns the labels an element carries now. `target` names one element, folders (`paths`) or a selection (`targets`). */
function tagsOf(target) {
  if (target.targets || target.paths) {
    // Several elements: only what they all carry is shown as chosen.
    const all = (target.targets || target.paths).map((x) => (target.paths ? (placeOf(x) || {}).tags || [] : tagsOf(x)));
    return all.length ? all[0].filter((x) => all.every((l) => l.some((y) => y.toLowerCase() === x.toLowerCase()))) : [];
  }
  if (target.kind === 'journal') return (J.list.find((e) => e.id === target.entry) || {}).tags || [];
  if (target.kind === 'archive') return ((S.archive.find((e) => e.id === target.entry) || {}).item || {}).tags || [];
  const c = S.project.checklists.find((x) => x.id === target.checklist);
  if (!c) return [];
  if (target.kind === 'checklist') return c.tags || [];
  if (target.kind === 'section') return ((c.sections || []).find((s) => s.name === target.section) || {}).tags || [];
  const item = c.items.find((i) => i.id === target.item);
  if (!item) return [];
  if (target.kind === 'note') return (item.notes.find((n) => n.id === target.note) || {}).tags || [];
  if (target.kind === 'file') return (item.notes.flatMap((n) => n.attachments).find((a) => a.file === target.file) || {}).tags || [];
  return item.tags || [];
}

/** Changes the labels of an element, of folders or of a selection, then redraws. */
async function changeTags(target, change) {
  if (target.paths) {
    try { S.config = await api('set_place_tags', { paths: target.paths, ...change }); } catch (e) { toast(errText(e), { type: 'bad' }); return; }
    render();
    return;
  }
  const out = target.targets ? await act('batch', { action: 'tags', targets: target.targets, ...change }) : await act('set_tags', { ...target, ...change });
  if (!out) return;
  const kind = target.targets ? target.targets[0].kind : target.kind;
  if (kind === 'journal') await loadJournal();
  if (kind === 'archive') await loadArchive();
  render();
}

/** Returns the quick menu of labels: one click puts or removes a label, the menu stays open. */
function tagMenu(target) {
  const now = tagsOf(target).map((n) => n.toLowerCase());
  const quick = S.config.settings.tag_catalog.filter((d) => d.quick || now.includes(d.name.toLowerCase()));
  const extra = tagsOf(target).filter((n) => !tagDef(n)).map((name) => ({ name, color: '' }));
  return [
    ...[...quick, ...extra].map((d) => {
      const on = now.includes(d.name.toLowerCase());
      return { label: tagName(d.name), color: d.color || '#8d92a6', cls: on ? 'tag-on' : '', stay: true, fn: async () => {
        const seq = $('#menu')._seq;
        const has = tagsOf(target).some((n) => n.toLowerCase() === d.name.toLowerCase());
        await changeTags(target, has ? { remove: [d.name] } : { add: [d.name] });
        if (!$('#menu').hidden && $('#menu')._seq === seq) fillMenu(tagMenu(target));
      } };
    }),
    '-',
    { label: t('tag_other'), icon: 'edit', fn: () => typeTags(target) },
    { label: t('tag_manage'), icon: 'gear', fn: () => { SET.cat = 'tags'; SET.search = ''; TAGS.usage = null; showView('settings'); } },
  ];
}

/** Asks for one new label and adds it: the labels already there are kept, and the text may hold commas. */
async function typeTags(target) {
  const out = await modal({ title: t('tag_new_t'), fields: [{ key: 'tag', label: t('tag_new_d') }] });
  const tag = out && tagFromText(out.tag);
  if (tag) await changeTags(target, { add: [tag] });
}

/** Edits a label shown on an element: only there, or everywhere it is used. */
async function editTag(target, tag) {
  const out = await modal({ title: t('tag_edit_t'), ok: t('tag_edit_ok'), fields: [{ key: 'tag', label: t('tag_new_d'), value: tagName(tag) }, { key: 'where', label: t('tm_del_where'), value: 'here', options: [['here', t('tag_here')], ['all', t('tag_everywhere')]] }] });
  if (!out) return;
  const typed = out.tag.trim();
  const next = tagFromText(typed);
  if (!next) return;
  // A built-in label written another way only changes how it is shown.
  if (next === tag && TAG_FIRST.includes(tag)) {
    if (typed !== tagName(tag)) await saveCatalog(S.config.settings.tag_catalog.map((d) => (d.name === tag ? { ...d, label: typed } : d)));
    return;
  }
  if (next === tag) return;
  if (out.where === 'all') { await replaceTag(tag, next); return; }
  await changeTags(target, { tags: tagsOf(target).map((x) => (x.toLowerCase() === tag.toLowerCase() ? next : x)) });
}

/** Puts a label in the global list, offered everywhere by the quick menu. */
async function makeGlobalTag(name) {
  const list = S.config.settings.tag_catalog.map((d) => ({ ...d }));
  const d = list.find((x) => x.name.toLowerCase() === name.toLowerCase());
  if (d) d.quick = true;
  else list.push({ name, color: '#7c6cff', quick: true });
  await saveCatalog(list);
  toast(t('tag_global_done', { name: tagName(name) }));
}

/** Returns the right-click menu of one label of an element. */
function chipMenu(target, tag) {
  const d = tagDef(tag);
  return [
    { label: t('tag_edit_t'), icon: 'edit', fn: () => editTag(target, tag) },
    d && d.quick
      ? { label: t('tag_unglobal'), icon: 'x', fn: () => saveCatalog(S.config.settings.tag_catalog.map((x) => (x.name === d.name ? { ...x, quick: false } : x))) }
      : { label: t('tag_global'), icon: 'plus', fn: () => makeGlobalTag(tag) },
    { label: t('tag_remove'), icon: 'trash', fn: () => changeTags(target, { remove: [tag] }) },
  ];
}

/** Returns the label chip under an event, with what it belongs to; `null` elsewhere or where nothing is changed. */
function chipAt(e) {
  const chip = e.target.closest && e.target.closest('.tag[data-tag]');
  if (!chip || e.target.closest('.tag-x') || e.target.closest('#sidebar') || S.view === 'now' || SEL.on) return null;
  const target = tagTarget(chip);
  return target ? { target, tag: chip.dataset.tag } : null;
}

document.addEventListener('dblclick', (e) => {
  const hit = chipAt(e);
  if (!hit) return;
  e.preventDefault();
  e.stopPropagation();
  editTag(hit.target, hit.tag);
}, true);

document.addEventListener('contextmenu', (e) => {
  const hit = chipAt(e);
  if (!hit) return;
  e.preventDefault();
  e.stopPropagation();
  showMenu(e.clientX, e.clientY, chipMenu(hit.target, hit.tag));
}, true);

/** Returns the entry "Labels" of a right-click menu; it opens the quick menu at the same place. */
function tagEntry(target) {
  return { label: t('tags_edit'), icon: 'tag', stay: true, fn: () => {
    const menu = $('#menu'), zoom = S.config.settings.ui_scale;
    const x = parseFloat(menu.style.left) * zoom, y = parseFloat(menu.style.top) * zoom;
    showMenu(x, y, tagMenu(target));
  } };
}

/* ---------- Filter ---------- */

/** Forgets the chosen label when nothing carries it any more in this project. */
function checkTagFilter() {
  if (S.tag && !projectTags().some((x) => x.toLowerCase() === S.tag.toLowerCase())) S.tag = '';
}

/** Lists the labels used on the Tests screen of the open project. */
function projectTags() {
  const seen = new Map();
  const add = (tags) => (tags || []).forEach((x) => { if (!seen.has(x.toLowerCase())) seen.set(x.toLowerCase(), x); });
  for (const c of S.project.checklists) {
    add(c.tags);
    (c.sections || []).forEach((s) => add(s.tags));
    c.items.forEach((i) => { add(i.tags); i.notes.forEach((n) => { add(n.tags); n.attachments.forEach((a) => add(a.tags)); }); });
  }
  (S.archive || []).forEach((e) => add(e.item.tags));
  // Same order as the list of the settings, then the labels that are not in it.
  const rank = (x) => { const i = S.config.settings.tag_catalog.findIndex((d) => d.name.toLowerCase() === x.toLowerCase()); return i < 0 ? 1e6 : i; };
  return [...seen.values()].sort((a, b) => rank(a) - rank(b) || tagName(a).localeCompare(tagName(b)));
}

/** Returns true when a line carries the chosen label, itself or through its checklist, its section, a note or a file. */
function tagMatch(item, c) {
  if (!S.tag) return true;
  const has = (tags) => (tags || []).some((x) => x.toLowerCase() === S.tag.toLowerCase());
  return has(item.tags) || item.notes.some((n) => has(n.tags) || n.attachments.some((a) => has(a.tags)))
    || (!!c && (has(c.tags) || (c.sections || []).some((s) => s.name === item.section && has(s.tags))));
}

/** Returns the list that filters by label, when the project uses labels. */
function tagFilterHtml() {
  const used = projectTags();
  if (!used.length) return '';
  return `<select class="field origin-sel" data-tag-filter title="${esc(t('tag_filter'))}"><option value="">${esc(t('tag_all'))}</option>${used.map((x) => `<option value="${esc(x)}" ${S.tag && S.tag.toLowerCase() === x.toLowerCase() ? 'selected' : ''}>${esc(tagName(x))}</option>`).join('')}</select>`;
}

/* ---------- Manager ---------- */

/** Returns the label "Details wanted", in the language of the user, with the rule TuringCheck proposes. */
function detailsTag() {
  return { name: t('tag_details'), color: '#ff8ad1', quick: true, rule: t('tag_details_rule'), rule_on: true, rule_ask: true };
}

/** Adds the label "Details wanted" once; a user who deletes it does not see it again. */
async function seedDetailsTag() {
  const s = S.config.settings;
  if (s.details_tag_added || X.overlay) return;
  const own = [window.I18N.en.tag_details, window.I18N.fr.tag_details].some((n) => tagDef(n));
  await quietSettings({ details_tag_added: true, ...(own ? {} : { tag_catalog: [...s.tag_catalog, detailsTag()] }) });
}

/** Returns the button that opens the rule of a label; the labels TuringCheck comes with have none. */
function ruleButton(d) {
  if (TAG_FIRST.includes(d.name.toLowerCase())) return '';
  return `<button class="btn small ${d.rule && d.rule_on ? 'primary' : 'ghost'}" data-act="tm-rule" aria-expanded="${TAGS.rule === d.name}" title="${esc(d.rule || t('tr_hint'))}">${esc(t('tr_button'))}</button>`;
}

/** Returns the rule of a label, open under its row. */
function rulePanel(d, i) {
  if (TAGS.rule !== d.name || TAG_FIRST.includes(d.name.toLowerCase())) return '';
  return `<div class="set tm-rule" data-tm-of="${i}"><textarea class="field" data-tm-rule rows="3" maxlength="2000" placeholder="${esc(t('tr_place'))}">${esc(d.rule || '')}</textarea>
      <label class="tm-quick"><input type="checkbox" data-tm-on ${d.rule_on || !d.rule ? 'checked' : ''}> ${esc(t('tr_on'))}</label>
      <label class="tm-quick" title="${esc(t('tr_ask_d'))}"><input type="checkbox" data-tm-ask ${d.rule_ask ? 'checked' : ''}> ${esc(t('tr_ask'))}</label>
      <small class="tm-uses">${esc(t('tr_hint'))} ${esc(t('tr_ask_d'))}</small></div>`;
}

/** Returns the settings card that manages the labels. */
function tagSettings() {
  const list = S.config.settings.tag_catalog;
  const uses = (name) => { const u = TAGS.usage && TAGS.usage.find((x) => x.name.toLowerCase() === name.toLowerCase()); return u ? u.count : 0; };
  const count = (name) => (TAGS.usage ? `<small class="tm-uses">${esc(t('tm_uses', { n: uses(name) }))}</small>` : '');
  const other = (TAGS.usage || []).filter((x) => !tagDef(x.name));
  return `<div class="card" data-cat="tags"><h2>${esc(t('s_tags'))}</h2><div class="hint" style="margin:-2px 0 10px">${esc(t('tm_hint'))}</div>
    ${list.map((d, i) => `<div class="set tm-row" data-tm="${i}"><span class="tm-grip" draggable="true" title="${esc(t('tag_drag'))}">⠿</span><input type="color" data-tm-color value="${esc(d.color)}" title="${esc(t('tm_color'))}">
      <input class="field tm-name" data-tm-name value="${esc(tagName(d.name))}" maxlength="300" spellcheck="false">${count(d.name)}<span class="spacer"></span>${ruleButton(d)}
      <label class="tm-quick"><input type="checkbox" data-tm-quick ${d.quick ? 'checked' : ''}> ${esc(t('tm_quick'))}</label>
      <button class="icon-btn up" data-act="tm-up" title="${esc(t('tm_up'))}" ${i ? '' : 'disabled'}>${ICON.chev}</button><button class="icon-btn" data-act="tm-del" title="${esc(t('delete'))}">${ICON.trash}</button></div>${rulePanel(d, i)}`).join('')}
    <div class="hint" style="margin:8px 0">${esc(t('tr_first'))}</div>
    <div class="set tm-row"><input type="color" id="tm-color" value="#7c6cff" title="${esc(t('tm_color'))}"><input class="field tm-name" id="tm-new" placeholder="${esc(t('tm_new'))}" maxlength="300" spellcheck="false"><button class="btn small primary" data-act="tm-add">${ICON.plus}${esc(t('tm_add'))}</button><span class="spacer"></span><button class="btn small ghost" data-act="tm-reset">${ICON.undo}${esc(t('tm_reset'))}</button></div>
    ${other.length ? `<div class="set"><div class="txt"><small>${esc(t('tm_unlisted'))}</small></div>${other.slice(0, 60).map((x) => `<button class="tag add" data-act="tm-list" data-name="${esc(x.name)}">${ICON.plus}${esc(x.name)} · ${x.count}</button>`).join('')}</div>` : ''}</div>`;
}

/** Counts the uses of each label in every known project, once each time the manager opens. */
async function loadTagUsage() {
  if (TAGS.busy || TAGS.usage) return;
  TAGS.busy = true;
  TAGS.usage = await api('tag_usage').catch(() => []);
  TAGS.busy = false;
  if (S.view === 'settings' && !$('.tm-name:focus')) render();
}

/** Saves the catalogue of labels. */
async function saveCatalog(list) {
  await quietSettings({ tag_catalog: list });
  render();
}

/** Renames a label everywhere, or removes it (`to` empty), with a way back. */
async function replaceTag(from, to, catalogOnly = false) {
  let out;
  try { out = await api('replace_tag', { from, to, catalog_only: catalogOnly }); } catch (e) { toast(errText(e), { type: 'bad' }); return; }
  S.config = out.config;
  TAGS.usage = null;
  const refresh = async () => { TAGS.usage = null; if (S.project) await act('open_project', {}); if (S.view === 'journal') await loadJournal(); render(); };
  await refresh();
  toast(t(to ? 'tm_renamed' : 'tm_deleted', { n: out.count }), { action: { label: t('undo'), fn: async () => {
    try { S.config = await api('restore_tags', { before: out.before, changed: out.changed }); } catch (e) { toast(errText(e), { type: 'bad' }); }
    await refresh();
  } } });
}

/** Runs the buttons of the manager; returns true when the action was handled. */
async function tagAction(name, el) {
  const list = S.config.settings.tag_catalog.map((d) => ({ ...d }));
  const row = el.closest('[data-tm]');
  const i = row ? Number(row.dataset.tm) : -1;
  switch (name) {
    case 'tm-add': {
      const text = tagFromText($('#tm-new').value);
      if (!text) { $('#tm-new').focus(); return true; }
      if (tagDef(text)) { toast(t('tm_exists'), { type: 'bad' }); return true; }
      await saveCatalog([...list, { name: text, color: $('#tm-color').value, quick: true }]);
      return true;
    }
    case 'tm-list': await saveCatalog([...list, { name: el.dataset.name, color: '#7c6cff', quick: true }]); return true;
    case 'tm-up': list.splice(i - 1, 0, ...list.splice(i, 1)); await saveCatalog(list); return true;
    case 'tm-reset': {
      const first = S.config.defaults.tag_catalog, own = list.filter((d) => !first.some((x) => x.name === d.name));
      await saveCatalog([...first, ...(own.some((d) => d.name === t('tag_details')) ? [] : [detailsTag()]), ...own]);
      return true;
    }
    case 'tm-rule': TAGS.rule = TAGS.rule === list[i].name ? '' : list[i].name; render(); if (TAGS.rule) $('[data-tm-rule]').focus(); return true;
    case 'tm-del': {
      const out = await modal({ title: t('tm_del_t', { name: tagName(list[i].name) }), ok: t('delete'), danger: true, fields: [{ key: 'where', label: t('tm_del_where'), value: 'list', options: [['list', t('tm_del_list')], ['all', t('tm_del_all')]] }] });
      if (out) await replaceTag(list[i].name, '', out.where === 'list');
      return true;
    }
    default: return false;
  }
}

document.addEventListener('change', async (e) => {
  if (!e.target.matches) return;
  if (e.target.matches('[data-tag-filter]')) { S.tag = e.target.value; sessionSoon(); render(); return; }
  const row = e.target.closest('[data-tm], [data-tm-of]');
  if (!row) return;
  const list = S.config.settings.tag_catalog.map((d) => ({ ...d }));
  const d = list[Number(row.dataset.tm ?? row.dataset.tmOf)];
  if (row.matches('.tm-rule')) {
    // The three fields are read together: what is typed is never lost by a click on a box.
    Object.assign(d, { rule: $('[data-tm-rule]', row).value.trim(), rule_on: $('[data-tm-on]', row).checked, rule_ask: $('[data-tm-ask]', row).checked });
    await quietSettings({ tag_catalog: list });
    // Changed in place: the text field and its cursor stay.
    const saved = tagDef(d.name), button = $(`[data-tm="${row.dataset.tmOf}"] [data-act="tm-rule"]`);
    if (button && saved) { button.classList.toggle('primary', saved.rule_on); button.classList.toggle('ghost', !saved.rule_on); button.title = saved.rule || t('tr_hint'); }
    return;
  }
  if (e.target.matches('[data-tm-color]')) { d.color = e.target.value; await saveCatalog(list); }
  if (e.target.matches('[data-tm-quick]')) { d.quick = e.target.checked; await saveCatalog(list); }
  if (e.target.matches('[data-tm-name]')) {
    const next = tagFromText(e.target.value);
    const typed = e.target.value.trim();
    // Typing a built-in label another way (capitals...) only changes how it is shown.
    if (next === d.name && TAG_FIRST.includes(d.name) && typed && typed !== tagName(d.name)) { d.label = typed; await saveCatalog(list); return; }
    if (!next || next === d.name) { render(); return; }
    if (tagDef(next) && next.toLowerCase() !== d.name.toLowerCase()) { toast(t('tm_exists'), { type: 'bad' }); render(); return; }
    await replaceTag(d.name, next);
  }
});

document.addEventListener('keydown', (e) => {
  if (e.key !== 'Enter' || !e.target.matches) return;
  if (e.target.matches('#tm-new')) { e.preventDefault(); tagAction('tm-add', e.target); }
  if (e.target.matches('[data-tm-name]')) { e.preventDefault(); e.target.blur(); }
});
