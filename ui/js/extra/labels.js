/* TuringCheck — pointers, origin, severity, labels */

'use strict';

/* ---------- Pointers, origin, severity, labels ---------- */

/** Asks, once per project, whether the pointers may be added to CLAUDE.md and AGENTS.md. */
async function askPointers() {
  const out = await modal({ title: t('ptr_title'), text: t('ptr_text'), ok: t('ptr_yes'), cancel: t('ptr_no') });
  await act('set_pointer_choice', { allow: !!out });
  S.ai = null;
}

/** A folder full of projects was opened as a project: offers to add it as a workspace instead. */
async function offerWorkspace(path) {
  const out = await modal({ title: t('ws_offer_t'), text: t('ws_offer_d'), ok: t('open'), fields: [{ key: 'as', label: t('ws_offer_as'), value: 'workspace', options: [['workspace', t('ws_offer_ws')], ['project', t('ws_offer_no')]] }] });
  if (!out) return;
  if (out.as === 'project') return openProject(path, true);
  try { S.config = await api('add_workspace', { path }); render(); refreshBadges(); toast(t('ws_added'), { type: 'info' }); } catch (e) { toast(errText(e), { type: 'bad' }); }
}

/** Returns the label of the group a checklist belongs to, following the "separators" setting. */
function originKey(c) {
  const g = S.config.settings.group_by;
  const parts = [];
  if (g.includes('version') && c.version) parts.push(`v${c.version}`);
  if (g.includes('branch') && c.branch) parts.push(c.branch);
  return g === 'none' ? '' : (parts.join(' · ') || t('no_origin'));
}

/** Returns the checklists in display order, each with the separator to draw before it (or an empty text). */
function groupedLists(lists) {
  if (S.config.settings.group_by === 'none') return lists.map((c) => ({ c, sep: '' }));
  const keys = [...new Set(lists.map(originKey))];
  const out = [];
  for (const key of keys) lists.filter((c) => originKey(c) === key).forEach((c, i) => out.push({ c, sep: i === 0 ? key : '' }));
  return out;
}

/** Returns the small origin marks of a checklist: version, branch and commit. */
function originHtml(c) {
  return `${c.version ? `<span class="chip origin" title="${esc(t('version'))}">v${esc(c.version)}</span>` : ''}${c.branch ? `<span class="chip origin" title="${esc(t('branch'))}${c.commit ? ` @ ${esc(c.commit)}` : ''}">${ICON.branch}${esc(c.branch)}${c.commit ? `<small>@${esc(c.commit)}</small>` : ''}</span>` : ''}`;
}

/** Git module: returns the commit a verdict was given on, and a warning when the project has moved to another commit since. */
function gitHtml(item) {
  const s = S.config.settings;
  if (!s.module_git || !item.tested_commit) return '';
  const now = S.project && S.project.git ? S.project.git.commit : '';
  const stale = s.git_stale && now && now !== item.tested_commit && item.status !== 'failed' && item.status !== 'todo';
  return `<span class="chip origin" title="${esc(t('git_tested', { c: item.tested_commit, b: item.tested_branch || '—' }))}">${ICON.branch}${esc(item.tested_commit)}</span>${stale ? `<span class="badge warn" title="${esc(t('git_stale_hint', { c: now }))}">${esc(t('git_stale_badge'))}</span>` : ''}`;
}

/** Returns the choices of the origin filter: every branch and version found in the checklists and the archive of the project. */
function originChoices() {
  const branches = new Set(), versions = new Set();
  const add = (x) => { if (x.branch) branches.add(x.branch); if (x.version) versions.add(x.version); };
  S.project.checklists.forEach(add);
  (S.archive || []).forEach(add);
  const cur = S.config.settings.module_git && S.project.git ? S.project.git.branch : '';
  return [...(cur ? [[`b:${cur}`, t('origin_current', { b: cur })]] : []), ...[...branches].filter((b) => b !== cur).sort().map((b) => [`b:${b}`, b]), ...[...versions].sort().reverse().map((v) => [`v:${v}`, `v${v}`])];
}

/** Returns true when a checklist or an archived line belongs to the branch or version chosen in the origin filter. */
function originMatch(x) {
  const o = S.origin || '';
  if (!o) return true;
  return o.startsWith('b:') ? x.branch === o.slice(2) : x.version === o.slice(2);
}

/** Returns the marks shown under the text of a line: to test again, severity and labels. */
function metaHtml(item) {
  return `${gitHtml(item)}${item.retest && item.status === 'todo' ? `<span class="badge warn">${esc(t('retest'))}</span>` : ''}${item.severity ? `<span class="badge sevb ${item.severity}">${esc(t(`sev_${item.severity}`))}</span>` : ''}${tagsHtml(item.tags)}`;
}

/** Returns the row that sets the severity and the labels of a line. */
function severityHtml(item) {
  return `<div class="sev-row"><span class="label">${esc(t('severity'))}</span>${['blocking', 'annoying', 'cosmetic'].map((s) => `<button class="sev ${s} ${item.severity === s ? 'on' : ''}" data-act="sev" data-sev="${s}">${esc(t(`sev_${s}`))}</button>`).join('')}
    <button class="tag add" data-act="tag-menu">${ICON.tag}${esc(t('tags_edit'))}</button></div>`;
}

/** Archives a line as "not applicable", with a way back. */
async function ignoreItem(ctx) {
  if (kindOf(ctx.checklist) === 'discussion') return closeTalk(ctx);
  await flushNote(ctx);
  const out = await act('ignore_item', { checklist: ctx.checklist, item: ctx.item });
  if (!out) return;
  S.open.delete(ctx.item);
  render();
  const entry = out.result.archived;
  toast(t('ignored_toast'), { action: { label: t('undo'), fn: async () => { if (await act('restore_entry', { entry: entry.id })) { S.seen.delete(ctx.item); render(); } } } });
}
