/* TuringCheck — fragile zones */

'use strict';

/* ---------- Fragile zones ---------- */

/** Problems counted per zone for the open project, loaded with the Archive screen. */
const ZONES = { list: [], path: '', mark: '' };

/** Loads the count of problems per zone of the open project. */
async function loadZones() {
  const out = await api('zones', { path: S.project.path }).catch(() => null);
  ZONES.list = out && Array.isArray(out.result) ? out.result : [];
  ZONES.path = S.project.path;
  ZONES.mark = S.project.fingerprint;
}

/** Returns the card of the fragile zones: one bar per zone, the longest for the zone that broke most. */
function zonesHtml() {
  const named = ZONES.list.filter((z) => z.zone);
  const max = Math.max(1, ...ZONES.list.map((z) => z.fails));
  const row = (z) => `<div class="zone-row" title="${esc(t('zones_lines', { n: z.lines }))}"><span class="zone-name">${esc(z.zone || t('zones_no_zone'))}</span>
    <div class="zone-bar"><i style="width:${Math.max(z.fails ? 3 : 0, (z.fails / max) * 100)}%" class="${z.open ? 'open' : ''}"></i></div>
    <span class="zone-n"><b>${z.fails}</b> · ${esc(t('zones_lines', { n: z.lines }))}${z.open ? ` · <em>${esc(t('zones_open', { n: z.open }))}</em>` : ''}</span></div>`;
  return `<section class="card zones"><h2>${esc(t('zones_title'))}</h2><div class="hint">${esc(t(named.length ? 'zones_intro' : 'zones_none'))}</div>${named.length ? ZONES.list.map(row).join('') : ''}</section>`;
}

/** Asks for the zone of a line and saves it. */
async function editZone(ctx) {
  const item = findItem(ctx.checklist, ctx.item);
  if (!item) return;
  if (ZONES.path !== S.project.path) await loadZones();
  const known = ZONES.list.map((z) => z.zone).filter(Boolean);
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
