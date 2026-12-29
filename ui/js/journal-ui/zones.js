/* TuringCheck — fragile zones */

'use strict';

/* ---------- Fragile zones ---------- */

/** What the AI thinks of the parts of the open project, loaded with the Archive screen, and the zone names already used. */
const ZONES = { view: null, used: [], path: '', mark: '' };

/** Loads the assessment of the AI for the open project. */
async function loadZones() {
  const { path, fingerprint } = S.project;
  const out = await api('zones', { path }).catch(() => null);
  ZONES.view = out && out.result ? out.result : null;
  ZONES.used = ZONES.view ? ZONES.view.used : [];
  ZONES.path = path;
  ZONES.mark = fingerprint;
}

/** Returns the card of the fragile zones: what the AI concluded, with its reasons, most serious first. */
function zonesHtml() {
  const v = ZONES.path === S.project.path ? ZONES.view : null;
  const badge = { fragile: 'bad', watch: 'warn', stable: 'ok' };
  const row = (z) => `<div class="zone-row"><span class="badge ${badge[z.level]}">${esc(t(`zones_${z.level}`))}</span>
    <div class="zone-what"><b>${esc(z.zone)}</b><div>${esc(z.reason)}</div>${z.watch ? `<div class="hint">${esc(t('zones_check'))} ${esc(z.watch)}</div>` : ''}</div></div>`;
  const intro = !v || !v.assessed ? t('zones_none') : `${t('zones_intro')}${v.reviewed ? ` ${t('zones_reviewed', { d: when(v.reviewed) })}` : ''}${v.version ? ` · ${v.version}` : ''}`;
  return `<section class="card zones"><h2>${esc(t('zones_title'))}</h2><div class="hint">${esc(intro)}</div>
    ${v && v.assessed ? (v.zones.map(row).join('') || `<div>${esc(t('zones_calm'))}</div>`) : ''}
    ${v && v.since ? `<div class="hint zones-since">${esc(t('zones_since', { n: v.since }))}</div>` : ''}</section>`;
}

/** Asks for the zone of a line and saves it. */
async function editZone(ctx) {
  const item = findItem(ctx.checklist, ctx.item);
  if (!item) return;
  if (ZONES.path !== S.project.path) await loadZones();
  const known = ZONES.used;
  const out = await modal({ title: t('zone'), text: `${t('zone_hint')}${known.length ? `\n${t('zone_known', { list: known.join(', ') })}` : ''}`, fields: [{ key: 'zone', label: t('zone'), value: item.zone || '' }] });
  if (out && (await act('set_zone', { checklist: ctx.checklist, item: ctx.item, zone: out.zone }))) { await loadZones(); render(); }
}

// The menu of a line gets the entry that sets its zone, and a line shows its zone beside its other marks.
const lineMenuBefore = itemMenu;
itemMenu = function (ctx) {
  const entries = lineMenuBefore(ctx);
  if (entries.length) entries.splice(Math.max(0, entries.length - 2), 0, { label: t('zone_edit'), icon: 'layers', fn: () => editZone(ctx) });
  return entries;
};
const lineMarksBefore = metaHtml;
metaHtml = function (item) {
  return `${item.zone ? `<span class="chip zone-chip" title="${esc(t('zone'))}">${esc(item.zone)}</span>` : ''}${lineMarksBefore(item)}`;
};
