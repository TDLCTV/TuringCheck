/* TuringCheck — the custom list for the AI: each part on or off, its limits, its cost for Claude and what it writes. */

'use strict';

Object.assign(window.I18N.en, {
  ib_custom: 'Custom', ib_custom_d: 'Holds what you chose: each instruction, each content and each limit is on or off.', ib_custom_edit: 'Set up the custom list…', ibc_title: 'Custom list for the AI',
  ibc_note: 'Costs are in Claude tokens, at each reading. They are estimated for the recent Claude models (about 3 characters per token); another AI counts differently. For each choice: this project now, then the example (ex.), always the same (9 lines and 2 journal entries). The number and the text of each line are always written.',
  ibc_now: 'This project now: ≈ {n} Claude tokens', ibc_example: 'Example: ≈ {n} Claude tokens', ibc_from: 'Start from', ibc_all: 'All on', ibc_none: 'All off', ibc_choose: 'Choose a list…',
  ibc_short: '{a} tokens · ex. {b}', ibc_cost: 'Claude tokens, estimated: {a} for this project now, {b} for the example', ibc_here: 'Use in this project', ibc_everywhere: 'Use as the general list', ibc_everywhere_d: 'Used by every project that has no choice of its own.',
  ibc_see: 'See what the AI will read', ibc_see_now: 'This project', ibc_see_example: 'Example', ibc_done: 'Custom list saved', ibc_general_done: 'Custom list saved for every project without its own choice', ibc_risk: 'The AI may miss something: {names}.',
  ibg_guide: 'Instructions for the AI', ibg_lines: 'Lines shown and their order', ibg_details: 'What each line holds', ibg_checklist: 'What each checklist holds', ibg_journal: 'Journal and zones', ibg_limits: 'Limits',
  ibp_generated: 'Do not edit the file', ibp_generated_d: 'Says the file is written by TuringCheck.', ibp_read_first: 'Read this file first', ibp_read_first_d: 'Asks not to open the checklists without a reason.', ibp_order_note: 'Explain the order', ibp_order_note_d: 'Says the most serious problems come first.', ibp_why: 'Why the line waits', ibp_why_d: 'Problem, rework, to do… with what is expected of the AI.', ibp_hidden: 'Say what is hidden', ibp_hidden_d: 'Counts what waits but is not shown because of your choices.',
  ibp_problems: 'Problems you reported', ibp_problems_d: 'Lines marked as a problem.', ibp_reworks: 'Lines to rework', ibp_reworks_d: 'Double validation: what you sent back.', ibp_tasks: 'Tasks to do', ibp_tasks_d: 'Double validation: what the AI has not started.', ibp_remarks: 'Lines not tested, with a remark', ibp_remarks_d: 'You wrote a note without giving a result.', ibp_answers: 'Lines to confirm with a note from you', ibp_answers_d: 'Double validation: you wrote after the answer of the AI.', ibp_confirmed: 'Lines you confirmed', ibp_confirmed_d: 'Double validation: the AI still has to review them.', ibp_approved: 'Ideas you approved', ibp_approved_d: 'Lists of ideas: what the AI must build.', ibp_rules: 'Rules of the labels', ibp_rules_d: 'The rules of your labels, and the lines they ask to answer.', ibp_sort: 'Most serious first', ibp_sort_d: 'Sorts the lines by severity in each checklist.', ibp_quick_rank: 'Labels count for the order', ibp_quick_rank_d: '"critical" and "cosmetic" replace a missing severity.',
  ibp_severity: 'Severity', ibp_severity_d: 'Blocking, annoying or cosmetic.', ibp_tags: 'Labels of the line', ibp_tags_d: 'The labels you put on it.', ibp_section: 'Section', ibp_section_d: 'The group the line belongs to.', ibp_round: 'Round', ibp_round_d: 'Double validation: how many times it came back.', ibp_steps: 'Steps', ibp_steps_d: 'How to run the test.', ibp_expected: 'Expected result', ibp_expected_d: 'What must be observed.', ibp_answer: 'Last answer of the AI', ibp_answer_d: 'What it said it did, before your note.', ibp_notes: 'Your new notes', ibp_notes_d: 'What you wrote since that answer.', ibp_note_tags: 'Labels of the notes', ibp_note_tags_d: 'Written beside each note; needs your notes.', ibp_files: 'Your pictures and files', ibp_files_d: 'The path of each new file.', ibp_mentions: 'Content of the # mentions', ibp_mentions_d: 'What each number points at, in one sentence.',
  ibp_mode: 'Kind of checklist', ibp_mode_d: 'Simple, double validation or ideas.', ibp_list_file: 'File of the checklist', ibp_list_file_d: 'Where to change the line.', ibp_origin: 'Origin', ibp_origin_d: 'Version, branch and commit of the checklist.', ibp_list_tags: 'Labels of the checklist', ibp_list_tags_d: 'The labels you put on it.', ibp_context: 'Context', ibp_context_d: 'What changed, in one or two sentences.',
  ibp_unclear: 'Entries you did not understand', ibp_unclear_d: 'The AI must explain them again.', ibp_ideas: 'Your ideas without an answer', ibp_ideas_d: 'The AI must give its opinion.', ibp_journal_text: 'Full text of the entries', ibp_journal_text_d: 'Otherwise the title alone.', ibp_journal_file: 'File of the journal', ibp_journal_file_d: 'Where the entries are.', ibp_journal_how: 'How to answer', ibp_journal_how_d: 'With the tool, never by hand.', ibp_zones: 'Zones already used', ibp_zones_d: 'So that new lines use the same ones.',
  ibl_cut: 'Longest step, answer or context (characters)', ibl_note_cut: 'Longest note of yours (characters, 0: never cut)', ibl_mention_cut: 'Longest text of a # mention (characters)', ibl_max_lines: 'Lines shown at most (0: all)',
});
Object.assign(window.I18N.fr, {
  ib_custom: 'Personnalisée', ib_custom_d: 'Contient ce que vous avez choisi : chaque instruction, chaque contenu et chaque limite s\'active ou se désactive.', ib_custom_edit: 'Régler la liste personnalisée…', ibc_title: 'Liste personnalisée pour l\'IA',
  ibc_note: 'Les coûts sont en tokens Claude, à chaque lecture. Ils sont estimés pour les modèles Claude récents (environ 3 caractères par token) ; une autre IA compte autrement. Pour chaque choix : ce projet maintenant, puis l\'exemple (ex.), toujours le même (9 lignes et 2 entrées du journal). Le numéro et le texte de chaque ligne sont toujours écrits.',
  ibc_now: 'Ce projet maintenant : ≈ {n} tokens Claude', ibc_example: 'Exemple : ≈ {n} tokens Claude', ibc_from: 'Partir de', ibc_all: 'Tout activer', ibc_none: 'Tout désactiver', ibc_choose: 'Choisir une liste…',
  ibc_short: '{a} tokens · ex. {b}', ibc_cost: 'Tokens Claude, estimation : {a} pour ce projet maintenant, {b} pour l\'exemple', ibc_here: 'Utiliser dans ce projet', ibc_everywhere: 'Utiliser comme liste générale', ibc_everywhere_d: 'Utilisée par tous les projets qui n\'ont pas leur propre choix.',
  ibc_see: 'Voir ce que l\'IA lira', ibc_see_now: 'Ce projet', ibc_see_example: 'Exemple', ibc_done: 'Liste personnalisée enregistrée', ibc_general_done: 'Liste personnalisée enregistrée pour tous les projets sans choix propre', ibc_risk: 'L\'IA risque de manquer quelque chose : {names}.',
  ibg_guide: 'Instructions pour l\'IA', ibg_lines: 'Lignes montrées et leur ordre', ibg_details: 'Contenu de chaque ligne', ibg_checklist: 'Contenu de chaque checklist', ibg_journal: 'Journal et zones', ibg_limits: 'Limites',
  ibp_generated: 'Ne pas modifier le fichier', ibp_generated_d: 'Dit que le fichier est écrit par TuringCheck.', ibp_read_first: 'Lire ce fichier en premier', ibp_read_first_d: 'Demande de ne pas ouvrir les checklists sans raison.', ibp_order_note: 'Expliquer l\'ordre', ibp_order_note_d: 'Dit que les problèmes les plus graves viennent en premier.', ibp_why: 'Pourquoi la ligne attend', ibp_why_d: 'Problème, à retravailler, à faire… et ce que l\'IA doit faire.', ibp_hidden: 'Dire ce qui est caché', ibp_hidden_d: 'Compte ce qui attend mais n\'est pas montré à cause de vos choix.',
  ibp_problems: 'Problèmes signalés', ibp_problems_d: 'Les lignes marquées en problème.', ibp_reworks: 'Lignes à retravailler', ibp_reworks_d: 'Double validation : ce que vous avez renvoyé.', ibp_tasks: 'Tâches à faire', ibp_tasks_d: 'Double validation : ce que l\'IA n\'a pas commencé.', ibp_remarks: 'Lignes non testées avec une remarque', ibp_remarks_d: 'Vous avez écrit une note sans donner de résultat.', ibp_answers: 'Lignes à confirmer avec une note de vous', ibp_answers_d: 'Double validation : vous avez écrit après la réponse de l\'IA.', ibp_confirmed: 'Lignes confirmées', ibp_confirmed_d: 'Double validation : l\'IA doit encore les relire.', ibp_approved: 'Idées approuvées', ibp_approved_d: 'Listes d\'idées : ce que l\'IA doit réaliser.', ibp_rules: 'Règles des étiquettes', ibp_rules_d: 'Les règles de vos étiquettes, et les lignes auxquelles elles demandent de répondre.', ibp_sort: 'Les plus graves en premier', ibp_sort_d: 'Trie les lignes par gravité dans chaque checklist.', ibp_quick_rank: 'Les étiquettes comptent dans l\'ordre', ibp_quick_rank_d: '« critique » et « cosmétique » remplacent une gravité absente.',
  ibp_severity: 'Gravité', ibp_severity_d: 'Bloquant, gênant ou cosmétique.', ibp_tags: 'Étiquettes de la ligne', ibp_tags_d: 'Celles que vous y avez mises.', ibp_section: 'Catégorie', ibp_section_d: 'Le groupe de la ligne.', ibp_round: 'Tour', ibp_round_d: 'Double validation : combien de fois elle est revenue.', ibp_steps: 'Étapes', ibp_steps_d: 'Comment faire le test.', ibp_expected: 'Résultat attendu', ibp_expected_d: 'Ce qui doit être observé.', ibp_answer: 'Dernière réponse de l\'IA', ibp_answer_d: 'Ce qu\'elle a dit avoir fait, avant votre note.', ibp_notes: 'Vos nouvelles notes', ibp_notes_d: 'Ce que vous avez écrit depuis cette réponse.', ibp_note_tags: 'Étiquettes des notes', ibp_note_tags_d: 'Écrites à côté de chaque note ; demande vos notes.', ibp_files: 'Vos captures et fichiers', ibp_files_d: 'Le chemin de chaque nouveau fichier.', ibp_mentions: 'Contenu des mentions #', ibp_mentions_d: 'Ce que désigne chaque numéro, en une phrase.',
  ibp_mode: 'Type de checklist', ibp_mode_d: 'Simple, double validation ou idées.', ibp_list_file: 'Fichier de la checklist', ibp_list_file_d: 'Où modifier la ligne.', ibp_origin: 'Origine', ibp_origin_d: 'Version, branche et commit de la checklist.', ibp_list_tags: 'Étiquettes de la checklist', ibp_list_tags_d: 'Celles que vous y avez mises.', ibp_context: 'Contexte', ibp_context_d: 'Ce qui a changé, en une ou deux phrases.',
  ibp_unclear: 'Entrées pas comprises', ibp_unclear_d: 'L\'IA doit les réexpliquer.', ibp_ideas: 'Vos idées sans réponse', ibp_ideas_d: 'L\'IA doit donner son avis.', ibp_journal_text: 'Texte entier des entrées', ibp_journal_text_d: 'Sinon, le titre seul.', ibp_journal_file: 'Fichier du journal', ibp_journal_file_d: 'Où se trouvent les entrées.', ibp_journal_how: 'Comment répondre', ibp_journal_how_d: 'Avec l\'outil, jamais à la main.', ibp_zones: 'Zones déjà utilisées', ibp_zones_d: 'Pour que les nouvelles lignes reprennent les mêmes.',
  ibl_cut: 'Étape, réponse ou contexte le plus long (caractères)', ibl_note_cut: 'Votre note la plus longue (caractères, 0 : jamais coupée)', ibl_mention_cut: 'Texte le plus long d\'une mention # (caractères)', ibl_max_lines: 'Nombre de lignes au plus (0 : toutes)',
});

/** Limits of the custom list, with their smallest value. */
const INBOX_LIMITS = [['cut', 20], ['note_cut', 0], ['mention_cut', 20], ['max_lines', 0]];
/** Parts without which the AI may miss a request of the user. */
const INBOX_VITAL = ['problems', 'reworks', 'tasks', 'remarks', 'approved', 'notes', 'files', 'why'];

/** Opens the window of the custom list; every change shows its cost and its text at once. */
async function editInbox() {
  let options = { ...S.ai.inboxes.custom }, shown = await api('inbox_preview', { path: S.project.path, options }).catch((e) => { toast(errText(e), { type: 'bad' }); });
  if (!shown) return;
  let example = false, turn = 0;
  const groups = [...new Set(shown.parts.map((p) => p.group))];
  const part = (p) => `<label class="ibc-part"><span class="ib-txt"><b>${esc(t(`ibp_${p.id}`))}</b><small>${esc(t(`ibp_${p.id}_d`))}</small></span><span class="badge ibc-cost" data-cost="${p.id}"></span><span class="switch"><input type="checkbox" data-part="${p.id}"><i></i></span></label>`;
  const body = `<div class="ibc-tools"><select class="field" data-from><option value="">${esc(t('ibc_from'))} : ${esc(t('ibc_choose'))}</option>${INBOX_IDS.filter((id) => id !== 'custom').map((id) => `<option value="${id}">${esc(t(`ib_${id}`))}</option>`).join('')}</select><button type="button" class="btn small" data-all="1">${esc(t('ibc_all'))}</button><button type="button" class="btn small" data-all="0">${esc(t('ibc_none'))}</button></div>
    <div class="ibc-total"><b data-total="now"></b><span data-total="example"></span><span class="ibc-risk" data-risk></span></div>
    <div class="ib-list ibc-list">${groups.map((g) => `<section><h4>${esc(t(`ibg_${g}`))}</h4>${shown.parts.filter((p) => p.group === g).map(part).join('')}</section>`).join('')}
      <section><h4>${esc(t('ibg_limits'))}</h4>${INBOX_LIMITS.map(([key, min]) => `<label class="ibc-part"><span class="ib-txt"><b>${esc(t(`ibl_${key}`))}</b><small>${esc(t('range', { min, max: 100000 }))}</small></span><input class="field num" data-limit="${key}" inputmode="numeric" autocomplete="off"></label>`).join('')}</section>
      <details class="ibc-see"><summary>${esc(t('ibc_see'))}</summary><div class="ibc-tools"><button type="button" class="btn small" data-see="0">${esc(t('ibc_see_now'))}</button><button type="button" class="btn small" data-see="1">${esc(t('ibc_see_example'))}</button></div><pre></pre></details></div>`;
  const answer = modal({ title: t('ibc_title'), text: t('ibc_note'), ok: t('ibc_here'), extra: [{ value: 'general', label: t('ibc_everywhere') }], after: body });
  const box = $$('.ibc-list').pop().closest('.modal');
  box.classList.add('ib-modal', 'ibc-modal');
  $('[data-extra]', box).title = t('ibc_everywhere_d');

  /** Shows the last answer of the engine in place: nothing is drawn again. */
  const draw = () => {
    for (const p of shown.parts) {
      $(`[data-part="${p.id}"]`, box).checked = p.on;
      const cost = $(`[data-cost="${p.id}"]`, box);
      setText(cost, t('ibc_short', { a: p.now, b: p.example }));
      cost.title = t('ibc_cost', { a: p.now, b: p.example });
      cost.classList.toggle('off', !p.on);
    }
    for (const [key] of INBOX_LIMITS) { const f = $(`[data-limit="${key}"]`, box); if (f !== document.activeElement) f.value = shown.options[key]; }
    setText($('[data-total="now"]', box), t('ibc_now', { n: shown.now.toLocaleString(S.lang) }));
    setText($('[data-total="example"]', box), t('ibc_example', { n: shown.example.toLocaleString(S.lang) }));
    const missing = INBOX_VITAL.filter((id) => shown.options.off.includes(id));
    setText($('[data-risk]', box), missing.length ? t('ibc_risk', { names: missing.map((id) => t(`ibp_${id}`)).join(', ') }) : '');
    setText($('pre', box), example ? shown.example_text : shown.text);
    $$('[data-see]', box).forEach((b) => b.classList.toggle('primary', (b.dataset.see === '1') === example));
  };
  /** Asks the engine what the new choices give; a late answer never replaces a newer one. */
  const change = async (next) => {
    options = { ...options, ...next };
    const mine = ++turn;
    try {
      const out = await api('inbox_preview', { path: S.project.path, options });
      if (mine === turn) { shown = out; draw(); }
    } catch (e) { toast(errText(e), { type: 'bad' }); }
  };
  draw();
  box.addEventListener('change', (e) => {
    const { part: id, limit } = e.target.dataset;
    if (id) change({ off: e.target.checked ? options.off.filter((x) => x !== id) : [...options.off, id] });
    else if (limit) {
      const min = INBOX_LIMITS.find(([key]) => key === limit)[1], n = Number(e.target.value.trim().replace(',', '.'));
      const value = e.target.value.trim() !== '' && Number.isFinite(n) ? Math.min(100000, Math.max(min, Math.round(n))) : shown.options[limit];
      e.target.value = value;
      change({ [limit]: value });
    } else if (e.target.matches('[data-from]') && e.target.value) {
      // A version of the list holds the parts known at its time.
      const level = INBOX_IDS.filter((x) => x !== 'custom').reverse().indexOf(e.target.value) + 1;
      change({ off: shown.parts.filter((p) => p.since > level && p.since <= INBOX_IDS.length - 1).map((p) => p.id) });
      e.target.value = '';
    }
  });
  box.addEventListener('click', (e) => {
    const { all, see } = e.target.dataset;
    if (all) change({ off: all === '1' ? [] : shown.parts.map((p) => p.id) });
    if (see) { example = see === '1'; draw(); }
  });
  const done = await answer;
  if (!done) return;
  const general = done.extra === 'general';
  if (await act('set_inbox_custom', { options, general })) toast(t(general ? 'ibc_general_done' : 'ibc_done'), { id: 'set' });
  // The general setting changed in the engine: what the interface keeps must follow before it is saved again.
  if (general) S.config = await api('get_config').catch(() => S.config);
  showView('ai');
}

document.addEventListener('click', (e) => {
  if (e.target.closest && e.target.closest('[data-inbox-edit]')) editInbox();
});
