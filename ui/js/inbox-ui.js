/* TuringCheck — the versions of AI_TODO.md: choice of each project, description, origin and estimated cost. */

'use strict';

Object.assign(window.I18N.en, {
  ib_title: 'List for the AI (AI_TODO.md)', ib_general: 'General setting ({name})', ib_latest: 'Always the newest', ib_compare: 'Compare the lists', ib_done: 'List changed for this project', ib_use: 'Use this list', ib_newest: 'newest',
  ib_ref: 'Version {v} · branch {b}{c}', ib_commit: ' · commit {c}', ib_now: '≈ {n} Claude tokens now', ib_example: '≈ {n} Claude tokens for the example', ib_open: 'If the AI must also open the checklists that wait: about {n} tokens more.',
  ib_note: 'Estimated for the recent Claude models (about 3 characters per token), at each reading. The example is always the same: 9 lines and 2 journal entries. The older lists show less: the AI then has to open the checklists to know the rest.',
  ib_essential: 'Essential', ib_essential_d: 'The waiting lines, why they wait, your notes and your files. Without severity, order or journal.',
  ib_sorted: 'Sorted by severity', ib_sorted_d: 'Adds the severity, the labels and the origin of the checklist; the most serious problems come first.',
  ib_sections: 'With sections', ib_sections_d: 'Adds the section each line belongs to.',
  ib_journal: 'With the journal', ib_journal_d: 'Adds your ideas without an answer and the entries you did not understand, by their title.',
  ib_zones: 'With zones', ib_zones_d: 'Adds the zones already used, so that the AI uses them again for new lines.',
  ib_labels: 'With all labels', ib_labels_d: 'Adds the labels of the notes and of the checklists; "critical" and "cosmetic" count for the order.',
  ib_complete: 'Complete', ib_complete_d: 'Adds the steps, the expected result, the last answer of the AI, what your # mentions point at, the context and the full text of the ideas. The AI no longer has to open the checklist.',
  ib_rules: 'With the rules of the labels', ib_rules_d: 'Adds the rules you gave to your labels, and what they ask the AI to answer.',
  inbox_style: 'List for the AI (AI_TODO.md)', h_inbox_style: 'What the AI reads to know what waits for it. Each project can have its own choice, on its "AI instruction" screen.',
  inbox_cut: 'Longest text in the list (characters)', h_inbox_cut: 'Complete list only: longer steps, answers and contexts are cut. Your notes never are.',
});
Object.assign(window.I18N.fr, {
  ib_title: 'Liste pour l\'IA (AI_TODO.md)', ib_general: 'Réglage général ({name})', ib_latest: 'Toujours la plus récente', ib_compare: 'Comparer les listes', ib_done: 'Liste changée pour ce projet', ib_use: 'Utiliser cette liste', ib_newest: 'la plus récente',
  ib_ref: 'Version {v} · branche {b}{c}', ib_commit: ' · commit {c}', ib_now: '≈ {n} tokens Claude maintenant', ib_example: '≈ {n} tokens Claude pour l\'exemple', ib_open: 'Si l\'IA doit aussi ouvrir les checklists en attente : environ {n} tokens de plus.',
  ib_note: 'Estimation pour les modèles Claude récents (environ 3 caractères par token), à chaque lecture. L\'exemple est toujours le même : 9 lignes et 2 entrées du journal. Les anciennes listes en montrent moins : l\'IA doit alors ouvrir les checklists pour savoir le reste.',
  ib_essential: 'Essentielle', ib_essential_d: 'Les lignes en attente, pourquoi elles attendent, vos notes et vos fichiers. Sans gravité, ni ordre, ni journal.',
  ib_sorted: 'Triée par gravité', ib_sorted_d: 'Ajoute la gravité, les étiquettes et l\'origine de la checklist ; les problèmes les plus graves viennent en premier.',
  ib_sections: 'Avec catégories', ib_sections_d: 'Ajoute la catégorie de chaque ligne.',
  ib_journal: 'Avec le journal', ib_journal_d: 'Ajoute vos idées sans réponse et les entrées que vous n\'avez pas comprises, par leur titre.',
  ib_zones: 'Avec les zones', ib_zones_d: 'Ajoute les zones déjà utilisées, pour que l\'IA les reprenne dans les nouvelles lignes.',
  ib_labels: 'Avec toutes les étiquettes', ib_labels_d: 'Ajoute les étiquettes des notes et des checklists ; « critique » et « cosmétique » comptent dans l\'ordre.',
  ib_complete: 'Complète', ib_complete_d: 'Ajoute les étapes, le résultat attendu, la dernière réponse de l\'IA, ce que désignent vos mentions #, le contexte et le texte entier des idées. L\'IA n\'a plus besoin d\'ouvrir la checklist.',
  ib_rules: 'Avec les règles des étiquettes', ib_rules_d: 'Ajoute les règles données à vos étiquettes, et ce qu\'elles demandent à l\'IA.',
  inbox_style: 'Liste pour l\'IA (AI_TODO.md)', h_inbox_style: 'Ce que l\'IA lit pour savoir ce qui l\'attend. Chaque projet peut avoir son propre choix, dans son écran « Instruction IA ».',
  inbox_cut: 'Texte le plus long dans la liste (caractères)', h_inbox_cut: 'Liste complète seulement : les étapes, réponses et contextes plus longs sont coupés. Vos notes ne le sont jamais.',
});

/** Names of the versions of the list, the newest first and the custom one last (same names as in `core/src/store/inbox.rs`). */
const INBOX_IDS = ['rules', 'complete', 'labels', 'zones', 'journal', 'sections', 'sorted', 'essential', 'custom'];

/** Returns an estimated number of tokens, rounded and written for the user. */
const roundTokens = (n) => (Math.round((n || 0) / 10) * 10).toLocaleString(S.lang);

/** Returns the choices of the general setting: the newest list, then each version. */
const inboxChoices = () => [['latest', t('ib_latest')], ...INBOX_IDS.map((id) => [id, t(`ib_${id}`)])];

/** Returns the choices of a project: the general setting first. */
function projectInboxChoices() {
  const general = inboxChoices().find(([id]) => id === S.config.settings.inbox_style);
  return [['', t('ib_general', { name: general ? general[1] : '' })], ...inboxChoices()];
}

/** Returns where a version of the list comes from. */
const inboxRef = (b) => t('ib_ref', { v: b.version, b: b.branch, c: b.commit ? t('ib_commit', { c: b.commit }) : '' });

/** Returns the part of the "AI instruction" screen about the list. */
function inboxCard(a) {
  if (!a.inboxes) return '';
  const used = a.inboxes.all.find((b) => b.id === a.inboxes.used);
  return `<div class="ib-side"><div class="label">${esc(t('ib_title'))}</div>
    <select class="field guide-sel" data-inbox>${projectInboxChoices().map(([v, l]) => `<option value="${v}" ${(a.inbox || '') === v ? 'selected' : ''}>${esc(l)}</option>`).join('')}</select>
    <span class="hint"><b>${esc(t(`ib_${used.id}`))}</b> — ${esc(t(`ib_${used.id}_d`))}</span>
    <span class="hint">${esc(inboxRef(used))}<br>${esc(t('ib_now', { n: roundTokens(used.now) }))}</span>
    <button class="btn" data-inbox-compare>${ICON.eye}${esc(t('ib_compare'))}</button>
    <button class="btn" data-inbox-edit>${ICON.gear}${esc(t('ib_custom_edit'))}</button></div>`;
}

/** Saves the list chosen for the project and shows the screen again. */
async function setInbox(style) {
  if (await act('set_inbox', { style })) toast(t('ib_done'), { id: 'set' });
  showView('ai');
}

/** Opens the window that compares the lists, and applies the one chosen. */
async function compareInboxes() {
  const a = S.ai, before = a.inbox || '';
  const row = (id, title, text, more) => `<label class="ib-row"><input type="radio" name="inbox" value="${id}" ${before === id ? 'checked' : ''}><span class="ib-txt"><b>${esc(title)}</b>${text ? `<span>${esc(text)}</span>` : ''}${more}</span></label>`;
  const rows = projectInboxChoices().slice(0, 2).map(([id, name]) => row(id, name, '', '')).join('') + a.inboxes.all.map((b, i) => row(b.id, t(`ib_${b.id}`) + (i ? '' : ` (${t('ib_newest')})`), t(`ib_${b.id}_d`),
    `<small>${esc(inboxRef(b))}</small><span class="ib-cost"><span class="badge">${esc(t('ib_now', { n: roundTokens(b.now) }))}</span><span class="badge">${esc(t('ib_example', { n: roundTokens(b.example) }))}</span></span>`)).join('');
  let pick = before;
  const answer = modal({ title: t('ib_title'), text: t('ib_note') + (a.inboxes.open ? `\n${t('ib_open', { n: roundTokens(a.inboxes.open) })}` : ''), ok: t('ib_use'), after: `<div class="ib-list">${rows}</div>` });
  const list = $$('.ib-list').pop();
  list.closest('.modal').classList.add('ib-modal');
  list.addEventListener('change', (e) => { pick = e.target.value; });
  if (await answer && pick !== before) setInbox(pick);
}

document.addEventListener('change', (e) => {
  if (e.target.matches && e.target.matches('[data-inbox]')) setInbox(e.target.value);
});
document.addEventListener('click', (e) => {
  if (e.target.closest && e.target.closest('[data-inbox-compare]')) compareInboxes();
});
