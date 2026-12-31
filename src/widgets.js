// Desktop widgets: the date and time in big letters, a calendar, how hard the computer works,
// the focus timer and a to-do list. Drag any of them where you like; Rust keeps the window
// at the back of everything (in front of the desktop only while you look at it) and clips it
// to the widgets, so the desktop icons around them still work.

import { autoShape } from './shape.js';
import { macHover } from './machover.js';
import { furOf } from './fur.js';
import { catClock, startCatClock, catClockNow, setCalm } from './catclock.js';
import { periodic } from './periodic.js';

const T = window.__TAURI__;
const MOCK = !T;
const invoke = (cmd, args) => (T ? T.core.invoke(cmd, args) : Promise.resolve(window.__wMock?.(cmd, args) ?? null));
const listen = (ev, fn) => (T ? T.event.listen(ev, fn) : null);
const board = document.getElementById('board');
macHover();

const S = { settings: null, todos: [], vitals: null, hist: { cpu: [], gpu: [], mem: [] }, timer: null, preset: 25, adding: false, calm: false };

const ICON = {
  plus: '<svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>',
  minus: '<svg viewBox="0 0 24 24"><path d="M5 12h14"/></svg>',
  x: '<svg viewBox="0 0 24 24"><path d="M7 7l10 10M17 7 7 17"/></svg>',
  play: '<svg viewBox="0 0 24 24"><path d="M8 5.5v13l10.5-6.5z"/></svg>',
  pause: '<svg viewBox="0 0 24 24"><path d="M7 5h3.5v14H7zM13.5 5H17v14h-3.5z"/></svg>',
  stop: '<svg viewBox="0 0 24 24"><rect x="6.5" y="6.5" width="11" height="11" rx="2"/></svg>',
  chev: '<svg viewBox="0 0 24 24"><path d="M10 7l5 5-5 5"/></svg>',
  copy: '<svg viewBox="0 0 24 24"><rect x="8.5" y="8.5" width="11" height="11" rx="2.5"/><path d="M15.5 8.5V6.5a2 2 0 0 0-2-2h-7a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h2"/></svg>',
};

function h(tag, props, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props || {})) {
    if (v == null || v === false) continue;
    if (k === 'class') el.className = v;
    else if (k === 'text') el.textContent = v;
    else if (k === 'html') el.innerHTML = v;
    else if (k.startsWith('on') && typeof v === 'function') el.addEventListener(k.slice(2).toLowerCase(), v);
    else if (k === 'style' && typeof v === 'object') Object.assign(el.style, v);
    else el.setAttribute(k, v === true ? '' : String(v));
  }
  for (const kid of kids.flat(Infinity)) if (kid != null && kid !== false) el.append(kid instanceof Node ? kid : document.createTextNode(String(kid)));
  return el;
}

// ------------------------------------------------------------------ colours

function dress() {
  let u = {};
  try { u = JSON.parse(localStorage.getItem('catkey.ui.now') || 'null') || {}; } catch { /* default colours */ }
  const v = u.vars || {};
  for (const k of ['--ac', '--act', '--acs', '--glow']) if (v[k]) document.documentElement.style.setProperty(k, v[k]);
  S.calm = !!u.calm;
  setCalm(S.calm);
  document.documentElement.classList.toggle('calm', S.calm);
  document.documentElement.style.setProperty('--bean', furOf(u).bean);
  document.documentElement.classList.toggle('glass', (u.surface || 'black') !== 'black');
  tint();
}
function tint() {
  const c = S.settings?.color || 'accent';
  const val = c === 'accent' ? 'var(--ac)' : c === 'white' ? '#F5F5F6' : /^#[0-9a-f]{6}$/i.test(c) ? c : 'var(--ac)';
  document.documentElement.style.setProperty('--tint', val);
}
dress();
window.addEventListener('storage', (e) => { if (!e.key || e.key === 'catkey.ui.now') dress(); });
// The app also says so straight away when your cat or its colour changes (a window that's
// hidden can miss the storage event), and a window that comes up checks again.
window.__TAURI__?.event.listen('ck://look', () => dress());

const shape = autoShape([['.w', 0]]);

// ------------------------------------------------------------------ the widgets

const DAYS = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];
const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
const time = (d = new Date()) => d.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
function isoWeek(d) {
  const t = new Date(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()));
  const day = t.getUTCDay() || 7;
  t.setUTCDate(t.getUTCDate() + 4 - day);
  return Math.ceil(((t - Date.UTC(t.getUTCFullYear(), 0, 1)) / 864e5 + 1) / 7);
}

// The small ones: a little see-through cat's eye that watches the pointer, a tail curling off
// the numbers, or just the time and date on one line.
const MINI_EYE = '<svg viewBox="0 0 60 34" aria-hidden="true"><defs><clipPath id="me-c"><path d="M3 17C13 3 47 3 57 17C47 31 13 31 3 17Z"/></clipPath></defs>'
  + '<path class="me-w" d="M3 17C13 3 47 3 57 17C47 31 13 31 3 17Z"/><g clip-path="url(#me-c)"><g class="look"><circle class="me-i" cx="30" cy="17" r="11.5"/>'
  + '<ellipse class="me-p" cx="30" cy="17" rx="2.3" ry="10"/><circle class="me-s" cx="34.5" cy="11.5" r="2.3"/></g><path class="me-lid" d="M-4 -40H64V17C47 3 13 3 -4 17Z"/></g>'
  + '<path class="me-r" d="M3 17C13 3 47 3 57 17C47 31 13 31 3 17Z"/></svg>';
const MINI_TAIL = '<svg viewBox="0 0 44 58" aria-hidden="true"><path class="mt-t" d="M3 54C20 54 26 42 22 30C18 18 25 6 36 9"/><path class="mt-tip" d="M24 12C27 7 32 7 36 9"/></svg>';
const shortDate = (d) => `${DAYS[d.getDay()].slice(0, 3)} ${d.getDate()} ${MONTHS[d.getMonth()].slice(0, 3)}`;

function clockW() {
  const d = new Date();
  const style = S.settings?.clock || 'tail';
  if (style === 'cat') return catClock();
  if (style === 'eye') {
    return h('div', { class: 'clock mini eye' }, h('span', { class: 'meye', html: MINI_EYE }),
      h('div', { class: 'col' }, h('div', { class: 'tm', text: time(d) }), h('div', { class: 'dt', text: shortDate(d) })));
  }
  if (style === 'tail') {
    return h('div', { class: 'clock mini tail' },
      h('div', { class: 'row' }, h('span', { class: 'tm', text: time(d) }), h('span', { class: 'mtail', html: MINI_TAIL })),
      h('div', { class: 'dt', text: shortDate(d) }));
  }
  if (style === 'line') {
    return h('div', { class: 'clock mini line' }, h('span', { class: 'tm', text: time(d) }), h('span', { class: 'paw' }), h('span', { class: 'dt', text: shortDate(d) }));
  }
  if (style === 'clock' || style === 'minimal') {
    return h('div', { class: `clock ${style === 'clock' ? 'only' : 'minimal'}` },
      h('div', { class: 'tm', text: time(d) }),
      h('div', { class: 'dt' }, `${DAYS[d.getDay()]}, ${MONTHS[d.getMonth()]} ${d.getDate()}`, h('span', { class: 'paw' })));
  }
  return h('div', { class: 'clock big' },
    h('div', { class: 'day', text: String(d.getDate()).padStart(2, '0') }),
    h('div', { class: 'side' },
      h('div', { class: 'wd', text: DAYS[d.getDay()] }),
      h('div', { class: 'my', text: `${MONTHS[d.getMonth()]} ${d.getFullYear()}` }),
      h('div', { class: 'tm' }, time(d), h('span', { class: 'paw' }))));
}

function calendarW() {
  const d = new Date();
  const first = new Date(d.getFullYear(), d.getMonth(), 1);
  const start = new Date(first);
  start.setDate(1 - first.getDay());
  const grid = h('div', { class: 'grid' }, ...['S', 'M', 'T', 'W', 'T', 'F', 'S'].map((x) => h('i', { text: x })));
  for (let i = 0; i < 42; i++) {
    const c = new Date(start);
    c.setDate(start.getDate() + i);
    if (i >= 35 && c.getMonth() !== d.getMonth()) break;
    const today = c.toDateString() === d.toDateString();
    grid.append(h('span', { class: `${c.getMonth() !== d.getMonth() ? 'out' : ''}${today ? ' today' : ''}`, text: String(c.getDate()) }));
  }
  return h('div', { class: 'card cal' },
    h('div', { class: 'top' }, h('span', { class: 'n', text: String(d.getDate()) }),
      h('span', { class: 'md' }, h('span', { text: DAYS[d.getDay()].slice(0, 3) }), h('span', { text: MONTHS[d.getMonth()].slice(0, 3) })),
      h('span', { class: 'wk', text: `Week ${isoWeek(d)}` })),
    grid);
}

function spark(list, color) {
  const n = 40;
  const pts = list.slice(-n);
  if (pts.length < 2) return `<svg viewBox="0 0 100 18" preserveAspectRatio="none"><path d="M0 17 L100 17" stroke="${color}" opacity=".3"/></svg>`;
  const step = 100 / (n - 1);
  const off = (n - pts.length) * step;
  const xy = pts.map((v, i) => [off + i * step, 17 - (Math.max(0, Math.min(100, v)) / 100) * 16]);
  const line = xy.map(([x, y], i) => `${i ? 'L' : 'M'}${x.toFixed(1)} ${y.toFixed(1)}`).join(' ');
  const area = `${line} L${xy[xy.length - 1][0].toFixed(1)} 18 L${xy[0][0].toFixed(1)} 18 Z`;
  return `<svg viewBox="0 0 100 18" preserveAspectRatio="none"><path class="fill" d="${area}" fill="${color}"/><path d="${line}" stroke="${color}"/></svg>`;
}
function computerW() {
  const v = S.vitals || {};
  const row = (k, label, color) => h('div', { class: `row${v[k] == null ? ' na' : ''}` }, h('b', { text: label }), h('span', { html: spark(S.hist[k], color) }),
    h('em', { text: v[k] == null ? (S.vitals ? '—' : '…') : `${Math.round(v[k])}%` }));
  const busy = Math.max(v.cpu ?? 0, v.gpu ?? 0);
  const heat = v.heat == null ? '' : ` · ${['cool', 'warm', 'hot', 'very hot'][v.heat] || ''}`;
  return h('div', { class: 'card pc' },
    row('cpu', 'CPU', 'var(--tint)'), row('gpu', 'GPU', '#9C8CFF'), row('mem', 'RAM', '#5EC8FF'),
    h('div', { class: `mood${busy >= 85 ? ' serious' : ''}` }, h('span', {}, h('i'), ' ', h('i')),
      h('span', { text: (!S.vitals ? 'Reading the counters…' : busy >= 85 ? 'Working hard' : busy >= 50 ? 'Busy, but comfortable' : 'Relaxed') + heat })));
}

const fmt = (s) => { s = Math.max(0, Math.round(s || 0)); return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`; };
function timerLeft(t = S.timer) {
  if (!t || t.state === 'idle') return S.preset * 60;
  return t.state === 'running' ? Math.max(0, (t.endsAt - Date.now()) / 1000) : (t.leftMs || 0) / 1000;
}
function timerW() {
  const t = S.timer && S.timer.state !== 'idle' ? S.timer : null;
  const c = 2 * Math.PI * 32;
  const frac = t && t.totalMs ? 1 - (timerLeft() * 1000) / t.totalMs : 0;
  const run = t?.state === 'running';
  const btn = (ic, label, fn, cls = '') => h('button', { class: `ib solid ${cls}`, type: 'button', title: label, 'aria-label': label, html: ICON[ic], onclick: fn });
  return h('div', { class: 'card tmr' },
    h('div', { class: 'ring', html: `<svg viewBox="0 0 74 74"><circle class="tr" cx="37" cy="37" r="32"/><circle class="dn" cx="37" cy="37" r="32" stroke-dasharray="${c.toFixed(1)}" stroke-dashoffset="${(c * (1 - frac)).toFixed(1)}"/></svg><b>${fmt(timerLeft())}</b>` }),
    h('div', { class: 'side' },
      h('b', { text: 'Focus timer' }),
      h('span', { text: t ? (run ? (t.label || 'Focusing') : 'Paused') : `${S.preset} minutes` }),
      h('div', { class: 'btns' },
        t ? btn(run ? 'pause' : 'play', run ? 'Pause' : 'Go on', () => invoke(run ? 'timer_pause' : 'timer_resume'), 'go')
          : btn('play', 'Start', () => invoke('timer_start', { minutes: S.preset, label: 'Focus' }), 'go'),
        t ? btn('stop', 'Stop', () => invoke('timer_stop')) : h('button', { class: 'ib', type: 'button', title: '5 minutes less', html: ICON.minus, onclick: () => { S.preset = Math.max(5, S.preset - 5); repaint('timer'); } }),
        t ? null : h('button', { class: 'ib', type: 'button', title: '5 minutes more', html: ICON.plus, onclick: () => { S.preset = Math.min(120, S.preset + 5); repaint('timer'); } }))));
}

function saveTodos() { invoke('widgets_todos_save', { todos: S.todos }).catch(() => {}); }

// A to-do too long for its line: the whole of it, beside the widget, with Copy. It goes when
// the pointer leaves it (and its line).
let peekEl = null, peekTimer = 0;
function peekClose() { clearTimeout(peekTimer); peekEl?.remove(); peekEl = null; shape.now(200); }
function peekLater() { clearTimeout(peekTimer); peekTimer = setTimeout(peekClose, 420); }
function peekOpen(t, li) {
  peekClose();
  const card = li.closest('.w');
  const r = li.getBoundingClientRect(), c = card.getBoundingClientRect();
  const W = 300;
  const right = c.right + 12 + W < innerWidth;
  const copy = h('button', { type: 'button', class: 'pk-copy', html: `${ICON.copy}<span>Copy</span>`,
    onclick: () => invoke('widgets_copy', { text: t.text }).then((ok) => { copy.querySelector('span').textContent = ok ? 'Copied' : 'Couldn’t copy'; }).catch(() => {}) });
  peekEl = h('div', { class: `w td-peek ${right ? 'r' : 'l'}`, style: { left: `${right ? c.right + 12 : c.left - 12 - W}px`, top: `${Math.max(8, Math.min(r.top - 10, innerHeight - 220))}px`, width: `${W}px` },
    onpointerenter: () => clearTimeout(peekTimer), onpointerleave: peekLater },
    h('div', { class: 'card' }, h('p', { text: t.text }), copy));
  board.append(peekEl);
  shape.now(300);
}
function todoW() {
  const list = h('ul', {}, ...S.todos.map((t) => {
    const span = h('span', { text: t.text, title: '' });
    const more = h('button', { class: 'ib more', type: 'button', title: 'Show all of it', 'aria-label': 'Show all of it', html: ICON.chev });
    const li = h('li', { class: t.done ? 'done' : '' },
      h('button', { class: 'chk', type: 'button', 'aria-label': t.done ? 'Not done' : 'Done', onclick: () => { t.done = !t.done; saveTodos(); repaint('todo'); } }, h('i')),
      span, more,
      h('button', { class: 'ib x', type: 'button', 'aria-label': 'Remove', html: ICON.x, onclick: () => { peekClose(); S.todos = S.todos.filter((x) => x !== t); saveTodos(); repaint('todo'); } }));
    more.addEventListener('pointerenter', () => peekOpen(t, li));
    more.addEventListener('click', () => peekOpen(t, li));
    li.addEventListener('pointerleave', peekLater);
    // Only the ones that don't fit their line get the arrow.
    requestAnimationFrame(() => li.classList.toggle('long', span.scrollWidth > span.clientWidth + 1));
    return li;
  }));
  list.addEventListener('scroll', () => { if (peekEl) peekClose(); }, { passive: true });
  const left = S.todos.filter((t) => !t.done).length;
  const done = S.todos.length - left;
  let input = null;
  if (S.adding) {
    const finish = (keep) => {
      const text = input.value.trim();
      if (keep && text) { S.todos = [...S.todos, { id: Math.random().toString(36).slice(2, 10), text, done: false }]; saveTodos(); }
      S.adding = keep && !!text;
      invoke('widgets_typing', { on: S.adding }).catch(() => {});
      repaint('todo');
      if (S.adding) requestAnimationFrame(() => board.querySelector('.todo input')?.focus());
    };
    input = h('input', { type: 'text', placeholder: 'Something to do…', maxlength: '200', spellcheck: 'true',
      onkeydown: (e) => { if (e.key === 'Enter') finish(true); if (e.key === 'Escape') finish(false); },
      onblur: () => setTimeout(() => { if (S.adding && document.activeElement !== input) { S.adding = false; invoke('widgets_typing', { on: false }).catch(() => {}); repaint('todo'); } }, 120) });
  }
  return h('div', { class: 'card todo' },
    h('div', { class: 'hd' }, h('b', { text: 'To do' }),
      h('button', { class: 'ib', type: 'button', title: 'Add a to-do', 'aria-label': 'Add a to-do', html: ICON.plus,
        onclick: () => { S.adding = true; invoke('widgets_typing', { on: true }).catch(() => {}); repaint('todo'); requestAnimationFrame(() => board.querySelector('.todo input')?.focus()); } })),
    S.todos.length ? list : (S.adding ? null : h('div', { class: 'empty', text: 'Nothing to do. + adds one.' })),
    input ? h('div', { class: 'add' }, input) : null,
    done ? h('div', { class: 'foot' }, h('span', { text: `${left} left` }), h('button', { type: 'button', text: `Clear ${done} done`, onclick: () => { S.todos = S.todos.filter((t) => !t.done); saveTodos(); repaint('todo'); } })) : null);
}

const MAKE = { clock: clockW, calendar: calendarW, computer: computerW, timer: timerW, todo: todoW };

// ------------------------------------------------------------------ placing and dragging

/** Rebuild one widget in place (the clock each minute, the timer each second…). */
function repaint(kind) {
  const old = board.querySelector(`.w[data-kind="${kind}"]`);
  const it = S.settings?.items?.find((i) => i.kind === kind);
  if (!old || !it || S.dragging) return;
  if (kind === 'todo') peekClose();
  const el = MAKE[kind]();
  el.classList.add('w');
  el.dataset.kind = kind;
  el.style.left = old.style.left;
  el.style.top = old.style.top;
  draggable(el, it);
  old.replaceWith(el);
  shape.now(300);
}

function paint() {
  const s = S.settings;
  if (!s) return;
  board.classList.add('first');
  clearTimeout(paint.t);
  paint.t = setTimeout(() => board.classList.remove('first'), 800);
  const keep = board.querySelector('.todo input');
  const typed = keep ? keep.value : null;
  peekClose();
  board.textContent = '';
  board.classList.toggle('locked', !!s.locked);
  if (!s.on) { shape.now(300); return; }
  for (const it of s.items || []) {
    if (!it.on || !MAKE[it.kind]) continue;
    const el = MAKE[it.kind]();
    el.classList.add('w');
    el.dataset.kind = it.kind;
    el.style.left = `${Math.round(it.x * innerWidth)}px`;
    el.style.top = `${Math.round(it.y * innerHeight)}px`;
    draggable(el, it);
    board.append(el);
  }
  if (typed != null) { const i = board.querySelector('.todo input'); if (i) { i.value = typed; i.focus(); } }
  keepInside();
  shape.now(600);
}
/** A widget past the edge (a smaller screen than before) comes back in. */
function keepInside() {
  for (const el of board.querySelectorAll('.w')) {
    const r = el.getBoundingClientRect();
    if (r.right > innerWidth) el.style.left = `${Math.max(0, innerWidth - r.width - 8)}px`;
    if (r.bottom > innerHeight) el.style.top = `${Math.max(0, innerHeight - r.height - 8)}px`;
  }
}
function draggable(el, it) {
  el.addEventListener('pointerdown', (e) => {
    // Locked in the settings: they stay put.
    if (S.settings?.locked) return;
    if (e.button !== 0 || e.target.closest('button, input')) return;
    const sx = e.clientX, sy = e.clientY;
    const ox = el.offsetLeft, oy = el.offsetTop;
    let moved = false;
    el.setPointerCapture(e.pointerId);
    const move = (ev) => {
      const dx = ev.clientX - sx, dy = ev.clientY - sy;
      if (!moved && Math.hypot(dx, dy) < 5) return;
      moved = true;
      S.dragging = true;
      el.classList.add('dragging');
      el.style.left = `${Math.max(0, Math.min(innerWidth - 40, ox + dx))}px`;
      el.style.top = `${Math.max(0, Math.min(innerHeight - 40, oy + dy))}px`;
      shape.now(200);
    };
    const up = () => {
      el.removeEventListener('pointermove', move);
      el.removeEventListener('pointerup', up);
      el.classList.remove('dragging');
      S.dragging = false;
      if (moved) {
        it.x = el.offsetLeft / innerWidth;
        it.y = el.offsetTop / innerHeight;
        invoke('widgets_move', { kind: it.kind, x: it.x, y: it.y }).catch(() => {});
      }
    };
    el.addEventListener('pointermove', move);
    el.addEventListener('pointerup', up);
  });
}

// The clock and the running timer tick; the rest changes when told.
setInterval(() => {
  const cc = catClockNow();
  if (cc && !S.dragging) cc.update();
  if (new Date().getSeconds() === 0) { if (!cc) repaint('clock'); repaint('calendar'); }
  if (S.timer?.state === 'running') repaint('timer');
}, 1000);
window.addEventListener('resize', () => paint());

// The cat clock's eyes follow the pointer (Rust says where it is; the window lets most
// of the pointer's moves through to the desktop, so it can't see them itself).
const pointer = { x: null, y: null };
window.addEventListener('pointermove', (e) => { pointer.x = e.clientX; pointer.y = e.clientY; });
const cursorNow = () => (MOCK ? Promise.resolve(pointer.x == null ? null : [pointer.x, pointer.y]) : invoke('widgets_cursor').catch(() => null));
startCatClock(null);
// One look at the pointer for the cat clock's eyes and the little eye: about 11 times a
// second while it moves, and only now and then while it rests (it used to ask 17 times a
// second, moving or not, and each ask woke Cat Key).
let lastAt = null, still = 0;
async function lookLoop() {
  const eye = board.querySelector('.meye');
  const cc = catClockNow();
  if ((eye || cc) && !document.hidden && !S.calm && !S.dragging) {
    const p = await cursorNow();
    const moved = p && (!lastAt || Math.abs(p[0] - lastAt[0]) + Math.abs(p[1] - lastAt[1]) > 0.5);
    if (moved) {
      lastAt = p;
      still = 0;
      if (cc) cc.look(p[0], p[1]);
      if (eye) lookEye(eye, p);
    } else still++;
  } else {
    // No cat clock or eye showing (or hidden, or calm): nothing to look with, so it rests
    // instead of waking 11 times a second for nothing.
    still = 99;
  }
  setTimeout(lookLoop, still > 8 ? 420 : 90);
}
lookLoop();
// The eye widget's blink and the clock's tail: one short move each time (periodic.js).
periodic('.meye .me-lid', 6500, 330, { when: () => !S.calm });
periodic('.clock.mini.tail .mtail', 7000, 2100, { when: () => !S.calm });
function lookEye(eye, p) {
  const r = eye.getBoundingClientRect();
  const dx = p[0] - (r.left + r.width / 2), dy = p[1] - (r.top + r.height / 2);
  const dd = Math.hypot(dx, dy) || 1;
  const k = Math.min(1, dd / 320);
  eye.querySelector('.look').style.transform = `translate(${((dx / dd) * 6 * k).toFixed(1)}px, ${((dy / dd) * 2.6 * k).toFixed(1)}px)`;
  const rx = dd < 60 ? '4.6' : new Date().getHours() >= 20 || new Date().getHours() < 6 ? '4' : '2.3';
  const pupil = eye.querySelector('.me-p');
  if (pupil.getAttribute('rx') !== rx) pupil.setAttribute('rx', rx);
}

async function boot() {
  S.settings = await invoke('widgets_info').catch(() => null);
  tint();
  S.todos = (await invoke('widgets_todos').catch(() => null)) || [];
  const d = await invoke('dock_info').catch(() => null);
  if (d) S.timer = d.timer || null;
  paint();
  listen('ck://widgets-settings', (e) => { S.settings = e.payload; tint(); paint(); });
  listen('ck://todos', (e) => { if (!S.adding) { S.todos = e.payload || []; repaint('todo'); } });
  listen('ck://timer', (e) => { S.timer = e.payload || null; repaint('timer'); });
  listen('ck://vitals', (e) => {
    S.vitals = e.payload || null;
    for (const k of ['cpu', 'gpu', 'mem']) { if (S.vitals?.[k] != null) { S.hist[k].push(S.vitals[k]); if (S.hist[k].length > 60) S.hist[k].shift(); } }
    repaint('computer');
  });
}
boot();

if (MOCK) window.__w = { S, paint };
