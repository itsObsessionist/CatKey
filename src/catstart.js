// Cat Start: what the Cat Taskbar's Start button (and the Windows key alone) opens. A cat's
// eye at the top that blinks and watches the pointer, a search box (type anywhere), your
// pinned apps, recent files, every app A–Z, and power. Rust lists the apps and files, opens
// them and puts the window above the taskbar; this page draws it all.

import { Mascot } from './mascot.js';
import { glassWindow } from './glass.js';
import { sounds, setSoundsEnabled, setSoundParts, setSoundVolume } from './sound.js';
import { showToolKeys } from './nudge.js';

const T = window.__TAURI__;
const MOCK = !T;
// A Mac (in a browser: ?mac): Finder, System Settings and Activity Monitor instead of Windows' own.
const MAC = T ? /Macintosh|Mac OS X/i.test(navigator.userAgent) : /[?&]mac\b/.test(location.search);
const SYS = MAC
  ? { settings: '/System/Applications/System Settings.app', taskmgr: '/System/Applications/Utilities/Activity Monitor.app', files: '/System/Library/CoreServices/Finder.app' }
  : { settings: 'ms-settings:', taskmgr: 'taskmgr.exe', files: 'explorer.exe' };
const invoke = (cmd, args) => (T ? T.core.invoke(cmd, args) : Promise.resolve(window.__startMock?.(cmd, args) ?? null));
const listen = (ev, fn) => (T ? T.event.listen(ev, fn) : null);
const $ = (s, el = document) => el.querySelector(s);

const S = { pins: [], recent: [], apps: null, sys: [], files: null, fileQ: '', view: 'home', q: '', sel: 0, results: [], icons: new Map(), calm: false };
const main = $('#main');
const q = $('#q');
const menu = $('#menu');
const start = $('#start');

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

const ICON = {
  chev: '<svg class="i" viewBox="0 0 24 24"><path d="M9 6l6 6-6 6"/></svg>',
  back: '<svg class="i" viewBox="0 0 24 24"><path d="M15 6l-6 6 6 6"/></svg>',
  web: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17M12 3.5c3 3 3 14 0 17M12 3.5c-3 3-3 14 0 17"/></svg>',
  gear: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M12 3v2.5M12 18.5V21M5.6 5.6l1.8 1.8M16.6 16.6l1.8 1.8M3 12h2.5M18.5 12H21M5.6 18.4l1.8-1.8M16.6 7.4l1.8-1.8"/></svg>',
  store: '<svg viewBox="0 0 24 24"><path d="M5 8h14l-1 12H6z"/><path d="M9 8a3 3 0 0 1 6 0"/></svg>',
  folder: '<svg viewBox="0 0 24 24"><path d="M3.5 7a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/></svg>',
  finder: '<svg viewBox="0 0 24 24"><path d="M3.5 8a2 2 0 0 1 2-2h1.2l1.2-3 1.6 3h1l1.2-3 1.6 3H18.5a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/><path d="M9.5 13.5q2.5 2 5 0"/></svg>',
  lock: '<svg class="i" viewBox="0 0 24 24"><rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/></svg>',
  moon: '<svg class="i" viewBox="0 0 24 24"><path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z"/></svg>',
  out: '<svg class="i" viewBox="0 0 24 24"><path d="M15 4h3a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2h-3"/><path d="M10 8l-4 4 4 4M6 12h10"/></svg>',
  restart: '<svg class="i" viewBox="0 0 24 24"><path d="M4 12a8 8 0 1 0 2.4-5.7"/><path d="M4 4v4h4"/></svg>',
  power: '<svg class="i" viewBox="0 0 24 24"><path d="M12 3v8"/><path d="M6.3 6.6a8 8 0 1 0 11.4 0"/></svg>',
  pin: '<svg class="i" viewBox="0 0 24 24"><path d="M9 4h6l-1 6 4 3v2H6v-2l4-3z"/><path d="M12 15v6"/></svg>',
  unpin: '<svg class="i" viewBox="0 0 24 24"><path d="M9 4h6l-1 6 4 3v2H6v-2l4-3z"/><path d="M12 15v6M4 4l16 16"/></svg>',
  dock: '<svg class="i" viewBox="0 0 24 24"><rect x="3" y="15" width="18" height="5" rx="2"/><path d="M7 15V9M12 15V6M17 15V11"/></svg>',
  open: '<svg class="i" viewBox="0 0 24 24"><path d="M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/></svg>',
  panel: '<svg viewBox="0 0 24 24"><rect x="3.5" y="4.5" width="17" height="15" rx="2.5"/><path d="M7.5 9h3M7.5 13h3M7.5 17h3M14 8.5v2M14 12.5v5M17 8.5v6M17 16.5v1"/></svg>',
  tool: '<svg viewBox="0 0 24 24"><path d="M14.5 5.5a4 4 0 0 0-5 5l-5 5a1.8 1.8 0 0 0 2.5 2.5l5-5a4 4 0 0 0 5-5l-2.5 2.5-2.5-.5-.5-2.5z"/></svg>',
  shield: '<svg viewBox="0 0 24 24"><path d="M12 3.5l7 2.5v5.5c0 4.5-3 7.8-7 9-4-1.2-7-4.5-7-9V6z"/></svg>',
  win: '<svg class="i" viewBox="0 0 24 24"><rect x="4" y="4" width="7" height="7" rx="1.2"/><rect x="13" y="4" width="7" height="7" rx="1.2"/><rect x="4" y="13" width="7" height="7" rx="1.2"/><rect x="13" y="13" width="7" height="7" rx="1.2"/></svg>',
  gearI: '<svg class="i" viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M12 2.5v2.6M12 18.9v2.6M4.6 4.6l1.9 1.9M17.5 17.5l1.9 1.9M2.5 12h2.6M18.9 12h2.6M4.6 19.4l1.9-1.9M17.5 6.5l1.9-1.9"/></svg>',
  panelI: '<svg class="i" viewBox="0 0 24 24"><rect x="3.5" y="4.5" width="17" height="15" rx="2.5"/><path d="M7.5 9h3M7.5 13h3M7.5 17h3M14 8.5v2M14 12.5v5M17 8.5v6M17 16.5v1"/></svg>',
  folderI: '<svg class="i" viewBox="0 0 24 24"><path d="M3.5 7a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/></svg>',
  pulseI: '<svg class="i" viewBox="0 0 24 24"><rect x="3.5" y="4.5" width="17" height="15" rx="3"/><path d="M6.5 13h2.5l1.5-3 2.5 6 1.5-3h3"/></svg>',
  termI: '<svg class="i" viewBox="0 0 24 24"><rect x="3.5" y="4.5" width="17" height="15" rx="3"/><path d="M7.5 10l3 2.5-3 2.5M12.5 15.5h4"/></svg>',
};

// ------------------------------------------------------------------ colours, sounds, the cat

let avatar = null;
function dress() {
  let u = {};
  try { u = JSON.parse(localStorage.getItem('catkey.ui.now') || 'null') || {}; } catch { /* defaults */ }
  const v = u.vars || {};
  for (const k of ['--ac', '--act', '--acs', '--glow']) if (v[k]) document.documentElement.style.setProperty(k, v[k]);
  S.calm = !!u.calm;
  document.documentElement.classList.toggle('calm', S.calm);
  document.documentElement.classList.toggle('glass', (u.surface || 'black') !== 'black');
  setSoundsEnabled(u.sounds !== false);
  setSoundParts(u.soundParts || {});
  setSoundVolume(u.soundVolume ?? 25);
  $('#who').textContent = u.name || 'Mochi';
  if (!avatar) avatar = new Mascot($('#avatar'), { size: 40, look: u.look || null });
  else if (u.look) avatar.setLook(u.look);
}
dress();
window.addEventListener('storage', (e) => { if (!e.key || e.key === 'catkey.ui.now') dress(); });
// The app also says so straight away when your cat or its colour changes (a window that's
// hidden can miss the storage event), and a window that comes up checks again.
window.__TAURI__?.event.listen('ck://look', () => dress());
window.addEventListener('focus', () => dress());
document.addEventListener('visibilitychange', () => { if (!document.hidden) dress(); });

// ------------------------------------------------------------------ the eye

const eye = $('#eye');
const looks = [...document.querySelectorAll('#eye .look')];
const pupils = [...document.querySelectorAll('#eye .pupil')];
function blink(slow) {
  if (S.calm) return;
  eye.classList.remove('open');
  eye.classList.add('shut');
  setTimeout(() => { eye.classList.add('open'); eye.classList.remove('shut'); }, slow ? 420 : 130);
}
(function blinks() { setTimeout(() => { if (!document.hidden) blink(Math.random() < 0.15); blinks(); }, 3200 + Math.random() * 4200); })();
let movedAt = 0;
document.addEventListener('pointermove', (e) => {
  movedAt = performance.now();
  const r = eye.getBoundingClientRect();
  const cx = r.left + r.width / 2, cy = r.top + r.height / 2;
  const dx = e.clientX - cx, dy = e.clientY - cy;
  const d = Math.hypot(dx, dy) || 1;
  const k = Math.min(1, d / 260);
  const t = `translate(${((dx / d) * 11 * k).toFixed(1)}px, ${((dy / d) * 6 * k).toFixed(1)}px)`;
  for (const l of looks) l.style.transform = t;
});
// Round cat pupils: wide and round when something catches its eye, a thin slit while you
// type, and a soft round middle otherwise. They glide there (a little overshoot, like a
// real cat's), and when the pointer rests the eyes glance left, then right.
const PUP = { rx: 10, ry: 11, vx: 0, vy: 0, tx: 10, ty: 11, raf: 0 };
const PUPIL = { rest: [10, 11], wide: [16.5, 17], slit: [3, 17] };
function drawPupil() { for (const p of pupils) { p.setAttribute('rx', PUP.rx.toFixed(2)); p.setAttribute('ry', PUP.ry.toFixed(2)); } }
function stepPupil() {
  // a gentle spring: quick, with a soft overshoot
  for (const [k, v, t] of [['rx', 'vx', 'tx'], ['ry', 'vy', 'ty']]) {
    PUP[v] = PUP[v] * 0.72 + (PUP[t] - PUP[k]) * 0.16;
    PUP[k] += PUP[v];
  }
  drawPupil();
  const still = Math.abs(PUP.tx - PUP.rx) < 0.05 && Math.abs(PUP.ty - PUP.ry) < 0.05 && Math.abs(PUP.vx) + Math.abs(PUP.vy) < 0.02;
  PUP.raf = still ? 0 : requestAnimationFrame(stepPupil);
}
function pupilTo(kind) {
  [PUP.tx, PUP.ty] = PUPIL[kind];
  if (S.calm) { PUP.rx = PUP.tx; PUP.ry = PUP.ty; drawPupil(); return; }
  if (!PUP.raf) PUP.raf = requestAnimationFrame(stepPupil);
}
const restPupil = () => pupilTo(S.q.trim() ? 'slit' : 'rest');
drawPupil();
main.addEventListener('pointerover', (e) => { if (e.target.closest('.tile, .row, .best, .chip')) pupilTo('wide'); });
main.addEventListener('pointerout', (e) => { if (e.target.closest('.tile, .row, .best, .chip')) restPupil(); });
// A glance to each side while the pointer rests.
function glance() {
  if (S.calm || document.hidden || performance.now() - movedAt < 2500 || eye.classList.contains('shut')) return;
  const go = (x) => { for (const l of looks) l.style.transform = `translate(${x}px, 1px)`; };
  go(-10);
  setTimeout(() => go(10), 650);
  setTimeout(() => go(0), 1300);
}
(function glances() { setTimeout(() => { glance(); glances(); }, 4200 + Math.random() * 4800); })();

// ------------------------------------------------------------------ icons

const SPECIAL = { 'ms-settings:': 'gear', 'ms-windows-store:': 'store', 'catkey:finder': 'finder' };
const KIND_ICON = { Settings: 'gear', 'Control Panel': 'panel', Tool: 'tool', Folder: 'folder' };
const sysOf = (path) => (path?.startsWith('sys:') ? S.sys.find((x) => x.path === path) : null);
function iconEl(path, name, dir) {
  const box = h('span', { class: 'ic' });
  if (SPECIAL[path]) { box.append(h('span', { class: 'ph', html: ICON[SPECIAL[path]] })); return box; }
  if (dir) { box.append(h('span', { class: 'ph', html: ICON.folder })); return box; }
  // Windows' own places: the icon of the file behind it, or one drawn for its kind.
  if (path?.startsWith('sys:')) {
    const x = sysOf(path);
    const glyph = path === 'sys:security' ? 'shield' : KIND_ICON[x?.kind] || 'gear';
    if (!x?.icon) { box.append(h('span', { class: 'ph', html: ICON[glyph] })); return box; }
    const got = S.icons.get(x.icon.toLowerCase());
    if (got) { box.append(h('img', { src: got, alt: '' })); return box; }
    box.append(h('span', { class: 'ph', html: ICON[glyph] }));
    if (got === undefined) {
      S.icons.set(x.icon.toLowerCase(), null);
      invoke('appdock_icon', { path: x.icon, window: null }).then((url) => {
        if (!url) return;
        S.icons.set(x.icon.toLowerCase(), url);
        for (const b of document.querySelectorAll(`[data-path="${CSS.escape(path)}"] .ic .ph`)) b.replaceWith(h('img', { src: url, alt: '' }));
      }).catch(() => {});
    }
    return box;
  }
  const key = (path || '').toLowerCase();
  const got = S.icons.get(key);
  if (got) { box.append(h('img', { src: got, alt: '' })); return box; }
  const ph = h('span', { class: 'ph', text: (name || '?').trim().charAt(0).toUpperCase() });
  box.append(ph);
  if (got === undefined && path) {
    S.icons.set(key, null);
    invoke('appdock_icon', { path, window: null }).then((url) => {
      if (!url) return;
      S.icons.set(key, url);
      for (const b of document.querySelectorAll(`[data-path="${CSS.escape(path)}"] .ic .ph`)) b.replaceWith(h('img', { src: url, alt: '' }));
    }).catch(() => {});
  }
  return box;
}

const ago = (s) => (s < 60 ? 'Just now' : s < 3600 ? `${Math.round(s / 60)} min ago` : s < 86400 ? `${Math.round(s / 3600)} h ago` : s < 172800 ? 'Yesterday' : `${Math.round(s / 86400)} days ago`);
const folderOf = (p) => p.replace(/[\\/][^\\/]*$/, '');

// ------------------------------------------------------------------ the views

function open(path) {
  sounds.islandTab?.();
  invoke('catstart_open', { path }).catch(() => {});
}

function tile(a) {
  return h('button', { class: 'tile', type: 'button', 'data-path': a.path, title: a.name, onclick: () => open(a.path),
    oncontextmenu: (e) => { e.preventDefault(); appMenu(a, e); } }, iconEl(a.path, a.name), h('span', { class: 'nm', text: a.name }));
}
function row(a, sub, opts = {}) {
  return h('button', { class: `row${opts.sel ? ' sel' : ''}`, type: 'button', 'data-path': a.path, title: a.path, onclick: () => open(a.path),
    oncontextmenu: opts.app ? (e) => { e.preventDefault(); appMenu(a, e); } : null },
    iconEl(a.path, a.name, a.dir), h('span', { class: 'tx' }, h('b', { text: a.name }), sub ? h('span', { text: sub }) : null));
}

// The way into the system's own places, always at hand: Settings, Control Panel, the files,
// Task Manager, and Windows' own Start for anything Cat Start doesn't have.
const QUICK = MAC
  ? [['gearI', 'System Settings', 'sys:settings'], ['folderI', 'Finder', SYS.files], ['pulseI', 'Activity Monitor', 'sys:activity'], ['termI', 'Terminal', 'sys:terminal']]
  : [['gearI', 'Settings', 'ms-settings:'], ['panelI', 'Control Panel', 'sys:control'], ['folderI', 'File Explorer', SYS.files], ['pulseI', 'Task Manager', SYS.taskmgr], ['win', 'Windows Start', 'win:start']];
function quick() {
  return h('div', { class: 'quick', style: `--n: ${QUICK.length}` }, ...QUICK.map(([ic, text, path]) => h('button', { class: `chip${path === 'win:start' ? ' wstart' : ''}`, type: 'button', title: path === 'win:start' ? 'Windows\u2019 own Start menu' : text,
    html: `${ICON[ic]}<span>${text}</span>`, onclick: () => (path === 'win:start' ? winStart() : open(path)) })));
}
function winStart(q) { sounds.islandTab?.(); invoke('catstart_windows_start', { q: typeof q === 'string' ? q : null }).catch(() => {}); }

function home() {
  const v = h('div', { class: 'view' });
  v.append(quick());
  v.append(h('div', { class: 'hd' }, h('b', { text: 'Pinned' }), h('button', { class: 'pill', type: 'button', html: `All apps ${ICON.chev}`, onclick: () => show('all') })));
  if (S.pins.length) v.append(h('div', { class: 'grid' }, ...S.pins.slice(0, 18).map(tile)));
  else v.append(h('div', { class: 'empty', text: 'Right-click any app in All apps to pin it here.' }));
  v.append(h('div', { class: 'hd' }, h('b', { text: 'Recent' })));
  if (S.recent.length) v.append(h('div', { class: 'recent' }, ...S.recent.slice(0, 6).map((f) => row(f, ago(f.ago)))));
  else v.append(h('div', { class: 'empty', text: 'Files you open show up here.' }));
  return v;
}

function allApps() {
  const v = h('div', { class: 'view az' });
  v.append(h('div', { class: 'hd' }, h('b', { text: 'All apps' }), h('button', { class: 'pill', type: 'button', html: `${ICON.back} Back`, onclick: () => show('home') })));
  if (!S.apps) { v.append(h('div', { class: 'empty', text: 'Finding your apps…' })); loadApps(); return v; }
  let letter = '';
  for (const a of S.apps) {
    const l = /[a-z]/i.test(a.name[0]) ? a.name[0].toUpperCase() : '#';
    if (l !== letter) { letter = l; v.append(h('div', { class: 'letter', text: l })); }
    v.append(row(a, '', { app: true }));
  }
  return v;
}

// Letters and digits only, accents off: "notchpixel" finds NotchPixel, "vs code" finds VS Code.
const flat = (t) => t.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/[^\p{L}\p{N}]+/gu, '');
// One letter wrong, missing, extra or swapped still counts (for words of four letters and up).
function near(a, b) {
  if (Math.abs(a.length - b.length) > 1) return false;
  let i = 0;
  while (i < a.length && i < b.length && a[i] === b[i]) i += 1;
  const ra = a.slice(i), rb = b.slice(i);
  return ra.slice(1) === rb.slice(1) || ra.slice(1) === rb || ra === rb.slice(1) || (ra[0] === rb[1] && ra[1] === rb[0] && ra.slice(2) === rb.slice(2));
}
function score(name, term) {
  const n = name.toLowerCase();
  if (n === term) return 100;
  if (n.startsWith(term)) return 80;
  const words = n.split(/[\s\-_.&]+/).filter(Boolean);
  if (words.some((w) => w.startsWith(term))) return 60;
  const initials = words.map((w) => w[0]).join('');
  if (initials.startsWith(term)) return 50;
  if (n.includes(term)) return 40;
  // Spaces and marks aside ("notch pixel" finds NotchPixel).
  const fn = flat(n), ft = flat(term);
  if (ft && fn.startsWith(ft)) return 70;
  // Several words, in any order ("code visual").
  const parts = term.split(/\s+/).filter(Boolean);
  if (parts.length > 1 && parts.every((p) => words.some((w) => w.startsWith(p)))) return 58;
  if (parts.length > 1 && parts.every((p) => n.includes(p))) return 38;
  if (ft.length > 2 && fn.includes(ft)) return 36;
  // A slip of the finger ("notpad", "chorme").
  if (ft.length >= 4 && (words.some((w) => near(flat(w).slice(0, ft.length + 1), ft) || near(flat(w).slice(0, ft.length), ft) || near(flat(w), ft)) || near(fn.slice(0, ft.length), ft))) return 24;
  return 0;
}
// A system place matches by its name, or by the other words people use for it
// ("uninstall" finds Installed apps, "drivers" finds Device Manager).
function sysScore(x, term) {
  const byName = score(x.name, term);
  if (byName) return byName + 2;
  const words = x.keys.split(/\s+/);
  if (words.some((w) => w === term)) return 46;
  if (words.some((w) => w.startsWith(term))) return 42;
  if (term.length > 3 && x.keys.includes(term)) return 36;
  return 0;
}

// Files: the ones you opened lately match at once; the rest of your folders a moment later.
let fileTimer = 0;
function askFiles() {
  clearTimeout(fileTimer);
  const term = S.q.trim();
  if (term.length < 2) { S.files = null; S.fileQ = ''; return; }
  fileTimer = setTimeout(async () => {
    const got = await invoke('catstart_files', { q: term }).catch(() => null);
    if (S.q.trim() !== term) return;
    S.files = got || [];
    S.fileQ = term;
    if (S.view === 'search') {
      const at = S.results[S.sel];
      show('search');
      // Keep the same thing picked if it's still there.
      const i = at ? S.results.findIndex((r) => r.kind === at.kind && (r.a?.path ?? '') === (at.a?.path ?? '')) : -1;
      if (i > 0 && i !== S.sel) { S.sel = i; show('search'); }
    }
  }, 180);
}

function search() {
  const v = h('div', { class: 'view' });
  const term = S.q.trim().toLowerCase();
  const sysNames = new Set(S.sys.map((x) => x.name.toLowerCase()));
  const ranked = [
    ...(S.apps || []).filter((a) => !sysNames.has(a.name.toLowerCase())).map((a) => [score(a.name, term), 'app', a]),
    ...S.sys.map((x) => [sysScore(x, term), 'sys', x]),
  ].filter(([sc]) => sc > 0).sort((x, y) => y[0] - x[0] || x[2].name.localeCompare(y[2].name));
  const apps = ranked.filter((r) => r[1] === 'app').slice(0, 8).map(([, , a]) => ({ kind: 'app', a }));
  const sys = ranked.filter((r) => r[1] === 'sys').slice(0, 6).map(([, , a]) => ({ kind: 'sys', a }));
  const done = S.files && S.fileQ === S.q.trim();
  const fileList = done ? S.files : S.recent.filter((f) => f.name.toLowerCase().includes(term));
  const files = fileList.slice(0, 8).map((a) => ({ kind: 'file', a }));
  // The best match first (an app or a system place, whichever fits better), then the rest.
  const top = ranked[0] ? (ranked[0][1] === 'app' ? apps[0] : sys[0]) : null;
  S.results = [top, ...apps.filter((r) => r !== top), ...sys.filter((r) => r !== top), ...files, MAC ? null : { kind: 'win' }, { kind: 'web' }].filter(Boolean);
  if (S.sel >= S.results.length) S.sel = 0;
  const selOf = (r) => S.results.indexOf(r) === S.sel;
  if (top) {
    const a = top.a;
    const what = top.kind === 'app' ? 'App' : a.path === 'sys:control' ? 'Windows\u2019 classic settings' : a.kind === 'Settings' ? (MAC ? 'System Settings' : 'Settings') : a.kind === 'Folder' ? 'Folder' : a.kind === 'Tool' ? 'System tool' : 'Control Panel';
    v.append(h('div', { class: 'hd' }, h('b', { text: 'Best match' })),
      h('button', { class: `best${selOf(top) ? ' sel' : ''}`, type: 'button', 'data-path': a.path, onclick: () => open(a.path), oncontextmenu: (e) => { e.preventDefault(); appMenu(a, e); } },
        iconEl(a.path, a.name), h('span', { class: 'tx' }, h('b', { text: a.name }), h('span', { text: what })), h('span', { class: 'go', html: `Open ${ICON.open}` })));
  }
  const appsRest = apps.filter((r) => r !== top);
  if (appsRest.length) {
    v.append(h('div', { class: 'hd' }, h('b', { text: 'Apps' })));
    for (const r of appsRest) v.append(row(r.a, '', { app: true, sel: selOf(r) }));
  }
  const sysRest = sys.filter((r) => r !== top);
  if (sysRest.length) {
    v.append(h('div', { class: 'hd' }, h('b', { text: MAC ? 'Settings and tools' : 'Settings and Control Panel' })));
    for (const r of sysRest) v.append(row(r.a, r.a.kind === 'Settings' ? (MAC ? 'System Settings' : 'Settings') : r.a.kind === 'Tool' ? 'System tool' : r.a.kind, { app: true, sel: selOf(r) }));
  }
  if (files.length || (!done && term.length >= 2)) {
    v.append(h('div', { class: 'hd' }, h('b', { text: 'Files' }), !done && term.length >= 2 ? h('span', { class: 'busy', text: 'Looking through your folders…' }) : null));
    for (const r of files) v.append(row(r.a, `${folderOf(r.a.path)} · ${ago(r.a.ago)}`, { sel: selOf(r) }));
    if (done && !files.length) v.append(h('div', { class: 'empty', text: 'No files with that name.' }));
  }
  if (!S.apps) v.prepend(h('div', { class: 'hd' }, h('b', { text: 'Apps' }), h('span', { class: 'busy', text: 'Finding your apps…' })));
  if (!MAC) {
    const wi = S.results.findIndex((r) => r.kind === 'win');
    v.append(h('div', { class: 'hd' }, h('b', { text: 'Not here?' })),
      h('button', { class: `row${wi === S.sel ? ' sel' : ''}`, type: 'button', onclick: () => winStart(S.q.trim()) },
        h('span', { class: 'ic' }, h('span', { class: 'ph', html: ICON.win })), h('span', { class: 'tx' }, h('b', { text: `Look for “${S.q.trim()}” in Windows Start` }), h('span', { text: 'Opens Windows\u2019 own Start this once, with your search typed in' }))));
  }
  v.append(h('div', { class: 'hd' }, h('b', { text: 'The web' })),
    h('button', { class: `row${S.results.length - 1 === S.sel ? ' sel' : ''}`, type: 'button', onclick: web },
      h('span', { class: 'ic' }, h('span', { class: 'ph', html: ICON.web })), h('span', { class: 'tx' }, h('b', { text: `Search the web for “${S.q.trim()}”` }), h('span', { text: 'In your browser' }))));
  return v;
}
function web() { invoke('catstart_web', { q: S.q }).catch(() => {}); }

function show(view) {
  S.view = view;
  closeMenu();
  main.textContent = '';
  main.append(view === 'all' ? allApps() : view === 'search' ? search() : home());
  if (view !== 'search') main.scrollTop = 0;
}

// The list is read again every time Cat Start opens (in the background: what's on screen
// stays until the new list is in), so an app you just installed is there.
let appsAt = 0;
async function loadApps(fresh) {
  if (S.apps && !fresh) return;
  const got = (await invoke('catstart_apps', { fresh: !!fresh }).catch(() => null)) || [];
  appsAt = Date.now();
  const same = S.apps && S.apps.length === got.length && S.apps.every((a, i) => a.path === got[i].path && a.name === got[i].name);
  S.apps = got;
  if (!same && (S.view === 'all' || S.view === 'search')) show(S.view);
}

// ------------------------------------------------------------------ typing, keys

q.addEventListener('input', () => {
  S.q = q.value;
  S.sel = 0;
  askFiles();
  show(S.q.trim() ? 'search' : 'home');
  restPupil();
});
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') {
    if (!menu.hidden) { closeMenu(); return; }
    if (S.q) { q.value = ''; S.q = ''; show('home'); return; }
    if (S.view !== 'home') { show('home'); return; }
    invoke('catstart_hide').catch(() => {});
    return;
  }
  if (S.view === 'search') {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      S.sel = (S.sel + (e.key === 'ArrowDown' ? 1 : -1) + S.results.length) % S.results.length;
      show('search');
      main.querySelector('.sel')?.scrollIntoView({ block: 'nearest' });
      return;
    }
    if (e.key === 'Enter') {
      const r = S.results[S.sel];
      if (!r || r.kind === 'web') web(); else if (r.kind === 'win') winStart(S.q.trim()); else open(r.a.path);
      return;
    }
  }
  // Type anywhere: it goes to the search box.
  if (document.activeElement !== q && e.key.length === 1 && !e.ctrlKey && !e.altKey && !e.metaKey) q.focus();
});

// ------------------------------------------------------------------ menus

function placeMenu(x, y) {
  menu.hidden = false;
  const m = menu.getBoundingClientRect();
  const r = start.getBoundingClientRect();
  menu.style.left = `${Math.max(8, Math.min(r.width - m.width - 8, x - r.left))}px`;
  menu.style.top = `${Math.max(8, Math.min(r.height - m.height - 8, y - r.top))}px`;
}
function fill(items) {
  menu.textContent = '';
  for (const it of items) {
    if (!it) { menu.append(h('hr')); continue; }
    const [ic, text, fn, cls] = it;
    menu.append(h('button', { type: 'button', role: 'menuitem', class: cls || null, html: `${ICON[ic]}<span>${text}</span>`, onclick: () => { closeMenu(); fn(); } }));
  }
}
function appMenu(a, e) {
  const pinned = S.pins.some((p) => p.path.toLowerCase() === a.path.toLowerCase());
  fill([
    ['open', 'Open', () => open(a.path)],
    pinned ? ['unpin', 'Unpin from Start', () => invoke('catstart_pin', { path: a.path, name: a.name, pin: false })]
      : ['pin', 'Pin to Start', () => invoke('catstart_pin', { path: a.path, name: a.name, pin: true })],
    (MAC ? /^\/.+\.app$/i.test(a.path) : /^[a-z]:\\/i.test(a.path)) ? ['dock', MAC ? 'Keep in the Cat Dock' : 'Keep in the Cat Taskbar', () => invoke('appdock_pin', { path: a.path, name: a.name, pin: true })] : null,
  ].filter((x) => x !== null));
  placeMenu(e.clientX, e.clientY);
}
function closeMenu() { menu.hidden = true; $('#power').classList.remove('on'); }
document.addEventListener('pointerdown', (e) => { if (!menu.hidden && !menu.contains(e.target) && !e.target.closest('#power')) closeMenu(); });

$('#power').addEventListener('click', (e) => {
  if (!menu.hidden) { closeMenu(); return; }
  fill([
    ['lock', 'Lock', () => invoke('catstart_power', { what: 'lock' })],
    ['moon', 'Sleep', () => invoke('catstart_power', { what: 'sleep' })],
    ['out', MAC ? 'Log out' : 'Sign out', () => invoke('catstart_power', { what: 'signout' })],
    null,
    ['restart', 'Restart', () => invoke('catstart_power', { what: 'restart' }), 'warn'],
    ['power', 'Shut down', () => invoke('catstart_power', { what: 'shutdown' }), 'warn'],
  ]);
  const b = e.currentTarget.getBoundingClientRect();
  menu.hidden = false;
  const m = menu.getBoundingClientRect();
  placeMenu(b.right - m.width, b.top - m.height - 8);
  e.currentTarget.classList.add('on');
});
$('#files').addEventListener('click', () => open('catkey:finder'));
$('#files').addEventListener('contextmenu', (e) => { e.preventDefault(); open(SYS.files); });
if (MAC) $('#files').title = 'Cat Finder (right-click: Finder)';
$('#me').addEventListener('click', () => invoke('catstart_settings').catch(() => {}));

// ------------------------------------------------------------------ opening and closing

async function loadSys() {
  if (S.sys.length) return;
  S.sys = (await invoke('catstart_system').catch(() => null)) || [];
  if (S.view === 'search') show('search');
}
async function refresh() {
  const info = await invoke('catstart_info').catch(() => null);
  if (info) { S.pins = info.pins || []; S.recent = info.recent || []; }
  if (S.view === 'home') show('home');
}
const glass = glassWindow('.start', 22);
function opened() {
  setTimeout(glass.fit, 450);
  q.value = ''; S.q = ''; S.sel = 0; S.files = null; S.fileQ = '';
  show('home');
  start.classList.remove('in'); void start.offsetWidth; start.classList.add('in');
  eye.classList.remove('open'); eye.classList.add('shut');
  setTimeout(() => { eye.classList.add('open'); eye.classList.remove('shut'); }, 180);
  PUP.rx = 4; PUP.ry = 12; pupilTo('wide');
  setTimeout(restPupil, 900);
  q.focus();
  refresh();
  loadApps(!!S.apps && Date.now() - appsAt > 20000);
  loadSys();
  showToolKeys($('#nudge'), { invoke, tool: 'start', name: 'Cat Start', mac: MAC, words: 'opens Cat Start' });
}
window.addEventListener('blur', () => { if (!MOCK) setTimeout(() => { if (!document.hasFocus()) invoke('catstart_hide').catch(() => {}); }, 60); });

listen('ck://catstart-open', opened);
listen('ck://catstart-pins', (e) => { S.pins = e.payload || []; if (S.view === 'home') show('home'); });
opened();

if (MOCK) window.__start = { S, show, opened, blink };

window.__pageReady = true;
window.__pageLog?.(`ready in ${Math.round(performance.now())} ms`);
