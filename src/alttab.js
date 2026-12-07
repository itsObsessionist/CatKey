// Cat Key's Alt+Tab row (Windows): the icons of your open windows in one row. Cat Key
// sends the row and which one is picked; a click picks one too.
import { applyVars } from './theme.js';

const T = window.__TAURI__;
const invoke = (c, a) => (T ? T.core.invoke(c, a) : Promise.resolve(null));
const listen = (ev, fn) => (T ? T.event.listen(ev, fn) : null);
const $ = (s) => document.querySelector(s);
const root = $('#at');
const S = { items: [], sel: 0, icons: {} };

function applyUi() {
  let u = {};
  try { u = JSON.parse(localStorage.getItem('catkey.ui.now') || 'null') || {}; } catch { /* the defaults */ }
  root.classList.toggle('dark', u.dark !== false);
  root.classList.toggle('light', u.dark === false);
  for (const s of ['mochi', 'kuro', 'tora', 'sora']) root.classList.toggle(s, (u.skin || 'mochi') === s);
  applyVars(root, u.vars);
}

function name() {
  const it = S.items[S.sel];
  const el = $('#name');
  el.textContent = '';
  if (!it) return;
  el.append(it.app || it.title);
  const rest = it.title && it.title !== it.app ? it.title.replace(new RegExp(`\\s*[-–—|]\\s*${(it.app || '').replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\s*$`, 'i'), '') : '';
  if (rest && rest !== it.app) {
    const s = document.createElement('span');
    s.textContent = `  ·  ${rest}`;
    el.append(s);
  }
}

function cell(it, i) {
  const b = document.createElement('button');
  b.type = 'button';
  b.className = `at-cell${i === S.sel ? ' sel' : ''}${it.min ? ' min' : ''}`;
  b.title = it.title;
  b.dataset.icon = it.icon;
  const src = S.icons[it.icon];
  if (src) {
    const img = document.createElement('img');
    img.src = src; img.alt = '';
    b.append(img);
  } else {
    const ph = document.createElement('span');
    ph.className = 'ph';
    ph.textContent = (it.app || it.title || '?').trim().charAt(0).toUpperCase();
    b.append(ph);
  }
  b.addEventListener('click', () => invoke('alttab_pick', { index: i }));
  return b;
}

function draw() {
  const row = $('#row');
  row.textContent = '';
  S.items.forEach((it, i) => row.append(cell(it, i)));
  name();
}

function pick(sel) {
  S.sel = sel;
  document.querySelectorAll('.at-cell').forEach((c, i) => c.classList.toggle('sel', i === sel));
  name();
}

let lookGlass = false;
function readLook() { try { lookGlass = (JSON.parse(localStorage.getItem('catkey.ui.now') || 'null') || {}).surface === 'glass'; } catch { lookGlass = false; } }
readLook();
listen('ck://alttab', (e) => {
  applyUi(); readLook();
  // Liquid glass everywhere: the row is glass too, whatever its own switch says.
  if (lookGlass && !e.payload.glass) invoke('glass_here', { on: true, radius: 22 }).then((ok) => root.classList.toggle('glass', !!ok)).catch(() => {});
  else if (!lookGlass && readLook.was) invoke('glass_here', { on: false }).catch(() => {});
  readLook.was = lookGlass;
  root.classList.toggle('nopeek', e.payload.peek === false); root.classList.toggle('glass', !!e.payload.glass || (lookGlass && root.classList.contains('glass'))); S.items = e.payload.items || []; S.sel = e.payload.sel || 0; Object.assign(S.icons, e.payload.icons || {}); draw(); });
listen('ck://alttab-sel', (e) => pick(Number(e.payload) || 0));
listen('ck://alttab-icons', (e) => { Object.assign(S.icons, e.payload || {}); draw(); });
listen('ck://look', applyUi);
window.addEventListener('storage', (e) => { if (e.key === 'catkey.ui.now') applyUi(); });
applyUi();

if (!T) {
  // Looked at outside Cat Key (the preview): a row to see.
  S.items = ['Chrome', 'Notepad', 'Claude', 'Explorer', 'Spotify', 'Discord'].map((app, i) => ({ id: String(i), app, title: `Something — ${app}`, icon: app, min: i === 4 }));
  S.sel = 1;
  draw();
}
