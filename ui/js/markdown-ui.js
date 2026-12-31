/* TuringCheck — Markdown in the notes, the journal and the embedded .md files */

'use strict';

Object.assign(window.I18N.en, {
  markdown: 'Show the Markdown of the notes', h_markdown: 'Titles, **bold**, lists, boxes, tables, `code` and links are laid out in the notes, the journal and the embedded .md files. Turned off, the text shows as it was typed.',
});
Object.assign(window.I18N.fr, {
  markdown: 'Mettre en forme le Markdown des notes', h_markdown: 'Titres, **gras**, listes, cases, tableaux, `code` et liens sont mis en forme dans les notes, le journal et les fichiers .md joints. Coupé, le texte s\'affiche tel qu\'il a été tapé.',
});

/** What a text must hold to be worth reading as Markdown: a plain note is drawn as before. */
const MD_SIGNS = /[*_`~|]|^\s*(?:#{1,6}\s|>|[-+]\s|\d{1,9}[.)]\s|-{3,}\s*$)|https?:\/\/|\]\(/m;
const MD_ITEM = /^(\s*)([-*+]|\d{1,9}[.)])\s+(.*)$/;
const MD_RULE = /^ {0,3}(?:-{3,}|\*{3,}|_{3,})\s*$/;
const MD_DEPTH = 6;

/** Returns the safe HTML of a text: its Markdown laid out, or the text as typed when the setting is off or there is none. */
function md(text) {
  if (S.config.settings.markdown === false || !MD_SIGNS.test(text)) return rich(text);
  return `<div class="md">${mdBlocks(String(text).replace(/\0/g, '').replace(/\r\n?/g, '\n').split('\n'), 0)}</div>`;
}

/** Returns the HTML of a link: only web addresses, opened outside of the window; the real address shows under the mouse. */
function mdLink(url, label) {
  return `<a class="md-link" data-md-link="${esc(url)}" title="${esc(url)}">${label}</a>`;
}

/** Lays out what is inside one block: code, links, mentions, bold, italic, crossed out. Everything else is made safe. */
function mdInline(text) {
  const kept = [];
  const keep = (html) => `\0${kept.push(html) - 1}\0`;
  const out = text
    .replace(/(`+)(?!`)([^\n]*?[^`\n])\1(?!`)/g, (all, marks, code) => keep(`<code>${esc(code)}</code>`))
    // Not after a letter or a colon: `C:\*.exe` is a path, not a star written as such.
    .replace(/(^|[\s(*_])\\([*`])/g, (all, before, sign) => before + keep(sign))
    // A picture of the web is only a link: nothing is loaded from outside.
    .replace(/!?\[([^\]\n]+)\]\((https?:\/\/[^\s()<>"]+(?:\([^\s()<>"]*\)[^\s()<>"]*)*)\)/g, (all, label, url) => keep(mdLink(url, esc(label))))
    .replace(/https?:\/\/[^\s<>"\0]+/g, (url) => {
      const end = url.match(/[.,;:!?)\]*_~]*$/)[0];
      return keep(mdLink(url.slice(0, url.length - end.length), esc(url.slice(0, url.length - end.length)))) + end;
    });
  let html = rich(out).replace(/<a [\s\S]*?<\/a>/g, keep)
    .replace(/\*\*(?=\S)([\s\S]*?\S)\*\*/g, '<b>$1</b>').replace(/(^|[^\w])__(?=\S)([\s\S]*?\S)__(?!\w)/g, '$1<b>$2</b>')
    .replace(/~~(?=\S)([\s\S]*?\S)~~/g, '<s>$1</s>')
    .replace(/(^|[^\w*])\*(?=[^\s*])([^*\n]*?[^\s*])\*(?![\w*])/g, '$1<i>$2</i>').replace(/(^|[^\w])_(?=[^\s_])([^_\n]*?[^\s_])_(?!\w)/g, '$1<i>$2</i>');
  // What was put aside may hold something put aside before it.
  for (let n = 0; n < 4 && html.includes('\0'); n++) html = html.replace(/\0(\d+)\0/g, (all, i) => kept[i] ?? '');
  return html;
}

/** Cuts a row of a table into its cells. */
function mdCells(line) {
  return line.trim().replace(/^\||\|$/g, '').split('|').map((cell) => cell.trim());
}

/** Lays out lines of Markdown, block by block. Line breaks are kept as typed. */
function mdBlocks(lines, depth) {
  if (depth > MD_DEPTH) return mdInline(lines.join('\n'));
  let html = '', i = 0;
  while (i < lines.length) {
    const line = lines[i];
    if (!line.trim()) { i++; continue; }
    const fence = line.match(/^\s*(`{3,}|~{3,})([^`]*)$/);
    if (fence) {
      const code = [];
      for (i++; i < lines.length && !lines[i].trim().startsWith(fence[1]); i++) code.push(lines[i]);
      i++;
      html += `<pre class="md-code"><code>${esc(code.join('\n'))}</code></pre>`;
      continue;
    }
    const head = line.match(/^ {0,3}(#{1,6})\s+(.*?)\s*#*\s*$/);
    if (head) { html += `<div class="md-h md-h${head[1].length}" role="heading" aria-level="${head[1].length}">${mdInline(head[2])}</div>`; i++; continue; }
    if (MD_RULE.test(line)) { html += '<hr>'; i++; continue; }
    if (/^\s*>/.test(line)) {
      const inner = [];
      for (; i < lines.length && /^\s*>/.test(lines[i]); i++) inner.push(lines[i].replace(/^\s*> ?/, ''));
      html += `<div class="md-quote">${mdBlocks(inner, depth + 1)}</div>`;
      continue;
    }
    if (mdTableAt(lines, i)) {
      const names = mdCells(line), rows = [];
      const sides = mdCells(lines[i + 1]).map((c) => (/^:.*:$/.test(c) ? 'center' : /:$/.test(c) ? 'right' : 'left'));
      const cell = (tag, text, n) => `<${tag} class="md-${sides[n] || 'left'}">${mdInline(text || '')}</${tag}>`;
      for (i += 2; i < lines.length && lines[i].includes('|') && lines[i].trim(); i++) rows.push(mdCells(lines[i]));
      html += `<div class="md-table"><table><thead><tr>${names.map((c, n) => cell('th', c, n)).join('')}</tr></thead><tbody>${rows.map((r) => `<tr>${names.map((c, n) => cell('td', r[n], n)).join('')}</tr>`).join('')}</tbody></table></div>`;
      continue;
    }
    if (MD_ITEM.test(line)) { const list = mdList(lines, i, depth); html += list.html; i = list.next; continue; }
    const words = [];
    for (; i < lines.length && lines[i].trim() && !(words.length && mdStarts(lines, i)); i++) words.push(lines[i]);
    html += `<div class="md-p">${mdInline(words.join('\n'))}</div>`;
  }
  return html;
}

/** Returns true when a table starts at this line: a row of names, then a row of dashes. */
function mdTableAt(lines, i) {
  return lines[i].includes('|') && i + 1 < lines.length && lines[i + 1].includes('-') && /^\s*\|?\s*:?-+:?\s*(?:\|\s*:?-+:?\s*)*\|?\s*$/.test(lines[i + 1]) && mdCells(lines[i]).length === mdCells(lines[i + 1]).length;
}

/** Returns true when another kind of block starts at this line, which ends the paragraph before it. */
function mdStarts(lines, i) {
  return /^\s*(?:`{3,}|~{3,}|>)|^ {0,3}#{1,6}\s/.test(lines[i]) || MD_RULE.test(lines[i]) || MD_ITEM.test(lines[i]) || mdTableAt(lines, i);
}

/** Lays out a list and the lists inside it, from the line `at`; returns its HTML and the line that follows. */
function mdList(lines, at, depth) {
  const first = lines[at].match(MD_ITEM), base = first[1].length, ordered = /\d/.test(first[2]);
  let i = at, items = '';
  while (i < lines.length) {
    const m = lines[i].match(MD_ITEM);
    if (!m || m[1].length < base || m[1].length > base + 1 || /\d/.test(m[2]) !== ordered || MD_RULE.test(lines[i])) break;
    const box = m[3].match(/^\[([ xX])\]\s+(.*)$/), inner = [];
    // What is written further to the right belongs to this item, also after an empty line.
    for (i++; i < lines.length; i++) {
      const next = lines[i].trim() ? lines[i] : lines[i + 1] || '';
      if (!next.trim() || next.match(/^\s*/)[0].length < base + 2) break;
      inner.push(lines[i].slice(base + 2));
    }
    items += `<li class="${box ? `md-task ${box[1] === ' ' ? '' : 'done'}` : ''}">${box ? `<span class="md-box">${box[1] === ' ' ? '' : ICON.check}</span>` : ''}${mdInline(box ? box[2] : m[3])}${inner.length ? mdBlocks(inner, depth + 1) : ''}</li>`;
    // One empty line between two items does not cut the list.
    if (i + 1 < lines.length && !lines[i].trim() && MD_ITEM.test(lines[i + 1])) i++;
  }
  const start = parseInt(first[2], 10);
  return { html: ordered ? `<ol${start !== 1 ? ` start="${start}"` : ''}>${items}</ol>` : `<ul>${items}</ul>`, next: i };
}

/** Finds in the typed text the place that follows `shown`, the part of the laid out text before the caret. */
function mdCaret(typed, shown) {
  let at = 0;
  for (const c of shown.replace(/\s/g, '')) {
    const next = typed.indexOf(c, at);
    if (next < 0) break;
    at = next + 1;
  }
  return at;
}

document.addEventListener('click', (e) => {
  const link = e.target.closest && e.target.closest('[data-md-link]');
  if (!link) return;
  e.preventDefault();
  e.stopPropagation();
  if (T) T.core.invoke('open_link', { url: link.dataset.mdLink }).catch((err) => toast(errText(err), { type: 'bad' }));
  else window.open(link.dataset.mdLink, '_blank', 'noopener');
}, true);
