/* TuringCheck — what only a nightly shows: the warning in red, and sample modules that do nothing. */

'use strict';

Object.assign(window.I18N.en, {
  ni_title: 'Test version (nightly)', ni_short: 'Security flaws, bugs and crashes are possible.',
  ni_text: 'This version can hold security flaws, bugs and crashes. It is only advised for debugging and for testing the next release.',
  ni_keep: 'Do not keep it once a newer normal version is available.', ni_final: 'The normal version {v} is available: install it instead of this one.',
  mg_share: 'Sharing', mg_share_d: 'Sends things out of this PC', mg_access: 'Accessibility', mg_access_d: 'Other ways to read and to answer',
  ma_net: 'Uses the network', ma_local: 'Offline', demo_tag: 'Sample', demo_note: 'Sample modules, only in the nightly: they do nothing and their settings are not kept.',
  demo_tickets: 'GitHub tickets', demo_tickets_hint: 'Would open a ticket for each problem reported.', demo_repo: 'Repository', demo_auto: 'Open the ticket by itself', demo_labels: 'Labels sent',
  demo_report: 'Report by e-mail', demo_report_hint: 'Would send the test report at the end of a session.', demo_when: 'When to send it', demo_day: 'Every day', demo_end: 'At the end of the session', demo_files: 'Join the files of the notes', demo_size: 'Largest size (MB)',
  demo_voice: 'Read aloud', demo_voice_hint: 'Would read each line to test aloud.', demo_speed: 'Speed', demo_steps: 'Read the steps too',
});
Object.assign(window.I18N.fr, {
  ni_title: 'Version de test (nightly)', ni_short: 'Failles, bugs et plantages possibles.',
  ni_text: 'Cette version peut contenir des failles de sécurité, des bugs et des plantages. Elle n\'est recommandée que pour le débogage et pour tester la prochaine version.',
  ni_keep: 'Ne la gardez pas si une version normale plus récente est disponible.', ni_final: 'La version normale {v} est disponible : installez-la à la place de celle-ci.',
  mg_share: 'Partage', mg_share_d: 'Envoie des éléments hors de ce PC', mg_access: 'Accessibilité', mg_access_d: 'D\'autres façons de lire et de répondre',
  ma_net: 'Utilise internet', ma_local: 'Hors ligne', demo_tag: 'Exemple', demo_note: 'Modules d\'exemple, seulement dans la nightly : ils ne font rien et leurs réglages ne sont pas gardés.',
  demo_tickets: 'Tickets GitHub', demo_tickets_hint: 'Ouvrirait un ticket pour chaque problème signalé.', demo_repo: 'Dépôt', demo_auto: 'Ouvrir le ticket tout seul', demo_labels: 'Étiquettes envoyées',
  demo_report: 'Rapport par e-mail', demo_report_hint: 'Enverrait le rapport de test à la fin d\'une séance.', demo_when: 'Quand l\'envoyer', demo_day: 'Chaque jour', demo_end: 'À la fin de la séance', demo_files: 'Joindre les fichiers des notes', demo_size: 'Taille maximale (Mo)',
  demo_voice: 'Lecture à voix haute', demo_voice_hint: 'Lirait à voix haute chaque ligne à tester.', demo_speed: 'Vitesse', demo_steps: 'Lire aussi les étapes',
});

/** Values of the sample modules, forgotten when the program closes. */
const DEMO = { demo_tickets: true, demo_repo: 'name/project', demo_auto: false, demo_labels: 'bug', demo_report: false, demo_when: 'end', demo_files: true, demo_size: 10, demo_voice: true, demo_speed: 1, demo_steps: true };

/** Sample modules: group, what they reach, and their settings (`kind`, then the choices or the bounds). */
const DEMO_MODULES = [
  { group: 'code', key: 'demo_tickets', access: 'net', options: [['demo_repo', 'text'], ['demo_auto', 'switch'], ['demo_labels', 'text']] },
  { group: 'share', icon: 'arrow', key: 'demo_report', access: 'net', options: [['demo_when', 'choice', ['end', 'day']], ['demo_files', 'switch'], ['demo_size', 'number', [1, 100]]] },
  { group: 'access', icon: 'bell', key: 'demo_voice', access: 'local', options: [['demo_speed', 'range', [0.5, 2]], ['demo_steps', 'switch']] },
];

/** Returns true when this program is a nightly. */
function isNightly() {
  return S.config.version.includes('-nightly.');
}

/** Returns one setting of a sample module. */
function demoRow(key, kind, extra) {
  const v = DEMO[key];
  const field = kind === 'switch' ? `<span class="sw-state ${v ? 'on' : ''}">${esc(t(v ? 'set_on' : 'set_off'))}</span><label class="switch"><input type="checkbox" data-demo="${key}" ${v ? 'checked' : ''}><i></i></label>`
    : kind === 'choice' ? `<select class="field" data-demo="${key}">${extra.map((x) => `<option value="${x}" ${v === x ? 'selected' : ''}>${esc(t(`demo_${x}`))}</option>`).join('')}</select>`
    : kind === 'range' ? `<input type="range" data-demo="${key}" min="${extra[0]}" max="${extra[1]}" step="0.1" value="${v}">`
    : `<input class="field ${kind === 'number' ? 'num' : ''}" data-demo="${key}" ${kind === 'number' ? 'inputmode="decimal"' : ''} value="${esc(v)}" spellcheck="false">`;
  return `<div class="set"><div class="txt">${esc(t(key))}${kind === 'number' ? `<small>${esc(t('range', { min: extra[0], max: extra[1] }))}</small>` : ''}</div>${field}</div>`;
}

/** Returns the sample modules of a group, or nothing outside a nightly. */
function demoModulesHtml(group) {
  if (!isNightly()) return '';
  return DEMO_MODULES.filter((m) => m.group === group).map((m) => `${demoRow(m.key, 'switch')}<div class="hint mod-hint"><span class="badge warn">${esc(t('demo_tag'))}</span> ${accessBadge(m.access)} ${esc(t(`${m.key}_hint`))}</div>
    ${DEMO[m.key] ? m.options.map((o) => demoRow(...o)).join('') : ''}`).join('');
}

/** Returns the groups that only hold sample modules. */
function demoGroups() {
  return isNightly() ? DEMO_MODULES.filter((m) => m.icon).map((m) => ({ name: m.group, icon: m.icon, modules: [] })) : [];
}

/** Returns the normal version that should replace this nightly, or an empty text. */
function finalWaiting() {
  const latest = UPD.state && UPD.state.latest;
  return latest && !latest.version.includes('-nightly.') ? latest.version : '';
}

/** Returns the warning of a nightly: `full` for the settings, short for the left column. */
function nightlyHtml(full) {
  if (!isNightly()) return '';
  const final = finalWaiting();
  const end = final ? t('ni_final', { v: final }) : full ? t('ni_keep') : '';
  const body = `${ICON.alert}<span><b>${esc(t('ni_title'))}</b><span>${esc(t(full ? 'ni_text' : 'ni_short'))}</span>${end ? `<strong>${esc(end)}</strong>` : ''}</span>`;
  return full ? `<div class="nightly full" role="alert">${body}</div>` : `<button class="nightly" data-nightly title="${esc(`${t('ni_text')} ${t('ni_keep')}`)}">${body}</button>`;
}

document.addEventListener('click', (e) => {
  if (!e.target.closest || !e.target.closest('[data-nightly]')) return;
  SET.cat = 'updates';
  SET.search = '';
  showView('settings');
});

document.addEventListener('change', (e) => {
  const key = e.target.dataset && e.target.dataset.demo;
  if (!key) return;
  const rule = DEMO_MODULES.flatMap((m) => m.options).find((o) => o[0] === key);
  if (e.target.type === 'checkbox') DEMO[key] = e.target.checked;
  else if (rule[1] === 'number' || rule[1] === 'range') {
    const n = parseFloat(String(e.target.value).replace(',', '.'));
    if (Number.isFinite(n)) DEMO[key] = Math.min(rule[2][1], Math.max(rule[2][0], n)); else toast(t('invalid_number'), { type: 'bad', id: 'set' });
  } else DEMO[key] = e.target.value;
  render();
});
