// The Cat Dock: your pinned apps and the open ones in a black-glass bar, with a cat's ears
// and tail. Slide the pointer along it and the icons rise in a wave; click one to open it or
// bring it to the front (it pounces); right-click for more. The song playing and a running
// focus timer sit at the end as little tiles. Rust lists the apps, opens and switches them,
// and clips the window to the bar; this page draws it all in the app's accent colour.

import { autoShape } from './shape.js';
import { glassLook, liveGlass } from './glass.js';
import { macHover } from './machover.js';
import { periodic } from './periodic.js';
import { sounds, setSoundsEnabled, setSoundParts, setSoundVolume } from './sound.js';

const T = window.__TAURI__;
const MOCK = !T;
// On a Mac it's the Cat Dock in the Dock's place: the cat's nose (Cat Start), Cat Finder and
// CatGPT at its start, the litter box (the Bin) at its end, and no clock or tray (the menu
// bar has those). In a browser, ?mac shows it that way.
const MAC = T ? /Macintosh|Mac OS X/i.test(navigator.userAgent) : /[?&]mac\b/.test(location.search);
macHover();
const invoke = (cmd, args) => (T ? T.core.invoke(cmd, args) : Promise.resolve(window.__dockMock?.(cmd, args) ?? null));
const listen = (ev, fn) => (T ? T.event.listen(ev, fn) : null);
const $ = (s) => document.querySelector(s);
const dock = $('#dock');
const bar = $('#bar');
const appsEl = $('#apps');
const tilesEl = $('#tiles');
const tip = $('#tip');
const menu = $('#menu');

const S = { settings: { on: true, edge: 'bottom', magnify: true, hide: 'maximized', running: true, tiles: true, pinned: [], replace: true, autohide: false }, apps: [], tucked: false,
  hover: false, media: null, timer: null, calm: false, icons: new Map(), sys: { net: 'wifi', battery: null, charging: false }, tray: { active: false, icons: [] } };

const ICON = {
  play: '<svg viewBox="0 0 24 24"><path d="M8 5.5v13l10.5-6.5z"/></svg>',
  pause: '<svg viewBox="0 0 24 24"><path d="M7 5h3.5v14H7zM13.5 5H17v14h-3.5z"/></svg>',
  pin: '<svg viewBox="0 0 24 24"><path d="M9 4h6l-1 6 4 3v2H6v-2l4-3z"/><path d="M12 15v6"/></svg>',
  unpin: '<svg viewBox="0 0 24 24"><path d="M9 4h6l-1 6 4 3v2H6v-2l4-3z"/><path d="M12 15v6M4 4l16 16"/></svg>',
  plus: '<svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>',
  x: '<svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6 6 18"/></svg>',
  gear: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M4.2 4.2l2.1 2.1M17.7 17.7l2.1 2.1M2 12h3M19 12h3M4.2 19.8l2.1-2.1M17.7 6.3l2.1-2.1"/></svg>',
  up: '<svg viewBox="0 0 24 24"><path d="M6 15l6-6 6 6"/></svg>',
  wifi: '<svg viewBox="0 0 24 24"><path d="M2.5 9a14 14 0 0 1 19 0"/><path d="M5.5 12.5a9.5 9.5 0 0 1 13 0"/><path d="M8.7 16a5 5 0 0 1 6.6 0"/><circle cx="12" cy="19.2" r="1.1" fill="currentColor" stroke="none"/></svg>',
  wired: '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="12" rx="2"/><path d="M12 16v4M8 20h8"/></svg>',
  none: '<svg viewBox="0 0 24 24"><path d="M2.5 9a14 14 0 0 1 19 0" opacity=".35"/><path d="M5.5 12.5a9.5 9.5 0 0 1 13 0" opacity=".35"/><path d="M4 4l16 16"/></svg>',
  sound: '<svg viewBox="0 0 24 24"><path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M15.5 9a4.5 4.5 0 0 1 0 6"/><path d="M18 6.5a8 8 0 0 1 0 11"/></svg>',
  task: '<svg viewBox="0 0 24 24"><path d="M3 12h4l2.5-6 5 12 2.5-6h4"/></svg>',
  search: '<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="6.5"/><path d="M16 16l4.5 4.5"/></svg>',
  desk: '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="13" rx="2"/><path d="M8 21h8"/></svg>',
  settings: '<svg viewBox="0 0 24 24"><path d="M4 7h10M18 7h2M4 17h4M12 17h8"/><circle cx="16" cy="7" r="2"/><circle cx="10" cy="17" r="2"/></svg>',
  power: '<svg viewBox="0 0 24 24"><path d="M12 3v8"/><path d="M6.3 6.6a8 8 0 1 0 11.4 0"/></svg>',
};
const battery = (p, chg) => `<svg viewBox="0 0 28 16"><rect x="1" y="2" width="22" height="12" rx="3"/><path d="M25.5 6v4"/><rect class="lvl" x="3.2" y="4.2" width="${(17.6 * Math.max(0.06, Math.min(1, p / 100))).toFixed(1)}" height="7.6" rx="1.6"/>${chg ? '<path d="M13.5 3.5l-3 5h3.2l-2.2 4" stroke="#000" stroke-width="1.6"/>' : ''}</svg>`;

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

// ------------------------------------------------------------------ the app's colours and sounds

function dress() {
  let u = {};
  try { u = JSON.parse(localStorage.getItem('catkey.ui.now') || 'null') || {}; } catch { /* default colours */ }
  const v = u.vars || {};
  for (const k of ['--ac', '--act', '--acs', '--glow']) if (v[k]) document.documentElement.style.setProperty(k, v[k]);
  S.calm = !!u.calm;
  document.documentElement.classList.toggle('calm', S.calm);
  // The black look (the default) makes the dock solid black, like the island; other looks get glass.
  const black = (u.surface || 'black') === 'black';
  document.documentElement.classList.toggle('solid', black);
  setSoundsEnabled(u.sounds !== false);
  setSoundParts(u.soundParts || {});
  setSoundVolume(u.soundVolume ?? 25);
}
dress();
window.addEventListener('storage', (e) => { if (!e.key || e.key === 'catkey.ui.now') dress(); });
// The app also says so straight away when your cat or its colour changes (a window that's
// hidden can miss the storage event), and a window that comes up checks again.
window.__TAURI__?.event.listen('ck://look', () => dress());

// The window is clipped to the bar (and its ears, tail, name bubble and menu).
const shape = autoShape([['#bar', 0], ['#swell.on', 0, 'fine'], ['.notch .flare', 0, 'fine'], ['.app', 0], ['.ear', 0, 'fine'], ['.tail', 0, 'fine'], ['#tip.on', 2], ['#menu', 0], ['.tucked #catch', 0]]);
const tb = () => !MAC && S.settings.replace !== false;
const dockName = () => (tb() ? 'Cat Taskbar' : 'Cat Dock');

// ------------------------------------------------------------------ drawing the apps

const vertical = () => S.settings.edge === 'left' || S.settings.edge === 'right';

function iconFor(a) {
  const key = a.path ? a.path.toLowerCase() : `w:${a.windows[0] || ''}`;
  if (S.icons.has(key)) return S.icons.get(key);
  S.icons.set(key, null);
  invoke('appdock_icon', { path: a.path || '', window: a.windows[0] || null }).then((url) => {
    if (!url) return;
    S.icons.set(key, url);
    const el = appsEl.querySelector(`[data-key="${CSS.escape(a.key)}"]`);
    if (el) { const img = el.querySelector('img, .ph'); img.replaceWith(h('img', { src: url, alt: '' })); }
  }).catch(() => {});
  return null;
}

/** The dock's edge, and whether it's tucked away or being pointed at. */
function paintState() {
  // The size you picked (70% to 160%): every measure of the bar follows --k.
  const k = Math.min(1.6, Math.max(0.7, (Number(S.settings.size) || 100) / 100));
  if (document.documentElement.style.getPropertyValue('--k') !== String(k)) {
    document.documentElement.style.setProperty('--k', String(k));
    try { wave.cur.clear(); } catch { /* first paint */ }
  }
  dock.className = `dock ${['left', 'right'].includes(S.settings.edge) ? S.settings.edge : 'bottom'}${tb() ? ' tb' : ''}${MAC ? ' mac' : ''}${S.tucked && !S.hover ? ' tucked' : ''}${S.hover ? ' hover' : ''}${S.settings.finder === false ? ' nofinder' : ''}${S.settings.desktop === false ? ' nodesk' : ''}${S.settings.attach === 'island' ? '' : ' notch'}${S.settings.wave !== 'lift' ? ' swelling' : ''}`;
  shape.now(900);
  underKick();
  tellRoom();
}

// How much of its edge the bar takes (Mac): with "Tuck it away: Never", maximized windows
// stop there, the way they stop at the taskbar on Windows.
let roomSent = -1, roomTimer = 0;
addEventListener('resize', () => { roomSent = -1; tellRoom(); });
function tellRoom() {
  if (!MAC) return;
  clearTimeout(roomTimer);
  roomTimer = setTimeout(() => {
    if (S.tucked || S.hover) return;
    const b = document.getElementById('bar')?.getBoundingClientRect();
    if (!b || !b.width) return;
    const edge = S.settings.edge;
    const room = Math.round(edge === 'left' ? b.right : edge === 'right' ? innerWidth - b.left : innerHeight - b.top);
    if (Math.abs(room - roomSent) < 1) return;
    roomSent = room;
    invoke('appdock_room', { room }).catch(() => {});
  }, 700);
}

function render() {
  paintState();
  appsEl.textContent = '';
  const track = h('div', { class: 'track' });
  let sepDone = false;
  for (const a of S.apps) {
    if (!a.pinned && !sepDone && S.apps.some((x) => x.pinned)) {
      track.append(h('span', { class: 'sep', 'aria-hidden': 'true' }, h('i'), h('i'), h('i')));
      sepDone = true;
    }
    const url = iconFor(a);
    const el = h('button', { class: `app${a.windows.length ? ' open' : ''}${a.front ? ' front' : ''}`, type: 'button', 'data-key': a.key, 'aria-label': a.name,
      onclick: (e) => click(a, e.currentTarget), oncontextmenu: (e) => { e.preventDefault(); openMenu(a, e.currentTarget); },
      onpointerenter: (e) => showTip(a.name, e.currentTarget), onpointerleave: hideTip },
      url ? h('img', { src: url, alt: '' }) : h('span', { class: 'ph', text: (a.name || '?').trim().charAt(0).toUpperCase() }),
      a.windows.length ? h('span', { class: 'run' }) : null);
    if (a.pinned) dragToReorder(el, a);
    // Keep its place in the wave across redraws.
    const s0 = wave.cur.get(a.key);
    if (s0) el.style.setProperty('--s', s0.toFixed(3));
    track.append(el);
  }
  appsEl.append(track);
  renderTiles();
  renderSys();
  fitApps();
  kickWave();
}

// ------------------------------------------------------------------ lots of apps: the row scrolls

const scroll = { on: false, off: 0, max: 0, view: 0, edge: 0, raf: 0 };
const along = (e) => (vertical() ? e.clientY : e.clientX);
/** The longest the row of apps may get, so the whole bar stays a sensible length. */
function appsLimit() {
  const long = vertical() ? innerHeight : innerWidth;
  const barMax = Math.min(long - 80, Math.max(560, long * (tb() ? 0.72 : 0.82)));
  const barLen = vertical() ? bar.offsetHeight : bar.offsetWidth;
  const appsLen = vertical() ? appsEl.offsetHeight : appsEl.offsetWidth;
  return Math.max(140, barMax - (barLen - appsLen));
}
function fitApps() {
  const track = appsEl.querySelector('.track');
  if (!track) return;
  appsEl.classList.remove('scroll');
  appsEl.style.width = appsEl.style.height = '';
  const natural = vertical() ? track.scrollHeight : track.scrollWidth;
  const limit = appsLimit();
  scroll.on = natural > limit + 1;
  if (scroll.on) {
    appsEl.classList.add('scroll');
    appsEl.style[vertical() ? 'height' : 'width'] = `${Math.round(limit)}px`;
    scroll.view = limit;
    scroll.max = natural - limit;
  } else {
    scroll.max = 0;
  }
  scrollTo(scroll.off, true);
}
function scrollTo(v, live) {
  const track = appsEl.querySelector('.track');
  if (!track) return;
  scroll.off = scroll.on ? Math.max(0, Math.min(scroll.max, v)) : 0;
  track.classList.toggle('live', !!live);
  track.style.transform = scroll.on ? `translate${vertical() ? 'Y' : 'X'}(${(-scroll.off).toFixed(1)}px)` : '';
  // More apps that way: the icons fade out at that end.
  const FADE = 38;
  appsEl.style.setProperty('--fa', scroll.on && scroll.off > 1 ? `${FADE}px` : '0px');
  appsEl.style.setProperty('--fb', scroll.on && scroll.off < scroll.max - 1 ? `${FADE}px` : '0px');
  kickWave();
  shape.now(300);
}
// The wheel, or two fingers on a trackpad (either way).
appsEl.addEventListener('wheel', (e) => {
  if (!scroll.on) return;
  e.preventDefault();
  const d = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
  scrollTo(scroll.off + d * (e.deltaMode === 1 ? 36 : 1), true);
}, { passive: false });
// Hold and drag along the row (from an open app or between them; pinned ones drag to reorder).
appsEl.addEventListener('pointerdown', (e) => {
  if (!scroll.on || e.button !== 0) return;
  const appEl = e.target.closest('.app');
  if (appEl && S.apps.find((a) => a.key === appEl.dataset.key)?.pinned) return;
  const p0 = along(e);
  const o0 = scroll.off;
  let going = false;
  const mv = (ev) => {
    const p = along(ev);
    if (!going && Math.abs(p - p0) < 6) return;
    going = true;
    drag.moved = true;
    hideTip();
    scrollTo(o0 - (p - p0), true);
  };
  const up = () => { removeEventListener('pointermove', mv); removeEventListener('pointerup', up); setTimeout(() => { drag.moved = false; }, 50); };
  addEventListener('pointermove', mv);
  addEventListener('pointerup', up);
});
// Resting near either end of the row slides it along.
function edgeNudge(p) {
  if (!scroll.on) { scroll.edge = 0; return; }
  const r = appsEl.getBoundingClientRect();
  const a = vertical() ? r.top : r.left;
  const b = vertical() ? r.bottom : r.right;
  const zone = 26;
  let v = 0;
  if (p >= a && p < a + zone && scroll.off > 0) v = -(1 - (p - a) / zone);
  else if (p <= b && p > b - zone && scroll.off < scroll.max) v = 1 - (b - p) / zone;
  scroll.edge = v * 7;
  if (scroll.edge && !scroll.raf) scroll.raf = requestAnimationFrame(nudgeStep);
}
function nudgeStep() {
  scroll.raf = 0;
  if (!scroll.edge || !scroll.on) return;
  const before = scroll.off;
  scrollTo(scroll.off + scroll.edge, true);
  if (scroll.off !== before) scroll.raf = requestAnimationFrame(nudgeStep);
}
addEventListener('resize', () => fitApps());

// ------------------------------------------------------------------ the wave

// The swell: instead of the icons rising out of the bar, the bar's own edge rises around
// them, a smooth hill under each growing icon, so the bar and the icon move as one.
const swellEl = $('#swell');
const swellPath = swellEl.querySelector('path');
function drawSwell(els) {
  const on = S.settings.wave !== 'lift' && !vertical() && S.settings.magnify !== false && !S.calm;
  const hills = [];
  if (on) {
    const b = bar.getBoundingClientRect();
    for (const el of els) {
      const v = Number(el.style.getPropertyValue('--s')) || 1;
      if (v < 1.01) continue;
      const r = el.getBoundingClientRect();
      // As high as the icon rose past the bar's top, and a little more, so it sits inside.
      const rise = Math.max(0, b.top - r.top) + 7 * Math.min(1, (v - 1) / 0.5);
      hills.push({ c: r.left + r.width / 2 - b.left, w: r.width * 0.62 + 10, h: rise });
    }
  }
  if (!hills.length) { swellEl.classList.remove('on'); swellPath.setAttribute('d', ''); underKick(); return; }
  const top = Math.max(...hills.map((x) => x.h)) + 2;
  // How far it reaches down into the bar: well in on black; on glass only a hair, so the two
  // see-through layers don't overlap and darken.
  const dip = document.documentElement.classList.contains('glassy') ? 1 : 18;
  // The bar's two ends never rise: the wave fades out before its round corners (an icon at
  // the very end lifted the corner itself, and the bar looked bent).
  const W = bar.clientWidth;
  const R = parseFloat(getComputedStyle(bar).borderTopLeftRadius) || 14;
  const edge = Math.min(W / 4, R + 6);
  const ramp = Math.min(W / 4, Math.max(36, hills[0].w * 1.6));
  const from = Math.max(edge, Math.min(...hills.map((x) => x.c - x.w * 5.2)));
  const to = Math.min(W - edge, Math.max(...hills.map((x) => x.c + x.w * 5.2)));
  if (to - from < 8) { swellEl.classList.remove('on'); swellPath.setAttribute('d', ''); underKick(); return; }
  const ease = (t) => (t <= 0 ? 0 : t >= 1 ? 1 : t * t * (3 - 2 * t));
  const taper = (x) => ease((x - edge) / ramp) * ease((W - edge - x) / ramp);
  // The edge is ONE wave, however many icons have grown: the hills' outline, with every dip
  // between two of them filled in (it only ever climbs to its top and comes down again),
  // then smoothed, so neighbouring icons never make a second bump or a step.
  const ys = [];
  for (let x = from; x <= to + 0.1; x += 3) {
    let y = 0;
    // Wide and gentle: each hill spreads over a few icons either side, so the bar's edge
    // rolls like a slow wave under the pointer instead of standing up as a peak.
    for (const hl of hills) { const d = (x - hl.c) / (hl.w * 2.3); y = Math.max(y, hl.h * Math.exp(-d * d * 0.9)); }
    ys.push(y);
  }
  let peak = 0;
  for (let i = 1; i < ys.length; i++) if (ys[i] > ys[peak]) peak = i;
  for (let i = 1; i <= peak; i++) ys[i] = Math.max(ys[i], ys[i - 1]);
  for (let i = ys.length - 2; i >= peak; i--) ys[i] = Math.max(ys[i], ys[i + 1]);
  const high = ys[peak] || 1;
  let sm = ys;
  for (let pass = 0; pass < 3; pass++) {
    const out = new Array(sm.length);
    for (let i = 0; i < sm.length; i++) {
      let t = 0, n = 0;
      for (let k = -7; k <= 7; k++) { const j = i + k; t += j < 0 || j >= sm.length ? 0 : sm[j]; n += 1; }
      out[i] = t / n;
    }
    sm = out;
  }
  const gain = high / (Math.max(...sm) || 1);
  const pts = sm.map((y, i) => `${(i * 3).toFixed(1)},${(top - Math.min(high, y * gain) * taper(from + i * 3)).toFixed(1)}`);
  swellEl.style.left = `${from}px`;
  swellEl.style.width = `${Math.max(1, to - from)}px`;
  swellEl.style.top = `${-top + 1}px`;
  swellEl.style.height = `${top + dip}px`;
  swellEl.setAttribute('viewBox', `0 0 ${Math.max(1, to - from).toFixed(1)} ${top + dip}`);
  swellPath.setAttribute('d', `M0,${top + dip} L${pts.join(' L')} L${(to - from).toFixed(1)},${top + dip} Z`);
  swellEl.classList.add('on');
  underKick();
}

const wave = { x: null, raf: 0, cur: new Map(), last: 0 };
const BASE = 48;
const MAX = 1.72;
const SPREAD = 92;
bar.addEventListener('pointermove', (e) => { wave.x = vertical() ? e.clientY : e.clientX; kickWave(); edgeNudge(wave.x); });
bar.addEventListener('pointerleave', () => { wave.x = null; scroll.edge = 0; kickWave(); });
function kickWave() { if (!wave.raf) wave.raf = requestAnimationFrame(stepWave); }
function stepWave(t) {
  wave.raf = 0;
  const nowT = typeof t === 'number' ? t : performance.now();
  const dt = Math.min(64, Math.max(4, nowT - (wave.last || nowT - 16.7)));
  wave.last = nowT;
  const ease = 1 - Math.pow(1 - 0.4, dt / 16.7);
  const els = [...appsEl.querySelectorAll('.app')];
  const magnify = S.settings.magnify !== false && !S.calm;
  let moving = false;
  // Measure every icon first, then change them: measuring after each change made the page
  // lay itself out again once per icon, every frame (a Mac felt it as lag).
  const centers = els.map((el) => { const r = el.getBoundingClientRect(); return vertical() ? r.top + r.height / 2 : r.left + r.width / 2; });
  els.forEach((el, i) => {
    const c = centers[i];
    let goal = 1;
    if (magnify && wave.x != null) {
      const d = wave.x - c;
      const max = tb() ? 1.62 : MAX, spread = tb() ? 70 : SPREAD;
      goal = 1 + (max - 1) * Math.exp(-(d * d) / (2 * spread * spread / 2.2));
    }
    const key = el.dataset.key;
    const now = wave.cur.get(key) ?? 1;
    // Time-based, so a slow frame never leaves the wave behind the pointer: it closes about
    // 40% of the gap every 1/60 s, however many frames that takes.
    const next = now + (goal - now) * ease;
    const done = Math.abs(goal - next) < 0.004;
    const v = done ? goal : next;
    wave.cur.set(key, v);
    el.style.setProperty('--s', v.toFixed(3));
    if (!done) moving = true;
  });
  drawSwell(els);
  if (moving) wave.raf = requestAnimationFrame(stepWave);
  // While icons grow, the row grows too: keep how far it can scroll up to date.
  if (scroll.on) {
    const track = appsEl.querySelector('.track');
    if (track) {
      const natural = vertical() ? track.scrollHeight : track.scrollWidth;
      scroll.max = Math.max(0, natural - scroll.view);
      if (scroll.off > scroll.max) scroll.off = scroll.max;
    }
  }
  shape.now(250);
  if (tip.classList.contains('on') && tip._el) placeTip(tip._el);
}

// ------------------------------------------------------------------ names, clicks, the menu

function placeTip(el) {
  const r = el.getBoundingClientRect();
  const t = tip.getBoundingClientRect();
  if (S.settings.edge === 'left') { tip.style.left = `${r.right + 12}px`; tip.style.top = `${r.top + r.height / 2 - t.height / 2}px`; }
  else if (S.settings.edge === 'right') { tip.style.left = `${r.left - t.width - 12}px`; tip.style.top = `${r.top + r.height / 2 - t.height / 2}px`; }
  else { tip.style.left = `${r.left + r.width / 2 - t.width / 2}px`; tip.style.top = `${r.top - t.height - 12}px`; }
  // Never past the window's edges (the tray's names are at the far end, and some are long):
  // a name that ran off the side was cut off.
  const n = tip.getBoundingClientRect();
  if (n.right > innerWidth - 4) tip.style.left = `${Math.max(4, innerWidth - n.width - 4)}px`;
  if (n.left < 4) tip.style.left = '4px';
  if (n.top < 4) tip.style.top = '4px';
  if (n.bottom > innerHeight - 4) tip.style.top = `${Math.max(4, innerHeight - n.height - 4)}px`;
}
function showTip(text, el, full) {
  if (!menu.hidden || drag.on) return;
  tip.textContent = text;
  tip.classList.toggle('full', !!full);
  tip._el = el;
  tip.classList.add('on');
  placeTip(el);
  shape.now(400);
}
function hideTip() { tip.classList.remove('on'); tip._el = null; shape.now(300); }

async function click(a, el) {
  if (drag.moved) return;
  hideTip();
  if (!a.windows.length) {
    el.classList.remove('pounce'); void el.offsetWidth; el.classList.add('pounce');
    sounds.islandTab();
    setTimeout(() => el.classList.remove('pounce'), 2000);
  }
  try { await invoke('appdock_click', { key: a.key }); } catch (e) { showTip(String(e).slice(0, 60), el); setTimeout(hideTip, 2200); }
}

/** Put the menu next to `el` (above it, on the bottom edge) and tell Cat Key it's open. */
function placeMenu(el) {
  menu.hidden = false;
  menu._opener = el;
  const r = el.getBoundingClientRect();
  const m = menu.getBoundingClientRect();
  if (S.settings.edge === 'left') { menu.style.left = `${r.right + 10}px`; menu.style.top = `${Math.max(6, Math.min(innerHeight - m.height - 6, r.top))}px`; }
  else if (S.settings.edge === 'right') { menu.style.left = `${r.left - m.width - 10}px`; menu.style.top = `${Math.max(6, Math.min(innerHeight - m.height - 6, r.top))}px`; }
  else { menu.style.left = `${Math.max(6, Math.min(innerWidth - m.width - 6, r.left + r.width / 2 - m.width / 2))}px`; menu.style.top = `${Math.max(4, r.top - m.height - 10)}px`; }
  shape.now(500);
  invoke('appdock_menu', { open: true }).catch(() => {});
}

function openMenu(a, el) {
  hideTip();
  menu.className = 'menu';
  menu.textContent = '';
  const item = (ic, text, fn) => h('button', { type: 'button', role: 'menuitem', html: `${ICON[ic]}<span>${text}</span>`, onclick: () => { closeMenu(); fn(); } });
  menu.append(h('div', { class: 'hd', text: a.name }));
  if (a.path) {
    menu.append(a.pinned ? item('unpin', `Remove from the ${dockName()}`, () => invoke('appdock_pin', { path: a.path, name: a.name, pin: false }))
      : item('pin', `Keep in the ${dockName()}`, () => invoke('appdock_pin', { path: a.path, name: a.name, pin: true })));
    menu.append(item('plus', MAC ? 'New window' : 'Open a new window', () => invoke('appdock_new', { path: a.path }).catch(() => {})));
  }
  if (a.windows.length) menu.append(item('x', MAC ? 'Quit' : a.windows.length > 1 ? `Close ${a.windows.length} windows` : 'Close', () => invoke('appdock_close', { key: a.key })));
  // The bar itself (not an app): what Windows' own taskbar offers there (a Mac: the same, its way).
  if (a.bar && tb()) menu.append(item('task', 'Task Manager', () => sysDo('taskmgr')), item('desk', 'Show the desktop', () => sysDo('desktop')));
  if (a.bar && MAC) menu.append(item('desk', 'Show the desktop', () => sysDo('desktop')), item('task', 'Activity Monitor', () => sysDo('taskmgr')));
  menu.append(h('hr'), item('gear', `${dockName()} settings`, () => invoke('appdock_open_settings')));
  placeMenu(el);
}
function closeMenu() {
  const was = !menu.hidden;
  menu.hidden = true;
  shape.now(400);
  if (was) invoke('appdock_menu', { open: false }).catch(() => {});
}
// A click away closes the menu. Not a click on the button that opened it: that button's own
// click closes it (closing it here first made that click open it again, so the tray panel
// could never be closed with its own button).
document.addEventListener('pointerdown', (e) => {
  if (menu.hidden || menu.contains(e.target)) return;
  if (menu._opener && menu._opener.isConnected && menu._opener.contains(e.target)) return;
  closeMenu();
});
bar.addEventListener('contextmenu', (e) => { if (e.target === bar || e.target === appsEl || e.target.classList?.contains('track')) { e.preventDefault(); openMenu({ name: tb() ? 'Cat Taskbar' : 'Cat Dock', windows: [], path: '', bar: true }, bar); } });

// ------------------------------------------------------------------ Start, the system icons and the clock (in the taskbar's place)

const sysDo = (what) => invoke('appdock_system', { what }).catch(() => {});
const startBtn = $('#start');
const cgptBtn = $('#cgpt');
cgptBtn.addEventListener('click', () => { hideTip(); sounds.islandTab(); invoke('appdock_catgpt').catch(() => {}); });
// Right-click: CatGPT on the island instead of the app.
cgptBtn.addEventListener('contextmenu', (e) => { e.preventDefault(); hideTip(); invoke('appdock_catgpt_island').catch(() => {}); });
cgptBtn.addEventListener('pointerenter', (e) => showTip('CatGPT · right-click for the island', e.currentTarget));
cgptBtn.addEventListener('pointerleave', hideTip);
startBtn.addEventListener('click', () => { hideTip(); sounds.islandTab(); invoke('catstart_toggle').catch(() => sysDo('start')); });
startBtn.addEventListener('pointerenter', (e) => showTip(MAC ? 'Cat Start' : 'Start · right-click: Windows Start', e.currentTarget));
startBtn.addEventListener('pointerleave', hideTip);
startBtn.addEventListener('contextmenu', (e) => {
  e.preventDefault();
  if (MAC) {
    openList('Cat Start', [
      ['desk', 'Finder', () => sysDo('finder')],
      ['task', 'Activity Monitor', () => sysDo('taskmgr')],
      ['settings', 'System Settings', () => sysDo('settings')],
      ['desk', 'Show the desktop', () => sysDo('desktop')],
      null,
      ['gear', 'Cat Dock settings', () => invoke('appdock_open_settings')],
    ], startBtn);
    return;
  }
  // Right-click: Windows' own Start, this once. Shift and right-click: the menu of extras.
  if (!e.shiftKey) { hideTip(); sounds.islandTab(); invoke('catstart_windows_start', { q: null }).catch(() => sysDo('start')); return; }
  openList('Start', [
    ['search', 'Search', () => sysDo('search')],
    ['task', 'Task Manager', () => sysDo('taskmgr')],
    ['settings', 'Windows settings', () => sysDo('settings')],
    ['desk', 'Show the desktop', () => sysDo('desktop')],
    ['power', 'More (Windows’ own menu)', () => sysDo('menu')],
    null,
    ['gear', 'Cat Taskbar settings', () => invoke('appdock_open_settings')],
  ], startBtn);
});

const finderBtn = $('#finder');
finderBtn.addEventListener('click', () => { hideTip(); sounds.islandTab(); invoke('appdock_finder').catch(() => {}); });
finderBtn.addEventListener('pointerenter', (e) => showTip('Cat Finder', e.currentTarget));
finderBtn.addEventListener('pointerleave', hideTip);
finderBtn.addEventListener('contextmenu', (e) => {
  e.preventDefault();
  openList('Cat Finder', [
    MAC ? ['desk', 'Finder', () => sysDo('finder')] : ['desk', 'File Explorer', () => invoke('appdock_new', { path: 'explorer.exe' }).catch(() => {})],
    MAC ? ['desk', 'Downloads', () => sysDo('downloads')] : null,
    null,
    ['gear', `${dockName()} settings`, () => invoke('appdock_open_settings')],
  ].filter((x, i, all) => x !== null || (i > 0 && all[i - 1] !== null)), finderBtn);
});
// The tail at the far end shows the desktop (and again brings the windows back).
const tailEl = document.querySelector('.tail');
tailEl.addEventListener('click', () => {
  if (!(tb() || MAC) || S.settings.desktop === false) return;
  hideTip();
  tailEl.classList.remove('flick-d'); void tailEl.offsetWidth; tailEl.classList.add('flick-d');
  sysDo('desktop');
});
tailEl.addEventListener('pointerenter', (e) => { if ((tb() || MAC) && S.settings.desktop !== false) showTip('Show the desktop', e.currentTarget); });
tailEl.addEventListener('pointerleave', hideTip);

// The litter box at the far end is the Bin (a Mac): click it to open the Bin; drop files on it
// to throw them away (they can still be put back from the Bin).
const trashBtn = $('#trash');
// On Windows it sits at the start, right after CatGPT (the far end has the clock and tray).
if (!MAC) $('#cgpt')?.after(trashBtn);
trashBtn.setAttribute('aria-label', MAC ? 'Bin' : 'Recycle Bin');
trashBtn.addEventListener('click', () => { hideTip(); sounds.islandTab(); sysDo('trash'); });
trashBtn.addEventListener('pointerenter', (e) => showTip(MAC ? 'Bin' : 'Recycle Bin', e.currentTarget));
trashBtn.addEventListener('pointerleave', hideTip);

// Files dragged over the dock: onto an app to open them with it, onto the litter box to bin them.
function dropTarget(x, y) {
  const el = document.elementFromPoint(x, y);
  if (!el) return null;
  if (el.closest('#trash')) return { el: trashBtn, trash: true };
  const appEl = el.closest('.app');
  const a = appEl && S.apps.find((x) => x.key === appEl.dataset.key);
  return a && a.path ? { el: appEl, app: a } : null;
}
let dropOn = null;
function markDrop(t) {
  if (dropOn && dropOn !== t?.el) dropOn.classList.remove('drop');
  dropOn = t?.el || null;
  if (dropOn) dropOn.classList.add('drop');
}
listen('ck://appdock-drag', async (e) => {
  const p = e.payload || {};
  if (p.phase === 'leave') { markDrop(null); return; }
  const [x, y] = p.at || [0, 0];
  const t = dropTarget(x, y);
  if (p.phase === 'over') { setHover(true); markDrop(t); return; }
  markDrop(null);
  const paths = p.paths || [];
  if (!t || !paths.length) return;
  try {
    if (t.trash) {
      const n = await invoke('appdock_trash', { paths });
      trashBtn.classList.remove('gulp'); void trashBtn.offsetWidth; trashBtn.classList.add('gulp');
      sounds.islandTab();
      showTip(n === 1 ? `In the ${MAC ? 'Bin' : 'Recycle Bin'}` : `${n} in the ${MAC ? 'Bin' : 'Recycle Bin'}`, trashBtn); setTimeout(hideTip, 1800);
    } else {
      await invoke('appdock_open_with', { app: t.app.path, files: paths });
      t.el.classList.remove('pounce'); void t.el.offsetWidth; t.el.classList.add('pounce');
      setTimeout(() => t.el.classList.remove('pounce'), 2000);
    }
  } catch (err) { showTip(String(err).slice(0, 60), t.el); setTimeout(hideTip, 2600); }
});

/** A small menu of [icon, text, fn] (null: a line). */
function openList(title, items, el) {
  hideTip();
  menu.className = 'menu';
  menu.textContent = '';
  menu.append(h('div', { class: 'hd', text: title }));
  for (const it of items) {
    if (!it) { menu.append(h('hr')); continue; }
    const [ic, text, fn] = it;
    menu.append(h('button', { type: 'button', role: 'menuitem', html: `${ICON[ic]}<span>${text}</span>`, onclick: () => { closeMenu(); fn(); } }));
  }
  placeMenu(el);
}

// ------------------------------------------------------------------ the tray: the apps' little icons

function trayClick(i, what) {
  closeMenu();
  hideTip();
  invoke('appdock_tray_click', { key: i.key, what }).catch(() => {});
}
function trayIcon(i, inPanel) {
  const name = i.tip || i.exe.replace(/\.exe$/, '') || 'App';
  return h('button', { class: inPanel ? null : 'tray-i', type: 'button', 'aria-label': name, title: inPanel ? name : null,
    onclick: () => trayClick(i, 'left'), ondblclick: () => trayClick(i, 'double'),
    oncontextmenu: (e) => { e.preventDefault(); trayClick(i, 'right'); },
    onpointerenter: (e) => { if (!inPanel) showTip(name.trim(), e.currentTarget, true); }, onpointerleave: hideTip },
  i.icon ? h('img', { src: i.icon, alt: '' }) : h('span', { text: name.charAt(0).toUpperCase() }));
}
const inlineTray = () => (S.tray.active ? (S.tray.icons || []).filter((i) => i.shown).slice(0, 6) : []);
function openTray(el) {
  hideTip();
  menu.className = 'menu traygrid';
  menu.textContent = '';
  menu.append(h('div', { class: 'hd', text: 'Tray' }));
  const shown = new Set(inlineTray().map((i) => i.key));
  const rest = (S.tray.icons || []).filter((i) => !shown.has(i.key));
  if (!rest.length) menu.append(h('div', { class: 'empty', text: shown.size ? 'Everything is out on the bar.' : 'No tray icons right now.' }));
  for (const i of rest) menu.append(trayIcon(i, true));
  placeMenu(el);
}

const sysEl = $('#sys');
function renderSys() {
  sysEl.textContent = '';
  if (!tb()) return;
  const st = S.sys || {};
  const tray = h('button', { class: 'up', type: 'button', 'aria-label': 'Tray icons', html: ICON.up,
    onclick: (e) => { hideTip(); if (S.tray.active) { if (!menu.hidden && menu.classList.contains('traygrid')) closeMenu(); else openTray(e.currentTarget); } else sysDo('tray'); },
    onpointerenter: (e) => showTip('Tray icons', e.currentTarget), onpointerleave: hideTip });
  const net = st.net === 'none' ? 'none' : st.net === 'wired' ? 'wired' : 'wifi';
  const quick = h('button', { class: 'quick', type: 'button', 'aria-label': 'Network, sound and battery',
    onclick: () => { hideTip(); sysDo('quick'); },
    oncontextmenu: (e) => { e.preventDefault(); hideTip(); sysDo('catquick'); },
    onpointerenter: (e) => showTip(`${net === 'none' ? 'No internet' : 'Connected'}${st.battery != null ? ` · ${st.battery}%${st.charging ? ' (charging)' : ''}` : ''}\nClick: Windows' quick settings · right-click: the island's · scroll: volume`, e.currentTarget, true),
    onpointerleave: hideTip },
    h('span', { html: ICON[net] }), h('span', { html: ICON.sound }),
    st.battery != null ? h('span', { class: `bat${st.charging ? ' chg' : st.battery <= 15 ? ' low' : ''}`, html: `${battery(st.battery, st.charging)}<span>${st.battery}%</span>` }) : null);
  quick.addEventListener('wheel', (e) => { e.preventDefault(); sysDo(e.deltaY < 0 ? 'volup' : 'voldown'); }, { passive: false });
  sysEl.append(tray, ...inlineTray().map((i) => trayIcon(i, false)), quick);
  paintClock();
  shape.now(400);
}

const clockEl = $('#clock');
clockEl.addEventListener('click', () => { hideTip(); sysDo('notes'); });
function paintClock() {
  const d = new Date();
  const v = vertical();
  const hh = d.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
  clockEl.querySelector('b').textContent = v ? `${String(d.getHours()).padStart(2, '0')}\n${String(d.getMinutes()).padStart(2, '0')}` : hh;
  clockEl.querySelector('span').textContent = d.toLocaleDateString([], { day: 'numeric', month: 'numeric', year: 'numeric' });
  clockEl.title = d.toLocaleDateString([], { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' });
}
paintClock();
setInterval(paintClock, 5000);
async function sysStatus() {
  if (!tb()) return;
  const st = await invoke('appdock_status').catch(() => null);
  if (st && JSON.stringify(st) !== JSON.stringify(S.sys)) { S.sys = st; renderSys(); }
}
setInterval(sysStatus, 15000);
document.addEventListener('keydown', (e) => { if (e.key === 'Escape') closeMenu(); });

// ------------------------------------------------------------------ dragging pinned apps into a new order

const drag = { on: false, moved: false };
function dragToReorder(el, a) {
  el.addEventListener('pointerdown', (e) => {
    if (e.button !== 0) return;
    const start = vertical() ? e.clientY : e.clientX;
    drag.moved = false;
    const move = (ev) => {
      const p = vertical() ? ev.clientY : ev.clientX;
      if (!drag.on && Math.abs(p - start) < 8) return;
      drag.on = true; drag.moved = true;
      el.classList.add('dragging');
      hideTip();
      const pins = [...appsEl.querySelectorAll('.app')].filter((x) => S.apps.find((y) => y.key === x.dataset.key)?.pinned);
      const at = pins.findIndex((x) => { const r = x.getBoundingClientRect(); return p < (vertical() ? r.top + r.height / 2 : r.left + r.width / 2); });
      const target = at === -1 ? pins[pins.length - 1] : pins[at];
      if (target && target !== el) (at === -1 ? target.after(el) : target.before(el));
    };
    const up = () => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
      el.classList.remove('dragging');
      if (drag.on) {
        const order = [...appsEl.querySelectorAll('.app')].map((x) => x.dataset.key);
        const pinnedOrder = order.filter((k) => S.apps.find((y) => y.key === k)?.pinned);
        invoke('appdock_pin', { path: a.path, name: a.name, pin: true, at: pinnedOrder.indexOf(a.key) }).catch(() => {});
      }
      drag.on = false;
      setTimeout(() => { drag.moved = false; }, 50);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  });
}

// ------------------------------------------------------------------ the song and the timer

const fmt = (s) => { s = Math.max(0, Math.round(s || 0)); return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`; };
function timerLeft(t = S.timer) {
  if (!t || t.state === 'idle') return 0;
  return t.state === 'running' ? Math.max(0, (t.endsAt - Date.now()) / 1000) : (t.leftMs || 0) / 1000;
}
function renderTiles() {
  tilesEl.textContent = '';
  if (S.settings.tiles === false) return;
  const m = S.media;
  if (m && m.title) {
    tilesEl.append(h('div', { class: 'tile music', title: `${m.title}${m.artist ? ` · ${m.artist}` : ''}` },
      h('span', { class: 'art', style: m.art ? { backgroundImage: `url("${m.art}")` } : {} }),
      h('span', { class: 'txt' }, h('b', { text: m.title }), h('span', { text: m.artist || '' })),
      h('button', { class: 'pp', type: 'button', 'aria-label': m.playing ? 'Pause' : 'Play', html: m.playing ? ICON.pause : ICON.play,
        onclick: () => { S.media = { ...m, playing: !m.playing }; renderTiles(); invoke('media_do', { action: 'toggle' }).catch(() => {}); } })));
  }
  const t = S.timer;
  if (t && t.state !== 'idle') {
    const c = 2 * Math.PI * 13;
    const frac = t.totalMs ? 1 - (timerLeft() * 1000) / t.totalMs : 0;
    tilesEl.append(h('div', { class: 'tile timer', title: t.label || 'Focus timer' },
      h('span', { html: `<svg class="ring" viewBox="0 0 34 34"><circle class="tr" cx="17" cy="17" r="13"/><circle class="dn" cx="17" cy="17" r="13" stroke-dasharray="${c.toFixed(1)}" stroke-dashoffset="${(c * (1 - frac)).toFixed(1)}"/></svg>` }),
      h('span', { class: 'time', text: fmt(timerLeft()) })));
  }
  shape.now(600);
}
setInterval(() => { if (S.timer && S.timer.state === 'running') renderTiles(); }, 1000);

// ------------------------------------------------------------------ tucking away

let tuckTimer = 0;
function setHover(on) {
  clearTimeout(tuckTimer);
  if (on) { S.hover = true; paintState(); return; }
  tuckTimer = setTimeout(() => { if (!menu.hidden) return; S.hover = false; paintState(); }, S.tucked ? 140 : 0);
}
// Mac: tucked away, only the bottom edge brings it up: the pointer passing anywhere else over its
// (tall, mostly see-through) window never does.
dock.addEventListener('pointerenter', (e) => { if (MAC && S.tucked && !S.hover && !edgeTouch(e)) return; setHover(true); });
dock.addEventListener('pointermove', (e) => { if (MAC && S.tucked && !S.hover && edgeTouch(e)) setHover(true); });
function edgeTouch(e) {
  const ed = S.settings.edge || 'bottom';
  return ed === 'left' ? e.clientX <= 14 : ed === 'right' ? e.clientX >= innerWidth - 14 : e.clientY >= innerHeight - 14;
}
dock.addEventListener('pointerleave', () => { setHover(false); hideTip(); });

// The ears flick now and then.
(function flicks() {
  setTimeout(() => {
    if (!document.hidden && !S.calm) {
      const e = document.querySelector(Math.random() < 0.5 ? '.ear.l' : '.ear.r');
      e.classList.remove('flick'); void e.offsetWidth; e.classList.add('flick');
    }
    flicks();
  }, 4500 + Math.random() * 7000);
})();

// ------------------------------------------------------------------ start

function take(info) {
  if (!info) return;
  if (info.settings) S.settings = { ...S.settings, ...info.settings };
  if (Array.isArray(info.apps)) S.apps = info.apps;
  if (typeof info.tucked === 'boolean') S.tucked = info.tucked;
  if (info.apps || info.settings) render(); else paintState();
}

async function boot() {
  take(await invoke('appdock_info').catch(() => null));
  sysStatus();
  S.media = await invoke('media_now').catch(() => null);
  const d = await invoke('dock_info').catch(() => null);
  if (d) S.timer = d.timer || null;
  renderTiles();
  listen('ck://appdock', (e) => take(e.payload));
  // The bar coming or going (the pointer at the edge, or gone from it): just that, at once.
  listen('ck://appdock-tuck', (e) => { const t = !!e.payload; if (t === S.tucked) return; S.tucked = t; if (t) { clearTimeout(tuckTimer); S.hover = false; } paintState(); });
  listen('ck://appdock-settings', (e) => take({ settings: e.payload }));
  listen('ck://media', (e) => { S.media = e.payload || null; renderTiles(); });
  listen('ck://catstart', (e) => startBtn.classList.toggle('open', !!e.payload));
  listen('ck://appdock-away', () => closeMenu());
  listen('ck://tray', (e) => {
    S.tray = e.payload || { active: false, icons: [] };
    renderSys();
    if (!menu.hidden && menu.classList.contains('traygrid')) openTray(sysEl.querySelector('.up'));
  });
  const tr = await invoke('appdock_tray').catch(() => null);
  if (tr) { S.tray = tr; renderSys(); }
  listen('ck://timer', (e) => { S.timer = e.payload || null; renderTiles(); });
}
boot();

if (MOCK) window.__dock = { S, take, render, renderTiles, renderSys, openMenu, openList, openTray, wave, kickWave, setHover, scroll, scrollTo, fitApps };

// ------------------------------------------------------------------ Liquid glass under the bar
// With Liquid glass on (Windows), the bar, its swell and the fillets at the edge are one piece
// of glass: the screen just behind them, blurred and bent at the rim (glass.js), cut to their
// one outline, with one lit rim round it. This keeps that outline, the picture's place and
// the rim in step with the bar as it moves.
const rimPath = document.querySelector('#rim path');
const lgCanvas = document.getElementById('lg');
const LG_PAD = 24;
const under = {
  live: false, last: '', until: 0, raf: 0, box: null,
  on() { return this.live && !(S.tucked && !S.hover); },
  check() {},
  set(live) {
    this.live = live;
    this.last = '';
    lgGlass.set(live);
    this.kick();
  },
  kick(ms = 900) {
    this.until = Math.max(this.until, performance.now() + ms);
    if (!this.raf) this.raf = requestAnimationFrame(() => this.step());
  },
  step() {
    this.raf = 0;
    this.send();
    if (performance.now() < this.until) this.raf = requestAnimationFrame(() => this.step());
  },
  send() {
    const on = this.on();
    document.documentElement.classList.toggle('under', on);
    if (!on) { this.box = null; return; }
    const b = bar.getBoundingClientRect();
    if (b.width < 4) return;
    const edge = S.settings.edge || 'bottom';
    const notch = S.settings.attach !== 'island';
    const r = parseFloat(getComputedStyle(bar).borderTopLeftRadius) || 15;
    const R = Math.min(r, b.height / 2, b.width / 2);
    // The silhouette, in this window's pixels: the bar (square on the side against the edge)…
    const sq = notch ? edge : '';
    const c = { tl: R, tr: R, br: R, bl: R };
    if (sq === 'bottom') { c.bl = 0; c.br = 0; }
    if (sq === 'left') { c.tl = 0; c.bl = 0; }
    if (sq === 'right') { c.tr = 0; c.br = 0; }
    const L = b.left, Tp = b.top, Rt = b.right, B = b.bottom;
    const f = (n) => n.toFixed(1);
    // One outline round the whole thing, so its rim is one line: along the top, the swell's
    // hills where they rise; at a notch's foot, the fillets flowing into the edge.
    let top = Tp, left = L, right = Rt;
    const edgePts = [];
    if (swellEl.classList.contains('on')) {
      const sr = swellEl.getBoundingClientRect();
      for (const p of (swellPath.getAttribute('d') || '').match(/-?[\d.]+,-?[\d.]+/g) || []) {
        const [x, y] = p.split(',').map(Number);
        const X = sr.left + x, Y = Math.min(Tp, sr.top + y);
        if (X > L + c.tl + 0.5 && X < Rt - c.tr - 0.5) { edgePts.push(`${f(X)},${f(Y)}`); top = Math.min(top, Y); }
      }
    }
    let d = `M${f(L + c.tl)},${f(Tp)}${edgePts.length ? ' L' + edgePts.join(' L') : ''} L${f(Rt - c.tr)},${f(Tp)} A${c.tr} ${c.tr} 0 0 1 ${f(Rt)},${f(Tp + c.tr)}`;
    if (sq === 'bottom') {
      d += ` L${f(Rt)},${f(B - 16)} A16 16 0 0 0 ${f(Rt + 16)},${f(B)} L${f(L - 16)},${f(B)} A16 16 0 0 0 ${f(L)},${f(B - 16)}`;
      left = L - 16; right = Rt + 16;
    } else {
      d += ` L${f(Rt)},${f(B - c.br)} A${c.br} ${c.br} 0 0 1 ${f(Rt - c.br)},${f(B)} L${f(L + c.bl)},${f(B)} A${c.bl} ${c.bl} 0 0 1 ${f(L)},${f(B - c.bl)}`;
    }
    d += ` L${f(L)},${f(Tp + c.tl)} A${c.tl} ${c.tl} 0 0 1 ${f(L + c.tl)},${f(Tp)} Z`;
    rimPath.setAttribute('d', d);
    // The picture's place: the outline's box and a margin for the blur to fade in.
    const box = { x: left - LG_PAD, y: top - LG_PAD, w: right - left + 2 * LG_PAD, h: B - top + 2 * LG_PAD, pad: LG_PAD, r: R, flat: sq || null };
    const local = d.replace(/(-?[\d.]+),(-?[\d.]+)/g, (m, x, y) => `${f(+x - box.x)},${f(+y - box.y)}`);
    const key = `${f(box.x)},${f(box.y)},${f(box.w)},${f(box.h)}|${local}`;
    this.box = box;
    if (key === this.last) return;
    this.last = key;
    Object.assign(lgCanvas.style, { left: `${box.x}px`, top: `${box.y}px`, width: `${box.w}px`, height: `${box.h}px`, clipPath: `path('${local}')` });
  },
};
window.addEventListener('resize', () => under.kick());
bar.addEventListener('transitionend', () => under.kick(300));
setInterval(() => { if (under.live) under.kick(50); }, 1500);
const lgGlass = liveGlass(lgCanvas, () => under.box);
// Liquid glass (Appearance → Background) turns the glass under the bar on and off.
glassLook((live) => under.set(live));
function underKick() { try { under.kick(); } catch { /* not set up yet */ } }
if (MOCK) window.__dock.under = under;

// The cat's eye sniffs now and then, and Cat Finder's eye blinks: one short move each time,
// only while the bar is out (periodic.js).
periodic('.start .nose', 11000, 880, { when: () => !(S.tucked && !S.hover) && !S.calm });
periodic('.finder .fe', 7000, 490, { when: () => !(S.tucked && !S.hover) && !S.calm });
periodic('.tail', 7000, 1960, { when: () => !(S.tucked && !S.hover) && !S.calm });
periodic('.cgpt svg', 7200, 1800, { when: () => !(S.tucked && !S.hover) && !S.calm });
