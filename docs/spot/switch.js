// The app switcher's panel. Rust watches the pointer, lists the windows and places this
// window at the corner; this page shows the list, dressed like the cat you picked, and
// jumps to the one you click (or pick with the keys, when a shortcut opened it).

import { Mascot } from './mascot.js';
import { glassWindow } from './glass.js';
import { applyVars } from './theme.js';
const T = window.__TAURI__;
const invoke = (cmd, args) => (T ? T.core.invoke(cmd, args) : (window.__swMock?.(cmd, args) ?? Promise.resolve(null)));
const listen = (ev, fn) => (T ? T.event.listen(ev, fn) : window.__swListen?.(ev, fn));
const $ = (s) => document.querySelector(s);
const root = $('#sw');
const list = $('#list');
const search = $('#search');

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

const PAW = '<svg class="sw-paw" viewBox="0 0 24 24" aria-hidden="true"><ellipse cx="12" cy="16" rx="5" ry="4"/><circle cx="6.5" cy="10.5" r="2.2"/><circle cx="10" cy="7" r="2.2"/><circle cx="14" cy="7" r="2.2"/><circle cx="17.5" cy="10.5" r="2.2"/></svg>';
const X = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18"/></svg>';
const MIN = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 16h12"/></svg>';
const PIN = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 4h6l-1 6 3 3v1H7v-1l3-3z"/><path d="M12 14v6"/></svg>';
const PALETTE = ['#4F6FE0', '#0F8A7A', '#C0500C', '#7C3AED', '#C0266D', '#0A6CA8', '#4D7C0F', '#A85B07'];
const colorFor = (s) => {
  let n = 0;
  for (const c of s) n = (n * 31 + c.charCodeAt(0)) >>> 0;
  return PALETTE[n % PALETTE.length];
};

const S = { spot: { keys: {}, hidden: [], pins: [] }, gen: 0, how: 'spot', at: 'top-left', items: [], icons: {}, platform: 'windows', sel: -1, q: '', shown: [], found: [], apps: null, sys: null, files: null, fileQ: '' };
// Opened by a key (a shortcut, or its own key beside the pointer): the keyboard is here.
const withKeys = () => S.how === 'keys' || S.how === 'center';

// ------------------------------------------------------------------ the cat, dressed like the app

const cat = new Mascot($('#cat'), { size: 46, track: true });
function readUi() {
  try { return JSON.parse(localStorage.getItem('catkey.ui.now') || 'null') || {}; } catch { return {}; }
}
function applyUi() {
  const u = readUi();
  root.classList.toggle('dark', u.dark !== false);
  root.classList.toggle('light', u.dark === false);
  for (const s of ['mochi', 'kuro', 'tora', 'sora']) root.classList.toggle(s, (u.skin || 'mochi') === s);
  applyVars(root, u.vars);
  cat.setLook(u.look || { skin: 'mochi', gear: [] });
  cat.setName(u.name || 'Mochi');
}
window.addEventListener('storage', (e) => { if (e.key === 'catkey.ui.now') applyUi(); });
// The app also says so straight away when your cat or its colour changes (a window that's
// hidden can miss the storage event), and a window that comes up checks again.
window.__TAURI__?.event.listen('ck://look', () => applyUi());
applyUi();

// ------------------------------------------------------------------ what each row says

const plain = (s) => (s || '').replace(/[​-‏⁠﻿]/g, '').trim();
/** "Inbox - Outlook" next to the app's own name is just "Inbox". */
function shortTitle(title, app) {
  const t = plain(title);
  const a = plain(app);
  if (!a || t.toLowerCase() === a.toLowerCase()) return t;
  for (const sep of [' - ', ' — ', ' – ', ' | ']) {
    const tail = sep + a;
    if (t.toLowerCase().endsWith(tail.toLowerCase())) {
      const rest = t.slice(0, t.length - tail.length).trim();
      if (rest) return rest;
    }
  }
  return t;
}
const iconKey = (it) => (it.path ? it.path.toLowerCase() : `w:${it.id}`);
const isMac = () => S.platform === 'mac';

function lines(it) {
  const app = plain(it.app) || 'Window';
  if (it.closed) return { main: app, sub: 'Pinned · not open' };
  const title = shortTitle(it.title, app);
  const main = title && title.toLowerCase() !== app.toLowerCase() ? title : app;
  const bits = [];
  if (main !== app) bits.push(app);
  if (!it.front) bits.push(it.min ? (isMac() ? 'not on screen' : 'minimised') : 'open');
  if (it.pinned) bits.push('pinned');
  return { main, sub: bits.join(' · ') };
}

function iconEl(it) {
  const url = S.icons[iconKey(it)];
  if (url) return h('img', { class: 'sw-ico', src: url, alt: '' });
  const name = plain(it.app) || plain(it.title) || '?';
  return h('span', { class: 'sw-ico letter', 'data-key': iconKey(it), style: { background: colorFor(name.toLowerCase()) }, text: name[0].toUpperCase() });
}

function matches(it, q) {
  if (!q) return true;
  const hay = `${plain(it.title)} ${plain(it.app)}`.toLowerCase();
  return q.toLowerCase().split(/\s+/).filter(Boolean).every((w) => hay.includes(w));
}

function marked(text, q) {
  const words = q.toLowerCase().split(/\s+/).filter(Boolean);
  if (!words.length) return [text];
  const low = text.toLowerCase();
  const out = [];
  let i = 0;
  while (i < text.length) {
    let hit = null;
    for (const w of words) if (low.startsWith(w, i) && (!hit || w.length > hit.length)) hit = w;
    if (hit) { out.push(h('mark', { text: text.slice(i, i + hit.length) })); i += hit.length; } else {
      let j = i + 1;
      while (j < text.length && !words.some((w) => low.startsWith(w, j))) j++;
      out.push(text.slice(i, j));
      i = j;
    }
  }
  return out;
}

// ------------------------------------------------------------------ numbers and keys

// Every app gets a key the first time it shows up here (1, 2, 3… 9, 0 in the order you opened
// them, then the pinned ones, then letters: A, B, C…), and keeps it while it's open or pinned,
// whatever comes to the front meanwhile. Press it while the switcher is open and you're there.
// A key frees up when its app is gone, and the next new app takes the first free one.
// Or give an app a key of its own for good (the little key on its row): a letter or a number,
// that no other app gets, open or not; pressed when the app isn't open, it opens.
const NUM_KEY = 'catkey.switch.numbers';
const OWN_KEY = 'catkey.switch.keys';
const ORDER = [...'1234567890', ...'ABCDEFGHIJKLMNOPQRSTUVWXYZ'];
const appKey = (it) => String(it.path || it.app || it.title || '').toLowerCase();
const load = (k) => { try { return JSON.parse(localStorage.getItem(k) || '{}') || {}; } catch { return {}; } };
const save = (k, v) => { try { localStorage.setItem(k, JSON.stringify(v)); } catch { /* fine */ } };
/** The keys you gave apps for good: { app: { key: 'K', path, name } }. */
// Your own keys live in Cat Key's settings file (they last through restarts, updates and new
// installs); this page keeps a copy. Keys set before 2.25.11 (kept in this window's storage,
// which didn't always last) come over once.
// A key belongs to an app, whichever version of it is open or pinned: the app tells each row
// which key it has (it.own) and where that key is kept (it.ownId). Up to 2.25.12 the page looked
// keys up by the program's path, which a Store app or Discord changes with every update.
function ownKeys() { return S.spot.keys || {}; }
/** [where it's kept, the key] for a row, or null. */
function ownEntry(it) {
  const own = ownKeys();
  if (it.ownId && own[it.ownId]) return [it.ownId, own[it.ownId]];
  if (it.own) return [it.ownId || appKey(it), { key: it.own }];
  const k = appKey(it);
  if (own[k] && !own[k].act) return [k, own[k]];
  if (it.kind === 'act' && own[`act:${it.id}`]) return [`act:${it.id}`, own[`act:${it.id}`]];
  // A search result for an app: the key of the app with that name.
  if (it.kind === 'find' && it.what === 'app') {
    const n = String(it.name || '').trim().toLowerCase();
    const hit = n && Object.entries(own).find(([, o]) => !o.act && String(o.name || '').trim().toLowerCase() === n);
    if (hit) return hit;
  }
  return null;
}
/** One key set (entry) or taken off (null), and only that one: the settings do the rest. */
function setOwn(it, id, entry) {
  const own = { ...ownKeys() };
  if (entry) {
    for (const [x, o] of Object.entries(own)) if (o.key === entry.key) delete own[x];
    delete own[id];
    own[id] = entry;
    it.own = entry.key;
    it.ownId = id;
  } else {
    delete own[id];
    it.own = '';
    it.ownId = '';
  }
  S.spot = { ...S.spot, keys: own };
  invoke('spot_set_key', { id, entry }).then((keys) => {
    if (keys) S.spot = { ...S.spot, keys };
    S.nums = numbers(S.items);
    render();
  }).catch(() => {});
}
const hiddenSpot = (id) => (S.spot.hidden || []).includes(id);
async function loadSpot() {
  try {
    const sp = await invoke('spot_settings');
    if (sp) S.spot = { keys: sp.keys || {}, hidden: sp.hidden || [], pins: sp.pins || [] };
  } catch { /* the copy we have */ }
  const old = load(OWN_KEY);
  if (Object.keys(old).length) {
    try { localStorage.removeItem(OWN_KEY); } catch { /* fine */ }
    // Only where they fill a gap: nothing set since is written over.
    invoke('spot_save_keys', { keys: old }).then(() => invoke('spot_settings')).then((sp) => { if (sp) S.spot = { ...S.spot, keys: sp.keys || {} }; }).catch(() => {});
  }
}
function numbers(items) {
  const own = ownKeys();
  const used = new Set(Object.values(own).map((o) => o.key));
  for (const it of items) if (it.own) used.add(it.own);
  // The automatic ones, worked out afresh each time: the pinned apps first, in the Cat
  // Taskbar's order, then the other open ones (the longest-open first). A key you set
  // yourself is never moved or reused.
  const pins = S.spot.pins || [];
  const pinAt = (it) => pins.indexOf(String(it.path || '').toLowerCase());
  const pinned = items.filter((it) => pinAt(it) >= 0).sort((x, y) => pinAt(x) - pinAt(y));
  const others = items.filter((it) => pinAt(it) < 0 && !it.closed).reverse();
  const map = {};
  for (const it of [...pinned, ...others]) {
    const k = appKey(it);
    if (!k || map[k] || ownOf(it)) continue;
    const free = ORDER.find((x) => !used.has(x));
    if (!free) break;
    map[k] = free;
    used.add(free);
  }
  const out = { ...map };
  for (const [k, o] of Object.entries(own)) out[k] = o.key;
  for (const it of items) { const o = ownOf(it); if (o) out[appKey(it)] = o; }
  // Cat Key's keyboard swallows only these while Cat Spot (or the paw) is out.
  invoke('switch_keys_live', { keys: [...new Set(Object.values(out))] }).catch(() => {});
  return out;
}
const numOf = (it) => S.nums?.[appKey(it)] || '';
const isOwn = (it) => !!ownOf(it);
const numText = (n) => String(n);
function jumpKey(key) {
  const k = String(key).toUpperCase();
  const it = S.items.find((x) => numOf(x) === k);
  if (it) { jump(it); return; }
  // An app with a key of its own that isn't open: open it.
  const own = Object.values(ownKeys()).find((o) => o.key === k && (o.path || o.act));
  if (own?.act) { const a = ACTIONS.find((x) => x.id === own.act); if (a) runAction(actNow(a)); return; }
  if (own) { close(); invoke('switch_open_pin', { path: own.path }); }
}
const jumpNumber = (n) => jumpKey(n === 10 ? '0' : String(n));

// Giving an app its own key: its little key turns into a question, and the next letter or
// number you press is the one. Esc leaves it; Backspace gives it back to the automatic ones.
let asking = null;
function askKey(it, badge) {
  if (asking) stopAsking();
  asking = { it, badge };
  badge.classList.add('asking');
  badge.textContent = '?';
  $('#sub').textContent = `Press a letter or a number for ${plain(it.name || it.app) || plain(it.title)} · Esc: leave it · ⌫: no key`;
  invoke('switch_capture_key', { on: true }).catch(() => {});
}
function stopAsking() {
  if (!asking) return;
  invoke('switch_capture_key', { on: false }).catch(() => {});
  asking = null;
  render();
}
function gotKey(key) {
  if (!asking) return;
  const { it, badge } = asking;
  const [k] = ownEntry(it) || [it.kind === 'act' ? `act:${it.id}` : appKey(it)];
  if (key === 'Escape') { stopAsking(); return; }
  if (key === 'Backspace' || key === 'Delete') { setOwn(it, k, null); stopAsking(); return; }
  if (!/^[A-Z0-9]$/i.test(key)) {
    badge.classList.remove('nope'); void badge.offsetWidth; badge.classList.add('nope');
    $('#sub').textContent = 'Only a letter or a number (no ⌘, ⌥, ⌃, ⇧, Space, F-keys or Esc)';
    invoke('switch_capture_key', { on: true }).catch(() => {});
    return;
  }
  const K = key.toUpperCase();
  // Yours now: whoever had it lets it go (the app keeps it in the settings).
  setOwn(it, k, { key: K, path: it.kind === 'act' ? '' : (it.path || ''), name: plain(it.name || it.app) || plain(it.title) || '', ...(it.kind === 'act' ? { act: it.id } : {}) });
  // A key of its own pins it, so it's there to open (and here) without opening it first.
  pinIfNew(it);
  stopAsking();
}

// ------------------------------------------------------------------ actions
// What the island's top does, here too: copy text off the screen, screenshots, recording,
// drawing, the desktop, Cat Finder. Each can have a key of its own, like an app.

const ICO = {
  ocr: '<svg viewBox="0 0 24 24"><path d="M4 8V5.5A1.5 1.5 0 0 1 5.5 4H8M16 4h2.5A1.5 1.5 0 0 1 20 5.5V8M20 16v2.5a1.5 1.5 0 0 1-1.5 1.5H16M8 20H5.5A1.5 1.5 0 0 1 4 18.5V16"/><path d="M8 9.5h8M8 12.5h8M8 15.5h5"/></svg>',
  shot: '<svg viewBox="0 0 24 24"><path d="M4 8.5A2 2 0 0 1 6 6.5h1.8l1.4-2h5.6l1.4 2H18a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"/><circle cx="12" cy="12.6" r="3.4"/></svg>',
  area: '<svg viewBox="0 0 24 24"><path d="M4 8V5.5A1.5 1.5 0 0 1 5.5 4H8M16 4h2.5A1.5 1.5 0 0 1 20 5.5V8M20 16v2.5a1.5 1.5 0 0 1-1.5 1.5H16M8 20H5.5A1.5 1.5 0 0 1 4 18.5V16"/><circle cx="12" cy="12" r="3"/></svg>',
  rec: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3.6" fill="currentColor" stroke="none"/></svg>',
  recArea: '<svg viewBox="0 0 24 24"><path d="M4 8V5.5A1.5 1.5 0 0 1 5.5 4H8M16 4h2.5A1.5 1.5 0 0 1 20 5.5V8M20 16v2.5a1.5 1.5 0 0 1-1.5 1.5H16M8 20H5.5A1.5 1.5 0 0 1 4 18.5V16"/><circle cx="12" cy="12" r="3.2" fill="currentColor" stroke="none"/></svg>',
  stop: '<svg viewBox="0 0 24 24"><rect x="6.5" y="6.5" width="11" height="11" rx="2.5" fill="currentColor" stroke="none"/></svg>',
  draw: '<svg viewBox="0 0 24 24"><path d="M4 20l1.2-4.4L15.8 5a2.1 2.1 0 0 1 3 3L8.4 18.8z"/><path d="M13.8 7l3.2 3.2"/></svg>',
  desk: '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="12.5" rx="2"/><path d="M8.5 20.5h7M12 16.5v4"/></svg>',
  finder: '<svg viewBox="0 0 24 24"><path d="M3 8.2a2 2 0 0 1 2-2h1.3l1.4-3.3 1.8 3.3h1.4l1.4-3.3 1.8 3.3H19a2 2 0 0 1 2 2v9.3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M10.4 14.6q1.6 1.2 3.2 0"/></svg>',
  web: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17M12 3.5c2.6 2.4 3.8 5.2 3.8 8.5s-1.2 6.1-3.8 8.5c-2.6-2.4-3.8-5.2-3.8-8.5S9.4 5.9 12 3.5z"/></svg>',
  files: '<svg viewBox="0 0 24 24"><path d="M3 7.5a2 2 0 0 1 2-2h4l2 2.2h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M3 10.5h18"/></svg>',
  play: '<svg viewBox="0 0 24 24"><path d="M8 5.5v13l10.5-6.5z" fill="currentColor" stroke="none"/></svg>',
  pause: '<svg viewBox="0 0 24 24"><rect x="7" y="5.5" width="3.6" height="13" rx="1.2" fill="currentColor" stroke="none"/><rect x="13.4" y="5.5" width="3.6" height="13" rx="1.2" fill="currentColor" stroke="none"/></svg>',
  next: '<svg viewBox="0 0 24 24"><path d="M6 6v12l8.5-6z" fill="currentColor" stroke="none"/><rect x="15.5" y="6" width="2.6" height="12" rx="1" fill="currentColor" stroke="none"/></svg>',
  prev: '<svg viewBox="0 0 24 24"><path d="M18 6v12l-8.5-6z" fill="currentColor" stroke="none"/><rect x="5.9" y="6" width="2.6" height="12" rx="1" fill="currentColor" stroke="none"/></svg>',
  timer: '<svg viewBox="0 0 24 24"><circle cx="12" cy="13.5" r="7.5"/><path d="M12 9.5v4l2.6 1.8M9.5 3h5"/></svg>',
  music: '<svg viewBox="0 0 24 24"><path d="M9 18V5.5l11-2V16"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="17.5" cy="16" r="2.5"/></svg>',
};
const ACTIONS = [
  { id: 'ocr', name: 'Copy text', sub: 'Text off the screen (OCR)', ic: 'ocr', words: 'ocr text copy read grab' },
  { id: 'shot', name: 'Screenshot', sub: 'The whole screen', ic: 'shot', words: 'screenshot capture picture print' },
  { id: 'shot-area', name: 'Area shot', sub: 'Drag around a part', ic: 'area', words: 'screenshot area part region snip capture' },
  { id: 'record', name: 'Record', sub: 'Record the screen', ic: 'rec', words: 'record video screen recording capture' },
  { id: 'record-area', name: 'Record area', sub: 'Record just a part', ic: 'recArea', words: 'record area video part region recording' },
  { id: 'draw', name: 'Draw', sub: 'Draw on the screen', ic: 'draw', words: 'draw pen annotate mark' },
  { id: 'desktop', name: 'Desktop', sub: 'Show the desktop', ic: 'desk', words: 'desktop show hide windows' },
  { id: 'files', name: isMacNow() ? 'Finder' : isLinuxNow() ? 'Files' : 'File Explorer', sub: 'Your files and folders', ic: 'files', words: 'finder files explorer folders documents' },
  // Searchable and keyable, not in the row on top (the row below has them).
  { id: 'finder', name: 'Cat Finder', sub: 'Cat Key’s own file browser', ic: 'finder', words: 'cat finder files browser folders', more: true },
  { id: 'toggle', name: 'Play or pause', sub: 'The music that’s playing', ic: 'play', words: 'play pause music song resume', more: true, media: true },
  { id: 'next', name: 'Next song', sub: 'Skip ahead', ic: 'next', words: 'next song track skip music', more: true, media: true },
  { id: 'prev', name: 'Previous song', sub: 'Go back one', ic: 'prev', words: 'previous back song track music', more: true, media: true },
  { id: 'timer-25', name: 'Focus 25 min', sub: 'A focus timer', ic: 'timer', words: 'timer focus pomodoro 25 minutes', more: true, minutes: 25 },
  { id: 'timer-5', name: 'Timer 5 min', sub: 'A short timer', ic: 'timer', words: 'timer 5 minutes break', more: true, minutes: 5 },
  { id: 'timer-stop', name: 'Stop the timer', sub: 'The focus timer', ic: 'timer', words: 'timer stop cancel end', more: true },
  // Linux: screen recording comes later.
].filter((a) => !(a.media && isMacNow()) && !(isLinuxNow() && a.id.startsWith('record'))).map((a) => ({ ...a, kind: 'act', app: `act:${a.id}` }));
/** While recording, Record and Record area stop it. */
const actNow = (a) => (S.recording && a.id.startsWith('record') ? { ...a, name: 'Stop recording', sub: 'The recording goes to the basket', ic: 'stop', live: true } : a);
function runAction(a) {
  // The music: Cat Spot stays (it's a remote), and shows what plays now.
  if (a.media) { mediaDo(a.id); return; }
  close();
  if (a.minutes) { invoke('timer_start', { minutes: a.minutes, label: '' }).catch(() => {}); invoke('switch_hide').catch(() => {}); return; }
  if (a.id === 'timer-stop') { invoke('timer_stop').catch(() => {}); invoke('switch_hide').catch(() => {}); return; }
  if (a.id === 'desktop' || a.id === 'finder' || a.id === 'files') { invoke('switch_do', { what: a.id }).catch(() => {}); return; }
  invoke('switch_hide').catch(() => {});
  // The island takes it from here (the same as its own buttons), once this is out of the way.
  setTimeout(() => invoke('island_catgpt', { what: S.recording && a.id.startsWith('record') ? 'record' : a.id }).catch(() => {}), 180);
}
function mediaDo(action) {
  if (S.media && action === 'toggle') S.media = { ...S.media, playing: !S.media.playing };
  invoke('media_do', { action }).catch(() => {});
  render();
  setTimeout(() => invoke('media_now').then((m) => { S.media = m || null; render(); }).catch(() => {}), 450);
}
const mmss = (ms) => { const t = Math.max(0, Math.round(ms / 1000)); return `${Math.floor(t / 60)}:${String(t % 60).padStart(2, '0')}`; };
const timerLeft = (t) => (t?.state === 'running' ? Math.max(0, t.endsAt - Date.now()) : t?.leftMs || 0);
/** The row under the actions: what's playing (a little remote), and the focus timer. */
function nowRow() {
  const row = h('div', { class: 'sw-now' });
  if (!isMac() && !hiddenSpot('music')) {
    const m = S.media;
    row.append(h('div', { class: `sw-music${m ? '' : ' none'}` },
      h('span', { class: 'sw-art', style: m?.art ? { backgroundImage: `url("${m.art}")` } : {}, html: m?.art ? '' : ICO.music }),
      h('span', { class: 'sw-mt' }, h('b', { text: m ? m.title || 'Playing' : 'Nothing playing' }), h('small', { text: m ? m.artist || m.app || '' : 'Play something and it shows here' })),
      h('span', { class: 'sw-mbtns' },
        ...[['prev', ICO.prev, 'Previous'], ['toggle', m?.playing ? ICO.pause : ICO.play, m?.playing ? 'Pause' : 'Play'], ['next', ICO.next, 'Next']].map(([a, ic, label]) =>
          h('button', { type: 'button', class: `sw-mb${a === 'toggle' ? ' main' : ''}`, html: ic, title: label, 'aria-label': label, disabled: !m, onclick: (e) => { e.stopPropagation(); mediaDo(a); } })))));
  }
  if (hiddenSpot('timer')) return row;
  const t = S.timer || { state: 'idle' };
  const busy = t.state === 'running' || t.state === 'paused';
  const go = (min) => () => { close(); invoke('timer_start', { minutes: min, label: '' }).catch(() => {}); invoke('switch_hide').catch(() => {}); };
  row.append(h('div', { class: `sw-timer${busy ? ' on' : ''}` },
    h('span', { class: 'sw-tic', html: ICO.timer }),
    h('span', { class: 'sw-mt' }, h('b', { text: busy ? mmss(timerLeft(t)) : 'Focus timer' }), h('small', { text: busy ? (t.state === 'paused' ? 'Paused' : t.label || 'Focusing') : 'Your cat keeps watch' })),
    h('span', { class: 'sw-chips' }, ...(busy
      ? [h('button', { type: 'button', class: 'sw-chip', text: t.state === 'running' ? 'Pause' : 'Go on', onclick: () => invoke(t.state === 'running' ? 'timer_pause' : 'timer_resume').catch(() => {}) }),
        h('button', { type: 'button', class: 'sw-chip', text: 'Stop', onclick: () => invoke('timer_stop').catch(() => {}) })]
      : [5, 15, 25, 50].map((min) => h('button', { type: 'button', class: `sw-chip${min === 25 ? ' strong' : ''}`, text: `${min}`, title: `${min} minutes`, onclick: go(min) }))))));
  return row;
}
const ownOf = (it) => ownEntry(it)?.[1]?.key || '';
/** Anything with a path you gave a key goes on the Cat Taskbar too (unless it's there). */
function pinIfNew(it) {
  if (!it.path || it.kind === 'act' || it.kind === 'web') return;
  const pinned = S.items.some((x) => (x.closed || x.pinned) && (x.path || '').toLowerCase() === it.path.toLowerCase());
  if (pinned) return;
  invoke('switch_pin', { path: it.path, name: plain(it.name || it.app) || plain(it.title) || '', pin: true }).catch(() => {});
}
/** The little key on anything: its key, or + to give it one. */
function keyBadge(it, auto = '') {
  const own = ownOf(it);
  const k = own || auto;
  return h('button', { type: 'button', class: `sw-key${own ? ' own' : ''}${k ? '' : ' none'}`,
    title: k ? `Press ${k}${own ? ' (its own key)' : ''}. Click to give it a key of its own.` : `Click to give it a key of its own${it.path && it.kind !== 'act' ? ' (it goes on the Cat Taskbar too)' : ''}`,
    text: k || '+',
    onclick: (e) => { e.stopPropagation(); askKey(it, e.currentTarget); } });
}
const webUrl = (q) => (/^(https?:\/\/)?[\w-]+(\.[\w-]+)+(:\d+)?(\/\S*)?$/i.test(q) && !/\s/.test(q)
  ? (/^https?:\/\//i.test(q) ? q : `https://${q}`)
  : `https://www.google.com/search?q=${encodeURIComponent(q)}`);

// ------------------------------------------------------------------ finding (beside the pointer)
// Space (or a letter no app has) starts a search, as in a Start menu: the open windows that
// match, then apps, settings and system places, then files and folders.

function score(name, term) {
  const n = name.toLowerCase();
  if (!term) return 0;
  if (n === term) return 100;
  if (n.startsWith(term)) return 80;
  const words = n.split(/[\s\-_.&]+/).filter(Boolean);
  if (words.some((w) => w.startsWith(term))) return 60;
  if (words.map((w) => w[0]).join('').startsWith(term)) return 50;
  const parts = term.split(/\s+/).filter(Boolean);
  if (parts.length > 1 && parts.every((p) => words.some((w) => w.startsWith(p)))) return 58;
  if (n.includes(term)) return 40;
  const flat = (x) => x.replace(/[^a-z0-9]/g, '');
  if (flat(term).length > 2 && flat(n).includes(flat(term))) return 34;
  return 0;
}
let fileTimer = 0;
async function find() {
  const term = S.q.trim().toLowerCase();
  if (!term) { S.found = []; return; }
  if (!S.apps) {
    S.apps = [];
    Promise.all([invoke('catstart_apps', {}).catch(() => null), invoke('catstart_system').catch(() => null)]).then(([apps, sys]) => {
      S.apps = apps || [];
      S.sys = sys || [];
      if (S.q) { rank(); render(); }
    });
  }
  rank();
  clearTimeout(fileTimer);
  if (term.length >= 2) {
    fileTimer = setTimeout(async () => {
      const q = S.q.trim();
      const got = await invoke('catstart_files', { q }).catch(() => null);
      if (S.q.trim() !== q) return;
      S.files = got || [];
      S.fileQ = q;
      rank();
      render();
    }, 160);
  }
}
function rank() {
  const term = S.q.trim().toLowerCase();
  const open = new Set(S.items.map((it) => (it.path || '').toLowerCase()).filter(Boolean));
  const sysNames = new Set((S.sys || []).map((x) => x.name.toLowerCase()));
  const apps = (S.apps || []).filter((a) => !sysNames.has(a.name.toLowerCase()) && !open.has((a.path || '').toLowerCase()))
    .map((a) => [score(a.name, term), a]).filter(([sc]) => sc > 0).sort((x, y) => y[0] - x[0] || x[1].name.localeCompare(y[1].name)).slice(0, 6)
    .map(([, a]) => ({ kind: 'find', what: 'app', name: a.name, path: a.path, sub: 'App' }));
  const sys = (S.sys || []).map((x) => [score(x.name, term) || (x.keys.split(/\s+/).some((w) => w.startsWith(term)) ? 30 : 0), x]).filter(([sc]) => sc > 0)
    .sort((x, y) => y[0] - x[0]).slice(0, 4).map(([, x]) => ({ kind: 'find', what: 'sys', name: x.name, path: x.path, sub: x.kind, icon: x.icon }));
  const files = (S.files && S.fileQ.toLowerCase() === term ? S.files : []).slice(0, 8)
    .map((f) => ({ kind: 'find', what: f.dir ? 'folder' : 'file', name: f.name, path: f.path, sub: f.path.replace(/[\\/][^\\/]*$/, ''), dir: f.dir }));
  let acts = ACTIONS.map((a) => [Math.max(score(a.name, term), a.words.split(' ').some((w) => w.startsWith(term)) ? 45 : 0), a]).filter(([sc]) => sc > 0)
    .sort((x, y) => y[0] - x[0]).slice(0, 4).map(([, a]) => actNow(a));
  // "timer 10", "10 min", "focus 45": a timer that long.
  const tm = term.match(/^(?:timer|focus)?\s*(\d{1,3})\s*(?:m|min|mins|minutes?)?$/) || term.match(/^(?:timer|focus)\s+(\d{1,3})/);
  if (tm && (/timer|focus|m/.test(term)) && +tm[1] > 0 && +tm[1] <= 600) {
    acts = [{ id: `timer-${tm[1]}`, name: `Start a ${tm[1]}-minute timer`, sub: 'The focus timer', ic: 'timer', kind: 'act', app: `act:timer-${tm[1]}`, minutes: +tm[1] }, ...acts.filter((a) => !a.minutes)];
  }
  const placeSeen = new Set(files.map((f) => f.path.toLowerCase()));
  const places = (S.places || []).filter((p) => !placeSeen.has(p.path.toLowerCase())).map((p) => [score(p.label, term), p]).filter(([sc]) => sc > 0)
    .sort((x, y) => y[0] - x[0]).slice(0, 3).map(([, p]) => ({ kind: 'find', what: 'place', name: p.label, path: p.path, sub: p.path, dir: true }));
  const q = S.q.trim();
  const web = q ? [{ kind: 'web', what: 'web', name: webUrl(q).startsWith('https://www.google.com/search') ? `Search the web for “${q}”` : `Go to ${q}`, sub: 'In your browser', path: '', url: webUrl(q) }] : [];
  S.found = [...acts, ...apps, ...places, ...sys, ...files, ...web];
}
const FOLDER = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 7.5a2 2 0 0 1 2-2h4l2 2.2h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>';
const FILE = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 3h7l5 5v11a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/><path d="M14 3v5h5"/></svg>';
const GEAR = '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="3"/><path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M5.3 18.7l2.1-2.1M16.6 7.4l2.1-2.1"/></svg>';
function foundIcon(f) {
  if (f.kind === 'act') return h('span', { class: `sw-ico glyph act${f.live ? ' live' : ''}`, html: ICO[f.ic] });
  if (f.kind === 'web') return h('span', { class: 'sw-ico glyph', html: ICO.web });
  if (f.what === 'folder' || f.what === 'place') return h('span', { class: 'sw-ico glyph', html: FOLDER });
  const from = f.what === 'sys' ? f.icon : f.path;
  const key = `p:${(from || '').toLowerCase()}`;
  if (S.icons[key]) return h('img', { class: 'sw-ico', src: S.icons[key], alt: '' });
  const ph = h('span', { class: 'sw-ico glyph', 'data-pkey': key, html: f.what === 'sys' ? GEAR : f.what === 'file' ? FILE : '' });
  if (f.what === 'app') { ph.classList.add('letter'); ph.classList.remove('glyph'); ph.style.background = colorFor(f.name.toLowerCase()); ph.textContent = (f.name[0] || '?').toUpperCase(); }
  if (from && !(key in S.icons)) {
    S.icons[key] = null;
    invoke('appdock_icon', { path: from, window: null }).then((url) => {
      if (!url) return;
      S.icons[key] = url;
      list.querySelectorAll(`[data-pkey="${CSS.escape(key)}"]`).forEach((e) => e.replaceWith(h('img', { class: 'sw-ico', src: url, alt: '' })));
    }).catch(() => {});
  }
  return ph;
}
const SECTION = { act: 'Actions', app: 'Apps', place: 'Places', sys: isMacNow() ? 'Settings' : 'Settings and Control Panel', file: 'Files and folders', folder: 'Files and folders', web: 'The web' };
function isMacNow() { return /Macintosh|Mac OS X/i.test(navigator.userAgent); }
function isLinuxNow() { return /Linux/i.test(navigator.userAgent) && !/Android/i.test(navigator.userAgent); }
function startFinding(first = '') {
  search.focus();
  if (first) { search.value = first; S.q = first; S.sel = 0; find(); render(); }
}

// ------------------------------------------------------------------ drawing

function render() {
  const keys = withKeys();
  const near = S.how === 'center';
  root.dataset.how = near ? 'center' : keys ? 'keys' : 'spot';
  $('#search-wrap').hidden = !keys;
  search.placeholder = near ? 'Search apps, actions, folders, files and the web' : 'Type to find a window';
  root.classList.toggle('finding', near && (document.activeElement === search || !!S.q));
  // In the middle, before a search: the open apps as a grid of tiles.
  const grid = near && !S.q;
  list.classList.toggle('grid', grid);
  $('#title').textContent = near ? (S.q ? 'Results' : 'Cat Spot') : isMac() ? 'Your apps' : 'Your windows';
  $('#acts').hidden = isMac() || near;
  S.nums = numbers(S.items);
  const shown = S.items.filter((it) => matches(it, S.q));
  const found = near && S.q ? S.found : [];
  S.shown = [...shown, ...found];
  $('#count').textContent = String(shown.filter((it) => !it.closed).length);
  $('#count').title = 'Open windows';
  $('#sub').textContent = near
    ? (S.q ? `${shown.length + found.length - (found.some((f) => f.kind === 'web') ? 1 : 0)} found` : 'Press a key, or just start typing')
    : keys
    ? (S.q ? `${shown.length} found` : 'Pick one, or type to find it')
    : (isMac() ? 'Click one to bring it to the front' : 'Click one to jump to it');
  if (S.sel >= S.shown.length) S.sel = S.shown.length - 1;
  list.textContent = '';
  if (!shown.length && !found.length && !(near && S.q && (S.apps === null || S.fileQ.toLowerCase() !== S.q.trim().toLowerCase()))) {
    list.append(h('div', { class: 'sw-empty' },
      h('b', { text: S.q ? 'Nothing by that name' : (isMac() ? 'No other apps open' : 'No other windows open') }),
      h('span', { text: S.q ? 'Try another word.' : 'Everything is tidy. Purr.' })));
  }
  const tool = (cls, html, label, fn) => h('button', {
    class: `sw-x ${cls}`, type: 'button', html, 'aria-label': label, title: label,
    onclick: (e) => { e.stopPropagation(); fn(); },
  });
  // In the middle, before a search: the island's actions in a row on top.
  if (grid) {
    const tools = ACTIONS.filter((a) => !a.more && !hiddenSpot(a.id));
    if (tools.length) list.append(h('div', { class: 'sw-acts-row', style: { gridTemplateColumns: `repeat(${Math.max(tools.length, 6)}, minmax(0, 1fr))` } }, ...tools.map((a0) => {
      const a = actNow(a0);
      return h('button', { type: 'button', class: `sw-actt${a.live ? ' live' : ''}`, title: `${a.name}: ${a.sub}`, onclick: () => runAction(a) },
        h('span', { class: 'sw-actt-ic', html: ICO[a.ic] }), h('b', { text: a.name }), keyBadge(a0));
    })));
    const now = nowRow();
    if (now.childElementCount) list.append(now);
    if (shown.some((it) => !it.closed)) list.append(h('div', { class: 'sw-sec', text: isMac() ? 'Open apps' : 'Open windows' }));
  }
  let pinsHead = false;
  shown.forEach((it, i) => {
    const { main, sub } = lines(it);
    if (it.closed && !pinsHead) {
      pinsHead = true;
      list.append(h('div', { class: 'sw-sec', text: 'Pinned, not open' }));
    }
    if (grid) {
      const tile = h('div', {
        class: `sw-row sw-tile${i === S.sel ? ' sel' : ''}${it.min ? ' min' : ''}${it.closed ? ' closed' : ''}${it.front ? ' front' : ''}`, role: 'option', 'aria-selected': String(i === S.sel),
        'data-id': it.id, style: { '--i': Math.min(i, 12) }, title: [plain(it.app), plain(it.title)].filter(Boolean).join(' · '),
        onclick: () => jump(it), onmouseenter: () => select(i, false),
        onauxclick: (e) => { if (e.button === 1 && it.canClose) { e.preventDefault(); closeIt(it, tile); } },
      },
      iconEl(it),
      h('span', { class: 'sw-tx' }, h('b', { text: plain(it.app) || main }), h('small', { text: plain(it.title) && plain(it.title) !== plain(it.app) ? plain(it.title) : (it.closed ? 'Pinned' : it.min ? 'Minimised' : '') })),
      h('button', { type: 'button', class: `sw-key${isOwn(it) ? ' own' : ''}${numOf(it) ? '' : ' none'}`,
        title: numOf(it) ? `Press ${numText(numOf(it))}${isOwn(it) ? ' (its own key)' : ''}. Click to give it a key of its own.` : 'Click to give it a key of its own',
        text: numOf(it) ? numText(numOf(it)) : '+',
        onclick: (e) => { e.stopPropagation(); askKey(it, e.currentTarget); } }),
      it.canClose ? tool('sw-close', X, isMac() ? `Quit ${plain(it.app)}` : `Close ${main}`, () => closeIt(it, tile)) : null);
      list.append(tile);
      return;
    }
    const row = h('div', {
      class: `sw-row${i === S.sel ? ' sel' : ''}${it.min ? ' min' : ''}${it.closed ? ' closed' : ''}${it.front ? ' front' : ''}`, role: 'option', 'aria-selected': String(i === S.sel),
      'data-id': it.id, style: { '--i': Math.min(i, 10) }, title: plain(it.title) || plain(it.app),
      onclick: () => jump(it), onmouseenter: () => select(i, false),
      onauxclick: (e) => { if (e.button === 1 && it.canClose) { e.preventDefault(); closeIt(it, row); } },
    },
    iconEl(it),
    h('span', { class: 'sw-tx' }, h('b', {}, marked(main, S.q)), sub ? h('small', {}, marked(sub, S.q)) : null),
    it.front ? h('span', { class: 'sw-badge', text: 'In front' }) : null,
    h('button', { type: 'button', class: `sw-key${isOwn(it) ? ' own' : ''}${numOf(it) ? '' : ' none'}`,
      title: numOf(it) ? `Press ${numText(numOf(it))} while this is open${isOwn(it) ? ' (its own key)' : ''}. Click to give it a key of its own.` : 'Click to give it a key of its own',
      text: numOf(it) ? numText(numOf(it)) : '+',
      onclick: (e) => { e.stopPropagation(); askKey(it, e.currentTarget); } }),
    h('span', { html: PAW, style: { display: 'contents' } }),
    !isMac() && !it.closed && !it.min ? tool('sw-min', MIN, `Minimise ${main}`, () => { row.classList.add('min'); invoke('switch_minimize', { id: it.id }); }) : null,
    !isMac() && it.path ? tool(`sw-pin${it.pinned ? ' on' : ''}`, PIN, it.pinned ? `Unpin ${plain(it.app)} from the taskbar` : `Pin ${plain(it.app)} to the taskbar`,
      () => invoke('switch_pin', { path: it.path, name: plain(it.app) || main, pin: !it.pinned })) : null,
    it.canClose ? tool('sw-close', X, isMac() ? `Quit ${plain(it.app)}` : `Close ${main}`, () => closeIt(it, row)) : null);
    list.append(row);
  });
  let head = '';
  found.forEach((f, j) => {
    const i = shown.length + j;
    const sec = SECTION[f.kind === 'act' ? 'act' : f.what];
    if (sec !== head) { head = sec; list.append(h('div', { class: 'sw-sec', text: sec })); }
    // Anything you can open again (an app, a folder, a file, an action) can have its own key.
    const keyable = f.kind === 'act' || (f.kind === 'find' && f.what !== 'sys' && f.path);
    list.append(h('div', {
      class: `sw-row found${f.kind === 'web' ? ' web' : ''}${i === S.sel ? ' sel' : ''}`, role: 'option', 'aria-selected': String(i === S.sel), style: { '--i': Math.min(i, 10) }, title: f.url || f.path || f.sub || '',
      onclick: () => jump(f), onmouseenter: () => select(i, false) },
    foundIcon(f),
    h('span', { class: 'sw-tx' }, h('b', {}, marked(f.name, S.q)), f.sub ? h('small', { text: f.sub }) : null),
    keyable ? keyBadge(f) : null,
    h('span', { html: PAW, style: { display: 'contents' } })));
  });
  if (near && S.q && S.q.trim().length >= 2 && S.fileQ.toLowerCase() !== S.q.trim().toLowerCase()) list.append(h('div', { class: 'sw-sec busy', text: 'Looking through your folders…' }));
  const foot = $('#foot');
  foot.textContent = '';
  if (near) {
    const hint = (keysTx, label) => h('span', { class: 'sw-hint' }, ...keysTx.map((k) => h('kbd', { text: k })), h('span', { text: label }));
    if (S.q) foot.append(hint(['↑', '↓'], 'pick'), hint(['Enter'], 'open'), hint(['Esc'], 'back to your apps'));
    else foot.append(
      hint(['A', '1'], 'its app'),
      hint(['←', '→', '↑', '↓'], 'move'),
      hint(['Enter'], 'open'),
      hint(['Space'], 'search'),
      hint(['Esc'], 'close'));
  } else if (keys) {
    foot.append(h('kbd', { text: '↑' }), h('kbd', { text: '↓' }), ' pick ·', h('kbd', { text: 'Enter' }), ' jump ·', h('kbd', { text: 'Esc' }), ' close');
  } else {
    foot.append(isMac() ? 'Click, or press its key · click a key to give it one for good' : 'Click, or press its key · click a key to give it one for good · move away to close');
  }
}

/** How many tiles a row of the grid holds (as drawn). */
function gridCols() {
  const tiles = [...list.querySelectorAll('.sw-tile')];
  if (tiles.length < 2) return 1;
  const top = tiles[0].offsetTop;
  const n = tiles.findIndex((t) => t.offsetTop !== top);
  return n < 0 ? tiles.length : n;
}

function select(i, scroll = true) {
  if (i === S.sel) return;
  S.sel = i;
  list.querySelectorAll('.sw-row').forEach((r, n) => {
    r.classList.toggle('sel', n === i);
    r.setAttribute('aria-selected', String(n === i));
  });
  if (scroll) list.querySelectorAll('.sw-row')[i]?.scrollIntoView({ block: 'nearest' });
  // (rows are numbered across the windows and what a search found)
}

function origin(at) {
  const x = at.includes('left') ? '0%' : at.includes('right') ? '100%' : '50%';
  const y = at.startsWith('top') ? '0%' : at.startsWith('bottom') ? '100%' : at === 'center' ? '30%' : '50%';
  root.style.setProperty('--ox', x);
  root.style.setProperty('--oy', y);
  root.dataset.side = x === '0%' ? 'left' : x === '100%' ? 'right' : 'center';
}

// ------------------------------------------------------------------ open, update, close

function open(p) {
  if (!p) return;
  S.gen = p.gen;
  S.how = p.how;
  S.at = p.at || 'top-left';
  S.items = p.items || [];
  S.icons = { ...S.icons, ...(p.icons || {}) };
  S.platform = p.platform || 'windows';
  S.q = '';
  S.found = [];
  S.files = null;
  S.fileQ = '';
  search.value = '';
  search.blur();
  // With the keys, start on the window before this one (like Alt+Tab); with the mouse, on none.
  S.sel = withKeys() ? Math.max(0, S.items.findIndex((it) => !it.front && !it.closed)) : -1;
  if (withKeys() && !S.items.length) S.sel = -1;
  origin(S.at);
  root.classList.remove('on', 'off');
  render();
  void root.offsetWidth;
  root.classList.add('on');
  cat.setMood('happy');
  setTimeout(() => cat.setMood('awake'), 900);
  invoke('switch_ready', { gen: p.gen });
  if (S.how === 'keys') setTimeout(() => search.focus(), 30);
  // Beside the pointer: the keyboard is the panel's (an app's key, Space to search), not the box's.
  if (S.how === 'center') setTimeout(() => { window.focus(); search.blur(); root.focus?.(); }, 30);
  // Your keys and what's hidden, as the settings have them now.
  loadSpot().then(() => { S.nums = numbers(S.items); render(); });
  // Recording now? (Record says Stop then.) And the places (Downloads, Documents…) for a search.
  if (S.how === 'center') {
    invoke('catgpt_rec_state').then((r) => { const on = !!r?.on; if (on !== !!S.recording) { S.recording = on; render(); } }).catch(() => {});
    if (!isMac()) invoke('media_now').then((m) => { S.media = m || null; if (!S.q) render(); }).catch(() => {});
    invoke('dock_info').then((d) => { S.timer = d?.timer || null; if (!S.q) render(); }).catch(() => {});
    if (!S.places) invoke('finder_places').then((pl) => { S.places = pl || []; }).catch(() => { S.places = []; });
  }
  // The app list for a search, fetched ahead so the first letter finds apps at once.
  if (S.how === 'center' && !S.apps) {
    S.apps = [];
    Promise.all([invoke('catstart_apps', {}).catch(() => null), invoke('catstart_system').catch(() => null)]).then(([apps, sys]) => { S.apps = apps || []; S.sys = sys || []; });
  }
}

function update(p) {
  if (!p) return;
  S.items = p.items || [];
  S.icons = { ...S.icons, ...(p.icons || {}) };
  render();
}

function addIcons(map) {
  Object.assign(S.icons, map || {});
  for (const [key, url] of Object.entries(map || {})) {
    list.querySelectorAll(`.sw-ico.letter[data-key="${CSS.escape(key)}"]`).forEach((e) => e.replaceWith(h('img', { class: 'sw-ico', src: url, alt: '' })));
  }
}

function close() {
  if (asking) { invoke('switch_capture_key', { on: false }).catch(() => {}); asking = null; }
  root.classList.remove('on');
  root.classList.add('off');
}

function jump(it) {
  if (!it) return;
  close();
  if (it.kind === 'act') { runAction(it); return; }
  if (it.kind === 'web') { invoke('catstart_open', { path: it.url }).catch(() => {}); invoke('switch_hide').catch(() => {}); return; }
  if (it.kind === 'find') { invoke('catstart_open', { path: it.path }).catch(() => {}); invoke('switch_hide').catch(() => {}); return; }
  if (it.closed) { invoke('switch_open_pin', { path: it.path }); return; }
  invoke('switch_to', { id: it.id, reopen: !!(isMac() && it.min) });
}

function closeIt(it, row) {
  row?.classList.add('closing');
  invoke('switch_close_window', { id: it.id });
}

// ------------------------------------------------------------------ the keys (opened with a shortcut)

search.addEventListener('input', () => {
  S.q = search.value.trim();
  S.sel = 0;
  if (S.how === 'center') find();
  render();
});
search.addEventListener('focus', () => { if (S.how === 'center') root.classList.add('finding'); });
search.addEventListener('blur', () => { if (S.how === 'center' && !S.q) root.classList.remove('finding'); });

document.addEventListener('keydown', (e) => {
  // Asking for an app's own key (and this window has the keyboard).
  if (asking) { e.preventDefault(); e.stopPropagation(); if (!['Shift', 'Control', 'Alt', 'Meta', 'CapsLock'].includes(e.key)) gotKey(e.key.length === 1 && /[a-z0-9]/i.test(e.key) && !(e.metaKey || e.ctrlKey || e.altKey) ? e.key : e.key.length === 1 ? 'other' : e.key); return; }
  if (!withKeys()) return;
  const n = S.shown.length;
  const typing = document.activeElement === search;
  // Beside the pointer, before a search: a letter or number is an app's key, Space searches.
  if (S.how === 'center' && !typing && !e.metaKey && !e.ctrlKey && !e.altKey) {
    if (e.key === ' ' || e.code === 'Space') { e.preventDefault(); startFinding(); render(); return; }
    if (/^[a-z0-9]$/i.test(e.key)) {
      e.preventDefault();
      const k = e.key.toUpperCase();
      const has = S.items.some((x) => numOf(x) === k) || Object.values(ownKeys()).some((o) => o.key === k && (o.path || o.act));
      if (has) jumpKey(k); else startFinding(e.key);
      return;
    }
  }
  if (e.key === 'Escape') {
    e.preventDefault();
    if (S.q) { search.value = ''; S.q = ''; S.sel = 0; S.found = []; if (S.how === 'center') search.blur(); render(); } else if (S.how === 'center' && typing) { search.blur(); render(); } else { close(); invoke('switch_hide'); }
  } else if (list.classList.contains('grid') && ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(e.key)) {
    // The grid: left and right step, up and down go a whole row.
    e.preventDefault();
    if (!n) return;
    const cols = gridCols();
    const d = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -cols, ArrowDown: cols }[e.key];
    const at = S.sel < 0 ? 0 : S.sel + d;
    select(Math.max(0, Math.min(n - 1, at)));
  } else if (e.key === 'ArrowDown' || (e.key === 'Tab' && !e.shiftKey)) {
    e.preventDefault();
    if (n) select((S.sel + 1) % n);
  } else if (e.key === 'ArrowUp' || (e.key === 'Tab' && e.shiftKey)) {
    e.preventDefault();
    if (n) select((S.sel - 1 + n) % n);
  } else if (e.key === 'Enter') {
    e.preventDefault();
    jump(S.shown[Math.max(0, S.sel)]);
  } else if (/^[0-9]$/.test(e.key) && !S.q && S.how === 'keys') {
    e.preventDefault();
    jumpKey(e.key);
  } else if (e.key === 'Delete' && S.shown[S.sel]?.canClose && !S.q && !typing) {
    e.preventDefault();
    closeIt(S.shown[S.sel], list.querySelectorAll('.sw-row')[S.sel]);
  }
});

// ------------------------------------------------------------------ from Rust

listen('ck://switch-open', (e) => { open(e.payload); setTimeout(glass.fit, 60); });
const glass = glassWindow('#panel', 20);
listen('ck://switch-items', (e) => { update(e.payload); setTimeout(glass.fit, 60); });
listen('ck://switch-icons', (e) => addIcons(e.payload));
loadSpot();
listen('ck://timer', (e) => { S.timer = e.payload || null; if (S.how === 'center' && !S.q && root.classList.contains('on')) render(); });
listen('ck://switch-close', () => close());
// In the middle: a click in the clear room around the panel is a click elsewhere.
root.addEventListener('pointerdown', (e) => {
  if (S.how === 'center' && !e.target.closest('.sw-panel')) { close(); invoke('switch_hide').catch(() => {}); }
});
// A number key while the switcher is open under the pointer (Cat Key's keyboard hears it).
listen('ck://switch-number', (e) => (typeof e.payload === 'number' ? jumpNumber(e.payload) : jumpKey(e.payload)));
// The key you pressed for an app's own key (Cat Key's keyboard heard it).
listen('ck://switch-capture', (e) => gotKey(String(e.payload)));
invoke('switch_state').then((p) => { if (p) { open(p); } });

// Show the desktop, or Cat Finder, from the panel's header (Windows).
for (const [id, what] of [['go-desk', 'desktop'], ['go-finder', 'finder']]) {
  document.getElementById(id)?.addEventListener('click', () => { if (window.__TAURI__) window.__TAURI__.core.invoke('switch_do', { what }).catch(() => {}); });
}
