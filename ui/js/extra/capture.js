/* TuringCheck — screen capture, picture editor, text marker */

'use strict';

/* ---------- Screen capture and annotation ---------- */

/** Captures the screen, lets the user crop and draw on it, then embeds the picture in the current line. */
async function startCapture(fromShortcut, line = null) {
  if (!T) return;
  const ctx = line || currentLine();
  if (!ctx || !S.project) { toast(t('open_line_first'), { type: 'info', id: 'hint' }); return; }
  // The pinned widget is too small for the editor: the main window does it for the same line.
  if (X.overlay) return T.core.invoke('forward_capture', { line: { path: S.project.path, checklist: ctx.checklist, item: ctx.item, back: !!fromShortcut } }).catch(() => {});
  X.returnFocus = !!fromShortcut;
  let shot;
  try { shot = await T.core.invoke('capture_screen'); } catch (e) { giveFocusBack(); return toast(errText(e), { type: 'bad' }); }
  openEditor({ src: shot, crop: true, onClose: giveFocusBack, onSave: (png) => embedPicture(ctx, png) });
}

/** Embeds an annotated picture in a line, in the note being written or in the given note. */
async function embedPicture(ctx, png) {
  const out = await act('attach_png', { checklist: ctx.checklist, item: ctx.item, note: noteTarget(ctx), data: png });
  if (!out) return;
  if (S.view === 'quick') X.quick.note = true;
  finishAttach(ctx, out.result);
}

/** Opens the annotation tool for an embedded file: drawing for a picture, line marking for a text. */
async function annotateFile(ctx) {
  let data = S.files.get(ctx.file);
  if (!data) { try { data = await api('read_attachment', { path: S.project.path, file: ctx.file }); } catch { data = null; } }
  const name = ctx.file.split('/').pop();
  if (data && data.kind === 'image') return openEditor({ src: data.data_url, crop: false, onSave: (png) => embedPicture(ctx, png) });
  if (data && data.kind === 'text') return openMarker(name, data.text, async (text) => {
    const out = await act('attach_quote', { checklist: ctx.checklist, item: ctx.item, note: ctx.note, text });
    if (out) finishAttach(ctx, out.result);
  });
  toast(t('no_annot'), { type: 'info' });
}

/** Opens the picture editor: crop, arrow, circle, frame, free drawing and text; `onSave` receives a PNG data URL. */
function openEditor({ src, crop, onSave, onClose = () => {} }) {
  const COLORS = ['#ff3b5c', '#ffb454', '#37d99a', '#4aa8ff', '#ffffff'];
  const TOOLS = [['crop', 'crop', 'ed_crop', 'c'], ['arrow', 'arrow', 'ed_arrow', 'a'], ['circle', 'circle', 'ed_circle', 'e'], ['rect', 'square', 'ed_rect', 'r'], ['pen', 'pen', 'ed_pen', 'd'], ['text', 'type', 'ed_text', 't']];
  const veil = document.createElement('div');
  veil.className = 'veil editor';
  veil.innerHTML = `<div class="ed-bar">${TOOLS.map(([id, icon, label, k]) => `<button class="ed-tool" data-tool="${id}" title="${esc(t(label))} (${k.toUpperCase()})">${ICON[icon]}<span>${esc(t(label))}</span></button>`).join('')}
      <span class="ed-colors">${COLORS.map((c) => `<button class="ed-color" data-color="${c}" style="--c:${c}"></button>`).join('')}</span><span class="spacer"></span>
      <button class="btn small" data-ed="undo">${ICON.undo}${esc(t('ed_undo'))}</button><button class="btn small ghost" data-ed="cancel">${esc(t('cancel'))}</button><button class="btn small primary" data-ed="save">${ICON.check}${esc(t('ed_save'))}</button></div>
    <div class="ed-stage"><canvas></canvas></div><div class="ed-hint"></div>`;
  $('#modal-root').appendChild(veil);
  const canvas = $('canvas', veil), g = canvas.getContext('2d'), stage = $('.ed-stage', veil);
  const st = { img: null, view: null, scale: 1, tool: crop ? 'crop' : 'arrow', color: COLORS[0], ops: [], draft: null, input: null };

  /** Sizes the canvas so the visible part of the picture fits the window. */
  const fit = () => {
    const w = stage.clientWidth - 24, h = stage.clientHeight - 24;
    st.scale = Math.min(w / st.view.w, h / st.view.h, 3);
    canvas.width = Math.max(1, Math.round(st.view.w * st.scale));
    canvas.height = Math.max(1, Math.round(st.view.h * st.scale));
  };
  /** Draws one shape; coordinates are in picture pixels. */
  const shape = (c, o) => {
    c.strokeStyle = o.color; c.fillStyle = o.color; c.lineWidth = o.lw; c.lineCap = 'round'; c.lineJoin = 'round';
    const { a, b } = o;
    if (o.type === 'rect') c.strokeRect(Math.min(a.x, b.x), Math.min(a.y, b.y), Math.abs(b.x - a.x), Math.abs(b.y - a.y));
    if (o.type === 'circle') { c.beginPath(); c.ellipse((a.x + b.x) / 2, (a.y + b.y) / 2, Math.abs(b.x - a.x) / 2, Math.abs(b.y - a.y) / 2, 0, 0, Math.PI * 2); c.stroke(); }
    if (o.type === 'pen') { c.beginPath(); o.pts.forEach((p, i) => (i ? c.lineTo(p.x, p.y) : c.moveTo(p.x, p.y))); c.stroke(); }
    if (o.type === 'arrow') {
      const ang = Math.atan2(b.y - a.y, b.x - a.x), head = o.lw * 4.5;
      c.beginPath(); c.moveTo(a.x, a.y); c.lineTo(b.x - Math.cos(ang) * head * 0.7, b.y - Math.sin(ang) * head * 0.7); c.stroke();
      c.beginPath(); c.moveTo(b.x, b.y); c.lineTo(b.x - Math.cos(ang - 0.45) * head, b.y - Math.sin(ang - 0.45) * head); c.lineTo(b.x - Math.cos(ang + 0.45) * head, b.y - Math.sin(ang + 0.45) * head); c.closePath(); c.fill();
    }
    if (o.type === 'text') {
      c.font = `700 ${o.lw * 5}px "Segoe UI", sans-serif`; c.textBaseline = 'top';
      c.lineWidth = o.lw * 1.2; c.strokeStyle = 'rgba(0,0,0,.75)'; c.strokeText(o.text, a.x, a.y); c.fillText(o.text, a.x, a.y);
    }
  };
  /** Paints the picture and every shape into a canvas showing the area `view` at the given scale. */
  const paint = (c, view, scale) => {
    c.setTransform(1, 0, 0, 1, 0, 0);
    c.clearRect(0, 0, c.canvas.width, c.canvas.height);
    c.setTransform(scale, 0, 0, scale, -view.x * scale, -view.y * scale);
    c.drawImage(st.img, 0, 0);
    st.ops.filter((o) => o.type !== 'crop').forEach((o) => shape(c, o));
  };
  const draw = () => {
    paint(g, st.view, st.scale);
    if (!st.draft) return;
    if (st.draft.type === 'crop') {
      const { a, b } = st.draft;
      g.save(); g.fillStyle = 'rgba(4,5,10,.55)'; g.beginPath(); g.rect(st.view.x, st.view.y, st.view.w, st.view.h);
      g.rect(Math.min(a.x, b.x), Math.min(a.y, b.y), Math.abs(b.x - a.x), Math.abs(b.y - a.y)); g.fill('evenodd');
      g.strokeStyle = '#fff'; g.lineWidth = 1.5 / st.scale; g.setLineDash([6 / st.scale, 4 / st.scale]); g.strokeRect(Math.min(a.x, b.x), Math.min(a.y, b.y), Math.abs(b.x - a.x), Math.abs(b.y - a.y)); g.restore();
    } else shape(g, st.draft);
  };
  const sync = () => {
    $$('.ed-tool', veil).forEach((b) => b.classList.toggle('on', b.dataset.tool === st.tool));
    $$('.ed-color', veil).forEach((b) => b.classList.toggle('on', b.dataset.color === st.color));
    $('.ed-hint', veil).textContent = t(st.tool === 'crop' ? 'ed_hint_crop' : 'ed_hint');
    canvas.style.cursor = st.tool === 'text' ? 'text' : 'crosshair';
  };
  const point = (e) => {
    const r = canvas.getBoundingClientRect();
    const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
    return { x: clamp(st.view.x + (e.clientX - r.left) / st.scale, st.view.x, st.view.x + st.view.w), y: clamp(st.view.y + (e.clientY - r.top) / st.scale, st.view.y, st.view.y + st.view.h) };
  };
  const close = (saved) => {
    X.editor = null;
    removeEventListener('resize', onResize);
    veil.classList.add('out');
    setTimeout(() => veil.remove(), 180);
    if (!saved) onClose();
  };
  const save = async () => {
    commitText();
    const out = document.createElement('canvas');
    out.width = Math.round(st.view.w); out.height = Math.round(st.view.h);
    paint(out.getContext('2d'), st.view, 1);
    close(true);
    await onSave(out.toDataURL('image/png'));
    onClose();
  };
  const undo = () => {
    const op = st.ops.pop();
    if (op && op.type === 'crop') { st.view = op.prev; fit(); }
    draw();
  };
  /** Turns the text typed on the picture into a shape. */
  const commitText = () => {
    if (!st.input) return;
    const { el, at, lw } = st.input;
    st.input = null;
    const text = el.value.trim();
    el.remove();
    if (text) st.ops.push({ type: 'text', color: st.color, lw, a: at, text });
    draw();
  };
  const onResize = () => { if (st.img) { fit(); draw(); } };

  canvas.addEventListener('pointerdown', (e) => {
    if (!st.img || e.button !== 0) return;
    commitText();
    const p = point(e), lw = Math.max(2, 4 / st.scale);
    if (st.tool === 'text') {
      const el = document.createElement('input');
      el.className = 'ed-input';
      el.style.left = `${e.clientX - stage.getBoundingClientRect().left}px`; el.style.top = `${e.clientY - stage.getBoundingClientRect().top}px`; el.style.color = st.color;
      stage.appendChild(el);
      st.input = { el, at: p, lw };
      setTimeout(() => el.focus(), 0);
      return;
    }
    canvas.setPointerCapture(e.pointerId);
    st.draft = st.tool === 'pen' ? { type: 'pen', color: st.color, lw, pts: [p] } : { type: st.tool, color: st.color, lw, a: p, b: p };
  });
  canvas.addEventListener('pointermove', (e) => {
    if (!st.draft) return;
    const p = point(e);
    if (st.draft.type === 'pen') st.draft.pts.push(p); else st.draft.b = p;
    draw();
  });
  canvas.addEventListener('pointerup', () => {
    const d = st.draft;
    st.draft = null;
    if (!d) return;
    const big = d.type === 'pen' ? d.pts.length > 2 : Math.hypot(d.b.x - d.a.x, d.b.y - d.a.y) * st.scale > 6;
    if (d.type === 'crop') {
      const w = Math.abs(d.b.x - d.a.x), h = Math.abs(d.b.y - d.a.y);
      if (w * st.scale > 12 && h * st.scale > 12) { st.ops.push({ type: 'crop', prev: st.view }); st.view = { x: Math.min(d.a.x, d.b.x), y: Math.min(d.a.y, d.b.y), w, h }; fit(); st.tool = 'arrow'; sync(); }
    } else if (big) st.ops.push(d);
    draw();
  });
  veil.addEventListener('click', (e) => {
    const tool = e.target.closest('.ed-tool'), color = e.target.closest('.ed-color'), cmd = e.target.closest('[data-ed]');
    if (tool) { commitText(); st.tool = tool.dataset.tool; sync(); }
    if (color) { st.color = color.dataset.color; sync(); }
    if (cmd) ({ undo, save, cancel: () => close(false) })[cmd.dataset.ed]();
  });
  X.editor = {
    /** Keyboard of the editor: Enter embeds, Escape cancels, Ctrl+Z undoes, letters choose a tool. */
    key(e) {
      if (st.input) {
        if (e.key === 'Enter') { e.preventDefault(); commitText(); }
        if (e.key === 'Escape') { e.preventDefault(); st.input.el.value = ''; commitText(); }
        return true;
      }
      const k = e.key.toLowerCase();
      if (e.key === 'Enter') { e.preventDefault(); save(); } else if (e.key === 'Escape') close(false);
      else if (e.ctrlKey && k === 'z') { e.preventDefault(); undo(); }
      else { const tool = TOOLS.find((x) => x[3] === k); if (tool && !e.ctrlKey) { st.tool = tool[0]; sync(); } }
      return true;
    },
    state: st,
  };
  addEventListener('resize', onResize);
  const img = new Image();
  img.onload = () => { st.img = img; st.view = { x: 0, y: 0, w: img.naturalWidth, h: img.naturalHeight }; fit(); sync(); draw(); };
  img.src = src;
  sync();
}

/** Opens the line marker of a text file; `onSave` receives the annotated extract as text. */
function openMarker(name, text, onSave) {
  const lines = text.replace(/\r/g, '').split('\n').slice(0, 2000);
  const marked = new Set();
  let last = -1;
  const veil = document.createElement('div');
  veil.className = 'veil';
  veil.innerHTML = `<div class="modal marker"><h3>${esc(t('mk_title', { name }))}</h3><div class="hint">${esc(t('mk_hint'))}</div>
    <div class="mk-lines">${lines.map((l, i) => `<div class="ln" data-i="${i}"><i>${i + 1}</i><span>${esc(l) || ' '}</span></div>`).join('')}</div>
    <label>${esc(t('mk_comment'))}<input class="field" name="comment" autocomplete="off"></label>
    <div class="actions"><button type="button" class="btn ghost" data-x>${esc(t('cancel'))}</button><button type="button" class="btn primary" data-ok>${ICON.check}${esc(t('ed_save'))}</button></div></div>`;
  $('#modal-root').appendChild(veil);
  const done = () => { veil.classList.add('out'); setTimeout(() => veil.remove(), 180); };
  veil.addEventListener('mousedown', (e) => { if (e.target === veil) done(); });
  veil.addEventListener('keydown', (e) => { if (e.key === 'Escape') done(); });
  $('.mk-lines', veil).addEventListener('click', (e) => {
    const row = e.target.closest('.ln');
    if (!row) return;
    const i = Number(row.dataset.i);
    const on = !marked.has(i);
    const range = e.shiftKey && last >= 0 ? [Math.min(last, i), Math.max(last, i)] : [i, i];
    for (let n = range[0]; n <= range[1]; n++) { on ? marked.add(n) : marked.delete(n); $(`.ln[data-i="${n}"]`, veil).classList.toggle('on', on); }
    last = i;
  });
  $('[data-x]', veil).addEventListener('click', done);
  $('[data-ok]', veil).addEventListener('click', async () => {
    if (!marked.size) return toast(t('mk_none'), { type: 'info', id: 'hint' });
    // Keep the marked lines with three lines of context around them.
    const keep = new Set();
    marked.forEach((i) => { for (let n = Math.max(0, i - 3); n <= Math.min(lines.length - 1, i + 3); n++) keep.add(n); });
    const pad = String(lines.length).length;
    const out = [t('mk_head', { name })];
    const comment = $('[name=comment]', veil).value.trim();
    if (comment) out.push(comment);
    out.push('');
    let prev = -1;
    [...keep].sort((a, b) => a - b).forEach((i) => {
      if (prev >= 0 && i > prev + 1) out.push('   …');
      out.push(`${marked.has(i) ? '>>' : '  '} ${String(i + 1).padStart(pad)} | ${lines[i]}`);
      prev = i;
    });
    done();
    await onSave(out.join('\n'));
  });
  $('.mk-lines', veil).focus();
}
