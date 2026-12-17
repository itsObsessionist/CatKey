// The Cat Island: resting, a little black pill with cat ears that shows what's going on
// (the song playing, a running focus timer, a copy, a drop, or the cat's eyes and the
// time). Rest the pointer on it and it springs open into cards: music, the shelf, what
// you copied and the focus timer. Rust places the window, clips it to the island, reads
// the music and runs the shelf; this page draws it all in the app's accent colour.

import { autoShape } from './shape.js';
import { periodic } from './periodic.js';
import { glassLook, liveGlass } from './glass.js';
import { macHover } from './machover.js';
import { furOf, lum } from './fur.js';
import { sounds, setSoundsEnabled, setSoundParts, setSoundVolume } from './sound.js';

const T = window.__TAURI__;
const MOCK = !T;
const invoke = (cmd, args) => (T ? T.core.invoke(cmd, args) : Promise.resolve(window.__islMock?.(cmd, args) ?? null));
const listen = (ev, fn) => (T ? T.event.listen(ev, fn) : null);
const $ = (s) => document.querySelector(s);
const isl = $('#isl');

const I = {
  music: '<path d="M9 18V5l11-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="17" cy="16" r="3"/>',
  shelf: '<path d="M3 7l2-3h14l2 3M3 7v11a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V7M3 7h18M9 11h6"/>',
  clip: '<rect x="8" y="3" width="8" height="4" rx="1"/><path d="M16 5h2a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h2"/>',
  timer: '<circle cx="12" cy="13" r="8"/><path d="M12 9v4l2.5 2.5M9 2h6"/>',
  gear: '<circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M4.2 4.2l2.1 2.1M17.7 17.7l2.1 2.1M2 12h3M19 12h3M4.2 19.8l2.1-2.1M17.7 6.3l2.1-2.1"/>',
  play: '<path d="M8 5.5v13l10.5-6.5z"/>',
  pause: '<path d="M7 5h3.5v14H7zM13.5 5H17v14h-3.5z"/>',
  next: '<path d="M5 6v12l8.5-6zM14 6v12l8.5-6z"/>',
  prev: '<path d="M19 6v12l-8.5-6zM10 6v12l-8.5-6z"/>',
  x: '<path d="M6 6l12 12M18 6 6 18"/>',
  copy: '<rect x="8" y="8" width="12" height="12" rx="2.5"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/>',
  open: '<path d="M14 4h6v6M20 4l-9 9"/><path d="M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4"/>',
  folder: '<path d="M4 7a2 2 0 0 1 2-2h4l2 2h6a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"/>',
  pin: '<path d="M9 4h6l-1 6 4 3v2H6v-2l4-3z"/><path d="M12 15v6"/>',
  paw: '<ellipse cx="12" cy="16" rx="4.6" ry="3.8"/><circle cx="6.6" cy="10.6" r="2.1"/><circle cx="10" cy="7.2" r="2.1"/><circle cx="14" cy="7.2" r="2.1"/><circle cx="17.4" cy="10.6" r="2.1"/>',
  down: '<path d="M12 4v12M7 11l5 5 5-5M4 20h16"/>',
  rain: '<path d="M7 14.5a4 4 0 0 1-.6-7.96A5.5 5.5 0 0 1 17 7.1a3.7 3.7 0 0 1 .3 7.4z"/><path d="M8.5 18l-1 2.5M12.5 18l-1 2.5M16.5 18l-1 2.5"/>',
  storm: '<path d="M7 14.5a4 4 0 0 1-.6-7.96A5.5 5.5 0 0 1 17 7.1a3.7 3.7 0 0 1 .3 7.4"/><path d="M12.5 12.5 10 17h3.5L11 21.5"/>',
  fire: '<path d="M12 3c.6 3 4.5 5 4.5 9.5a4.5 4.5 0 0 1-9 0c0-2.2 1.1-3.6 2.2-4.6.1 1.8.9 3 2 3.1-.4-3.2-.6-5.6.3-8z"/>',
  wind: '<path d="M3 8.5h10.5a2.75 2.75 0 1 0-2.6-3.6M3 12.5h15a3 3 0 1 1-2.8 4M3 16.5h7"/>',
  waves: '<path d="M2.5 10c1.6-1.8 3.2-1.8 4.75 0s3.15 1.8 4.75 0 3.2-1.8 4.75 0 3.15 1.8 4.75 0M2.5 15.5c1.6-1.8 3.2-1.8 4.75 0s3.15 1.8 4.75 0 3.2-1.8 4.75 0 3.15 1.8 4.75 0"/>',
  night: '<path d="M19.5 14.6A7.6 7.6 0 1 1 9.4 4.5a6.1 6.1 0 0 0 10.1 10.1z"/><path d="M17 3.5v3M15.5 5h3"/>',
  vol: '<path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11"/>',
  sparkle: '<path d="M12 3.5l1.9 5.1 5.1 1.9-5.1 1.9L12 17.5l-1.9-5.1L5 10.5l5.1-1.9z"/><path d="M18.5 15.5l.8 2 2 .8-2 .8-.8 2-.8-2-2-.8 2-.8z"/>',
  camera: '<path d="M4 8.5A2 2 0 0 1 6 6.5h2l1.5-2h5L16 6.5h2a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"/><circle cx="12" cy="12.5" r="3.4"/>',
  pen: '<path d="M4 20l4.2-1 10.4-10.4a2.1 2.1 0 0 0-3-3L5.2 16 4 20z"/><path d="M13.8 7.4l2.8 2.8"/>',
  rec: '<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3.6" fill="currentColor"/>',
  eye: '<path d="M2.5 12s3.5-6.5 9.5-6.5 9.5 6.5 9.5 6.5-3.5 6.5-9.5 6.5S2.5 12 2.5 12z"/><circle cx="12" cy="12" r="3"/>',
  stop: '<rect x="6.5" y="6.5" width="11" height="11" rx="2.5"/>',
  files: '<path d="M14 3.5H7a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8.5z"/><path d="M14 3.5v5h5M12 11.5v6M9 14.5h6"/>',
  send: '<path d="M4.5 12 20 4.5 15.5 20l-3.2-6.3z"/><path d="M12.3 13.7 20 4.5"/>',
  chip: '<rect x="6.5" y="6.5" width="11" height="11" rx="2"/><path d="M9.5 3.5v3M14.5 3.5v3M9.5 17.5v3M14.5 17.5v3M3.5 9.5h3M3.5 14.5h3M17.5 9.5h3M17.5 14.5h3"/><rect x="10" y="10" width="4" height="4" rx=".8"/>',
  globe: '<circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17M12 3.5c3 3 3 14 0 17M12 3.5c-3 3-3 14 0 17"/>',
  sliders: '<path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/>',
  vol: '<path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M15.5 9a4.5 4.5 0 0 1 0 6"/><path d="M18 6.5a8 8 0 0 1 0 11"/>',
  mute: '<path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M16 9.5l5 5M21 9.5l-5 5"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2.5v2M12 19.5v2M4.2 4.2l1.4 1.4M18.4 18.4l1.4 1.4M2.5 12h2M19.5 12h2M4.2 19.8l1.4-1.4M18.4 5.6l1.4-1.4"/>',
  wifi: '<path d="M2.5 9a14 14 0 0 1 19 0"/><path d="M5.5 12.5a9.5 9.5 0 0 1 13 0"/><path d="M8.7 16a5 5 0 0 1 6.6 0"/><path d="M12 19.2h.01"/>',
  bt: '<path d="M7 7.5l10 9-5 4.5V3l5 4.5-10 9"/>',
  moon: '<path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z"/>',
  bell: '<path d="M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15z"/><path d="M10 20.5a2 2 0 0 0 4 0"/>',
  quick: '<rect x="3.5" y="4" width="7" height="7" rx="2"/><rect x="13.5" y="4" width="7" height="7" rx="2"/><rect x="3.5" y="14" width="7" height="7" rx="2"/><path d="M17 14v7M13.5 17.5h7"/>',
  go: '<path d="M5 12h14M13 6l6 6-6 6"/>',
  chev: '<path d="M7 10l5 5 5-5"/>',
  warn: '<path d="M12 4 21 19.5H3z"/><path d="M12 10v4.5M12 17.2v.1"/>',
  mic: '<path d="M12 3a3 3 0 0 1 3 3v6a3 3 0 0 1-6 0V6a3 3 0 0 1 3-3z"/><path d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21"/>',
  screen: '<rect x="3" y="4.5" width="18" height="12" rx="2"/><path d="M9 20h6M12 16.5V20"/>',
  ocr: '<path d="M4 8V5.5A1.5 1.5 0 0 1 5.5 4H8M16 4h2.5A1.5 1.5 0 0 1 20 5.5V8M20 16v2.5a1.5 1.5 0 0 1-1.5 1.5H16M8 20H5.5A1.5 1.5 0 0 1 4 18.5V16"/><path d="M8.5 9h7M12 9v6.5"/>',
  area: '<path d="M4 8V5.5A1.5 1.5 0 0 1 5.5 4H8M16 4h2.5A1.5 1.5 0 0 1 20 5.5V8M20 16v2.5a1.5 1.5 0 0 1-1.5 1.5H16M8 20H5.5A1.5 1.5 0 0 1 4 18.5V16"/><rect x="8.5" y="8.5" width="7" height="7" rx="1" stroke-dasharray="2 2"/>',
  phones: '<path d="M4 15.5v-3.5a8 8 0 0 1 16 0v3.5"/><rect x="3.5" y="14" width="4.5" height="6.5" rx="1.8"/><rect x="16" y="14" width="4.5" height="6.5" rx="1.8"/>',
  spk: '<rect x="6" y="3.5" width="12" height="17" rx="2.5"/><circle cx="12" cy="14.5" r="3"/><circle cx="12" cy="8" r="1.1"/>',
  check: '<path d="M5 12.5l4.5 4.5L19 7.5"/>',
  lock: '<rect x="5.5" y="11" width="13" height="9" rx="2"/><path d="M8.5 11V8a3.5 3.5 0 0 1 7 0v3"/>',
  refresh: '<path d="M19 12a7 7 0 1 1-2.05-4.95"/><path d="M19 4.5v4h-4"/>',
  mouse: '<rect x="7" y="3.5" width="10" height="17" rx="5"/><path d="M12 7v3"/>',
  kb: '<rect x="3" y="6.5" width="18" height="11" rx="2"/><path d="M7 10h.01M10 10h.01M13 10h.01M16 10h.01M8 14h8"/>',
  phone: '<rect x="7" y="3" width="10" height="18" rx="2.5"/><path d="M11 18h2"/>',
  micOff: '<path d="M15 9.5V6a3 3 0 0 0-5.7-1.3M9 9v3a3 3 0 0 0 4.7 2.5M5.5 11a6.5 6.5 0 0 0 10.2 5.3M18.5 11a6.4 6.4 0 0 1-.6 2.7M12 17.5V21M4 4l16 16"/>',
  sound: '<path d="M4 14v-2a8 8 0 0 1 16 0v2"/><path d="M4 14.5A1.5 1.5 0 0 1 5.5 13H7v6H5.5A1.5 1.5 0 0 1 4 17.5zM20 14.5a1.5 1.5 0 0 0-1.5-1.5H17v6h1.5a1.5 1.5 0 0 0 1.5-1.5z"/>',
  soundOff: '<path d="M4 14v-2a8 8 0 0 1 12.7-6.5M19.6 9.5A8 8 0 0 1 20 12v2"/><path d="M4 14.5A1.5 1.5 0 0 1 5.5 13H7v6H5.5A1.5 1.5 0 0 1 4 17.5zM20 14.5a1.5 1.5 0 0 0-1.5-1.5H17v6h1.5a1.5 1.5 0 0 0 1.5-1.5z"/><path d="M4 4l16 16"/>',
};
const FILLED = new Set(['play', 'pause', 'next', 'prev', 'paw']);
const icon = (n) => `<svg class="i${FILLED.has(n) ? ' fill' : ''}" viewBox="0 0 24 24" aria-hidden="true">${I[n]}</svg>`;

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

const S = {
  settings: { on: true, style: 'notch', music: true, ears: true, opensOn: 'last', slim: true },
  open: false, tab: 'music', media: null, items: [], clips: [], timer: null, amb: null, ai: null, vitals: null, hover: false,
  note: null, noteUntil: 0, drag: false, calm: false,
};
try { S.tab = localStorage.getItem('catkey.island.tab') || 'music'; } catch { /* first time */ }

// ------------------------------------------------------------------ the app's colours

function dress() {
  let u = {};
  try { u = JSON.parse(localStorage.getItem('catkey.ui.now') || 'null') || {}; } catch { /* default colours */ }
  const v = u.vars || {};
  for (const k of ['--ac', '--act', '--acs', '--glow']) if (v[k]) document.documentElement.style.setProperty(k, v[k]);
  S.calm = !!u.calm;
  document.documentElement.classList.toggle('calm', S.calm);
  document.documentElement.classList.toggle('m-smooth', (u.motion || 'smooth') === 'smooth');
  // The paws over the island's edge wear the cat's fur and toe beans.
  const f = furOf(u);
  const root = document.documentElement.style;
  root.setProperty('--fur', f.fur);
  root.setProperty('--furline', lum(f.fur) < 0.05 ? 'rgba(255,255,255,.3)' : f.line);
  root.setProperty('--bean', f.bean);
  root.setProperty('--stripes', f.stripes ? '.5' : '0');
  setSoundsEnabled(u.sounds !== false);
  setSoundParts(u.soundParts || {});
  setSoundVolume(u.soundVolume ?? 25);
}
dress();
window.addEventListener('storage', (e) => { if (!e.key || e.key === 'catkey.ui.now') dress(); });
// The app also says so straight away when your cat or its colour changes (a window that's
// hidden can miss the storage event), and a window that comes up checks again.
window.__TAURI__?.event.listen('ck://look', () => dress());
// Liquid glass (Appearance → Background): the screen behind the island, blurred and bent at
// its rim (Windows); smoky glass where that can't be.
const LG_PAD = 24;
const lgBody = document.getElementById('body');
const lg = liveGlass(document.getElementById('lg'), () => {
  const r = lgBody.getBoundingClientRect();
  if (r.width < 4) return null;
  const notch = document.getElementById('isl')?.classList.contains('notch');
  return { x: r.left - LG_PAD, y: r.top - LG_PAD, w: r.width + 2 * LG_PAD, h: r.height + 2 * LG_PAD, pad: LG_PAD,
    r: parseFloat(getComputedStyle(lgBody).borderBottomLeftRadius) || 16, flat: notch ? 'top' : null };
});
glassLook((live) => lg.set(live));

// ------------------------------------------------------------------ open and close

let openTimer = 0;
let closeTimer = 0;
// Typing on the island: see below, where the text boxes ask for the keyboard.
const TEXT = 'input[type="text"], input:not([type]), textarea, [contenteditable]';
const typing = () => !!document.activeElement?.matches?.(TEXT);
let keysOn = false;
function keys(on) {
  if (on === keysOn) return;
  keysOn = on;
  invoke('island_keys', { on }).then(() => { if (on && document.activeElement?.matches?.(TEXT)) document.activeElement.focus(); }).catch(() => {});
}
function setOpen(open, keepTab = false) {
  clearTimeout(openTimer);
  clearTimeout(closeTimer);
  if (S.open === open) return;
  S.open = open;
  if (!open && keysOn) { document.activeElement?.blur?.(); keys(false); }
  if (open && !keepTab && S.settings.opensOn === 'music' && S.settings.music) S.tab = 'music';
  if (open && S.tab === 'music' && !S.settings.music) S.tab = 'shelf';
  // The window keeps its whole shape while the island grows or shrinks, so nothing of it is
  // ever cut off on the way (and no shape has to be worked out on every frame).
  shape.hold(open ? 620 : 520);
  isl.classList.toggle('open', open);
  if (open) { renderCard(); waveLoop(); flick('both'); sounds.islandOpen(); }
  invoke('island_vitals', { open: open && S.tab === 'pc' }).catch(() => {});
  shape.now(1100);
}

// A shortcut opened the island (on a card, if it named one). Pressed again, it closes. Opened
// that way, it closes by itself after a while unless the pointer comes to it.
const TAB_IDS = { music: 'music', amb: 'amb', ambience: 'amb', shelf: 'shelf', clips: 'clips', copies: 'clips', timer: 'timer', ai: 'ai', catgpt: 'ai', pc: 'pc', computer: 'pc', ctl: 'ctl', control: 'ctl', web: 'web' };
function openFromKeys(which) {
  const tab = TAB_IDS[String(which || '').toLowerCase()] || '';
  if (S.open && (!tab || S.tab === tab)) { setOpen(false); return; }
  if (tab) { S.tab = tab; try { localStorage.setItem('catkey.island.tab', tab); } catch { /* fine */ } }
  if (S.open) renderCard(); else setOpen(true, !!tab);
  clearTimeout(closeTimer);
  closeTimer = setTimeout(() => { if (!S.hover && !S.holding && !typing()) setOpen(false); }, 7000);
}

// The ears flick now and then, one at a time, like a cat listening.
function flick(which) {
  const ears = which === 'both' ? ['.ear.l', '.ear.r'] : [which];
  for (const sel of ears) {
    const e = $(sel);
    if (!e || S.calm) continue;
    e.classList.remove('flick'); void e.offsetWidth; e.classList.add('flick');
  }
}
(function idleFlicks() {
  setTimeout(() => { if (!document.hidden) flick(Math.random() < 0.5 ? '.ear.l' : '.ear.r'); idleFlicks(); }, 3500 + Math.random() * 6500);
})();
isl.addEventListener('pointerenter', () => {
  S.hover = true;
  clearTimeout(closeTimer);
  if (!S.open) openTimer = setTimeout(() => setOpen(true), 130);
});
isl.addEventListener('pointerleave', () => {
  S.hover = false;
  clearTimeout(openTimer);
  if (S.open && !S.drag && !S.holding && !typing()) closeTimer = setTimeout(() => setOpen(false), 200);
});

// Typing on the island (Ask about it, the web address, a note). The island normally can't
// take the keyboard (so clicking its buttons never pulls you out of your app), so a text box
// asks for it while it has the cursor, and gives it back after. While you type, the island
// stays open even if the pointer wanders off.
document.addEventListener('pointerdown', (e) => { if (e.target.closest?.(TEXT)) keys(true); }, true);
document.addEventListener('focusin', (e) => { if (e.target.matches?.(TEXT)) keys(true); });
document.addEventListener('focusout', () => setTimeout(() => {
  if (typing()) return;
  keys(false);
  if (S.open && !S.hover && !S.drag && !S.holding) { clearTimeout(closeTimer); closeTimer = setTimeout(() => setOpen(false), 200); }
}, 0));
window.addEventListener('blur', () => { if (keysOn) { keysOn = false; invoke('island_keys', { on: false }).catch(() => {}); } });
document.addEventListener('keydown', (e) => { if (e.key === 'Escape') setOpen(false); });
document.addEventListener('paste', (e) => {
  if (!S.open || S.tab !== 'shelf' || e.target.closest?.('input, textarea, [contenteditable]')) return;
  e.preventDefault();
  invoke('dock_paste').then(() => note('drop', 'On the shelf')).catch(() => {});
});

// The window is clipped to the island (and its ears): clicks anywhere else go through.
// The ears, tail, paws and the notch's shoulders are cut out exactly: their boxes would
// show as dark boxes on some screens.
const shape = autoShape([['#isl .body', 0], ['#isl .ear', 0, 'fine'], ['#isl .sh', 0, 'fine'], ['#isl .tail', 0, 'fine'], ['#isl .paw', 0, 'fine']]);
// How wide the island is drawn: a recording's controls sit beside it and move with it.
(() => {
  let last = 0, at = 0, t = 0;
  const send = () => {
    const w = Math.round($('#body').getBoundingClientRect().width);
    if (w && Math.abs(w - last) > 1) { last = w; at = performance.now(); invoke('island_body', { w }).catch(() => {}); }
  };
  new ResizeObserver(() => {
    clearTimeout(t);
    if (performance.now() - at > 90) send();
    t = setTimeout(send, 100);
  }).observe($('#body'));
})();
// The tail swishes by itself (no change on the page says so): follow it while it does.
$('#isl .tail')?.addEventListener('animationiteration', () => setTimeout(() => shape.now(2400), 4700));
setTimeout(() => shape.now(2400), 4700);

// ------------------------------------------------------------------ resting

const fmt = (s) => { s = Math.max(0, Math.round(s || 0)); return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`; };
const clock = () => new Date().toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' }).replace(/\s?[AP]M$/i, '');
function timerLeft(t = S.timer) {
  if (!t || t.state === 'idle') return 0;
  return t.state === 'running' ? Math.max(0, (t.endsAt - Date.now()) / 1000) : (t.leftMs || 0) / 1000;
}
const eyes = (happy = false) => h('span', { class: `eyes${happy ? ' happy' : (S.vitals?.cpu ?? 0) >= 85 ? ' serious' : ''}` }, h('i'), h('i'));
const eq = (on) => h('span', { class: `eq${on ? '' : ' paused'}` }, h('i', { style: { height: '6px' } }), h('i', { style: { height: '12px' } }), h('i', { style: { height: '9px' } }), h('i', { style: { height: '4px' } }));
function ring(frac) {
  const c = 2 * Math.PI * 6;
  return h('span', { html: `<svg class="ring" viewBox="0 0 16 16"><circle class="tr" cx="8" cy="8" r="6"/><circle class="dn" cx="8" cy="8" r="6" stroke-dasharray="${c}" stroke-dashoffset="${c * (1 - frac)}"/></svg>` });
}

// The resting island is drawn again every second (the clock, a timer): only what really
// changed is put in, so the eyes' blink, the equalizer and the tail never restart (that
// looked like stutter) and the window's shape isn't worked out again for nothing.
function renderRest() {
  const live = { L: $('#r-left'), M: $('#r-mid'), R: $('#r-right') };
  const L = h('span'), M = h('span'), R = h('span');
  let mode = 'idle';
  if (S.vol && Date.now() < S.volUntil) mode = 'vol';
  else if (S.note && Date.now() < S.noteUntil) mode = 'note';
  else if (S.timer && S.timer.state !== 'idle') mode = 'timer';
  else if (S.priv?.length && !(S.settings.music && S.media?.playing)) mode = 'priv';
  else if (S.settings.music && S.media?.playing) mode = 'music';
  else if (ambOn().length) mode = 'amb';
  const purring = ambOn().includes('purr');
  isl.classList.toggle('purring', purring);
  isl.classList.toggle('note', mode === 'note' || mode === 'vol');
  isl.classList.toggle('volhud', mode === 'vol');
  isl.classList.toggle('wide', mode === 'music' || mode === 'timer' || mode === 'amb' || mode === 'priv');
  // The privacy light: a dot at the island's edge whenever something listens, watches or
  // records, whatever the island is showing.
  const kinds = new Set((S.priv || []).map((p) => p.kind));
  isl.classList.toggle('priv-mic', kinds.has('mic'));
  isl.classList.toggle('priv-cam', kinds.has('camera'));
  isl.classList.toggle('priv-screen', kinds.has('screen'));
  if (mode === 'vol') {
    const { level, muted } = S.vol;
    L.append(h('span', { class: `note-ic vol${muted ? ' muted' : ''}`, html: icon(muted || !level ? 'mute' : 'vol') }));
    M.append(h('span', { class: 'vbar' }, h('span', { class: 'vfill', style: { width: `${muted ? 0 : level}%` } })));
    R.textContent = muted ? 'Muted' : `${level}`;
  } else if (mode === 'note') {
    const k = S.note.kind;
    L.append(h('span', { class: `note-ic ${k}`, html: k === 'rec' ? '<span class="rec-dot"></span>' : icon(NOTE_ICON[k] || 'paw') }));
    M.textContent = S.note.text;
    R.append(eyes(k !== 'warn'));
  } else if (mode === 'priv') {
    const p = S.priv[0];
    const what = (k) => (k === 'mic' ? 'Microphone' : k === 'camera' ? 'Camera' : 'Screen');
    L.append(...[...kinds].map((k) => h('span', { class: `pv-dot ${k}`, title: what(k) })));
    const apps = [...new Set(S.priv.map((x) => x.app))];
    M.textContent = `${[...kinds].map(what).join(' + ')} · ${apps.slice(0, 2).join(', ')}${apps.length > 2 ? ` +${apps.length - 2}` : ''}`;
    const sec = Math.max(0, Math.floor((Date.now() - p.since) / 1000));
    R.textContent = sec >= 3600 ? `${Math.floor(sec / 3600)}:${String(Math.floor(sec / 60) % 60).padStart(2, '0')}:${String(sec % 60).padStart(2, '0')}` : `${Math.floor(sec / 60)}:${String(sec % 60).padStart(2, '0')}`;
  } else if (mode === 'timer') {
    const t = S.timer;
    L.append(ring(t.totalMs ? 1 - (timerLeft() * 1000) / t.totalMs : 0));
    M.textContent = t.label || (t.state === 'paused' ? 'Paused' : 'Focus');
    R.textContent = fmt(timerLeft());
  } else if (mode === 'music') {
    L.append(h('span', { class: 'art-s', style: S.media.art ? { backgroundImage: `url("${S.media.art}")` } : {} }));
    M.textContent = S.media.title;
    R.append(eq(true));
  } else if (mode === 'amb') {
    const on = ambOn();
    L.append(eyes(purring));
    M.textContent = on.map((id) => (id === 'purr' ? 'Purring' : AMB_NAMES[id])).join(' · ');
    const lead = on.find((id) => id !== 'purr') || 'paw';
    R.append(h('span', { class: 'amb-now', html: icon(lead === 'paw' ? 'paw' : AMB_ICON[lead]) }));
  } else {
    L.append(eyes());
    R.textContent = clock();
  }
  const color = mode === 'idle' ? 'var(--mu)' : '';
  if (live.R.style.color !== color) live.R.style.color = color;
  for (const [k, next] of [['L', L], ['M', M], ['R', R]]) {
    if (live[k].innerHTML !== next.innerHTML) live[k].replaceChildren(...next.childNodes);
  }
}

const NOTE_ICON = { drop: 'down', copy: 'clip', shot: 'camera', warn: 'warn', mic: 'mic', paw: 'paw', bell: 'bell' };
// How wide the note's words are, so the island grows just enough to say them.
const measure = (() => { const c = document.createElement('canvas').getContext('2d'); return (t) => { c.font = '550 12.5px Geist, "Segoe UI", sans-serif'; return c.measureText(t).width; }; })();

/** Cat Key says something: the island grows down and out to say it, then goes back. */
function note(kind, text, ms) {
  text = String(text || '').trim();
  if (!text) return;
  const long = text.length > 46;
  ms = ms || Math.min(8000, 2400 + text.length * 45);
  S.note = { kind, text };
  S.noteUntil = Date.now() + ms;
  const w = long ? 470 : Math.max(250, Math.min(470, Math.ceil(measure(text)) + 116));
  isl.style.setProperty('--nw', `${w}px`);
  isl.classList.toggle('note2', long);
  isl.classList.remove('twitch', 'ping'); void isl.offsetWidth; isl.classList.add('twitch', 'ping');
  sounds.islandNote();
  shape.hold(560);
  renderRest();
  clearTimeout(note.t);
  note.t = setTimeout(() => { shape.hold(520); isl.classList.remove('note2', 'ping'); renderRest(); shape.now(900); }, ms + 30);
  shape.now(1200);
}

// ------------------------------------------------------------------ open: the cards

// Your cat's face, in its own fur, for the profile button.
const CAT_FACE = '<svg viewBox="0 0 32 32" aria-hidden="true"><path class="f" d="M6.5 13.5 5 4.5l7 4.2a12 12 0 0 1 8 0l7-4.2-1.5 9A11 11 0 1 1 6.5 13.5z"/><path class="in" d="M7.4 7.6l3.2 2M24.6 7.6l-3.2 2"/><ellipse class="e" cx="12" cy="17.5" rx="1.7" ry="2.2"/><ellipse class="e" cx="20" cy="17.5" rx="1.7" ry="2.2"/><path class="n" d="M14.6 21.4h2.8L16 23z"/></svg>';
const TABS = [['ai', 'CatGPT', 'sparkle'], ['music', 'Music', 'music'], ['ctl', 'Control centre', 'sliders'], ['bell', 'Notifications', 'bell'], ['web', 'The web', 'globe'], ['amb', 'Ambience', 'rain'], ['shelf', 'Shelf', 'shelf'], ['clips', 'What you copied', 'clip'], ['timer', 'Focus timer', 'timer'], ['pc', 'How hard your computer works', 'chip']];
function renderCard() {
  const tabs = $('#tabs');
  tabs.textContent = '';
  for (const [id, label, ic] of TABS) {
    if (id === 'music' && !S.settings.music) continue;
    const n = id === 'shelf' ? S.items.length : id === 'bell' ? noticeUnseen() : 0;
    if (id === 'pc' && S.settings.vitals === false) continue;
    if (id === 'bell' && S.settings.notices === false) continue;
    const ai = id === 'ai';
    tabs.append(h('button', { class: `tab${ai ? ' ai' : ''}`, type: 'button', role: 'tab', 'aria-selected': String(S.tab === id), title: label, 'aria-label': label, html: icon(ic) + (ai ? '<span class="ai-name">CatGPT</span>' : ''),
      onclick: () => { S.tab = id; try { localStorage.setItem('catkey.island.tab', id); } catch { /* fine */ } sounds.islandTab(); invoke('island_vitals', { open: id === 'pc' }).catch(() => {}); renderCard(); } },
      n ? h('span', { class: 'badge', text: n > 9 ? '9+' : String(n) }) : null));
  }
  tabs.append(h('span', { class: 'sp' }), h('button', { class: 'tab', type: 'button', title: 'Island settings in Cat Key', 'aria-label': 'Island settings', html: icon('gear'), onclick: () => invoke('island_open_settings') }),
    h('button', { class: 'me', type: 'button', title: 'Your profile in Cat Key', 'aria-label': 'Your profile in Cat Key', html: CAT_FACE, onclick: () => { setOpen(false); invoke('island_open_profile').catch(() => {}); } }));
  const pane = $('#pane');
  pane.textContent = '';
  isl.classList.toggle('tall', false);
  isl.classList.toggle('ai-on', S.tab === 'ai');
  isl.classList.toggle('ctl-on', S.tab === 'ctl');
  isl.classList.toggle('bell-on', S.tab === 'bell');
  if (S.tab === 'bell') noticeSeen();
  if (S.tab !== 'ctl') S.ctlList = null;
  pane.append(S.tab === 'shelf' ? shelfPane() : S.tab === 'clips' ? clipsPane() : S.tab === 'timer' ? timerPane() : S.tab === 'amb' ? ambPane()
    : S.tab === 'ai' ? aiPane() : S.tab === 'pc' ? pcPane() : S.tab === 'ctl' ? ctlPane() : S.tab === 'bell' ? noticesPane() : S.tab === 'web' ? webPane() : musicPane());
}

// ---- control centre: volume, brightness, Wi-Fi, Bluetooth, and Windows' own switches
async function ctlLoad() {
  const st = await invoke('control_state').catch(() => null);
  if (st) { S.ctl = st; if (S.open && S.tab === 'ctl') paintCtl(); }
}
let ctlBusy = 0;
function ctlSet(what, value) {
  clearTimeout(ctlBusy);
  const slow = what === 'volume' || what === 'brightness' || what === 'mic';
  ctlBusy = setTimeout(async () => { const st = await invoke('control_set', { what, value }).catch(() => null); if (st) { S.ctl = st; paintCtl(); } }, slow ? 60 : 0);
}

// The control centre: two tall sliders (brightness, or the microphone where the screen
// has no brightness to set, and the volume), then tiles. Wi-Fi, Bluetooth and the
// microphone switch on and off with a tap; their arrow (and the Sound tile) opens a list:
// where the sound plays, which microphone listens, networks to join, Bluetooth devices.
const isMac = () => isl.classList.contains('mac') || /Mac/.test(navigator.platform);
function vSlider(k) {
  const fill = h('span', { class: 'vs-fill' });
  const val = h('span', { class: 'vs-v', text: '…' });
  const ic = h('button', { class: 'vs-ic', type: 'button', 'aria-label': k === 'volume' ? 'Mute' : k === 'mic' ? 'Mute the microphone' : 'Display settings',
    onclick: (e) => { e.stopPropagation(); if (k === 'volume') ctlSet('mute', !S.ctl?.muted); else if (k === 'mic') ctlSet('micmute', !S.ctl?.micMuted); else invoke('control_open', { what: 'display' }).catch(() => {}); } });
  const el = h('div', { class: 'vs', 'data-k': k, role: 'slider', tabindex: '0', 'aria-label': k === 'volume' ? 'Volume' : k === 'mic' ? 'Microphone' : 'Brightness' }, fill, val, ic);
  const put = (v) => {
    v = Math.max(0, Math.min(100, Math.round(v)));
    el.style.setProperty('--v', `${v}%`);
    val.textContent = `${v}%`;
    el.setAttribute('aria-valuenow', String(v));
    if (S.ctl) S.ctl = { ...S.ctl, [k]: v, ...(k === 'volume' && v > 0 ? { muted: false } : {}) };
    ctlSet(k, v);
  };
  const at = (e) => { const r = el.getBoundingClientRect(); return ((r.bottom - e.clientY) / r.height) * 100; };
  el.addEventListener('pointerdown', (e) => {
    if (e.button !== 0 || e.target.closest('.vs-ic')) return;
    el.setPointerCapture(e.pointerId); el.classList.add('drag'); put(at(e));
  });
  el.addEventListener('pointermove', (e) => { if (el.classList.contains('drag')) put(at(e)); });
  const end = () => el.classList.remove('drag');
  el.addEventListener('pointerup', end); el.addEventListener('pointercancel', end);
  el.addEventListener('wheel', (e) => { e.preventDefault(); put((S.ctl?.[k] ?? 50) + (e.deltaY < 0 ? 4 : -4)); }, { passive: false });
  el.addEventListener('keydown', (e) => { if (e.key === 'ArrowUp' || e.key === 'ArrowRight') put((S.ctl?.[k] ?? 50) + 5); if (e.key === 'ArrowDown' || e.key === 'ArrowLeft') put((S.ctl?.[k] ?? 50) - 5); });
  return el;
}
function ctlTile(k, ic, label, tap, more) {
  return h('div', { class: 'cc-t', 'data-k': k },
    h('button', { class: 'cc-main', type: 'button', onclick: tap, oncontextmenu: (e) => { e.preventDefault(); invoke('control_open', { what: k }).catch(() => {}); } },
      h('span', { class: 'cc-ti', html: icon(ic) }), h('span', { class: 'cc-tx' }, h('b', { text: label }), h('span', { class: 'cc-st', text: '' }))),
    more ? h('button', { class: 'cc-more', type: 'button', 'aria-label': `${label}: more`, html: icon('chev'), onclick: more }) : null);
}
function ctlPane() {
  ctlLoad();
  if (S.ctlList) return ctlListPane();
  const left = h('div', { class: 'cc-sl2' }, vSlider('brightness'), vSlider('volume'));
  const grid = h('div', { class: 'cc-grid2' },
    ctlTile('wifi', 'wifi', 'Wi-Fi', () => (S.ctl?.wifi == null ? invoke('control_open', { what: 'wifi' }) : ctlSet('wifi', !S.ctl.wifi)), () => ctlList('wifi')),
    ctlTile('bluetooth', 'bt', 'Bluetooth', () => (S.ctl?.bluetooth == null ? invoke('control_open', { what: 'bluetooth' }) : ctlSet('bluetooth', !S.ctl.bluetooth)), isMac() ? null : () => ctlList('bt')),
    ctlTile('sound', 'phones', 'Sound', () => ctlList('out'), () => ctlList('out')),
    ctlTile('mic', 'mic', 'Microphone', () => ctlSet('micmute', !S.ctl?.micMuted), () => ctlList('in')),
    ctlTile('night', 'moon', isMac() ? 'Night Shift' : 'Night light', () => invoke('control_open', { what: 'night' })),
    ctlTile('focus', 'bell', 'Focus', () => invoke('control_open', { what: 'focus' })));
  const el = h('div', { class: 'ccp ccp2' }, left, grid);
  requestAnimationFrame(paintCtl);
  return el;
}
function paintCtl() {
  const p = $('.ccp2');
  if (!p) return;
  const c = S.ctl || {};
  // No brightness to set on this screen: the microphone's level in its place.
  const bs = p.querySelector('.vs[data-k="brightness"], .vs[data-k="mic"]');
  if (bs) {
    const want = S.ctl && c.brightness == null ? 'mic' : 'brightness';
    if (bs.dataset.k !== want) bs.replaceWith(vSlider(want));
  }
  for (const el of p.querySelectorAll('.vs')) {
    const k = el.dataset.k;
    const v = c[k];
    if (!el.classList.contains('drag') && v != null) { el.style.setProperty('--v', `${v}%`); el.setAttribute('aria-valuenow', String(v)); }
    const off = (k === 'volume' && c.muted) || (k === 'mic' && c.micMuted);
    el.classList.toggle('off', !!off);
    el.querySelector('.vs-v').textContent = v == null ? '…' : off ? 'Off' : `${v}%`;
    el.querySelector('.vs-ic').innerHTML = icon(k === 'volume' ? (off ? 'mute' : 'vol') : k === 'mic' ? (off ? 'micOff' : 'mic') : 'sun');
  }
  const st = {
    wifi: c.wifi == null ? 'Settings' : !c.wifi ? 'Off' : c.wifiName || 'On',
    bluetooth: c.bluetooth == null ? 'Settings' : c.bluetooth ? 'On' : 'Off',
    sound: c.muted ? 'Muted' : c.output || 'Choose where it plays',
    mic: c.micMuted ? 'Muted' : c.input || (c.mic == null ? 'None' : 'On'),
    night: 'Settings', focus: 'Settings',
  };
  for (const t of p.querySelectorAll('.cc-t')) {
    const k = t.dataset.k;
    const on = k === 'wifi' ? c.wifi === true : k === 'bluetooth' ? c.bluetooth === true : k === 'mic' ? c.mic != null && !c.micMuted : k === 'sound' ? !c.muted && c.volume != null : false;
    t.classList.toggle('on', on);
    t.querySelector('.cc-st').textContent = st[k] || '';
    if (k === 'mic') t.querySelector('.cc-ti').innerHTML = icon(c.micMuted ? 'micOff' : 'mic');
    if (k === 'sound') t.querySelector('.cc-ti').innerHTML = icon(/speak|realtek|display|hdmi|monitor|nvidia|ultragear|digital|tv|built-in/i.test(c.output || '') && !/head|phone|buds|airpods/i.test(c.output || '') ? 'spk' : 'phones');
  }
}

// ---- notifications: what your apps told you, newest first (from the system's own list)
const NK = { cleared: 'catkey.notices.cleared', after: 'catkey.notices.after', seen: 'catkey.notices.seen' };
const nGet = (k, d) => { try { return JSON.parse(localStorage.getItem(k) || 'null') ?? d; } catch { return d; } };
const nPut = (k, v) => { try { localStorage.setItem(k, JSON.stringify(v)); } catch { /* fine */ } };
function noticesShown() {
  const gone = new Set(nGet(NK.cleared, []));
  const after = nGet(NK.after, 0);
  return (S.notices?.items || []).filter((n) => n.at > after && !gone.has(n.id));
}
const noticeUnseen = () => { const seen = nGet(NK.seen, 0); return noticesShown().filter((n) => n.at > seen).length; };
function noticeSeen() { const top = Math.max(0, ...noticesShown().map((n) => n.at)); if (top > nGet(NK.seen, 0)) nPut(NK.seen, top); }
async function noticesLoad() {
  const got = await invoke('notices_list').catch(() => null);
  if (!got) return;
  S.notices = got;
  if (S.open && S.tab === 'bell') { renderCard(); }
}
const agoShort = (ms) => { const s = Math.max(0, (Date.now() - ms) / 1000); return s < 60 ? 'now' : s < 3600 ? `${Math.floor(s / 60)}m` : s < 86400 ? `${Math.floor(s / 3600)}h` : `${Math.floor(s / 86400)}d`; };
function noticeIcon(n) {
  const box = h('span', { class: 'nt-ic', text: (n.app || '?').slice(0, 1).toUpperCase() });
  const win = !isMac();
  const path = win ? (/^[a-z]:\\.*\.exe$/i.test(n.open) ? n.open : n.open ? `shell:AppsFolder\\${n.open}` : '') : '';
  if (!path) return box;
  const key = `n:${path.toLowerCase()}`;
  const known = S.nIcons?.get(key);
  const put = (url) => { box.textContent = ''; box.classList.add('img'); box.append(h('img', { src: url, alt: '' })); };
  if (known) put(known);
  else if (known === undefined) {
    S.nIcons = S.nIcons || new Map();
    S.nIcons.set(key, null);
    invoke('appdock_icon', { path, window: null }).then((url) => { if (url) { S.nIcons.set(key, url); for (const b of document.querySelectorAll(`.nt-ic[data-k="${CSS.escape(key)}"]`)) { b.textContent = ''; b.classList.add('img'); b.append(h('img', { src: url, alt: '' })); } } }).catch(() => {});
  }
  box.dataset.k = key;
  return box;
}
function noticesPane() {
  if (!S.notices) noticesLoad();
  const list = noticesShown();
  const wrap = h('div', { class: 'ntp' });
  const rows = h('div', { class: 'nt-rows' });
  if (!S.notices) rows.append(h('div', { class: 'nt-empty', text: 'One moment…' }));
  else if (!list.length) {
    rows.append(h('div', { class: 'nt-empty' }, h('span', { class: 'nt-big', html: icon('bell') }),
      h('b', { text: S.notices.problem ? 'Notifications' : 'All caught up' }),
      h('span', { text: S.notices.problem || 'New ones pop up on the island as they come.' }),
      S.notices.fix ? h('button', { class: 'cl-done', type: 'button', text: 'Open the setting', onclick: () => invoke('notices_system', { fix: S.notices.fix }).catch(() => {}) }) : null));
  }
  // The same app's notifications go together: the newest shows, with how many more.
  const groups = [];
  for (const n of list) {
    const g = groups.find((x) => x.app === n.app && x.items.length < 99);
    if (g) g.items.push(n); else groups.push({ app: n.app, items: [n] });
  }
  for (const g of groups) {
    const n = g.items[0];
    const open = S.nOpen === g.app;
    const shown = open ? g.items : [n];
    for (const [i, m] of shown.entries()) {
      rows.append(h('div', { class: `nt${i ? ' sub' : ''}`, role: 'button', tabindex: '0', title: `${m.app}: open it`,
        onclick: () => invoke('notices_open', { open: m.open }).then(() => setOpen(false)).catch((e) => note('warn', String(e).slice(0, 60))) },
        i ? h('span', { class: 'nt-ic ghost' }) : noticeIcon(m),
        h('span', { class: 'nt-tx' },
          h('b', { text: m.title || m.app }),
          h('span', { text: [m.title ? m.app : '', m.body].filter(Boolean).join(' · ') })),
        h('span', { class: 'nt-r' },
          h('span', { class: 'nt-t', text: agoShort(m.at) }),
          !i && g.items.length > 1 ? h('button', { class: 'nt-more', type: 'button', title: open ? 'Show fewer' : `${g.items.length - 1} more from ${g.app}`, text: open ? 'less' : `+${g.items.length - 1}`,
            onclick: (e) => { e.stopPropagation(); S.nOpen = open ? null : g.app; renderCard(); } }) : null),
        h('button', { class: 'nt-x', type: 'button', 'aria-label': 'Clear it', title: 'Clear it', html: icon('x'),
          onclick: (e) => { e.stopPropagation(); const c = new Set(nGet(NK.cleared, [])); c.add(m.id); nPut(NK.cleared, [...c].slice(-400)); renderCard(); } })));
    }
  }
  wrap.append(rows, h('div', { class: 'nt-foot' },
    h('span', { text: list.length ? `${list.length} notification${list.length === 1 ? '' : 's'}` : '' }),
    h('span', { class: 'sp' }),
    h('button', { class: 'cl-link', type: 'button', text: isMac() ? 'Notification settings' : 'Windows’ list', title: isMac() ? 'macOS’s notification settings' : 'Windows’ own notification centre', onclick: () => invoke('notices_system', {}).catch(() => {}) }),
    list.length ? h('button', { class: 'cl-done', type: 'button', text: 'Clear all', onclick: () => { nPut(NK.after, Math.max(...list.map((x) => x.at))); nPut(NK.cleared, []); sounds.islandTab(); renderCard(); } }) : null));
  return wrap;
}

// ---- the lists behind the tiles
const LIST_TITLE = { out: 'Play sound on', in: 'Listen with', wifi: 'Wi-Fi', bt: 'Bluetooth devices' };
function ctlList(which) {
  S.ctlList = which;
  S.ctlRows = null;
  S.ctlNote = '';
  sounds.islandTab();
  renderCard();
  ctlFill(which === 'wifi');
}
async function ctlFill(scan) {
  const which = S.ctlList;
  if (!which) return;
  if (which === 'out' || which === 'in') S.ctlRows = await invoke('control_audio', { input: which === 'in' }).catch(() => []);
  else if (which === 'bt') S.ctlRows = await invoke('control_bt_list').catch(() => []);
  else {
    const w = await invoke('control_wifi_list', { scan: !!scan }).catch(() => null);
    S.ctlRows = w?.nets || [];
    S.ctlNote = w?.problem || '';
    // A fresh scan takes a moment: look again once it's done.
    if (scan) setTimeout(() => { if (S.ctlList === 'wifi' && S.open && S.tab === 'ctl') ctlFill(false); }, 3500);
  }
  if (S.ctlList === which && S.open && S.tab === 'ctl') renderCard();
}
const bars = (sig) => `<svg class="i sig" viewBox="0 0 24 24" aria-hidden="true">${[[5, 17, 2], [10, 13, 6], [15, 9, 10], [20, 5, 14]].map(([x, y, hgt], i) => `<rect x="${x - 1.5}" y="${y}" width="3" height="${hgt}" rx="1" class="${sig >= (i + 1) * 22 ? 'b on' : 'b'}"/>`).join('')}</svg>`;
function ctlListPane() {
  const which = S.ctlList;
  const rows = S.ctlRows;
  const done = () => { S.ctlList = null; sounds.islandTab(); renderCard(); };
  const head = h('div', { class: 'cl-head' },
    h('b', { text: LIST_TITLE[which] }),
    which === 'wifi' ? h('button', { class: 'cl-btn', type: 'button', 'aria-label': 'Look again', title: 'Look for networks again', html: icon('refresh'), onclick: () => { S.ctlRows = null; renderCard(); ctlFill(true); } }) : null,
    h('span', { class: 'sp' }),
    h('button', { class: 'cl-link', type: 'button', text: 'Settings', onclick: () => invoke('control_open', { what: which === 'out' ? 'sound' : which === 'in' ? 'mic' : which === 'bt' ? 'bluetooth' : 'wifi' }).catch(() => {}) }),
    h('button', { class: 'cl-done', type: 'button', text: 'Done', onclick: done }));
  const list = h('div', { class: 'cl-rows' });
  if (!rows) list.append(h('div', { class: 'cl-empty', text: which === 'wifi' ? 'Looking for networks…' : 'One moment…' }));
  else if (!rows.length && !S.ctlNote) list.append(h('div', { class: 'cl-empty', text: which === 'bt' ? 'No Bluetooth devices paired yet.' : which === 'wifi' ? 'No networks nearby.' : 'Nothing here.' }));
  const row = (on, ic, name, sub, right, fn, title) => h('button', { class: `cl-row${on ? ' on' : ''}`, type: 'button', title: title || name, onclick: fn },
    h('span', { class: 'cl-ck', html: on ? icon('check') : '' }),
    h('span', { class: 'cl-ic', html: ic }),
    h('span', { class: 'cl-tx' }, h('b', { text: name }), sub ? h('span', { text: sub }) : null),
    right ? h('span', { class: 'cl-r', html: right }) : null);
  for (const d of rows || []) {
    if (which === 'out' || which === 'in') {
      const ic = which === 'in' ? icon('mic') : /speak|realtek|display|hdmi|monitor|nvidia|ultragear|digital|tv|built-in/i.test(`${d.name} ${d.sub}`) && !/head|phone|buds|airpods/i.test(`${d.name} ${d.sub}`) ? icon('spk') : icon('phones');
      list.append(row(d.on, ic, d.name, d.sub, '', async () => {
        if (d.on) return;
        const got = await invoke('control_audio_use', { id: d.id, input: which === 'in' }).catch((e) => { note('warn', String(e).slice(0, 60)); return null; });
        if (got) { S.ctlRows = got; renderCard(); ctlLoad(); }
      }));
    } else if (which === 'wifi') {
      const sub = d.connected ? 'Connected' : d.known ? 'Saved' : d.secure ? 'Secured' : 'Open';
      list.append(row(d.connected, bars(d.signal), d.ssid, sub, d.secure ? icon('lock') : '', async () => {
        if (d.connected || isMac()) return;
        const joined = await invoke('control_wifi_join', { ssid: d.ssid, join: true }).catch((e) => { note('warn', String(e).slice(0, 60)); return null; });
        if (joined === false) note('paw', 'Windows asks for the password in its own list');
        else if (joined) { note('paw', `Joining ${d.ssid}…`); setTimeout(() => { ctlFill(false); ctlLoad(); }, 2500); }
      }, d.connected ? `${d.ssid} (connected)` : d.known ? `Join ${d.ssid}` : `Join ${d.ssid}: Windows asks for its password`));
    } else {
      const ic = icon(d.kind === 'audio' ? 'phones' : d.kind === 'mouse' ? 'mouse' : d.kind === 'keyboard' ? 'kb' : d.kind === 'phone' ? 'phone' : 'bt');
      list.append(row(d.connected, ic, d.name, d.connected ? 'Connected' : 'Paired', '', () => invoke('control_open', { what: 'bluetooth' }).catch(() => {}), `${d.name}: connect or disconnect in Bluetooth settings`));
    }
  }
  const foot = S.ctlNote ? h('div', { class: 'cl-note' }, h('span', { text: S.ctlNote }),
    !isMac() && which === 'wifi' ? h('button', { class: 'cl-link', type: 'button', text: 'Windows’ list', onclick: () => invoke('control_open', { what: 'networks' }).catch(() => {}) }) : null) : null;
  return h('div', { class: 'ccp cl' }, head, list, foot);
}

// ---- the web: a small browser that drops down from the island, like a phone
const WEB_SITES = [['Google', 'https://www.google.com'], ['YouTube', 'https://m.youtube.com'], ['Wikipedia', 'https://en.m.wikipedia.org'], ['Maps', 'https://www.google.com/maps'], ['Translate', 'https://translate.google.com'], ['Weather', 'https://www.google.com/search?q=weather']];
function webRecent() { try { return JSON.parse(localStorage.getItem('catkey.island.web') || '[]'); } catch { return []; } }
// Where the web opens: "mini", the little phone-shaped browser under the island, or
// "system", your own default browser (Safari, Chrome, Dia, Edge…).
const webIn = () => { try { return localStorage.getItem('catkey.island.webIn') === 'system' ? 'system' : 'mini'; } catch { return 'mini'; } };
// A web address as typed, or else a search for the words.
function webUrl(t) {
  if (/^[a-z][a-z0-9+.-]*:\/\//i.test(t)) return t;
  if (!/\s/.test(t) && /^[^\s/]+\.[a-z]{2,}(?:[/:?#].*)?$/i.test(t)) return `https://${t}`;
  return `https://www.google.com/search?q=${encodeURIComponent(t)}`;
}
function webOpen(text) {
  const t = (text || '').trim();
  if (t) { const r = [t, ...webRecent().filter((x) => x !== t)].slice(0, 5); try { localStorage.setItem('catkey.island.web', JSON.stringify(r)); } catch { /* fine */ } }
  sounds.islandTab();
  if (webIn() === 'system') {
    if (t) invoke('open_link', { url: webUrl(t) }).catch((e) => note('warn', String(e).slice(0, 60)));
  } else invoke('islandweb_open', { url: t || null }).catch(() => {});
  setOpen(false);
}
function webPane() {
  const q = h('input', { class: 'web-q', type: 'text', placeholder: 'Search, or type a web address', spellcheck: 'false',
    onkeydown: (e) => { e.stopPropagation(); if (e.key === 'Enter') webOpen(q.value); } });
  const recent = webRecent();
  return h('div', { class: 'webp' },
    h('div', { class: 'web-row' }, h('span', { class: 'web-gl', html: icon('globe') }), q, h('button', { class: 'web-go', type: 'button', 'aria-label': 'Open', html: icon('go'), onclick: () => webOpen(q.value) })),
    h('div', { class: 'web-sites' }, ...WEB_SITES.map(([n, u]) => h('button', { class: 'web-site', type: 'button', text: n, onclick: () => webOpen(u) }))),
    recent.length ? h('div', { class: 'web-recent' }, h('span', { class: 'web-l', text: 'Lately' }), ...recent.map((r) => h('button', { class: 'web-r', type: 'button', text: r, onclick: () => webOpen(r) }))) : null,
    h('div', { class: 'web-foot' },
      h('div', { class: 'web-in', role: 'group', 'aria-label': 'Open in' },
        ...[['mini', 'Mini browser', 'Like a phone, under the island'], ['system', 'System browser', 'Your own default browser']].map(([v, t, title]) =>
          h('button', { type: 'button', title, 'aria-pressed': String(webIn() === v), text: t, onclick: () => { try { localStorage.setItem('catkey.island.webIn', v); } catch { /* fine */ } renderCard(); } }))),
      webIn() === 'mini' ? h('button', { class: 'ai-link', type: 'button', text: 'Where I was', onclick: () => webOpen('') }) : h('span', { text: 'Opens in your default browser.' })));
}

// ---- CatGPT: show Claude or ChatGPT what's on your screen, from the island
const AI_NAMES = { claude: 'Claude', chatgpt: 'ChatGPT', gemini: 'Gemini' };
async function aiLoad() {
  const info = await invoke('catgpt_info').catch(() => null);
  if (info) { S.ai = info; if (S.open && S.tab === 'ai' && !S.peek) renderCard(); }
}
async function aiDo(what) {
  if (what === 'files') {
    const got = await invoke('catgpt_pick_files').catch((e) => { note('paw', String(e)); return null; });
    if (got?.length) note('paw', `${got.length} file${got.length === 1 ? '' : 's'} in the basket`);
    return aiLoad();
  }
  // "Area": a screenshot or a recording of just the part of the screen you drag around.
  const area = aiArea();
  if (what === 'shot' && area) what = 'shot-area';
  if (what === 'record' && area && !S.ai?.recording) what = 'record-area';
  if (what === 'draw' && area) what = 'draw-area';
  if (what === 'shot' || what === 'draw' || what === 'ocr' || what.endsWith('-area')) setOpen(false);
  await new Promise((r) => setTimeout(r, what === 'record' ? 0 : 260));
  try {
    await invoke('island_catgpt', { what });
    if (what === 'record-area') { aiLoad(); return; }
    if (what === 'record') { S.ai = { ...(S.ai || {}), recording: !S.ai?.recording }; renderCard(); }
  } catch (e) { note('paw', String(e).slice(0, 60)); }
  aiLoad();
}
/** "Area" is on: screenshots and recordings take only the part of the screen you drag around
 *  (shared with the CatGPT app and the CatGPT page). */
const aiArea = () => { try { return localStorage.getItem('catkey.catgpt.area') === '1'; } catch { return false; } };
const aiAreaSet = (on) => { try { localStorage.setItem('catkey.catgpt.area', on ? '1' : '0'); } catch { /* fine */ } };
// CatGPT's settings, shared with the CatGPT page: the default AI, and whether each one opens
// as its app or its website.
function cgPrefs() {
  const d = { app: 'claude', now: false, video: false, use: { claude: true, chatgpt: true, gemini: true }, open: { claude: 'app', chatgpt: 'app' } };
  try { const p = { ...d, ...JSON.parse(localStorage.getItem('catkey.catgpt') || '{}') }; p.open = { ...d.open, ...(p.open || {}) }; return p; } catch { return d; }
}
const webFor = (p, app) => app === 'gemini' || p.open?.[app] === 'web';
const AI_GET = { claude: 'https://claude.ai/download', chatgpt: 'https://openai.com/chatgpt/download/' };
const AI_WEB = { claude: 'claude.ai', chatgpt: 'chatgpt.com', gemini: 'gemini.google.com' };
/** The AI can be reached: its app is on this computer, or it's set to open on the web. */
function aiReady(info, p, app) {
  if (webFor(p, app)) return true;
  const a = (info?.apps || []).find((x) => x.id === app);
  return !info?.apps?.length || !!a?.installed;
}
async function aiSend(app, text, dest = 'new') {
  const p = cgPrefs();
  S.aiMenu = false;
  // Its app isn't here (and it isn't set to the web): say so, with the ways to connect it.
  if (!aiReady(S.ai, p, app)) { S.aiConnect = { app, text, dest, why: 'missing' }; renderCard(); return; }
  try {
    // Only what you picked goes (nothing picked: a screenshot of the screen as it is).
    const ids = [...aiPicked(S.ai || { items: [] })];
    await invoke('catgpt_send', { req: { app, dest, ids, exact: true, text, now: !!p.now, video: !!p.video, web: webFor(p, app) } });
    aiPut(AIK.pick, new Set());
    note('paw', `Sent to ${AI_NAMES[app] || app}${dest === 'new' ? ': a new chat' : ''}${p.now ? '' : ', waiting for you'}`);
    setOpen(false);
  } catch (e) {
    const msg = String(e);
    // It didn't come up, or no message box answered: most often it isn't signed in.
    if (/didn.t (come to the front|open)|nothing was pasted|sign/i.test(msg)) { S.aiConnect = { app, text, dest, why: 'signin', msg }; renderCard(); }
    else note('warn', msg.slice(0, 80));
  }
}
// The AIs you can send to: every one you haven't switched off. The ones that aren't set up
// yet (no app, not on the web) are offered too, and ask to be connected when you pick them.
function aiChoices(info, p) {
  const known = info.apps?.length ? info.apps : [{ id: 'claude', name: 'Claude', installed: true }, { id: 'chatgpt', name: 'ChatGPT', installed: true }, { id: 'gemini', name: 'Gemini', installed: true }];
  return known.filter((a) => p.use?.[a.id] !== false);
}
/** "Connect it": its app isn't on this computer, or it didn't answer (not signed in). */
function aiConnectBox(info, p) {
  const c = S.aiConnect;
  const name = AI_NAMES[c.app] || c.app;
  const close = () => { S.aiConnect = null; renderCard(); };
  const btn = (label, fn, strong) => h('button', { class: `ai-cb${strong ? ' strong' : ''}`, type: 'button', text: label, onclick: (e) => { e.stopPropagation(); fn(); } });
  const missing = c.why === 'missing';
  return h('div', { class: 'ai-connect', role: 'dialog', onclick: (e) => e.stopPropagation() },
    h('b', { text: missing ? `Connect ${name} first` : `Is ${name} signed in?` }),
    h('span', { text: missing
      ? `${name}’s app isn’t on this computer${c.app === 'gemini' ? '' : ', and it isn’t set to open on the web'}. Get the app and sign in, or use ${AI_WEB[c.app]} in your browser (signed in there).`
      : `${name} didn’t take the message. Open it, sign in, and send again.` }),
    h('div', { class: 'ai-cbs' },
      missing && AI_GET[c.app] ? btn(`Get the ${name} app`, () => { invoke('open_link', { url: AI_GET[c.app] }).catch(() => {}); close(); }, true) : null,
      missing ? btn(`Use ${AI_WEB[c.app]}`, () => {
        const q = cgPrefs(); q.open = { ...(q.open || {}), [c.app]: 'web' };
        try { localStorage.setItem('catkey.catgpt', JSON.stringify(q)); } catch { /* fine */ }
        S.aiConnect = null; aiSend(c.app, c.text, c.dest);
      }, !AI_GET[c.app]) : btn(`Open ${name} to sign in`, () => { invoke('hub_open_chat', { app: c.app, dest: 'new', web: webFor(p, c.app) }).catch(() => {}); close(); }, true),
      !missing ? btn('Send again', () => { S.aiConnect = null; aiSend(c.app, c.text, c.dest); }) : null,
      btn('Not now', close)));
}
// The send button's other half: a new chat in another AI this once, or the chat that's open,
// or a recent one.
function aiMenu(info, p, ask) {
  const choices = aiChoices(info, p);
  const def = choices.find((a) => a.id === p.app) || choices[0];
  const item = (label, sub, fn, on) => h('button', { class: `ai-mi${on ? ' on' : ''}`, type: 'button', onclick: (e) => { e.stopPropagation(); fn(); } }, h('b', { text: label }), sub ? h('span', { text: sub }) : null);
  const menu = h('div', { class: 'ai-menu', role: 'menu', onclick: (e) => e.stopPropagation() },
    h('div', { class: 'ai-mh', text: 'A new chat in' }),
    ...choices.map((a) => item(AI_NAMES[a.id] || a.name, !aiReady(info, p, a.id) ? 'Connect it' : a.id === def?.id ? 'Default' : webFor(p, a.id) ? 'On the web' : 'This time only', () => aiSend(a.id, ask.value.trim()), a.id === def?.id)));
  if (def && def.id !== 'gemini') {
    const name = AI_NAMES[def.id] || def.name;
    menu.append(h('div', { class: 'ai-mh', text: `In ${name}` }), item('The chat that’s open', '', () => aiSend(def.id, ask.value.trim(), 'open')));
    const rec = h('div', { class: 'ai-rec' });
    menu.append(rec);
    invoke('catgpt_recent', { app: def.id }).then((list) => {
      for (const r of (list || []).slice(0, 6)) rec.append(item(r.title, '', () => aiSend(def.id, ask.value.trim(), r.dest)));
    }).catch(() => {});
  }
  return menu;
}
// What you made lately (screenshots, drawings, recordings, files), small. You pick what goes
// with the next send: a click picks one (or lets it go), "All" picks them all. What you've
// just made is picked for you; nothing else is. "Clear" only tidies the island: it all stays
// in the CatGPT app, where you can look at it again (the little eye opens one here too).
const aiThumbs = new Map();
const AIK = { pick: 'catkey.island.aiPick', seen: 'catkey.island.aiSeen', hide: 'catkey.island.aiHidden' };
const aiGet = (k) => { try { return new Set(JSON.parse(localStorage.getItem(k) || '[]')); } catch { return new Set(); } };
const aiPut = (k, set) => { try { localStorage.setItem(k, JSON.stringify([...set].slice(-300))); } catch { /* fine */ } };
/** The things the strip shows (not cleared away), newest first. */
function aiShown(info) {
  const hid = aiGet(AIK.hide);
  return (info.items || []).filter((i) => !hid.has(i.id));
}
/** The picked ones that are still there; anything new since last look is picked for you. */
function aiPicked(info) {
  const items = aiShown(info);
  // Not loaded yet: nothing to learn from an empty list.
  if (!S.ai) return aiGet(AIK.pick);
  const seen = aiGet(AIK.seen), pick = aiGet(AIK.pick);
  const first = !localStorage.getItem(AIK.seen);
  for (const it of items) if (!seen.has(it.id)) { seen.add(it.id); if (!first && !it.sent) pick.add(it.id); }
  for (const id of [...pick]) if (!items.some((i) => i.id === id)) pick.delete(id);
  aiPut(AIK.seen, seen); aiPut(AIK.pick, pick);
  return pick;
}
function aiToggle(id) { const p = aiGet(AIK.pick); if (p.has(id)) p.delete(id); else p.add(id); aiPut(AIK.pick, p); renderCard(); }
function aiRecent(info) {
  const items = aiShown(info).slice(0, 14);
  const pick = aiPicked(info);
  const all = items.length && items.every((i) => pick.has(i.id));
  const strip = h('div', { class: 'ai-strip' });
  // Words of your own: a note goes in the holder like a picture, and opens to edit.
  strip.append(h('button', { class: 'ai-th ai-addtx', type: 'button', title: 'Add words: a note that goes with what you send', 'aria-label': 'Add a note',
    onclick: (e) => { e.stopPropagation(); aiPeek(null, e.currentTarget); } }, h('span', { text: 'Aa' }), h('i', { text: '+' })));
  for (const it of items) {
    const img = h('img', { alt: '' });
    const note = it.kind === 'note';
    const pic = ['shot', 'canvas', 'rec'].includes(it.kind) || (it.kind === 'file' && /\.(png|jpe?g|gif|webp|bmp)$/i.test(it.name));
    const video = it.kind === 'rec' || /\.(mp4|webm|mov)$/i.test(it.name);
    const on = pick.has(it.id);
    const ck = h('span', { class: 'ai-ck', role: note ? 'checkbox' : null, 'aria-checked': note ? String(on) : null, title: note ? (on ? 'Goes with the next send' : 'Send it too') : null, html: '<svg viewBox="0 0 24 24"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>',
      onclick: note ? (e) => { e.stopPropagation(); aiToggle(it.id); } : null });
    const tile = h('div', { class: `ai-th${on ? ' on' : ''}${note ? ' note' : ''}`, role: note ? 'button' : 'checkbox', tabindex: '0', 'aria-checked': note ? null : String(on),
      title: note ? `${it.text.split('\n')[0].slice(0, 80)} · click to read and edit it; the circle picks it` : `${it.name}${on ? ' · goes with the next send (click to leave it out)' : ' · click to send it too'}`,
      onclick: (e) => (note ? aiPeek(it, e.currentTarget) : aiToggle(it.id)), onkeydown: (e) => { if (e.key === ' ' || e.key === 'Enter') { e.preventDefault(); e.stopPropagation(); if (note) aiPeek(it, e.currentTarget); else aiToggle(it.id); } } },
      note ? h('span', { class: 'ai-tx', text: (it.text || '').split('\n')[0] }) : pic ? img : h('span', { class: 'ai-fi', text: '📄' }), it.kind === 'rec' ? h('span', { class: 'ai-rb', html: icon('rec') }) : null,
      ck,
      !note ? h('span', { class: 'ai-tbs' },
        (pic || video) ? h('button', { class: 'ai-eye', type: 'button', title: 'Draw on it, write on it' + (video ? ', trim it' : ''), 'aria-label': 'Edit', html: icon('pen'),
          onclick: (e) => { e.stopPropagation(); invoke('editor_open', { id: it.id }).catch((err) => note2(String(err))); } }) : null,
        h('button', { class: 'ai-eye', type: 'button', title: 'Look at it', 'aria-label': 'Look at it', html: icon('eye'),
          onclick: (e) => { e.stopPropagation(); invoke('catgpt_open_item', { id: it.id, reveal: false }).catch((err) => note2(String(err))); } })) : null);
    if (pic) {
      if (aiThumbs.has(it.id)) img.src = aiThumbs.get(it.id);
      else invoke('catgpt_image', { id: it.id, frame: it.kind === 'rec' ? 0 : null }).then((u) => { if (u) { aiThumbs.set(it.id, u); img.src = u; } }).catch(() => {});
    }
    strip.append(tile);
  }
  // All / None, Copy and Clear sit at the end of the same row (the card keeps its height).
  const picked = items.filter((i) => pick.has(i.id));
  const some = items.length > 0;
  const bar = h('div', { class: 'ai-sbar' },
    !some ? null : h('button', { class: 'ai-sb', type: 'button', text: 'All', disabled: !!all, title: 'Pick them all', onclick: () => { aiPut(AIK.pick, new Set(items.map((i) => i.id))); renderCard(); } }),
    !some ? null : h('button', { class: 'ai-sb', type: 'button', text: 'None', disabled: !picked.length, title: 'Let them all go: nothing picked', onclick: () => { aiPut(AIK.pick, new Set()); renderCard(); } }),
    !some ? null : h('button', { class: 'ai-sb', type: 'button', text: picked.length ? `Copy ${picked.length}` : 'Copy', disabled: !picked.length, title: 'Copy the picked ones, to paste anywhere: pictures and files as files, notes as words',
      onclick: () => invoke('catgpt_copy', { ids: picked.map((i) => i.id) }).then((m) => note('copy', m)).catch((e) => note('warn', String(e))) }),
    h('button', { class: 'ai-sb', type: 'button', text: 'Folder', title: 'Open the folder your screenshots, recordings and drawings are kept in',
      onclick: () => invoke('catgpt_open_folder', { ids: picked.map((i) => i.id) }).catch((e) => note('warn', String(e))) }),
    !some ? null : h('button', { class: 'ai-sb', type: 'button', text: 'Clear', title: 'Tidy them off the island (they stay in the CatGPT app)',
      onclick: () => { const hid = aiGet(AIK.hide); for (const i of items) hid.add(i.id); aiPut(AIK.hide, hid); aiPut(AIK.pick, new Set()); note('paw', 'Cleared from the island; they’re still in the CatGPT app'); renderCard(); } }));
  return h('div', { class: 'ai-pickbox' }, strip, bar);
}
const note2 = (m) => note('warn', m.slice(0, 80));
// The peek editor: a note opens over the card to read and edit; it goes away (and keeps what
// you wrote) when the pointer leaves it. Its first line is the note's headline.
function aiPeek(it, anchor) {
  aiPeekClose(true);
  S.peek = { id: it?.id || null, text: it?.text || '' };
  const card = anchor.closest('.aip') || document.body;
  const ta = h('textarea', { class: 'ai-pk-t', spellcheck: 'true', placeholder: 'A headline on the first line…\nthen whatever you want to say.', onkeydown: (e) => { e.stopPropagation(); if (e.key === 'Escape') aiPeekClose(); } });
  ta.value = S.peek.text;
  const head = h('b', { class: 'ai-pk-h', text: (ta.value.split('\n')[0] || (it ? 'Note' : 'New note')) });
  ta.addEventListener('input', () => { S.peek.text = ta.value; head.textContent = ta.value.split('\n')[0] || 'New note'; });
  let t = 0;
  const box = h('div', { class: 'ai-peek', onclick: (e) => e.stopPropagation(),
    onpointerenter: () => clearTimeout(t), onpointerleave: () => { t = setTimeout(() => aiPeekClose(), 380); } },
  h('div', { class: 'ai-pk-top' }, head, h('span', { text: it ? 'Saved as you go' : 'Saved when you leave it' }),
    h('button', { class: 'ai-sb', type: 'button', text: 'Done', onclick: () => aiPeekClose() })), ta);
  S.peekEl = box;
  card.append(box);
  anchor.addEventListener('pointerleave', () => { t = setTimeout(() => { if (!box.matches(':hover')) aiPeekClose(); }, 380); }, { once: true });
  setTimeout(() => { ta.focus(); ta.setSelectionRange(ta.value.length, ta.value.length); }, 30);
}
function aiPeekClose(quiet) {
  const p = S.peek;
  S.peekEl?.remove();
  S.peekEl = null; S.peek = null;
  if (!p) return;
  const text = p.text.trim();
  const done = () => { if (!quiet) aiLoad().then(() => renderCard()); };
  if (p.id) invoke('catgpt_note_set', { id: p.id, text: p.text }).then(done).catch(done);
  else if (text) invoke('catgpt_note', { text: p.text }).then((n) => { if (n?.id) { const k = aiGet(AIK.pick); k.add(n.id); aiPut(AIK.pick, k); const sn = aiGet(AIK.seen); sn.add(n.id); aiPut(AIK.seen, sn); } done(); }).catch(done);
  else done();
}
function aiPane() {
  if (!S.ai) aiLoad();
  const info = S.ai || { apps: [], items: [], recording: false };
  const p = cgPrefs();
  const fresh = aiPicked(info).size;
  const act = (what, label, ic, sub) => h('button', { class: `ai-act mini${what === 'record' && info.recording ? ' live' : ''}`, type: 'button', title: sub, onclick: () => aiDo(what) },
    h('span', { class: 'ai-ic', html: icon(ic) }), h('b', { text: label }), h('span', { text: sub }));
  // Screenshot, Draw and Record: the card takes the last kind you picked; inside it, Screen and Area
  // take that kind straight away (and the card remembers it).
  const act2 = (what, label, ic) => {
    const live = what === 'record' && info.recording;
    const area = aiArea();
    const go = (a) => (e) => { e.stopPropagation(); aiAreaSet(a); aiDo(what); };
    // Recording: the whole card is Stop (a click anywhere on it stops it).
    if (live) {
      return h('button', { class: 'ai-act live', type: 'button', title: 'Stop recording', onclick: () => aiDo(what) },
        h('span', { class: 'ai-ic', html: icon('stop') }), h('b', { text: 'Stop' }), h('span', { text: 'Recording' }));
    }
    return h('div', { class: `ai-act two${live ? ' live' : ''}`, role: 'group', 'aria-label': label },
      h('button', { class: 'ai-main', type: 'button', title: live ? 'Stop recording' : `${label}: ${area ? 'drag around the part you want' : 'the whole screen'}`, onclick: () => aiDo(what) },
        h('span', { class: 'ai-ic', html: icon(live ? 'stop' : ic) }), h('b', { text: live ? 'Stop' : label })),
      live ? h('span', { class: 'ai-sub', text: 'The recording' })
        : h('span', { class: 'ai-seg' },
          h('button', { class: area ? '' : 'on', type: 'button', title: what === 'draw' ? 'Draw on the whole screen' : `${label} of the whole screen`, html: `${icon('screen')}<span>Screen</span>`, onclick: go(false) }),
          h('button', { class: area ? 'on' : '', type: 'button', title: what === 'draw' ? 'Draw on just the part you drag around' : `${label} of just the part you drag around`, html: `${icon('area')}<span>Area</span>`, onclick: go(true) })));
  };
  const choices = aiChoices(info, p);
  const def = choices.find((a) => a.id === p.app) || choices[0] || { id: 'claude', name: 'Claude' };
  const ask = h('input', { class: 'ai-ask', type: 'text', placeholder: fresh ? 'Ask about it (or leave it blank)' : 'Ask about your screen…', spellcheck: 'false',
    onkeydown: (e) => { if (e.key === 'Enter') aiSend(def.id, ask.value.trim()); if (e.key === 'Escape' && S.aiMenu) { S.aiMenu = false; renderCard(); } e.stopPropagation(); } });
  const split = h('div', { class: 'ai-split' },
    h('button', { class: 'ai-send', type: 'button', title: `A new ${AI_NAMES[def.id] || def.name} chat${webFor(p, def.id) ? ', on the web' : ''}`, html: `${icon('send')}<span>${AI_NAMES[def.id] || def.name}</span>`, onclick: () => aiSend(def.id, ask.value.trim()) }),
    h('button', { class: `ai-more${S.aiMenu ? ' on' : ''}`, type: 'button', title: 'Another AI this time, or a chat that’s already going', 'aria-label': 'More ways to send', 'aria-expanded': String(!!S.aiMenu), html: icon('chev'),
      onclick: () => { S.aiMenu = !S.aiMenu; renderCard(); } }));
  return h('div', { class: 'aip' },
    h('div', { class: 'ai-acts' },
      act2('shot', 'Screenshot', 'camera'),
      act2('draw', 'Draw', 'pen'),
      act2('record', 'Record', 'rec'),
      act('ocr', 'OCR', 'ocr', 'Copy text'),
      act('files', 'Files', 'files', 'Add some')),
    aiRecent(info),
    h('div', { class: 'ai-row' }, ask, split),
    S.aiMenu ? aiMenu(info, p, ask) : null,
    S.aiConnect ? aiConnectBox(info, p) : null,
    h('div', { class: 'ai-foot' }, h('span', { class: 'ai-n', text: fresh ? `Sends ${fresh === 1 ? 'the one' : `the ${fresh}`} you picked${ask.value ? '' : ', with your words if you type some'}` : 'Nothing picked: sending takes a screenshot' }),
      h('button', { class: `ai-mic${info.recMic ? ' on' : ''}`, type: 'button',
        title: info.recMic ? 'Recordings take the microphone too: press to record without it' : 'Press to record the microphone too (it comes in straight away if you’re recording)',
        html: `${icon(info.recMic ? 'mic' : 'micOff')}<span>${info.recMic ? 'Mic on' : 'Mic off'}</span>`,
        onclick: () => invoke('catgpt_rec_set', { mic: !info.recMic }).then(() => { S.ai = { ...info, recMic: !info.recMic }; renderCard(); }).catch((e) => note('warn', String(e))) }),
      h('button', { class: `ai-mic${info.recSystem ? ' on' : ''}`, type: 'button',
        title: isMac() ? 'On a Mac, recordings can’t take the computer’s own sound yet'
          : info.recSystem ? 'Recordings take the computer’s own sound too: press to record without it' : 'Press to record what plays on the computer too (it comes in straight away if you’re recording)',
        html: `${icon(info.recSystem ? 'sound' : 'soundOff')}<span>${info.recSystem ? 'Sound on' : 'Sound off'}</span>`,
        onclick: () => invoke('catgpt_rec_set', { system: !info.recSystem }).then(() => { S.ai = { ...info, recSystem: !info.recSystem }; renderCard(); }).catch((e) => note('warn', String(e))) }),
      h('button', { class: 'ai-link', type: 'button', text: 'Open the CatGPT app', onclick: () => invoke('island_open_catgpt').catch(() => {}) })));
}

// ---- how hard the computer works (the same counters the system uses, every 2 s)
function pcPane() {
  const row = (k, label) => h('div', { class: 'pc-row', 'data-k': k }, h('span', { class: 'pc-l', text: label }), h('span', { class: 'pc-bar' }, h('i')), h('span', { class: 'pc-v', text: '…' }));
  const el = h('div', { class: 'pcp' }, h('div', { class: 'pc-mood' }, h('span', { class: 'pc-eyes' }), h('b')),
    row('cpu', 'Processor'), row('mem', 'Memory'), row('gpu', 'Graphics'), h('div', { class: 'pc-heat' }));
  requestAnimationFrame(paintPc);
  return el;
}
/** Bring the computer card up to date in place (it changes every 2 seconds). */
function paintPc() {
  const p = $('.pcp');
  if (!p) return;
  const v = S.vitals || {};
  for (const r of p.querySelectorAll('.pc-row')) {
    const val = v[r.dataset.k];
    const i = r.querySelector('i');
    i.style.width = `${Math.round(val ?? 0)}%`;
    i.classList.toggle('hot', (val ?? 0) >= 85);
    r.classList.toggle('na', val == null);
    r.querySelector('.pc-v').textContent = val == null ? (S.vitals ? (r.dataset.k === 'gpu' ? 'not reported' : '…') : '…') : `${Math.round(val)}%`;
  }
  const busy = Math.max(v.cpu ?? 0, v.gpu ?? 0);
  p.querySelector('.pc-mood b').textContent = !S.vitals ? 'Reading the counters…' : busy >= 85 ? 'Working hard. The cat is concentrating.' : busy >= 50 ? 'Busy, but comfortable.' : 'Relaxed. Nothing much going on.';
  const e = p.querySelector('.pc-eyes'); e.textContent = ''; e.append(eyes());
  const heat = v.heat == null ? '' : ['Cool', 'Warm', 'Hot', 'Very hot'][v.heat] || '';
  p.querySelector('.pc-heat').textContent = heat ? `Heat: ${heat}` : '';
}

// ---- ambience: the purr, rain, a storm, a fire, wind, waves and a summer night
const AMB = [['purr', 'Purr', 'paw'], ['rain', 'Rain', 'rain'], ['storm', 'Storm', 'storm'], ['fire', 'Fire', 'fire'], ['wind', 'Wind', 'wind'], ['waves', 'Waves', 'waves'], ['night', 'Night', 'night']];
const AMB_NAMES = Object.fromEntries(AMB.map(([id, l]) => [id, l]));
const AMB_ICON = Object.fromEntries(AMB.map(([id, , ic]) => [id, ic]));
const ambOn = () => (S.amb?.layers || []).filter((l) => l.on).map((l) => l.id);
const ambLayer = (id) => (S.amb?.layers || []).find((l) => l.id === id) || { id, on: false, level: 50 };
function ambTake(st) {
  if (st && Array.isArray(st.layers)) S.amb = st;
  paintAmb();
  renderRest();
}
function ambLocal(id, patch) {
  const layers = AMB.map(([k]) => ({ ...ambLayer(k), ...(k === id ? patch : {}) }));
  S.amb = { volume: 80, ...(S.amb || {}), layers };
}
function ambSet(id, on) {
  if (on) sounds.ambienceOn(); else sounds.ambienceOff();
  ambLocal(id, { on });
  ambTake(null);
  invoke('ambience_set', { id, on }).then(ambTake).catch(() => {});
}
let ambSave = 0;
function ambLevel(id, level) {
  level = Math.max(0, Math.min(100, Math.round(level / 5) * 5));
  ambLocal(id, { level });
  paintAmb();
  invoke('ambience_set', { id, level }).catch(() => {});
  clearTimeout(ambSave);
  ambSave = setTimeout(() => invoke('ambience_set', { id, level, save: true }).catch(() => {}), 700);
}
const DIAL = 2 * Math.PI * 21;
function ambPane() {
  const tiles = AMB.map(([id, label, ic]) => {
    const tile = h('button', { class: 'amb', type: 'button', 'data-id': id, 'aria-label': label,
      onclick: () => { if (tile._turned) { tile._turned = false; return; } ambSet(id, !ambLayer(id).on); } },
      h('span', { class: 'amb-dial', html: `<svg viewBox="0 0 48 48"><circle class="tr" cx="24" cy="24" r="21"/><circle class="lv" cx="24" cy="24" r="21" stroke-dasharray="${DIAL.toFixed(1)}"/><circle class="knob" r="3.4" cx="24" cy="3"/></svg>${icon(ic)}<b class="amb-pct"></b>` }),
      h('span', { class: 'amb-l', text: label }));
    // The ring is the sound's own volume, a dial: drag round it (or scroll on it) to turn it.
    // A tap still switches the sound on and off. Turning a sound that's off switches it on.
    const dial = tile.querySelector('.amb-dial');
    const turnTo = (e) => {
      const r = dial.getBoundingClientRect();
      let a = Math.atan2(e.clientX - (r.left + r.width / 2), -(e.clientY - (r.top + r.height / 2)));
      if (a < 0) a += Math.PI * 2;
      // Past the top, from either side, it stops at full or at nothing rather than jumping.
      let v = (a / (Math.PI * 2)) * 100;
      const was = ambLayer(id).level;
      if (was > 80 && v < 20) v = 100;
      if (was < 20 && v > 80) v = 0;
      ambLevel(id, v);
      if (!ambLayer(id).on && v > 0) ambSet(id, true);
    };
    let down = null;
    dial.addEventListener('pointerdown', (e) => { if (e.button === 0) down = { x: e.clientX, y: e.clientY, id: e.pointerId }; });
    dial.addEventListener('pointermove', (e) => {
      if (!down) return;
      if (!tile.classList.contains('turning') && Math.hypot(e.clientX - down.x, e.clientY - down.y) < 5) return;
      if (!tile.classList.contains('turning')) { dial.setPointerCapture(down.id); tile.classList.add('turning'); }
      turnTo(e);
    });
    const done = () => { if (tile.classList.contains('turning')) { tile._turned = true; setTimeout(() => tile.classList.remove('turning'), 650); } down = null; };
    dial.addEventListener('pointerup', done);
    dial.addEventListener('pointercancel', done);
    // A mouse wheel moves one step a notch; a trackpad's many small nudges add up first.
    let acc = 0;
    tile.addEventListener('wheel', (e) => {
      e.preventDefault();
      const d = e.deltaMode ? e.deltaY * 40 : e.deltaY;
      if (Math.abs(d) >= 50) acc = d; else acc += d;
      if (Math.abs(acc) < 40) return;
      ambLevel(id, ambLayer(id).level + (acc < 0 ? 5 : -5));
      acc = 0;
      tile.classList.add('turning');
      clearTimeout(tile._wt);
      tile._wt = setTimeout(() => tile.classList.remove('turning'), 900);
    }, { passive: false });
    return tile;
  });
  const vol = h('input', { type: 'range', min: '0', max: '100', step: '5', class: 'amb-vol', 'aria-label': 'Mix volume',
    oninput: (e) => { S.amb = { ...(S.amb || {}), volume: Number(e.target.value) }; invoke('ambience_volume', { volume: Number(e.target.value) }).catch(() => {}); },
    onchange: (e) => invoke('ambience_volume', { volume: Number(e.target.value), save: true }).catch(() => {}) });
  const el = h('div', { class: 'ambp' }, h('div', { class: 'amb-grid' }, ...tiles),
    h('div', { class: 'amb-foot' }, h('span', { class: 'amb-hint' }), h('span', { class: 'amb-mix', html: icon('vol') }), vol,
      h('button', { class: 'amb-stop', type: 'button', text: 'Stop', onclick: () => { ambTake({ volume: S.amb?.volume ?? 80, layers: AMB.map(([k]) => ({ ...ambLayer(k), on: false })) }); invoke('ambience_stop').then(ambTake).catch(() => {}); } })));
  requestAnimationFrame(paintAmb);
  return el;
}
/** Bring the open ambience card up to date without rebuilding it. */
function paintAmb() {
  const p = $('.ambp');
  if (!p) return;
  for (const t of p.querySelectorAll('.amb')) {
    const l = ambLayer(t.dataset.id);
    t.classList.toggle('on', !!l.on);
    t.setAttribute('aria-pressed', String(!!l.on));
    t.title = `${AMB_NAMES[t.dataset.id]}: ${l.on ? 'on' : 'off'}, volume ${l.level}%. Drag round the ring (or scroll) to turn it.`;
    t.querySelector('.lv').setAttribute('stroke-dashoffset', (DIAL * (1 - l.level / 100)).toFixed(1));
    // The knob at the end of the ring, where the volume is now.
    const a = (l.level / 100) * Math.PI * 2;
    const k = t.querySelector('.knob');
    k.setAttribute('cx', (24 + 21 * Math.cos(a)).toFixed(2));
    k.setAttribute('cy', (24 + 21 * Math.sin(a)).toFixed(2));
    t.querySelector('.amb-pct').textContent = `${l.level}%`;
  }
  const any = ambOn().length > 0;
  p.querySelector('.amb-hint').textContent = any ? 'Drag round a ring to set that sound’s volume.' : 'Tap a sound to mix it in. Its ring is its volume.';
  p.querySelector('.amb-stop').disabled = !any;
  const v = p.querySelector('.amb-vol');
  if (document.activeElement !== v) v.value = String(S.amb?.volume ?? 80);
}

// ---- music
let wave = { raf: 0 };
function trackSvg(frac, w = 300) {
  // A string of yarn: twisted where the song has played, a loose thread after, and a ball of
  // yarn that rolls along as it plays (it turns with the song's position).
  const x = Math.max(7, Math.min(w - 7, Math.max(0, Math.min(1, frac)) * w));
  const sag = (a, b) => `M${a} 10 Q${(a + b) / 2} ${10 + Math.min(3, (b - a) / 60)} ${b} 10`;
  const turn = (posNow() * 46) % 360;
  return `<svg viewBox="0 0 ${w} 20" width="${w}" height="20">`
    + `<path class="thread" d="${sag(x, w)}"/>`
    + `<path class="yarn" d="M1 10 L${x} 10"/><path class="ply" d="M1 10 L${x} 10" stroke-dashoffset="${(-posNow() * 4).toFixed(1)}"/>`
    + `<g transform="translate(${x} 10) rotate(${turn.toFixed(1)})"><circle class="ball" r="7.5"/>`
    + `<path class="wrap" d="M-6.2 -3.2 Q0 -7.4 6.2 -3.2 M-7.2 0.8 Q0 -4.2 7.2 0.8 M-5.6 4.6 Q0 0.6 5.6 4.6 M-2.5 -7 Q2.6 0 -1.2 7.2"/></g></svg>`;
}
function posNow() {
  const m = S.media;
  if (!m) return 0;
  const p = m.position + (m.playing ? (Date.now() - m.at) / 1000 : 0);
  return m.duration ? Math.min(p, m.duration) : p;
}
function appName(id) {
  const s = String(id || '').toLowerCase();
  const known = { spotify: 'Spotify', chrome: 'Chrome', msedge: 'Edge', firefox: 'Firefox', arc: 'Arc', zunemusic: 'Media Player', applemusic: 'Apple Music', vlc: 'VLC', youtube: 'YouTube', brave: 'Brave', opera: 'Opera', tidal: 'TIDAL', deezer: 'Deezer', soundcloud: 'SoundCloud' };
  for (const [k, v] of Object.entries(known)) if (s.includes(k)) return v;
  return (s.split(/[!\\/]/).pop() || '').replace(/\.exe$/, '').replace(/_[a-z0-9]{10,}$/, '') || 'Music';
}
function musicPane() {
  const m = S.media;
  if (!m) {
    return h('div', { class: 'empty' }, h('span', { class: 'zz', text: 'z z z' }), h('b', { text: 'Nothing playing' }),
      h('span', { text: 'Play something in Spotify, a browser or any music app, and it shows up here.' }));
  }
  const frac = m.duration ? posNow() / m.duration : 0;
  const track = h('div', { class: `track${m.canSeek ? '' : ' noseek'}`, html: trackSvg(frac) });
  requestAnimationFrame(paintWave);
  if (m.canSeek) track.addEventListener('click', (e) => {
    const r = track.getBoundingClientRect();
    const at = ((e.clientX - r.left) / r.width) * m.duration;
    S.media = { ...m, position: at, at: Date.now() };
    invoke('media_do', { action: 'seek', at }).catch(() => {});
    paintWave();
  });
  const act = (a) => () => {
    if (a === 'toggle' && S.media) { S.media = { ...S.media, playing: !S.media.playing, position: posNow(), at: Date.now() }; renderCard(); renderRest(); }
    invoke('media_do', { action: a }).catch(() => {});
  };
  return h('div', { class: 'music' },
    h('div', { class: `art${m.art ? '' : ' none'}`, style: m.art ? { backgroundImage: `url("${m.art}")` } : {}, html: m.art ? '' : icon('music') }),
    h('div', { class: 'mus' },
      h('div', { class: 'top' },
        h('div', { class: 'who' }, h('div', { class: 't', text: m.title, title: m.title }), h('div', { class: 'a', text: m.artist || m.album || '' }), h('div', { class: 'src', text: appName(m.app) })),
        h('div', { class: 'ctl' },
          h('button', { type: 'button', title: 'Previous', 'aria-label': 'Previous', html: icon('prev'), onclick: act('prev') }),
          h('button', { class: 'pp', type: 'button', title: m.playing ? 'Pause' : 'Play', 'aria-label': m.playing ? 'Pause' : 'Play', html: icon(m.playing ? 'pause' : 'play'), onclick: act('toggle') }),
          h('button', { type: 'button', title: 'Next', 'aria-label': 'Next', html: icon('next'), onclick: act('next') }))),
      h('div', { class: 'bar' }, h('span', { class: 'pos', text: fmt(posNow()) }), track, h('span', { text: m.duration ? `-${fmt(m.duration - posNow())}` : '' }))));
}
function paintWave() {
  const t = $('.music .track');
  if (!t || !S.media) return;
  t.innerHTML = trackSvg(S.media.duration ? posNow() / S.media.duration : 0, Math.max(60, Math.round(t.clientWidth || 300)));
  const p = $('.music .pos');
  if (p) p.textContent = fmt(posNow());
  const left = p?.parentElement?.lastElementChild;
  if (left && S.media.duration) left.textContent = `-${fmt(S.media.duration - posNow())}`;
}
function waveLoop() {
  cancelAnimationFrame(wave.raf);
  const step = () => {
    wave.raf = 0;
    if (!S.open || S.tab !== 'music' || !S.media) return;
    paintWave();
    wave.raf = requestAnimationFrame(step);
  };
  wave.raf = requestAnimationFrame(step);
}

// ---- shelf (the same shelf as the Cat Dock)
const base = (p) => String(p).split(/[\\/]/).pop();
const EMOJI = { pdf: '📕', png: '🖼️', jpg: '🖼️', jpeg: '🖼️', gif: '🖼️', webp: '🖼️', mp4: '🎬', mov: '🎬', mp3: '🎵', wav: '🎵', zip: '🗜️', txt: '📝', md: '📝', doc: '📄', docx: '📄', xls: '📊', xlsx: '📊', ppt: '📽️', pptx: '📽️', exe: '⚙️' };
const emoji = (p) => EMOJI[String(p).split('.').pop().toLowerCase()] || '📄';
const icons = new Map();
function fileIcon(path, el) {
  if (icons.has(path)) { if (icons.get(path)) el.replaceChildren(h('img', { src: icons.get(path), alt: '' })); return; }
  invoke('app_icon', { path }).then((u) => { icons.set(path, u || ''); if (u) el.replaceChildren(h('img', { src: u, alt: '' })); }).catch(() => icons.set(path, ''));
}
// The shelf holds whatever you put there (files, links, text) until you clear it: drop it
// on the island, or press Paste for what's on the clipboard. The newest is always first.
const shelfPick = new Set();
function shelfBar() {
  const n = S.items.length;
  for (const id of [...shelfPick]) if (!S.items.some((i) => i.id === id)) shelfPick.delete(id);
  const k = shelfPick.size;
  return h('div', { class: 'shelf-bar' },
    h('span', { class: 'lbl', text: S.drag ? 'Let go to hold it' : k ? `${k} picked` : n ? `Holding ${n} ${n === 1 ? 'thing' : 'things'} · click to pick` : 'The shelf' }),
    k ? h('button', { class: 'chip strong', type: 'button', title: 'Copy the picked ones, to paste anywhere: files as files, words and links as text',
      onclick: () => invoke('dock_copy_items', { ids: [...shelfPick] }).then((m) => note('copy', m)).catch((e) => note('warn', String(e))) },
    h('span', { class: 'ci', html: icon('copy') }), `Copy ${k}`) : null,
    n ? h('button', { class: 'chip', type: 'button', text: k === n ? 'None' : 'All', onclick: () => { if (k === n) shelfPick.clear(); else for (const i of S.items) shelfPick.add(i.id); renderCard(); } }) : null,
    h('button', { class: 'chip', type: 'button', title: 'Hold what’s on the clipboard', onclick: () => invoke('dock_paste').then(() => note('drop', 'On the shelf')).catch((e) => note('warn', String(e))) },
      h('span', { class: 'ci', html: icon('clip') }), 'Paste'),
    n ? h('button', { class: 'chip', type: 'button', title: 'Take everything off the shelf', onclick: () => invoke('dock_clear_all').then(() => note('drop', 'Shelf cleared')).catch(() => {}) },
      h('span', { class: 'ci', html: icon('x') }), 'Clear') : null);
}
let freshId = '';
function shelfPane() {
  const wrap = h('div', { class: `shelf${S.drag ? ' catching' : ''}` }, shelfBar());
  if (!S.items.length && !S.drag) {
    wrap.append(h('div', { class: 'empty' }, h('span', { class: 'zz', html: icon('down'), style: { width: '28px', height: '28px' } }), h('b', { text: 'Drop files, links or text on the island' }),
      h('span', { text: 'They wait here until you clear them. Drag them back out into any folder or app.' })));
    return wrap;
  }
  const strip = h('div', { class: 'strip' });
  wrap.append(strip);
  if (S.drag) strip.append(h('div', { class: 'it ghost' }, h('span', { class: 'ico', html: icon('down') }), h('b', { text: 'Drop to hold' }), h('span', { class: 'sub', text: 'It goes first' })));
  for (const it of S.items) {
    const files = it.kind === 'files';
    const first = files ? it.paths[0] : '';
    const ico = h('span', { class: 'ico', text: files ? (it.paths.length > 1 ? '🗂️' : emoji(first)) : it.kind === 'link' ? '🔗' : '📝' });
    if (files && it.paths.length === 1) fileIcon(first, ico);
    const title = files ? (it.paths.length > 1 ? `${base(first)} +${it.paths.length - 1}` : base(first)) : it.kind === 'link' ? it.text.replace(/^https?:\/\//, '').split('/')[0] : it.text.split('\n')[0];
    const ib = (ic, label, fn) => h('button', { type: 'button', title: label, 'aria-label': label, html: icon(ic), onclick: (e) => { e.stopPropagation(); fn(); } });
    const picked = shelfPick.has(it.id);
    const card = h('div', { class: `it${picked ? ' picked' : ''}`, title: `${files ? 'Drag it out to a folder or an app' : it.text.slice(0, 200)} · click to pick it` },
      h('span', { class: 'sh-ck', html: '<svg viewBox="0 0 24 24"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>' }),
      h('div', { class: 'acts' },
        ib('copy', 'Copy', () => invoke('dock_copy_item', { id: it.id }).then(() => note('copy', 'Copied')).catch(() => {})),
        files ? ib('folder', 'Show in Cat Finder', () => invoke('dock_reveal', { id: it.id }).catch(() => {})) : null,
        ib('x', 'Remove', () => invoke('dock_remove', { id: it.id }))),
      ico, h('b', { text: title || '(empty)' }), h('span', { class: 'sub', text: files ? (it.cut ? 'Moves when dragged' : 'Copies when dragged') : it.kind === 'link' ? 'Link' : `${it.text.length.toLocaleString()} characters` }));
    card.addEventListener('click', (e) => { if (e.target.closest('.acts')) return; if (shelfPick.has(it.id)) shelfPick.delete(it.id); else shelfPick.add(it.id); renderCard(); });
    card.addEventListener('dblclick', () => (files || it.kind === 'link' ? invoke('dock_open_item', { id: it.id }) : invoke('dock_copy_item', { id: it.id }).then(() => note('copy', 'Copied'))).catch(() => {}));
    if (files) {
      let down = null;
      card.addEventListener('pointerdown', (e) => { if (e.button === 0 && !e.target.closest('.acts')) down = { x: e.clientX, y: e.clientY }; });
      card.addEventListener('pointermove', (e) => {
        if (!down || (Math.abs(e.clientX - down.x) < 5 && Math.abs(e.clientY - down.y) < 5)) return;
        down = null;
        S.holding = true;
        invoke('dock_drag_out', { id: it.id }).finally(() => { S.holding = false; });
      });
      card.addEventListener('pointerup', () => { down = null; });
    } else {
      card.draggable = true;
      card.addEventListener('dragstart', (e) => { e.dataTransfer.setData('text/plain', it.text); if (it.kind === 'link') e.dataTransfer.setData('text/uri-list', it.text); });
    }
    if (it.id === freshId) card.classList.add('fresh');
    strip.append(card);
  }
  return wrap;
}

// ---- what you copied
function clipsPane() {
  if (!S.clips.length) return h('div', { class: 'empty' }, h('b', { text: 'Nothing copied yet' }), h('span', { text: 'Copy something anywhere: it shows up here, ready to copy again.' }));
  const strip = h('div', { class: 'strip' });
  for (const c of S.clips.slice(0, 30)) {
    const files = c.kind === 'files';
    const ib = (ic, label, fn) => h('button', { type: 'button', title: label, 'aria-label': label, html: icon(ic), onclick: (e) => { e.stopPropagation(); fn(); } });
    strip.append(h('div', { class: `it clip${c.pinned ? ' pinned' : ''}`, title: 'Click to copy it again',
      onclick: () => invoke('clip_copy', { id: c.id }).then(() => note('copy', 'Copied again')).catch(() => {}) },
    h('div', { class: 'acts' }, ib('pin', c.pinned ? 'Unpin' : 'Pin', () => invoke('clip_pin', { id: c.id, pinned: !c.pinned })), ib('x', 'Forget it', () => invoke('clip_delete', { id: c.id }))),
    h('div', { class: 'txt', text: files ? c.paths.map(base).join(', ') : c.text })));
  }
  return strip;
}

// ---- focus timer (the same timer as the Cat Dock)
function timerPane() {
  const t = S.timer || { state: 'idle' };
  const total = (t.totalMs || 1) / 1000;
  const left = timerLeft(t);
  const C = 2 * Math.PI * 54;
  const dial = h('div', { class: 'dial', html: `<svg viewBox="0 0 128 128"><circle class="tr" cx="64" cy="64" r="54"/><circle class="dn" cx="64" cy="64" r="54" stroke-dasharray="${C}" stroke-dashoffset="${t.state === 'idle' ? C : C * (left / total)}"/></svg>` },
    h('div', { class: 'num' }, h('b', { text: t.state === 'idle' ? '0:00' : fmt(left) }), h('span', { text: t.state === 'idle' ? 'Ready' : t.label || (t.state === 'paused' ? 'Paused' : 'Focus') })));
  const start = (m) => invoke('timer_start', { minutes: m, label: '' });
  const fx = t.state === 'idle'
    ? h('div', { class: 'fx' }, h('div', { class: 'hint', text: 'One thing at a time. Your cat keeps watch, and lets you know when it’s done.' }),
      h('div', { class: 'chips' }, ...[5, 15, 25, 50].map((m) => h('button', { class: `chip${m === 25 ? ' strong' : ''}`, type: 'button', text: `${m} min`, onclick: () => start(m) }))))
    : h('div', { class: 'fx' }, h('div', { class: 'hint', text: t.state === 'paused' ? 'Paused. Go on when you’re ready.' : 'Focusing. The island shows the time left.' }),
      h('div', { class: 'chips' },
        t.state === 'running' ? h('button', { class: 'chip', type: 'button', text: 'Pause', onclick: () => invoke('timer_pause') }) : h('button', { class: 'chip strong', type: 'button', text: 'Go on', onclick: () => invoke('timer_resume') }),
        h('button', { class: 'chip', type: 'button', text: 'Stop', onclick: () => invoke('timer_stop') })));
  return h('div', { class: 'focus' }, dial, fx);
}

// ------------------------------------------------------------------ drops

// A drag reaching the island opens it straight onto the shelf; let go and it's held there,
// first in the row. On a drag that leaves again, the island closes unless you're on it.
function dragPhase(phase) {
  S.drag = phase === 'enter';
  clearTimeout(closeTimer);
  if (S.drag) {
    S.tab = 'shelf';
    if (S.open) renderCard(); else setOpen(true, true);
    isl.classList.add('catching');
  } else {
    isl.classList.remove('catching');
    if (S.open && S.tab === 'shelf') renderCard();
    if (phase === 'drop') {
      isl.classList.remove('caught'); void isl.offsetWidth; isl.classList.add('caught');
      note('drop', 'On the shelf');
    }
    if (S.open && !S.hover && !S.holding) closeTimer = setTimeout(() => { if (!S.hover && !S.drag && !typing()) setOpen(false); }, phase === 'drop' ? 2600 : 700);
  }
  shape.now(900);
}
$('.drop-ic').innerHTML = icon('down');

// ------------------------------------------------------------------ start

function applySettings(s) {
  S.settings = { ...S.settings, ...(s || {}) };
  if (S.settings.slim === false) isl.classList.remove('slim');
  isl.classList.toggle('notch', S.settings.style === 'notch');
  isl.classList.toggle('noears', S.settings.ears === false);
  renderRest();
  if (S.open) renderCard();
}

setInterval(() => {
  renderRest();
  if (S.open && S.tab === 'timer' && S.timer && S.timer.state !== 'idle') renderCard();
}, 1000);

/** On a Mac: the notch the island sits in (how wide and tall), or the menu bar's middle. */
function applyNotch(n) {
  isl.classList.toggle('mac', !!n);
  isl.classList.toggle('hw', !!n?.real);
  if (n) {
    isl.style.setProperty('--hw', `${Math.round(n.w)}px`);
    isl.style.setProperty('--hh', `${Math.round(n.h)}px`);
  }
  shape.now(900);
}

// The ears beside the notch give way to the menu bar (Mac): how far each side may reach.
// A side with no room folds away, and what it showed (the eyes, the time) with it.
function applyRoom(r) {
  if (!r) return;
  isl.style.setProperty('--sl', `${Math.round(r.l)}px`);
  isl.style.setProperty('--sr', `${Math.round(r.r)}px`);
  isl.classList.toggle('nol', r.l < 1);
  isl.classList.toggle('nor', r.r < 1);
  shape.now(900);
}

macHover();

async function boot() {
  applySettings(await invoke('island_info').catch(() => null));
  applyNotch(await invoke('island_notch').catch(() => null));
  listen('ck://island-notch', (e) => applyNotch(e.payload));
  applyRoom(await invoke('island_room').catch(() => null));
  listen('ck://island-room', (e) => applyRoom(e.payload));
  if (!MOCK) isl.classList.toggle('slim', S.settings.slim !== false && !!(await invoke('island_slim').catch(() => false)));
  S.media = await invoke('media_now').catch(() => null);
  S.amb = await invoke('ambience_state').catch(() => null);
  const dock = await invoke('dock_info').catch(() => null);
  if (dock) { S.items = dock.items || []; S.clips = dock.clips || []; S.timer = dock.timer || null; }
  renderRest();
  listen('ck://island-settings', (e) => applySettings(e.payload));
  listen('ck://media', (e) => { S.media = e.payload || null; renderRest(); if (S.open && S.tab === 'music') { renderCard(); waveLoop(); } });
  listen('ck://dock-items', (e) => {
    const was = new Set(S.items.map((x) => x.id));
    S.items = e.payload || [];
    const first = S.items[0];
    if (first && !was.has(first.id)) { freshId = first.id; setTimeout(() => { if (freshId === first.id) freshId = ''; }, 1600); }
    if (S.open) { renderCard(); if (S.tab === 'shelf') $('.shelf .strip')?.scrollTo({ left: 0, behavior: 'smooth' }); }
  });
  listen('ck://dock-clips', (e) => {
    const next = e.payload || [];
    const fresh = next[0] && next[0].id !== S.clips[0]?.id && next.length >= S.clips.length;
    S.clips = next;
    if (fresh) note('copy', next[0].kind === 'files' ? `Copied ${next[0].paths.length} file${next[0].paths.length === 1 ? '' : 's'}` : `Copied “${next[0].text.replace(/\s+/g, ' ').slice(0, 40)}”`);
    if (S.open && S.tab === 'clips') renderCard();
  });
  listen('ck://timer', (e) => { S.timer = e.payload || null; renderRest(); if (S.open && S.tab === 'timer') renderCard(); });
  listen('ck://dock-drag', (e) => dragPhase(e.payload));
  listen('ck://island-slim', (e) => { isl.classList.toggle('slim', S.settings.slim !== false && !!e.payload); shape.now(900); });
  listen('ck://island-note', (e) => note(e.payload?.kind || 'paw', e.payload?.text || ''));
  // The volume keys: the island shows the volume for a moment (Windows' own box stays away).
  listen('ck://island-volume', (e) => {
    const p = e.payload || {};
    S.vol = { level: Math.round(p.level || 0), muted: !!p.muted };
    S.volUntil = Date.now() + 1700;
    isl.style.setProperty('--nw', '290px');
    isl.classList.remove('note2');
    if (S.ctl) { S.ctl = { ...S.ctl, volume: S.vol.level, muted: S.vol.muted }; if (S.open && S.tab === 'ctl') paintCtl(); }
    renderRest();
    shape.now(1200);
    clearTimeout(S.volT);
    S.volT = setTimeout(() => { renderRest(); shape.now(900); }, 1730);
  });
  listen('ck://ambience', (e) => ambTake(e.payload));
  // A new notification: it pops up on the island, and the list has it.
  listen('ck://island-notice', (e) => {
    const fresh = Array.isArray(e.payload) ? e.payload : [];
    if (!fresh.length) return;
    S.notices = { ...(S.notices || { items: [] }), items: [...fresh, ...(S.notices?.items || [])].filter((n, i, all) => all.findIndex((m) => m.id === n.id) === i) };
    const n = fresh[0];
    if (!(S.open && S.tab === 'bell')) note('bell', `${n.app}: ${n.title || n.body}${fresh.length > 1 ? ` (+${fresh.length - 1})` : ''}`);
    if (S.open) renderCard();
  });
  listen('ck://island-open', (e) => openFromKeys(e.payload));
  // Something started using the microphone, the camera or the screen: say so once, then keep
  // the light on while it lasts.
  listen('ck://privacy', (e) => {
    const was = S.priv || [];
    S.priv = Array.isArray(e.payload) ? e.payload : [];
    const fresh = S.priv.filter((p) => !was.some((w) => w.kind === p.kind && w.app === p.app));
    if (fresh.length) {
      const p = fresh[0];
      note(p.kind === 'mic' ? 'mic' : p.kind === 'camera' ? 'shot' : 'rec', `${p.app} ${p.kind === 'mic' ? 'is using the microphone' : p.kind === 'camera' ? 'is using the camera' : 'is capturing the screen'}`);
    } else renderRest();
    shape.now(900);
  });
  listen('ck://recording', (e) => {
    const on = !!e.payload;
    if (!!S.ai?.recording === on) return;
    S.ai = { ...(S.ai || { apps: [], items: [] }), recording: on };
    if (S.open && S.tab === 'ai') renderCard();
  });
  listen('ck://catgpt', (e) => { if (S.ai) { S.ai = { ...S.ai, items: e.payload || [] }; if (S.open && S.tab === 'ai') renderCard(); } });
  listen('ck://vitals', (e) => {
    const was = (S.vitals?.cpu ?? 0) >= 85;
    S.vitals = e.payload || null;
    if (S.open && S.tab === 'pc') paintPc();
    if (was !== ((S.vitals?.cpu ?? 0) >= 85) && !S.open) renderRest();
  });
}
boot();

// For checking the page in a browser (no Cat Key behind it).
if (MOCK) {
  window.__isl = { S, setOpen, renderRest, renderCard, note, dragPhase, applySettings, set: (p) => { Object.assign(S, p); renderRest(); if (S.open) renderCard(); } };
}

// Idle moves once every few seconds (periodic.js): an endless animation redrew the island on
// every frame of the screen, all day.
periodic('.eyes i', 6000, 260, { when: () => !S.calm });
periodic('.tail', 7000, 2100, { when: () => !S.calm });
