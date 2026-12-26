/* TuringCheck — measure of the speed of the interface: tells a slow program, a slow disk and a slow remote screen apart. */

'use strict';

Object.assign(window.I18N.en, {
  sp_title: 'Is the interface slow?', sp_hint: 'Measures this computer for a few seconds, on the project that is open. Nothing is changed or sent.', sp_go: 'Measure', sp_wait: 'Measuring…', sp_need: 'Open a project first', sp_copy: 'Copy the result',
  sp_disk: 'Reading the project', sp_draw: 'Drawing the checklists', sp_fps: 'Images per second', sp_mode: 'Light interface', sp_on: 'on', sp_off: 'off',
  sp_v_disk: 'The disk or the network share that holds the project is the slowest part.', sp_v_draw: 'Drawing the window is the slowest part.', sp_v_fps: 'The window shows few images per second: the graphics of this computer are the slowest part.', sp_v_ok: 'The program is fast here. If it still feels slow through a remote screen (VNC), the remote screen is probably the cause: compare on a screen plugged into the computer.',
});
Object.assign(window.I18N.fr, {
  sp_title: 'L\'interface est lente ?', sp_hint: 'Mesure cet ordinateur pendant quelques secondes, sur le projet ouvert. Rien n\'est modifié ni envoyé.', sp_go: 'Mesurer', sp_wait: 'Mesure en cours…', sp_need: 'Ouvrez d\'abord un projet', sp_copy: 'Copier le résultat',
  sp_disk: 'Lecture du projet', sp_draw: 'Dessin des checklists', sp_fps: 'Images par seconde', sp_mode: 'Interface allégée', sp_on: 'oui', sp_off: 'non',
  sp_v_disk: 'Le disque ou le partage réseau du projet est la partie la plus lente.', sp_v_draw: 'Le dessin de la fenêtre est la partie la plus lente.', sp_v_fps: 'La fenêtre affiche peu d\'images par seconde : l\'affichage graphique de cet ordinateur est la partie la plus lente.', sp_v_ok: 'Le programme est rapide ici. S\'il paraît lent à travers un écran distant (VNC), celui-ci est probablement en cause : comparez sur un écran branché à l\'ordinateur.',
});

/** Returns the middle value of some measures. */
function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.floor(sorted.length / 2)] || 0;
}

/** Returns the card of the help screen that measures the speed. */
function speedCard() {
  return `<div class="card" id="speed-card"><h2>${esc(t('sp_title'))}</h2><div class="set col"><div class="txt"><small>${esc(t('sp_hint'))}</small></div><div class="pre" data-speed></div>
    <div><button class="btn small" data-act="speed-test">${esc(t('sp_go'))}</button></div></div></div>`;
}

/** Counts the images shown during a moment while something moves, in images per second. */
function countFrames(ms) {
  return new Promise((done) => {
    const dot = document.createElement('i');
    dot.style.cssText = 'position:fixed;left:0;bottom:0;width:6px;height:6px;border-radius:3px;background:var(--accent);z-index:90';
    document.body.append(dot);
    const start = performance.now();
    let n = 0;
    const step = (now) => {
      n++;
      dot.style.left = `${(n * 7) % Math.max(1, innerWidth)}px`;
      if (now - start < ms) { requestAnimationFrame(step); return; }
      dot.remove();
      done((n * 1000) / (now - start));
    };
    requestAnimationFrame(step);
  });
}

/** Measures the engine, the drawing and the images per second, then shows the result and what it means. */
async function speedTest() {
  if (!S.project) { toast(t('sp_need'), { type: 'info', id: 'hint' }); return; }
  if (speedTest.busy) return;
  speedTest.busy = true;
  const box = () => $('[data-speed]');
  try {
    if (box()) setText(box(), t('sp_wait'));
    const disk = [], draw = [];
    for (let i = 0; i < 5; i++) {
      const at = performance.now();
      await api('open_project', { path: S.project.path });
      disk.push(performance.now() - at);
    }
    // The checklists are drawn outside of the page: the screen of the user does not move.
    const page = document.createElement('div');
    page.style.cssText = 'position:absolute;left:-10000px;top:0;width:1000px';
    document.body.append(page);
    for (let i = 0; i < 5; i++) {
      const at = performance.now();
      page.innerHTML = viewTests(false);
      page.getBoundingClientRect();
      draw.push(performance.now() - at);
    }
    page.remove();
    const fps = Math.round(await countFrames(2000)), d = Math.round(median(disk)), w = Math.round(median(draw));
    const verdict = d > 250 && d >= w ? 'disk' : w > 100 ? 'draw' : fps < 30 ? 'fps' : 'ok';
    const text = [`${t('sp_disk')} : ${d} ms`, `${t('sp_draw')} : ${w} ms`, `${t('sp_fps')} : ${fps}`, `${t('sp_mode')} : ${t(S.config.low_power ? 'sp_on' : 'sp_off')}`, `TuringCheck ${S.config.version}`, '', t(`sp_v_${verdict}`)].join('\n');
    if (box()) setText(box(), text);
    toast(t(`sp_v_${verdict}`), { type: 'info', id: 'hint', action: { label: t('sp_copy'), fn: () => copyText(text) } });
  } catch (e) {
    if (box()) setText(box(), '');
    toast(errText(e), { type: 'bad' });
  } finally { speedTest.busy = false; }
}
