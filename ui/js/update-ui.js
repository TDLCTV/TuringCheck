/* TuringCheck — updates: new versions published on GitHub. Nothing is installed without a click of the user. */

'use strict';

Object.assign(window.I18N.en, {
  s_updates: 'Updates', cat_updates_d: 'New versions of TuringCheck', upd_page_d: 'Every version and what changed, in your browser.', module_update: 'Look for new versions', module_update_hint: 'Looks for new versions of TuringCheck on its GitHub page. Only that page is contacted and nothing about you is sent. The file is checked before use, and nothing is installed without your agreement. When off, TuringCheck never uses the network.', update_auto: 'Look by itself', update_hours: 'Hours between two looks',
  h_module_update: 'Turn off to cut every connection.', h_update_auto: 'Otherwise, only when you click the button below.', h_update_hours: '24 looks once a day.',
  upd_now: 'Look now', upd_last: 'Last look: {d}', upd_never: 'Never looked yet', upd_none: 'TuringCheck {v} is the latest version.', upd_new: 'Version {v} is available', upd_open: 'See', upd_skipped: 'Version {v} is ignored', upd_unskip: 'Stop ignoring it',
  upd_ask_t: 'Look for new versions?', upd_ask_d: 'TuringCheck can look once a day on its GitHub page if a new version exists. Nothing about you is sent, and nothing is installed without your agreement.\n\nYou can change this in Settings, Updates.', upd_yes: 'Yes, look', upd_no: 'No, stay offline',
  upd_from: 'You have version {v}.', upd_get: 'Download ({s})', upd_later: 'Later', upd_skip: 'Ignore this version', upd_page: 'Open the page', upd_loading: 'Downloading… {p} %', upd_ready: 'The file is downloaded and verified. TuringCheck closes, updates itself, then opens again. What you were writing is kept.', upd_ready_portable: 'The file is downloaded and verified. The program files are replaced, your data is not touched, then TuringCheck opens again.', upd_install: 'Install and restart', upd_installing: 'Installing…',
  upd_notify: 'This copy is updated by hand: download the new package on the page, then install it as you did the first time.', upd_nofile: 'This version has no file that can be verified for your copy. You can open its page.', upd_window: 'Installing is only possible in the program itself.',
  err_update_network: 'GitHub cannot be reached. Check the connection and try again.', err_update_none: 'No newer version was found.', err_update_answer: 'The answer of GitHub was not understood.', err_update_unsafe: 'The file is not the published one, or cannot be verified: it was not kept.', err_update_file: 'The files could not be replaced. Nothing was changed.', err_update_busy: 'A download is already running.', err_module_off: 'The search for new versions is off.',
  help_private_upd: 'No account, no telemetry. The search for new versions only reads the GitHub page of TuringCheck; it can be turned off.',
});
Object.assign(window.I18N.fr, {
  s_updates: 'Mises à jour', cat_updates_d: 'Nouvelles versions de TuringCheck', upd_page_d: 'Toutes les versions et leurs nouveautés, dans votre navigateur.', module_update: 'Chercher les nouvelles versions', module_update_hint: 'Cherche les nouvelles versions de TuringCheck sur sa page GitHub. Seule cette page est contactée et rien sur vous n\'est envoyé. Le fichier est vérifié avant usage, et rien n\'est installé sans votre accord. Coupé, TuringCheck n\'utilise jamais le réseau.', update_auto: 'Chercher tout seul', update_hours: 'Heures entre deux recherches',
  h_module_update: 'Coupez-le pour supprimer toute connexion.', h_update_auto: 'Sinon, seulement quand vous cliquez sur le bouton ci-dessous.', h_update_hours: '24 : une recherche par jour.',
  upd_now: 'Chercher maintenant', upd_last: 'Dernière recherche : {d}', upd_never: 'Aucune recherche pour l\'instant', upd_none: 'TuringCheck {v} est la dernière version.', upd_new: 'La version {v} est disponible', upd_open: 'Voir', upd_skipped: 'La version {v} est ignorée', upd_unskip: 'Ne plus l\'ignorer',
  upd_ask_t: 'Chercher les nouvelles versions ?', upd_ask_d: 'TuringCheck peut regarder une fois par jour sur sa page GitHub si une nouvelle version existe. Rien sur vous n\'est envoyé, et rien n\'est installé sans votre accord.\n\nVous pourrez changer d\'avis dans Paramètres, Mises à jour.', upd_yes: 'Oui, chercher', upd_no: 'Non, rester hors ligne',
  upd_from: 'Vous avez la version {v}.', upd_get: 'Télécharger ({s})', upd_later: 'Plus tard', upd_skip: 'Ignorer cette version', upd_page: 'Ouvrir la page', upd_loading: 'Téléchargement… {p} %', upd_ready: 'Le fichier est téléchargé et vérifié. TuringCheck se ferme, se met à jour, puis se rouvre. Ce que vous écriviez est gardé.', upd_ready_portable: 'Le fichier est téléchargé et vérifié. Les fichiers du programme sont remplacés, vos données ne sont pas touchées, puis TuringCheck se rouvre.', upd_install: 'Installer et redémarrer', upd_installing: 'Installation…',
  upd_notify: 'Cette copie se met à jour à la main : téléchargez le nouveau paquet sur la page, puis installez-le comme la première fois.', upd_nofile: 'Cette version n\'a pas de fichier vérifiable pour votre copie. Vous pouvez ouvrir sa page.', upd_window: 'L\'installation n\'est possible que dans le programme lui-même.',
  err_update_network: 'GitHub est injoignable. Vérifiez la connexion et réessayez.', err_update_none: 'Aucune version plus récente.', err_update_answer: 'La réponse de GitHub n\'a pas été comprise.', err_update_unsafe: 'Le fichier n\'est pas celui publié, ou ne peut pas être vérifié : il n\'a pas été gardé.', err_update_file: 'Les fichiers n\'ont pas pu être remplacés. Rien n\'a changé.', err_update_busy: 'Un téléchargement est déjà en cours.', err_module_off: 'Ce module est coupé.',
  help_private_upd: 'Pas de compte, pas de télémétrie. La recherche de nouvelles versions lit seulement la page GitHub de TuringCheck ; elle peut être coupée.',
});

/** Last known state of the module, and the version already announced in this session. */
const UPD = { state: null, told: '', timer: 0 };

/** Runs a command of the module and keeps the state it returns. */
async function updCall(cmd, args = {}) {
  UPD.state = await api(cmd, args);
  return UPD.state;
}

/** Looks for a new version; `force` is the click of the user, who then always gets an answer. */
async function lookForUpdate(force) {
  if (!S.config.settings.module_update) return;
  try {
    const u = await updCall('update_check', { force });
    if (force && !u.latest) toast(t('upd_none', { v: u.current }), { id: 'upd' });
    if (force && u.latest) { render(); updateWindow(); return; }
    if (u.latest && !u.skipped && UPD.told !== u.latest.version) {
      UPD.told = u.latest.version;
      toast(t('upd_new', { v: u.latest.version }), { type: 'info', id: 'upd', action: { label: t('upd_open'), fn: updateWindow } });
    }
  } catch (e) {
    // Without a click, a missing connection is not worth a message.
    if (force) toast(errText(e), { type: 'bad', id: 'upd' });
  }
  if (S.view === 'settings') render(); else renderSidebar();
}

/** Starts the module: asks once whether it may be used, then looks from time to time. */
async function startUpdates() {
  if (X.overlay) return;
  const s = S.config.settings;
  if (!s.update_asked && !s.module_update) {
    const out = await modal({ title: t('upd_ask_t'), text: t('upd_ask_d'), ok: t('upd_yes'), cancel: t('upd_no') });
    await quietSettings({ update_asked: true, module_update: !!out });
    if (S.view === 'settings') render();
  }
  lookForUpdate(false);
  // The engine only contacts GitHub when the chosen delay has passed.
  clearInterval(UPD.timer);
  UPD.timer = setInterval(() => lookForUpdate(false), 10 * 60 * 1000);
}

/** Returns the button of the left column that announces a new version. */
function updateButtonHtml() {
  const u = UPD.state;
  if (!S.config.settings.module_update || !u || !u.latest || S.config.settings.update_skip === u.latest.version) return '';
  return `<button class="btn now-btn upd-btn" data-act="upd-open">${ICON.download}${esc(t('upd_new', { v: u.latest.version }))}</button>`;
}

/** Returns the category "Updates" of the settings. */
function updateSettings(sw, num) {
  const s = S.config.settings, u = UPD.state;
  const head = `<div class="card" data-cat="updates"><h2>${esc(t('s_updates'))}</h2>${nightlyHtml(true)}${isNightly() ? sw('nightly_quiet') : ''}${sw('module_update')}<div class="hint" style="margin:-4px 0 10px">${esc(t('module_update_hint'))}</div>`;
  const page = `<div class="set"><div class="txt"><small>${esc(t('upd_page_d'))}</small></div><button class="btn small" data-act="upd-page">${esc(t('upd_page'))}</button></div></div>`;
  if (!s.module_update) return head + page;
  const skipped = s.update_skip && u && u.latest && u.latest.version === s.update_skip;
  const last = u && u.checked ? t('upd_last', { d: when(new Date(u.checked * 1000).toISOString()) }) : t('upd_never');
  return `${head}${sw('update_auto')}${num('update_hours')}<div class="set"><div class="txt">${esc(u && u.latest ? t(skipped ? 'upd_skipped' : 'upd_new', { v: u.latest.version }) : `TuringCheck ${S.config.version}`)}<small>${esc(last)}</small></div>
    ${skipped ? `<button class="btn small" data-act="upd-unskip">${esc(t('upd_unskip'))}</button>` : ''}${u && u.latest ? `<button class="btn small primary" data-act="upd-open">${esc(t('upd_open'))}</button>` : ''}<button class="btn small" data-act="upd-check">${ICON.search}${esc(t('upd_now'))}</button></div>${page}`;
}

/** Shows the new version: what changed, the download with its progress, then the installation. */
function updateWindow() {
  if ($('.upd-veil') || !UPD.state || !UPD.state.latest) return;
  const veil = document.createElement('div');
  veil.className = 'veil upd-veil';
  veil.innerHTML = '<div class="modal"><h3></h3><div class="hint" data-p="from"></div><div class="upd-notes pre"></div><div class="hint" data-p="text"></div><div class="upd-bar"><i></i></div><div class="actions"></div></div>';
  let timer = 0, installing = false;
  const close = () => { clearInterval(timer); veil.remove(); };
  const draw = () => {
    const u = UPD.state, v = u.latest;
    const manual = u.kind === 'notify', file = v.file;
    const p = u.total ? Math.floor((u.done / u.total) * 100) : 0;
    const text = installing ? t('upd_installing') : u.busy ? t('upd_loading', { p }) : u.ready ? t(u.kind === 'portable' ? 'upd_ready_portable' : 'upd_ready') : manual ? t('upd_notify') : file ? '' : t('upd_nofile');
    const main = installing || u.busy ? '' : u.ready ? `<button class="btn primary" data-u="install">${ICON.check}${esc(t('upd_install'))}</button>`
      : file && !manual ? `<button class="btn primary" data-u="get">${ICON.download}${esc(t('upd_get', { s: bytes(file.size) }))}</button>` : `<button class="btn primary" data-u="page">${esc(t('upd_page'))}</button>`;
    // Drawing the whole window again would play its entrance again at each step of the download.
    setText($('h3', veil), t('upd_new', { v: v.version }));
    setText($('[data-p="from"]', veil), t('upd_from', { v: u.current }));
    setText($('.upd-notes', veil), v.notes);
    setText($('[data-p="text"]', veil), text);
    $('[data-p="text"]', veil).hidden = !text;
    $('.upd-bar', veil).hidden = !u.busy;
    $('.upd-bar i', veil).style.width = `${p}%`;
    setHtml($('.actions', veil), `${installing || u.busy || u.ready ? '' : `<button class="btn ghost" data-u="skip">${esc(t('upd_skip'))}</button>`}${file && !manual && !u.busy && !u.ready ? `<button class="btn ghost" data-u="page">${esc(t('upd_page'))}</button>` : ''}${installing ? '' : `<button class="btn" data-u="later">${esc(t('upd_later'))}</button>`}${main}`);
  };
  veil.addEventListener('click', async (e) => {
    const b = e.target.closest('[data-u]');
    if (!b) return;
    switch (b.dataset.u) {
      case 'later': close(); break;
      case 'skip': close(); await quietSettings({ update_skip: UPD.state.latest.version }); render(); break;
      case 'page': openReleasePage(); break;
      case 'get':
        UPD.state.busy = true; UPD.state.done = 0;
        draw();
        // The download answers when it is over; its progress is read meanwhile.
        timer = setInterval(async () => { const s = await api('update_state').catch(() => null); if (s && s.busy && UPD.state.busy) { UPD.state = s; draw(); } }, 400);
        try { await updCall('update_download'); } catch (err) { toast(errText(err), { type: 'bad' }); await updCall('update_state').catch(() => {}); UPD.state.busy = false; }
        clearInterval(timer);
        if (veil.isConnected) draw(); else toast(t('upd_new', { v: UPD.state.latest.version }), { type: 'info', id: 'upd', action: { label: t('upd_install'), fn: updateWindow } });
        break;
      case 'install':
        if (!T) { toast(t('upd_window'), { type: 'bad' }); break; }
        installing = true;
        draw();
        await saveSession();
        try { await T.core.invoke('install_update'); } catch (err) { installing = false; toast(errText(err), { type: 'bad' }); await updCall('update_state').catch(() => {}); if (UPD.state.latest) draw(); else close(); }
        break;
      default:
    }
  });
  veil.addEventListener('keydown', (e) => { if (e.key === 'Escape' && !installing) close(); });
  draw();
  $('#modal-root').appendChild(veil);
}

/** Opens the page of the releases in the browser of the user. */
async function openReleasePage() {
  if (T) T.core.invoke('open_releases').catch((e) => toast(errText(e), { type: 'bad' }));
  else window.open((UPD.state || await updCall('update_state')).page, '_blank', 'noopener');
}

/** Runs the buttons of the module; returns true when the action was handled. */
function updateAction(name) {
  switch (name) {
    case 'upd-check': lookForUpdate(true); return true;
    case 'upd-open': updateWindow(); return true;
    case 'upd-page': openReleasePage(); return true;
    case 'upd-unskip': quietSettings({ update_skip: '' }).then(() => render()); return true;
    default: return false;
  }
}

document.addEventListener('change', (e) => {
  // The module was just turned on: it looks at once, and the question of the first start is answered.
  if (!e.target.matches || !e.target.matches('[data-set="module_update"]')) return;
  S.config.settings.update_asked = true;
  if (e.target.checked) setTimeout(() => lookForUpdate(false), 1200); else UPD.state = null;
}, true);
