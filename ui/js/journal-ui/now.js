/* TuringCheck — lines waiting in every project, sidebar buttons */

'use strict';

/* ---------- "To do now": the waiting lines of every known project ---------- */

/** Lines waiting for the user in every project, loaded when the screen opens. */
const NOW = { rows: [] };

/** Loads the lines waiting for the user in every known project, most serious first, then oldest. */
async function loadNow() {
  const out = await api('watch').catch(() => null);
  const rank = { blocking: 0, annoying: 1, '': 2, cosmetic: 3 };
  const rows = [];
  for (const p of (out && out.projects) || []) {
    for (const c of p.checklists) {
      for (const i of c.items) {
        const waiting = c.mode === 'double' ? i.status === 'review' && !i.human_ok : i.status === 'todo';
        if (waiting) rows.push({ p, c, i });
      }
    }
  }
  const call = (i) => (i.highlight && !i.highlight_read ? (i.highlight_important ? 0 : 1) : 2);
  rows.sort((a, b) => (call(a.i) - call(b.i)) || (rank[a.i.severity || ''] - rank[b.i.severity || '']) || String(a.i.created).localeCompare(String(b.i.created)));
  NOW.rows = rows;
}

/** Returns the project chosen in the "To do now" screen ('' for all, also when the chosen one has nothing waiting). */
function nowProject() {
  const chosen = localStorage.getItem('turingcheck.now') || '';
  return NOW.rows.some((r) => r.p.path === chosen) ? chosen : '';
}

/** Returns the rows cut into groups of the same key, in the order each key first appears. */
function groupRows(rows, key) {
  const map = new Map();
  rows.forEach((r) => { const k = key(r); if (map.has(k)) map.get(k).push(r); else map.set(k, [r]); });
  return [...map.values()];
}

/** Returns the HTML of one waiting line of the "To do now" screen. */
function nowRowHtml({ p, i }, index) {
  return `<div class="item now-row ${index % 2 ? 'alt' : ''}" data-now="${esc(p.path)}" data-now-item="${esc(i.id)}" title="${esc(t('now_open'))}">
    <div class="item-row"><span class="check"></span><div class="item-main"><div class="item-text">${esc(i.text)}</div>
      <div class="item-sub">${metaHtml({ ...i, tested_commit: '' })}${i.highlight && !i.highlight_read ? `<span class="badge ${i.highlight_important ? 'bad' : 'ai'}">${esc(t('hl_title'))}</span>` : ''}<span class="chip">${esc(when(i.created))}</span></div></div></div></div>`;
}

/** Returns the HTML of the "To do now" screen: a filter by project, then each project with its checklists and their sections. */
function viewNow() {
  const chosen = nowProject();
  const projects = groupRows(NOW.rows, (r) => r.p.path);
  const pick = (path, name, n) => `<button class="${chosen === path ? 'on' : ''}" data-now-project="${esc(path)}" title="${esc(path)}">${esc(name)} <small>${n}</small></button>`;
  const shown = projects.filter((rows) => !chosen || rows[0].p.path === chosen);
  const head = `<div class="toolbar stick"><div class="grow"><h2 class="now-h">${esc(t('now_title'))} <span class="chip">${shown.reduce((n, rows) => n + rows.length, 0)}</span></h2><div class="hint">${esc(t('now_intro'))} ${esc(t('now_order'))}</div></div>${zoomHtml()}</div>
    ${projects.length > 1 ? `<div class="seg now-pick">${pick('', t('now_all'), NOW.rows.length)}${projects.map((rows) => pick(rows[0].p.path, rows[0].p.name, rows.length)).join('')}</div>` : ''}`;
  if (!NOW.rows.length) return `${head}<div class="empty"><b>${esc(t('now_empty'))}</b></div>`;
  return head + shown.map((rows) => `<div class="origin-sep"><span>${ICON.folder}${esc(rows[0].p.name)}</span></div>${groupRows(rows, (r) => r.c.id).map((list) => {
    const c = list[0].c;
    const names = ['', ...sectionNames(c)];
    let index = 0;
    return `<section class="card cl ${S.config.settings.zebra ? 'zebra' : ''}"><header class="cl-head now-head"><div class="grow"><h3>${esc(c.title)}</h3></div><span class="chip">${list.length}</span></header>
      ${names.map((name) => { const part = list.filter((r) => (r.i.section || '') === name); return part.length ? `${name ? `<div class="sec"><div class="sec-head now-head"><b>${esc(name)}</b><span class="chip">${part.length}</span></div>` : ''}${part.map((r) => nowRowHtml(r, index++)).join('')}${name ? '</div>' : ''}` : ''; }).join('')}</section>`;
  }).join('')}`).join('');
}

// The Journal is one more screen: its tab is added after each drawing, and it draws itself when chosen.
/** Critical entries already announced, by project, so that each one is announced once. */
const ANNOUNCED = { path: '', unread: -1 };

/** Announces, once each, the critical entries of the journal that are not read yet. */
async function announceCritical() {
  const path = S.project.path;
  const out = await api('journal', { path }).catch(() => null);
  const list = out && Array.isArray(out.result) ? out.result : [];
  let seen = [];
  try { seen = JSON.parse(localStorage.getItem('turingcheck.critical') || '[]'); } catch { seen = []; }
  const fresh = list.filter((e) => e.importance === 'critical' && !e.read && !seen.includes(e.id));
  if (!fresh.length) return;
  localStorage.setItem('turingcheck.critical', JSON.stringify(seen.concat(fresh.map((e) => e.id)).slice(-200)));
  notify(`${t('j_critical_notif')} — ${S.project.name || 'TuringCheck'}`, `${fresh[0].title}\n${fresh[0].text}`.slice(0, 400));
}

/** Adds the "To do now" button to the left column when it is not there. */
function dressSidebar() {
  const side = $('#sidebar');
  if (!side || $('[data-now-open]', side)) return;
  const anchor = $('[data-act="open-project"]', side);
  if (anchor) anchor.insertAdjacentHTML('beforebegin', updateButtonHtml());
  if (anchor) anchor.insertAdjacentHTML('beforebegin', `<button class="btn now-btn ${S.view === 'now' ? 'on' : ''}" data-now-open>${ICON.bolt}${esc(t('now_btn'))}</button>`);
}

// The left column is also drawn alone (counts of the projects): the button is put back each time.
const sidebarBefore = renderSidebar;
renderSidebar = function () {
  sidebarBefore();
  dressSidebar();
  dressSelection();
};
