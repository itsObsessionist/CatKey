// See-through windows clip themselves to what they show. On some PCs the graphics driver
// draws a see-through window's empty parts as a solid box; clipped to the cat, the wheel or
// the tip, nothing else can show, and clicks around them go through. On a Mac nothing is
// cut: the window lets the pointer through wherever these shapes aren't (boxes are enough).
// parts: [[selector, padding px, how], …]. how: true for an ellipse around it (a cat that
// isn't box-shaped), or 'fine' to follow the SVG drawn inside it exactly (ears, a tail,
// paws: their box would show as a box). follow: keep tracking (things that move by themselves).

const T = window.__TAURI__;
const MAC = !!T && /Macintosh|Mac OS X/i.test(navigator.userAgent);
const ON = !!T && (/Windows/i.test(navigator.userAgent) || MAC);

const radius = (raw, side) => {
  let v = parseFloat(raw || '0') || 0;
  if (String(raw || '').trim().endsWith('%')) v = (side * v) / 100;
  return Math.min(v, side / 2);
};

// The outline of a filled shape, as rows a pixel high.
function scan(pts, out) {
  let lo = Infinity, hi = -Infinity;
  for (const [, y] of pts) { lo = Math.min(lo, y); hi = Math.max(hi, y); }
  const STEP = 1;
  for (let y = Math.floor(lo); y < hi; y += STEP) {
    const yc = y + STEP / 2;
    const xs = [];
    for (let i = 0; i < pts.length; i++) {
      const [x1, y1] = pts[i], [x2, y2] = pts[(i + 1) % pts.length];
      if ((y1 <= yc && y2 > yc) || (y2 <= yc && y1 > yc)) xs.push(x1 + ((yc - y1) * (x2 - x1)) / (y2 - y1));
    }
    xs.sort((a, b) => a - b);
    for (let k = 0; k + 1 < xs.length; k += 2) if (xs[k + 1] - xs[k] > 0.3) out.push({ x: xs[k], y, w: xs[k + 1] - xs[k], h: STEP, r: 0 });
  }
}

// Where an SVG's own units land on the page, CSS turns and scales included (getScreenCTM
// leaves those out): three invisible dots in it, measured.
const probes = new WeakMap();
function userToPage(svg) {
  let p = probes.get(svg);
  if (!p || !p[0].isConnected) {
    p = [[0, 0], [100, 0], [0, 100]].map(([x, y]) => {
      const r = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
      for (const [k, v] of Object.entries({ x, y, width: 0.01, height: 0.01, fill: 'none', 'data-probe': '' })) r.setAttribute(k, v);
      svg.append(r);
      return r;
    });
    probes.set(svg, p);
  }
  const [o, ax, ay] = p.map((r) => { const b = r.getBoundingClientRect(); return [b.left + b.width / 2, b.top + b.height / 2]; });
  return new DOMMatrix([(ax[0] - o[0]) / 100, (ax[1] - o[1]) / 100, (ay[0] - o[0]) / 100, (ay[1] - o[1]) / 100, o[0], o[1]]);
}

// Exactly what an SVG inside `el` paints: filled shapes row by row, thick lines as a string
// of circles along them. The points along each shape are measured once, in its own units
// (that's the slow part), and only moved to where the shape is now; a shape that hasn't
// moved gives its last answer straight back. So a swishing tail costs little, and the ears
// next to it nothing.
const SAMPLES = new WeakMap();
const DONE = new WeakMap();
const GEO_ATTRS = ['d', 'points', 'x', 'y', 'width', 'height', 'cx', 'cy', 'r', 'rx', 'ry', 'x1', 'y1', 'x2', 'y2'];
function fineShapes(el) {
  const out = [];
  const maps = new Map();
  for (const g of el.querySelectorAll('path, polygon, polyline, rect:not([data-probe]), ellipse, circle, line')) {
    if (typeof g.getTotalLength !== 'function') continue;
    const cs = getComputedStyle(g);
    if (cs.display === 'none' || cs.visibility === 'hidden' || Number(cs.opacity) < 0.02) continue;
    const svg = g.ownerSVGElement;
    if (!svg) continue;
    if (!maps.has(svg)) maps.set(svg, userToPage(svg));
    let m = maps.get(svg);
    const own = g.transform?.baseVal?.consolidate?.();
    if (own) m = m.multiply(DOMMatrix.fromMatrix(own.matrix));
    const geo = GEO_ATTRS.map((a) => g.getAttribute(a) ?? '').join('|');
    const look = `${cs.fill}|${cs.fillOpacity}|${cs.stroke}|${cs.strokeWidth}|${cs.strokeOpacity}`;
    const key = `${geo}#${look}#${[m.a, m.b, m.c, m.d].map((v) => v.toFixed(4)).join(',')},${m.e.toFixed(2)},${m.f.toFixed(2)}`;
    const done = DONE.get(g);
    if (done && done.key === key) { for (const r of done.rects) out.push(r); continue; }
    const k = Math.hypot(m.a, m.b) || 1;
    const filled = cs.fill !== 'none' && Number(cs.fillOpacity) > 0.02;
    const sw = (parseFloat(cs.strokeWidth) || 0) * k;
    const stroked = cs.stroke !== 'none' && sw >= 2 && Number(cs.strokeOpacity) > 0.02;
    const half = sw / 2 + 0.5;
    let smp = SAMPLES.get(g);
    if (!smp || smp.geo !== geo || Math.abs(smp.k - k) / k > 0.25 || Math.abs(smp.half - half) > 0.6) {
      let len = 0;
      try { len = g.getTotalLength(); } catch { continue; }
      if (!(len > 0)) continue;
      const pt = (d) => { const p = g.getPointAtLength(d); return [p.x, p.y]; };
      const nf = Math.max(24, Math.min(180, Math.ceil((len * k) / 2)));
      const ns = Math.max(2, Math.ceil((len * k) / Math.max(1.5, half * 0.8)));
      smp = { geo, k, half, fill: [], line: [] };
      for (let i = 0; i < nf; i++) smp.fill.push(pt((len * i) / nf));
      for (let i = 0; i <= ns; i++) smp.line.push(pt(Math.min(len, (len * i) / ns)));
      SAMPLES.set(g, smp);
    }
    const at = ([x, y]) => [m.a * x + m.c * y + m.e, m.b * x + m.d * y + m.f];
    const rects = [];
    if (filled) scan(smp.fill.map(at), rects);
    if (stroked) for (const p of smp.line) { const [x, y] = at(p); rects.push({ x: x - half, y: y - half, w: half * 2, h: half * 2, r: half }); }
    DONE.set(g, { key, rects });
    for (const r of rects) out.push(r);
  }
  return out;
}

const BLEED = 1.5;
function shapesOf(parts) {
  const out = [];
  for (const [sel, pad = 0, how = false] of parts) {
    for (const el of document.querySelectorAll(sel)) {
      if (el.hidden || el.closest('[hidden]')) continue;
      const cs = getComputedStyle(el);
      if (cs.display === 'none' || cs.visibility === 'hidden' || Number(cs.opacity) < 0.02) continue;
      const r = el.getBoundingClientRect();
      if (r.width < 1 || r.height < 1) continue;
      if (how === 'fine' && !MAC) { out.push(...fineShapes(el)); continue; }
      const side = Math.min(r.width, r.height);
      const box = { x: r.left - pad, y: r.top - pad, w: r.width + 2 * pad, h: r.height + 2 * pad };
      if (how === true) { out.push({ ...box, r: Math.max(r.width, r.height) }); continue; }
      const top = radius(cs.borderTopLeftRadius, side), bottom = radius(cs.borderBottomLeftRadius, side);
      if (Math.abs(top - bottom) > 0.5) {
        // Square at the top and round at the bottom (the notch), or the other way round: the
        // rounder corners all round, and the squarer half filled in.
        const big = Math.max(top, bottom), small = Math.min(top, bottom);
        out.push({ ...box, r: big + pad });
        out.push({ x: box.x, w: box.w, h: box.h / 2, y: top < bottom ? box.y : box.y + box.h / 2, r: small + pad });
      } else out.push({ ...box, r: top + pad });
    }
  }
  // Windows cuts a window's outline on whole pixels, with no soft edge: cut exactly along a
  // curve, it bites into the page's own smooth edge and leaves steps (the island's corners
  // looked chewed once it settled). So every piece is cut a little wide: the page's own soft
  // edge is what shows, and the extra sliver is see-through.
  const B = MAC ? 0 : BLEED;
  return out.map((q) => ({ x: q.x - B, y: q.y - B, w: q.w + 2 * B, h: q.h + 2 * B, r: q.r > 0 ? q.r + B : 0 })).map((s) => ({ x: Math.round(s.x * 10) / 10, y: Math.round(s.y * 10) / 10, w: Math.round(s.w * 10) / 10, h: Math.round(s.h * 10) / 10, r: Math.round(s.r * 10) / 10 }));
}

// For checking a page in a browser: what the window would be clipped to.
window.__shapesOf = shapesOf;

// Make the page draw these parts again: a see-through sheet over them for two frames.
function redraw(parts, id = '__redraw') {
  let l = Infinity, t = Infinity, r = -Infinity, b = -Infinity;
  for (const p of parts) { l = Math.min(l, p.x); t = Math.min(t, p.y); r = Math.max(r, p.x + p.w); b = Math.max(b, p.y + p.h); }
  if (!(r > l && b > t)) return;
  let el = document.getElementById(id);
  if (!el) {
    el = document.createElement('div');
    el.id = id;
    el.setAttribute('aria-hidden', 'true');
    el.style.cssText = 'position:fixed;pointer-events:none;z-index:2147483647;background:rgba(0,0,0,.004);contain:strict';
    document.documentElement.append(el);
  }
  Object.assign(el.style, { left: `${l - 1}px`, top: `${t - 1}px`, width: `${r - l + 2}px`, height: `${b - t + 2}px`, display: 'block' });
  clearTimeout(el._t);
  el._t = setTimeout(() => { el.style.display = 'none'; }, 90);
}

// One count for the whole page (a page can shape itself from more than one place).
let SEQ = Date.now() * 1000; // a reloaded page starts above where it left off
export function autoShape(parts, { follow = false, fps = 30, never_empty = false } = {}) {
  if (!ON) return { now() {}, hold() {} };
  let last = '';
  let until = 0;
  let raf = 0;
  let prev = 0;
  let before = [];
  let cut = 0;
  // Held: the whole window stays in, and nothing is measured (see hold()).
  let holdUntil = 0;
  let settle = 0;
  const whole = () => [{ x: 0, y: 0, w: innerWidth, h: innerHeight, r: 0 }];
  const inside = (n, p) => n.x >= p.x - 0.5 && n.y >= p.y - 0.5 && n.x + n.w <= p.x + p.w + 0.5 && n.y + n.h <= p.y + p.h + 0.5;
  // Numbered: Cat Key puts them in side by side, so a late one must not undo a newer one.
  const apply = (shapes) => T.core.invoke('shape_window', { shapes, seq: (SEQ = SEQ * 1 + 1) }).catch(() => {});
  const send = (shapes) => {
    // Some windows are only ever their one thing (a Drift bubble): measured as nothing (not
    // drawn yet, mid-animation), they keep the shape they have rather than vanish.
    if (never_empty && !shapes.length) return;
    const key = JSON.stringify(shapes);
    if (key === last) return;
    last = key;
    // Parts that weren't in the window's shape a moment ago get drawn again on the way in:
    // what WebView2 last drew there (a menu since closed) must never show through.
    // Windows keeps no drawing for a part that's cut out, so the page draws it again only
    // once the window takes it back in (before that, the drawing goes nowhere), and once more
    // on the next frame.
    const fresh = shapes.filter((n) => !before.some((p) => inside(n, p)));
    const again = fresh.length && before.length && !MAC
      ? () => { redraw(fresh, '__redraw2'); requestAnimationFrame(() => requestAnimationFrame(() => redraw(fresh, '__redraw2'))); }
      : null;
    // Parts that are going (a menu just closed): Windows keeps whatever was last drawn in a
    // part cut out of the window, and shows it again the moment that spot is let back in (a
    // tooltip there showed the old menu through it). So the page first draws them empty,
    // with the window still showing them, and they're cut out a few frames later.
    const gone = MAC ? [] : before.filter((p) => !shapes.some((n) => inside(p, n)));
    before = shapes;
    window.__shapes = shapes;
    clearTimeout(cut);
    if (gone.length) {
      redraw(gone);
      apply([...shapes, ...gone]).then(again);
      cut = setTimeout(() => apply(shapes), 110);
    } else apply(shapes).then(again);
  };
  // Measured on a timer at `fps`, not on every frame of the screen: asking for every frame
  // (120 a second on a ProMotion Mac) to measure 30 times woke the page four times as often.
  const frame = () => {
    raf = 0;
    const t = performance.now();
    prev = t;
    if (!document.hidden) send(t < holdUntil ? whole() : shapesOf(parts));
    if (follow || performance.now() < until) raf = setTimeout(frame, 1000 / fps);
  };
  // Track for a moment after anything changes (transitions and spins settle within it).
  const kick = (ms = 900) => {
    until = Math.max(until, performance.now() + ms);
    if (!raf) raf = setTimeout(frame, Math.max(0, 1000 / fps - (performance.now() - prev)));
  };
  // (A one-shot idle move, periodic.js's 'go' class, never changes the outline: no follow.)
  const onlyGo = (m) => {
    if (m.type !== 'attributes' || m.attributeName !== 'class') return false;
    const a = new Set((m.oldValue || '').split(/\s+/).filter(Boolean)); a.delete('go');
    const b = new Set(m.target.classList); b.delete('go');
    return a.size === b.size && [...a].every((c) => b.has(c));
  };
  new MutationObserver((list) => { if (!list.every(onlyGo)) kick(); }).observe(document.body, { subtree: true, childList: true, attributes: true, attributeOldValue: true, attributeFilter: ['class', 'hidden', 'style'] });
  for (const ev of ['transitionend', 'animationend', 'resize']) window.addEventListener(ev, () => kick(300), true);
  document.addEventListener('visibilitychange', () => { last = ''; kick(); });
  kick();
  return {
    // Shape right now (and keep following for a moment).
    now(ms) { last = ''; kick(ms); },
    // While something grows or shrinks (the island opening), the window keeps all of itself:
    // its see-through parts stay see-through, and nothing drawn is ever cut off mid-way.
    // When it's done, the shape follows what's there again.
    hold(ms = 600) {
      holdUntil = Math.max(holdUntil, performance.now() + ms);
      send(whole());
      kick(ms + 400);
      // Once it has settled, the page draws all of itself again: a corner that was the open
      // island's a moment ago and is see-through now must never keep showing the old black
      // (Windows can keep a window's last drawing where nothing new is drawn).
      if (!MAC) {
        clearTimeout(settle);
        settle = setTimeout(() => {
          if (performance.now() < holdUntil) return;
          const all = whole();
          redraw(all, '__settle');
          requestAnimationFrame(() => requestAnimationFrame(() => redraw(all, '__settle')));
        }, ms + 700);
      }
    },
  };
}
