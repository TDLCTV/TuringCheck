/* TuringCheck — the kinds of checklist: their names, what their buttons say and how their lines move */

'use strict';

Object.assign(window.I18N.en, {
  mode_bugs: 'Bugs — the AI fixes, you confirm', bugs_badge: 'Bugs', mode_bugs_hint: 'The AI reproduces and fixes each bug; the line is archived once you confirm the fix', to_bugs: 'Convert to a list of bugs', sel_bugs: 'List of bugs', rework__bugs: 'Still there', confirm__bugs: 'Fixed', rework_asked__bugs: 'Still there',
  mode_questions: 'Questions — the AI asks, you answer', questions_badge: 'Questions', mode_questions_hint: 'Write your answer in a note, then press "Answered": the AI reads it, uses it and closes the line', to_questions: 'Convert to a list of questions', sel_questions: 'List of questions', idea_yes__questions: 'Answered', idea_no__questions: 'Not relevant', idea_approved__questions: 'Answered · waiting for the AI', idea_toast__questions: 'Answer sent. The AI will find it in its list.', idea_declined_toast__questions: 'Question set aside and archived', question_empty: 'Write your answer in a note first, then press "Answered" again.',
  mode_release: 'Before a release — checks to run again each time', release_badge: 'Release', mode_release_hint: 'Validated lines stay in place, ticked. Right-click the checklist to reset every line for the next release', to_release: 'Convert to release checks', sel_release: 'Release checks',
  mode_personal: 'My tasks — for you only', personal_badge: 'My tasks', mode_personal_hint: 'Things only you can do: the AI is not asked for them, unless you mark one as blocked', to_personal: 'Convert to my tasks', sel_personal: 'My tasks', problem__personal: 'Blocked', validate__personal: 'Done', k_validate__personal: 'Done', k_fail__personal: 'Blocked',
});
Object.assign(window.I18N.fr, {
  mode_bugs: 'Bugs — l\'IA corrige, vous confirmez', bugs_badge: 'Bugs', mode_bugs_hint: 'L\'IA reproduit et corrige chaque bug ; la ligne est archivée quand vous confirmez la correction', to_bugs: 'Convertir en liste de bugs', sel_bugs: 'Liste de bugs', rework__bugs: 'Toujours là', confirm__bugs: 'Corrigé', rework_asked__bugs: 'Toujours là',
  mode_questions: 'Questions — l\'IA demande, vous répondez', questions_badge: 'Questions', mode_questions_hint: 'Écrivez votre réponse dans une note, puis cliquez sur « Répondu » : l\'IA la lit, en tient compte et ferme la ligne', to_questions: 'Convertir en liste de questions', sel_questions: 'Liste de questions', idea_yes__questions: 'Répondu', idea_no__questions: 'Sans objet', idea_approved__questions: 'Répondu · attend l\'IA', idea_toast__questions: 'Réponse transmise. L\'IA la trouvera dans sa liste.', idea_declined_toast__questions: 'Question écartée et archivée', question_empty: 'Écrivez d\'abord votre réponse dans une note, puis cliquez de nouveau sur « Répondu ».',
  mode_release: 'Avant publication — vérifications à refaire à chaque fois', release_badge: 'Publication', mode_release_hint: 'Les lignes validées restent en place, cochées. Clic droit sur la checklist pour tout remettre à tester à la prochaine publication', to_release: 'Convertir en vérifications avant publication', sel_release: 'Vérifications avant publication',
  mode_personal: 'Mes tâches — pour vous seul', personal_badge: 'Mes tâches', mode_personal_hint: 'Ce que vous seul pouvez faire : l\'IA n\'est pas sollicitée, sauf si vous marquez une ligne comme bloquée', to_personal: 'Convertir en mes tâches', sel_personal: 'Mes tâches', problem__personal: 'Bloqué', validate__personal: 'Fait', k_validate__personal: 'Fait', k_fail__personal: 'Bloqué',
});

/** The kinds of checklist, in the order of the menus. The engine holds the same list (`MODES`, `core/src/store/mod.rs`). */
const KINDS = ['simple', 'double', 'bugs', 'ideas', 'questions', 'release', 'personal', 'discussion'];

/** Returns true for a kind whose lines are validated by the AI, then by the user. */
function doubleKind(mode) {
  return mode === 'double' || mode === 'bugs';
}

/** Returns true for a kind whose lines are answered by the user, then handled by the AI. */
function answerKind(mode) {
  return mode === 'ideas' || mode === 'questions';
}

/** Returns a text in the words of a kind of checklist (key `text__kind`), or the usual text when this kind has none. */
function kindText(mode, key) {
  return t(window.I18N.en[`${key}__${mode}`] ? `${key}__${mode}` : key);
}

/** Returns the kind of a checklist of the open project. */
function kindOf(id) {
  const c = S.project && S.project.checklists.find((x) => x.id === id);
  return c ? c.mode : 'simple';
}

/** Returns the badge that names the kind of a checklist; a list of plain tests has none. */
function kindBadge(mode) {
  if (mode === 'simple' || !KINDS.includes(mode)) return '';
  return `<span class="badge ${doubleKind(mode) ? 'warn' : answerKind(mode) || mode === 'discussion' ? 'ai' : ''}" title="${esc(t(`mode_${mode}_hint`))}">${esc(t(`${mode}_badge`))}</span>`;
}

/** Returns the entries of the selection menu that change the kind of the chosen checklists. */
function kindEntries() {
  return KINDS.map((mode) => ({ label: t(`sel_${mode}`), icon: 'layers', fn: () => selRun('list_mode', { mode }) }));
}
