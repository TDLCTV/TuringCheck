/* TuringCheck — what only a nightly shows: the warning in red. */

'use strict';

Object.assign(window.I18N.en, {
  nightly_quiet: 'Discreet warning (small and grey)', ni_title: 'Test version (nightly)', ni_short: 'Security flaws, bugs and crashes are possible.',
  ni_text: 'This version can hold security flaws, bugs and crashes. It is only advised for debugging and for testing the next release.',
  ni_keep: 'Do not keep it once a newer normal version is available.', ni_final: 'The normal version {v} is available: install it instead of this one.',
});
Object.assign(window.I18N.fr, {
  nightly_quiet: 'Avertissement discret (petit et gris)', ni_title: 'Version de test (nightly)', ni_short: 'Failles, bugs et plantages possibles.',
  ni_text: 'Cette version peut contenir des failles de sécurité, des bugs et des plantages. Elle n\'est recommandée que pour le débogage et pour tester la prochaine version.',
  ni_keep: 'Ne la gardez pas si une version normale plus récente est disponible.', ni_final: 'La version normale {v} est disponible : installez-la à la place de celle-ci.',
});

/** Returns true when this program is a nightly. */
function isNightly() {
  return S.config.version.includes('-nightly.');
}

/** Returns the normal version that should replace this nightly, or an empty text. */
function finalWaiting() {
  const latest = UPD.state && UPD.state.latest;
  return latest && !latest.version.includes('-nightly.') ? latest.version : '';
}

/** Names the nightly in the title of the window while its warning is discreet. */
function nightlyTitle() {
  const [number, day] = S.config.version.split('-nightly.');
  const title = S.config.settings.nightly_quiet ? `TuringCheck - nightly ${number} (${day})` : 'TuringCheck';
  if (!T || title === nightlyTitle.shown) return;
  nightlyTitle.shown = title;
  T.core.invoke('set_title', { title }).catch(() => {});
}

/** Returns the warning of a nightly: `full` for the settings, short for the left column. */
function nightlyHtml(full) {
  if (!isNightly()) return '';
  nightlyTitle();
  const quiet = S.config.settings.nightly_quiet ? ' quiet' : '';
  const final = finalWaiting();
  const end = final ? t('ni_final', { v: final }) : full ? t('ni_keep') : '';
  const body = `${ICON.alert}<span><b>${esc(t('ni_title'))}</b><span>${esc(t(full ? 'ni_text' : 'ni_short'))}</span>${end ? `<strong>${esc(end)}</strong>` : ''}</span>`;
  return full ? `<div class="nightly full${quiet}" role="alert">${body}</div>` : `<button class="nightly${quiet}" data-nightly title="${esc(`${t('ni_text')} ${t('ni_keep')}`)}">${body}</button>`;
}

document.addEventListener('click', (e) => {
  if (!e.target.closest || !e.target.closest('[data-nightly]')) return;
  SET.cat = 'updates';
  SET.search = '';
  showView('settings');
});
