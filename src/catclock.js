// The cat clock: a black cat's head on the desktop. Its eyes follow the pointer and blink,
// the pupils open wide at night and close to slits at noon, an ear flicks now and then, and
// the time is written in strokes like a cat's tail, each with a pale tip; a digit that
// changes is drawn in, like a swish. The colon is two toe beans keeping the seconds.

const NS = 'http://www.w3.org/2000/svg';

/** Each digit as one stroke in a 40 × 64 box, drawn the way a tail would write it. */
const DIG = {
  0: 'M21 6 C10 6 6 19 6 32 C6 46 10 58 20 58 C30 58 34 46 34 32 C34 19 30 6 21 6',
  1: 'M10 18 C15 14 19 10 22 6 L22 58',
  2: 'M8 18 C8 10 14 6 20.5 6 C28 6 33 11 33 18 C33 28 22 37 8 58 L35 58',
  3: 'M8 13 C11 8 15 6 20 6 C28 6 32 11 32 17 C32 24 26 29 18 30 C27 30 34 35 34 44 C34 53 27 58 20 58 C14 58 9 56 6 51',
  4: 'M27 58 L27 6 L5 42 L36 42',
  5: 'M33 7 L12 7 L9.5 29 C12.5 26.5 16 25.5 20 25.5 C28 25.5 34 31 34 41 C34 51 27 58 19 58 C13 58 9 56 6 52',
  6: 'M31 10 C28 7 24.5 6 21 6 C11 6 6 17 6 33 C6 50 11 58 20 58 C28 58 34 52 34 43 C34 34 28 28 20 28 C13 28 8 32 6 38',
  7: 'M6 7 L34 7 C26 20 19.5 36 16.5 58',
  8: 'M20 30 C12 30 8.5 25 8.5 18 C8.5 11 13 6 20 6 C27 6 31.5 11 31.5 18 C31.5 25 28 30 20 30 C11 30 6 36 6 44 C6 52 12 58 20 58 C28 58 34 52 34 44 C34 36 29 30 20 30',
  9: 'M34 25 C32 32 27 36 20 36 C12 36 6 30 6 21 C6 12 12 6 20 6 C29 6 34 13 34 26 C34 44 28 58 18 58 C14 58 11 57 8 55',
};

const svg = (tag, attrs = {}, ...kids) => {
  const el = document.createElementNS(NS, tag);
  for (const [k, v] of Object.entries(attrs)) if (v != null) el.setAttribute(k, String(v));
  for (const k of kids) if (k) el.append(k);
  return el;
};

const EYE = [[128, 134], [232, 134]];
const almond = (cx, cy) => `M${cx - 36} ${cy} C${cx - 20} ${cy - 27} ${cx + 20} ${cy - 27} ${cx + 36} ${cy} C${cx + 20} ${cy + 27} ${cx - 20} ${cy + 27} ${cx - 36} ${cy} Z`;
// Digit slots (x of each 40-wide box, scaled .9) and the colon's place.
const SLOTS = [88, 126, 198, 236];
const DIG_Y = 190;

let live = null;

/** A new cat clock (the board makes one each time it's laid out). */
export function catClock() {
  const uid = Math.random().toString(36).slice(2, 7);
  const ears = svg('g', { class: 'cc-ears' },
    svg('g', { class: 'cc-ear l' }, svg('path', { class: 'cc-head', d: 'M70 106 L84 24 Q88 10 100 17 L158 68 Z' }), svg('path', { class: 'cc-in', d: 'M88 92 L95 40 Q97 32 104 37 L140 70 Z' })),
    svg('g', { class: 'cc-ear r' }, svg('path', { class: 'cc-head', d: 'M290 106 L276 24 Q272 10 260 17 L202 68 Z' }), svg('path', { class: 'cc-in', d: 'M272 92 L265 40 Q263 32 256 37 L220 70 Z' })));
  const head = svg('path', { class: 'cc-head', d: 'M60 128 C58 84 108 58 180 58 C252 58 302 84 300 128 C299 156 311 180 310 204 C307 256 252 287 180 287 C108 287 53 256 50 204 C49 180 61 156 60 128 Z', fill: `url(#cc-g${uid})` });
  const defs = svg('defs', {},
    svg('linearGradient', { id: `cc-g${uid}`, x1: 0, y1: 0, x2: 0, y2: 1 }, svg('stop', { offset: 0, 'stop-color': '#17171C' }), svg('stop', { offset: 1, 'stop-color': '#060608' })),
    svg('radialGradient', { id: `cc-i${uid}`, cx: '50%', cy: '42%', r: '62%' },
      svg('stop', { offset: 0, style: 'stop-color: color-mix(in srgb, var(--tint) 45%, white)' }),
      svg('stop', { offset: 0.55, style: 'stop-color: var(--tint)' }),
      svg('stop', { offset: 1, style: 'stop-color: color-mix(in srgb, var(--tint) 45%, black)' })),
    ...EYE.map(([cx, cy], i) => svg('clipPath', { id: `cc-c${uid}${i}` }, svg('path', { d: almond(cx, cy) }))));
  const eyes = EYE.map(([cx, cy], i) => {
    const look = svg('g', { class: 'cc-look' },
      svg('circle', { cx, cy, r: 20, fill: `url(#cc-i${uid})` }),
      svg('ellipse', { class: 'cc-pupil', cx, cy, rx: 4, ry: 17 }),
      svg('circle', { class: 'cc-shine', cx: cx + 6, cy: cy - 8, r: 3.6 }),
      svg('circle', { class: 'cc-shine', cx: cx - 6, cy: cy + 7, r: 1.6, opacity: 0.6 }));
    return svg('g', { class: 'cc-eye' },
      svg('path', { class: 'cc-white', d: almond(cx, cy) }),
      svg('g', { 'clip-path': `url(#cc-c${uid}${i})` }, look),
      svg('path', { class: 'cc-rim', d: almond(cx, cy) }));
  });
  const face = svg('g', { class: 'cc-face' },
    svg('path', { class: 'cc-nose', d: 'M171 162 Q180 157 189 162 Q185 170 180 172 Q175 170 171 162 Z' }),
    svg('path', { class: 'cc-mouth', d: 'M180 172 L180 175 M168 175 Q174 182 180 175 Q186 182 192 175' }),
    svg('path', { class: 'cc-wh', d: 'M150 168 L34 156 M150 175 L30 178 M152 182 L38 199 M210 168 L326 156 M210 175 L330 178 M208 182 L322 199' }));
  const digits = svg('g', { class: 'cc-digits' });
  const slots = SLOTS.map((x) => {
    const g = svg('g', { transform: `translate(${x} ${DIG_Y}) scale(.9)` });
    digits.append(g);
    return g;
  });
  const colon = svg('g', { class: 'cc-colon', transform: `translate(180 ${DIG_Y + 29})` },
    svg('ellipse', { cx: 0, cy: -11, rx: 4.6, ry: 5.4 }), svg('ellipse', { cx: 0, cy: 11, rx: 4.6, ry: 5.4 }));
  digits.append(colon);
  const date = svg('text', { class: 'cc-date', x: 180, y: 268, 'text-anchor': 'middle' });
  const root = svg('svg', { class: 'cc-svg', viewBox: '0 0 360 300', 'aria-hidden': 'true' }, defs, ears, head, ...eyes, face, digits, date);
  const el = document.createElement('div');
  el.className = 'clock cat';
  el.setAttribute('role', 'img');
  el.append(root);

  digits.style.transition = 'transform .6s cubic-bezier(.22,1,.36,1)';
  const me = { el, shown: ['', '', '', ''], eyes, colon, date, slots, ears: [...ears.children], last: null };

  me.update = (d = new Date(), first = false) => {
    const h24 = d.getHours();
    const twelve = new Intl.DateTimeFormat([], { hour: 'numeric' }).resolvedOptions().hour12;
    const hh = twelve ? ((h24 + 11) % 12) + 1 : h24;
    const text = `${String(hh).padStart(2, '0')}${String(d.getMinutes()).padStart(2, '0')}`;
    text.split('').forEach((c, i) => {
      if (me.shown[i] === c) return;
      me.shown[i] = c;
      const g = slots[i];
      g.textContent = '';
      // A 12-hour clock leaves the first slot empty before ten (the time moves over to stay centred).
      if (i === 0 && twelve && c === '0') return;
      const stroke = svg('path', { class: `cc-stroke${first ? '' : ' draw'}`, d: DIG[c], pathLength: 100 });
      const tip = svg('path', { class: `cc-tip${first ? '' : ' draw'}`, d: DIG[c], pathLength: 100 });
      g.append(stroke, tip);
    });
    digits.style.transform = twelve && text[0] === '0' ? 'translateX(-19px)' : '';
    const ampm = twelve ? ` · ${h24 < 12 ? 'AM' : 'PM'}` : '';
    date.textContent = `${d.toLocaleDateString([], { weekday: 'short' })} ${d.getDate()} ${d.toLocaleDateString([], { month: 'short' })}${ampm}`.toUpperCase();
    el.setAttribute('aria-label', d.toLocaleString([], { weekday: 'long', hour: 'numeric', minute: '2-digit', day: 'numeric', month: 'long' }));
    // Pupils: wide open at night, a thin slit at midday.
    const hour = h24 + d.getMinutes() / 60;
    const day = Math.max(0, Math.cos(((hour - 13) / 12) * Math.PI));
    const rx = 12.5 - day * 10;
    for (const e of eyes) e.querySelector('.cc-pupil').setAttribute('rx', rx.toFixed(1));
    if (me.last != null && me.last !== text) blink(me, true);
    me.last = text;
  };

  /** Look toward a point (the window's own pixels). */
  me.look = (px, py) => {
    const r = root.getBoundingClientRect();
    if (!r.width) return;
    const k = r.width / 360;
    eyes.forEach((e, i) => {
      const [cx, cy] = EYE[i];
      const ex = r.left + cx * k, ey = r.top + cy * k;
      const dx = px - ex, dy = py - ey;
      const dist = Math.hypot(dx, dy) || 1;
      const reach = Math.min(1, dist / (260 * k));
      const ox = (dx / dist) * 9 * reach, oy = (dy / dist) * 6 * reach;
      e.querySelector('.cc-look').style.transform = `translate(${ox.toFixed(2)}px, ${oy.toFixed(2)}px)`;
    });
  };

  me.second = (d = new Date()) => {
    colon.classList.toggle('dim', d.getSeconds() % 2 === 1);
  };

  me.update(new Date(), true);
  live = me;
  return el;
}

function blink(me, slow) {
  for (const e of me.eyes) {
    e.classList.remove('blink', 'slow');
    void e.getBoundingClientRect();
    e.classList.add(slow ? 'slow' : 'blink');
  }
  setTimeout(() => me.eyes.forEach((e) => e.classList.remove('blink', 'slow')), slow ? 1400 : 400);
}

// The clock's life: seconds, blinks, ear flicks and the eyes following the pointer.
let calm = false;
export function setCalm(c) { calm = !!c; }

export function startCatClock(cursor) {
  setInterval(() => { if (live && live.el.isConnected) live.second(); }, 1000);
  (function blinks() {
    setTimeout(() => { if (live && live.el.isConnected && !document.hidden && !calm) blink(live, Math.random() < 0.15); blinks(); }, 3500 + Math.random() * 5000);
  })();
  (function flicks() {
    setTimeout(() => {
      if (live && live.el.isConnected && !document.hidden && !calm) {
        const e = live.ears[Math.random() < 0.5 ? 0 : 1];
        e.classList.remove('flick'); void e.getBoundingClientRect(); e.classList.add('flick');
      }
      flicks();
    }, 5000 + Math.random() * 8000);
  })();
  // With no way to ask where the pointer is, the page that shows the clock tells it (look).
  if (!cursor) return;
  let busy = false;
  setInterval(async () => {
    if (busy || !live || !live.el.isConnected || document.hidden || calm) return;
    busy = true;
    try { const p = await cursor(); if (p) live.look(p[0], p[1]); } finally { busy = false; }
  }, 160);
}

export function catClockNow() { return live && live.el.isConnected ? live : null; }
