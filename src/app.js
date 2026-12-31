// Cat Key UI. Talks to the Rust side through `invoke` + events; everything the
// keyboard does happens in Rust, so this window can be closed at any time.

import * as K from './keys.js';
import { Mascot, SKINS, CATS, GEAR, RANKS, rankFor, gearById, catGroup, CAT_GROUPS } from './mascot.js';
import { applyVars, lookVars, HOUSE_ACCENT, SURFACES } from './theme.js';
import { sounds, setSoundsEnabled, setSoundParts, setSoundVolume, soundOn, PART_DEFAULTS, trainSounds, clickSound } from './sound.js';
import { AUTHOR, SUPPORT_WAYS, SOCIALS, APP_SOCIALS } from './author.js';

const backend = window.__TAURI__
  ? { invoke: window.__TAURI__.core.invoke, listen: window.__TAURI__.event.listen }
  : (await import('./mock.js')).createMock();
const invoke = (cmd, args) => backend.invoke(cmd, args);

// ------------------------------------------------------------------ icons

const I = {
  drift: '<circle cx="9.5" cy="13" r="6"/><circle cx="18" cy="6.5" r="3"/><path d="M7.5 11.2a2.6 2.6 0 0 1 2.3-1.4"/>',
  island: '<rect x="4" y="7" width="16" height="7" rx="3.5"/><path d="M6.5 7 8 4.2 9.6 7M14.4 7 16 4.2 17.5 7"/><path d="M8 18h8" opacity=".5"/>',
  palette: '<path d="M12 3a9 9 0 1 0 0 18c1.1 0 1.7-.9 1.4-1.8-.4-1.1.4-2.2 1.6-2.2H17a4 4 0 0 0 4-4c0-5.5-4-10-9-10z"/><circle cx="7.5" cy="11" r="1.2"/><circle cx="10.5" cy="7" r="1.2"/><circle cx="15" cy="7.5" r="1.2"/>',
  sliders: '<path d="M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M20 18h0"/><circle cx="16" cy="6" r="2"/><circle cx="10" cy="12" r="2"/><circle cx="18" cy="18" r="2"/>',
  stethoscope: '<path d="M6 3v6a5 5 0 0 0 10 0V3M11 14v2a5 5 0 0 0 10 0v-2"/><circle cx="21" cy="12" r="2"/>',
  coffee: '<path d="M4 9h13v5a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5zM17 10h1.5a2.5 2.5 0 0 1 0 5H17M8 3v3M12 3v3"/>',
  coin: '<circle cx="12" cy="12" r="9"/><path d="M9.5 8h4a2 2 0 0 1 0 4h-4m0 0h4.5a2 2 0 0 1 0 4H9.5zm0-4V8m0 8v-4M11 6v2m0 8v2"/>',
  gear: '<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>',
  minus: '<path d="M5 12h14"/>',
  chev: '<path d="m6 9 6 6 6-6"/>',
  x: '<path d="M6 6l12 12M18 6 6 18"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  more: '<circle cx="12" cy="5" r="1.7"/><circle cx="12" cy="12" r="1.7"/><circle cx="12" cy="19" r="1.7"/>',
  globe: '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/>',
  app: '<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M3 9h18"/>',
  launch: '<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M3 9h18M8 14l2.5 2.5L16 12"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/>',
  warn: '<path d="M12 3 2 20h20L12 3z"/><path d="M12 10v4M12 17h.01"/>',
  sparkle: '<path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z"/>',
  ball: '<circle cx="12" cy="13" r="8"/><path d="M6.5 7.5 6 3.5l3.5 2.3M17.5 7.5 18 3.5l-3.5 2.3"/><path d="M9.5 13h.01M14.5 13h.01M11 16q1 .8 2 0"/>',
  keyboard: '<rect x="2.5" y="6" width="19" height="12" rx="3"/><path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M7 14h10"/>',
  paw: '<ellipse cx="12" cy="16" rx="5" ry="4"/><circle cx="6.5" cy="10.5" r="2.2"/><circle cx="10" cy="7" r="2.2"/><circle cx="14" cy="7" r="2.2"/><circle cx="17.5" cy="10.5" r="2.2"/>',
  text: '<path d="M5 6h14M12 6v13M8 19h8"/>',
  block: '<circle cx="12" cy="12" r="9"/><path d="m5.6 5.6 12.8 12.8"/>',
  check: '<path d="m5 12.5 4.5 4.5L19 7.5"/>',
  refresh: '<path d="M3 12a9 9 0 1 0 3-6.7L3 8M3 3v5h5"/>',
  folder: '<path d="M4 7a2 2 0 0 1 2-2h4l2 2h6a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"/>',
  down: '<path d="M12 3v12M7 10l5 5 5-5M4 19h16"/>',
  up: '<path d="M12 15V3M7 8l5-5 5 5M4 19h16"/>',
  trash: '<path d="M4 7h16M10 11v6M14 11v6M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12M9 7V4h6v3"/>',
  copy: '<rect x="8" y="8" width="12" height="12" rx="2.5"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/>',
  edit: '<path d="M4 20h4L19 9l-4-4L4 16v4z"/><path d="m13.5 6.5 4 4"/>',
  link: '<path d="M10 14a4 4 0 0 0 5.66 0l3-3a4 4 0 0 0-5.66-5.66l-1 1"/><path d="M14 10a4 4 0 0 0-5.66 0l-3 3a4 4 0 0 0 5.66 5.66l1-1"/>',
  shield: '<path d="M12 3 4 6v6c0 5 3.5 8 8 9 4.5-1 8-4 8-9V6l-8-3z"/>',
  moon: '<path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z"/>',
  swap: '<path d="M4 8h15M15 4l4 4-4 4M20 16H5M9 12l-4 4 4 4"/>',
  layers: '<path d="M12 3 3 8l9 5 9-5-9-5z"/><path d="m3 13 9 5 9-5"/>',
  lock: '<rect x="5" y="11" width="14" height="10" rx="2.5"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>',
  wand: '<path d="m4 20 11-11M14 4v3M19 9h-3M17.5 5.5l-2 2M18 14v2M20 15h-4M8 3v2M9 4H7"/>',
  chat: '<path d="M21 12a8 8 0 0 1-11.6 7.1L4 20l1.1-4.6A8 8 0 1 1 21 12z"/><path d="M8.5 12h.01M12 12h.01M15.5 12h.01" stroke-width="2.6"/>',
  star: '<path d="m12 3.5 2.6 5.3 5.9.9-4.3 4.1 1 5.8L12 16.9l-5.2 2.7 1-5.8-4.3-4.1 5.9-.9z"/>',
  book: '<path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H20v15H6.5A2.5 2.5 0 0 0 4 20.5z"/><path d="M4 20.5A2.5 2.5 0 0 0 6.5 23H20v-5"/>',
  target: '<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="5"/><circle cx="12" cy="12" r="1.5"/>',
  select: '<rect x="3.5" y="3.5" width="17" height="17" rx="4"/><path d="m8 12 3 3 5-6"/>',
  sound: '<path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M15.5 9a4.2 4.2 0 0 1 0 6M18.2 6.5a8 8 0 0 1 0 11"/>',
  mute: '<path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="m16 9.5 5 5M21 9.5l-5 5"/>',
  rain: '<path d="M7 14.5a4 4 0 0 1-.6-7.96A5.5 5.5 0 0 1 17 7.1a3.7 3.7 0 0 1 .3 7.4z"/><path d="M8.5 18l-1 2.5M12.5 18l-1 2.5M16.5 18l-1 2.5"/>',
  storm: '<path d="M7 14.5a4 4 0 0 1-.6-7.96A5.5 5.5 0 0 1 17 7.1a3.7 3.7 0 0 1 .3 7.4"/><path d="M12.5 12.5 10 17h3.5L11 21.5"/>',
  fire: '<path d="M12 3c.6 3 4.5 5 4.5 9.5a4.5 4.5 0 0 1-9 0c0-2.2 1.1-3.6 2.2-4.6.1 1.8.9 3 2 3.1-.4-3.2-.6-5.6.3-8z"/>',
  wind: '<path d="M3 8.5h10.5a2.75 2.75 0 1 0-2.6-3.6M3 12.5h15a3 3 0 1 1-2.8 4M3 16.5h7"/>',
  image: '<rect x="3" y="4" width="18" height="16" rx="3"/><circle cx="9" cy="10" r="2"/><path d="M21 16l-5.5-5.5L6 20"/>',
  video: '<rect x="3" y="5" width="13" height="14" rx="3"/><path d="M16 10l5-3v10l-5-3"/>',
  widgets: '<rect x="3" y="3" width="8" height="8" rx="2.2"/><rect x="13" y="3" width="8" height="5" rx="2"/><rect x="13" y="10" width="8" height="11" rx="2.2"/><rect x="3" y="13" width="8" height="8" rx="2.2"/>',
  dockbar: '<rect x="2.5" y="13" width="19" height="7.5" rx="3.2"/><rect x="5.5" y="15.2" width="3.2" height="3.2" rx="1"/><rect x="10.4" y="15.2" width="3.2" height="3.2" rx="1"/><rect x="15.3" y="15.2" width="3.2" height="3.2" rx="1"/><path d="M5 13l1.4-3.2L8 13M16 13l1.6-3.2L19 13"/>',
  waves: '<path d="M2.5 10c1.6-1.8 3.2-1.8 4.75 0s3.15 1.8 4.75 0 3.2-1.8 4.75 0 3.15 1.8 4.75 0M2.5 15.5c1.6-1.8 3.2-1.8 4.75 0s3.15 1.8 4.75 0 3.2-1.8 4.75 0 3.15 1.8 4.75 0"/>',
  night: '<path d="M19.5 14.6A7.6 7.6 0 1 1 9.4 4.5a6.1 6.1 0 0 0 10.1 10.1z"/><path d="M17 3.5v3M15.5 5h3"/>',
  heart: '<path d="M12 20s-7.5-4.6-7.5-10.2A4.3 4.3 0 0 1 12 7.3a4.3 4.3 0 0 1 7.5 2.5C19.5 15.4 12 20 12 20z"/>',
  power: '<path d="M12 3v8"/><path d="M6.4 6.6a8 8 0 1 0 11.2 0"/>',
  user: '<circle cx="12" cy="8.5" r="4"/><path d="M4.5 20a7.5 7.5 0 0 1 15 0"/>',
  news: '<path d="M6 3.5h9l3.5 3.5v13.5H6z"/><path d="M14.5 3.5V7.5h4M9 11h6.5M9 14.5h6.5M9 18h4"/>',
  purr: '<path d="M4.5 10.5 4 4l4.5 3.2h7L20 4l-.5 6.5"/><path d="M4.5 10.5C4.5 16 7.8 19 12 19s7.5-3 7.5-8.5"/><path d="M9.5 12.5h.01M14.5 12.5h.01M11 15.2q1 .8 2 0"/>',
};
const FILLED = new Set(['paw', 'more', 'sparkle', 'star']);
const icon = (name, extra = '') =>
  `<svg class="i ${FILLED.has(name) ? 'fill' : ''} ${extra}" viewBox="0 0 24 24" aria-hidden="true">${I[name]}</svg>`;

// ------------------------------------------------------------------ DOM helpers

const $ = (sel, root = document) => root.querySelector(sel);
// Overlays (menus, dialogs, confetti) live inside #app, where the theme colors are defined.
const layer = () => document.getElementById('app') || document.body;
function h(tag, props, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props || {})) {
    if (v == null || v === false) continue;
    if (k === 'class') el.className = v;
    else if (k === 'text') el.textContent = v;
    else if (k === 'html') el.innerHTML = v; // trusted static markup only (icons)
    else if (k.startsWith('on') && typeof v === 'function') el.addEventListener(k.slice(2).toLowerCase(), v);
    else if (k === 'style' && typeof v === 'object') Object.assign(el.style, v);
    else el.setAttribute(k, v === true ? '' : String(v));
  }
  for (const kid of kids.flat(Infinity)) {
    if (kid == null || kid === false) continue;
    el.append(kid instanceof Node ? kid : document.createTextNode(String(kid)));
  }
  return el;
}
const reduced = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
const newId = () => 'r' + (crypto.randomUUID ? crypto.randomUUID().replace(/-/g, '').slice(0, 16) : Date.now().toString(36) + Math.random().toString(36).slice(2, 8));
const clone = (x) => JSON.parse(JSON.stringify(x));

// ------------------------------------------------------------------ state

const S = {
  config: null,
  status: { version: '', admin: false, powertoysRunning: false, problems: {} },
  stats: { today: 0, total: 0, perRule: {} },
  filter: 'all',
  collection: null, // show one collection's shortcuts only (its source), or all
  query: '',
  fresh: new Set(),
  firedTimers: new Map(),
  bannerDismissed: false,
  view: 'warrior', // your profile first; 'shortcuts' | 'library' | 'templates' | 'ai' | 'train' | …
  templates: [], // built-in templates (from Rust); the user's own live in config.templates
  tplReversed: new Set(), // template ids shown (and added) with keys swapped
  tplOpen: new Set(), // template ids showing every shortcut
};
let hero = null; // hero Mascot
let REC = null; // active recording target
let E = null; // editor state

// A cat's name comes with the cat: the house cats and warriors keep theirs, and only a cat you make gets a name from you.
const cat = () => catTitle(myCat());
const rules = () => S.config.rules;

const SUGGESTIONS = [
  ['LAlt+X', 'LCtrl+X', 'Cut'],
  ['LAlt+T', 'LCtrl+T', 'New tab'],
  ['LAlt+LShift+T', 'LCtrl+LShift+T', 'Reopen tab'],
  ['LAlt+LShift+Z', 'LCtrl+Y', 'Redo'],
  ['LAlt+P', 'LCtrl+P', 'Print'],
  ['LAlt+O', 'LCtrl+O', 'Open'],
  ['LAlt+L', 'LCtrl+L', 'Address bar'],
  ['LAlt+K', 'LCtrl+K', 'Quick search'],
  ['LAlt+Backspace', 'LCtrl+Backspace', 'Delete word'],
  ['LAlt+Equals', 'LCtrl+Equals', 'Zoom in'],
  ['LAlt+Minus', 'LCtrl+Minus', 'Zoom out'],
];

const KNOWN_APPS = {
  'chrome.exe': 'Chrome', 'msedge.exe': 'Edge', 'firefox.exe': 'Firefox', 'brave.exe': 'Brave', 'opera.exe': 'Opera',
  'code.exe': 'VS Code', 'explorer.exe': 'File Explorer', 'wt.exe': 'Windows Terminal', 'windowsterminal.exe': 'Windows Terminal',
  'notepad.exe': 'Notepad', 'spotify.exe': 'Spotify', 'discord.exe': 'Discord', 'figma.exe': 'Figma', 'slack.exe': 'Slack',
  'mstsc.exe': 'Remote Desktop', 'winword.exe': 'Word', 'excel.exe': 'Excel', 'powerpnt.exe': 'PowerPoint', 'outlook.exe': 'Outlook',
  'claude.exe': 'Claude', 'cursor.exe': 'Cursor', 'obsidian.exe': 'Obsidian', 'notion.exe': 'Notion', 'telegram.exe': 'Telegram',
  'whatsapp.exe': 'WhatsApp', 'blender.exe': 'Blender', 'afterfx.exe': 'After Effects', 'photoshop.exe': 'Photoshop',
};
// Mac apps are known by their bundle id ("com.apple.safari").
const MAC_APP_NAMES = {
  'com.apple.safari': 'Safari', 'com.apple.finder': 'Finder', 'com.apple.terminal': 'Terminal', 'com.apple.textedit': 'TextEdit',
  'com.apple.notes': 'Notes', 'com.apple.mail': 'Mail', 'com.apple.finalcut': 'Final Cut Pro', 'com.apple.dt.xcode': 'Xcode',
  'com.apple.logic10': 'Logic Pro', 'com.apple.keynote': 'Keynote', 'com.apple.iwork.keynote': 'Keynote', 'com.apple.iwork.pages': 'Pages',
  'com.google.chrome': 'Chrome', 'com.microsoft.edgemac': 'Edge', 'org.mozilla.firefox': 'Firefox', 'com.brave.browser': 'Brave',
  'company.thebrowser.browser': 'Arc', 'company.thebrowser.dia': 'Dia', 'com.microsoft.vscode': 'VS Code', 'com.todesktop.230313mzl4w4u92': 'Cursor',
  'com.tinyspeck.slackmacgap': 'Slack', 'notion.id': 'Notion', 'com.figma.desktop': 'Figma', 'md.obsidian': 'Obsidian',
  'com.openai.chat': 'ChatGPT', 'com.anthropic.claudefordesktop': 'Claude', 'com.spotify.client': 'Spotify', 'com.hnc.discord': 'Discord',
  'com.googlecode.iterm2': 'iTerm', 'dev.warp.warp-stable': 'Warp', 'com.blackmagic-design.davinciresolve': 'DaVinci Resolve',
  'com.adobe.photoshop': 'Photoshop', 'com.adobe.illustrator': 'Illustrator', 'com.adobe.aftereffects': 'After Effects',
  'com.adobe.premierepro*': 'Premiere Pro', 'org.blenderfoundation.blender': 'Blender', 'com.microsoft.word': 'Word',
  'com.microsoft.excel': 'Excel', 'com.microsoft.powerpoint': 'PowerPoint', 'com.lemon.lvoverseas': 'CapCut',
  'com.ableton.live': 'Ableton Live', 'com.unity3d.unityeditor5.x': 'Unity',
};
const appNames = new Map([...Object.entries(KNOWN_APPS), ...Object.entries(MAC_APP_NAMES)]);
function appName(exeOrPath) {
  if (!exeOrPath) return '';
  if (CAT_TOOLS[exeOrPath.toLowerCase()]) return CAT_TOOLS[exeOrPath.toLowerCase()].name;
  if (/^[a-z]+:\/\//i.test(exeOrPath)) return exeOrPath.replace(/^https?:\/\//i, '').replace(/\/$/, '');
  const file = exeOrPath.split(/[\\/]/).pop().toLowerCase();
  if (appNames.has(file)) return appNames.get(file);
  if (/^[a-z0-9-]+(\.[a-z0-9-]+){2,}\*?$/.test(file)) {
    const known = [...appNames.entries()].find(([k]) => k.endsWith('*') && file.startsWith(k.slice(0, -1)));
    if (known) return known[1];
    const last = file.replace(/\*$/, '').split('.').pop();
    return last.charAt(0).toUpperCase() + last.slice(1);
  }
  const stem = file.replace(/\.(exe|lnk|bat|cmd|url)$/i, '');
  return stem.charAt(0).toUpperCase() + stem.slice(1);
}
const PALETTE = ['#4F6FE0', '#0F8A7A', '#C0500C', '#7C3AED', '#C0266D', '#0A6CA8', '#4D7C0F', '#A85B07'];
function colorFor(s) {
  let n = 0;
  for (const c of s) n = (n * 31 + c.charCodeAt(0)) >>> 0;
  return PALETTE[n % PALETTE.length];
}

const iconCache = new Map();
function appIcon(key, cls = 'appico') {
  if (!key) return h('span', { class: `${cls} letter`, style: { background: '#777' }, text: '?' });
  const k = key.toLowerCase();
  if (k.startsWith('catkey://')) return h('span', { class: `${cls} letter cattool`, html: icon('paw') });
  const url = iconCache.get(k);
  if (url) return h('img', { class: cls, src: url, alt: '' });
  const isUrl = /^[a-z]+:\/\//i.test(key);
  const el = h('span', {
    class: `${cls} letter`, 'data-icon': k, style: { background: isUrl ? 'var(--s3)' : colorFor(k) },
    html: isUrl ? icon('link') : null, text: isUrl ? null : (appName(key)[0] || '?').toUpperCase(),
  });
  if (!iconCache.has(k) && !isUrl) {
    iconCache.set(k, null);
    invoke('app_icon', { path: key }).then((data) => {
      if (!data) return;
      iconCache.set(k, data);
      document.querySelectorAll(`[data-icon="${CSS.escape(k)}"]`).forEach((e) => {
        e.replaceWith(h('img', { class: e.className.replace(/\bletter\b/, '').trim(), src: data, alt: '' }));
      });
    }).catch(() => {});
  }
  return el;
}
function primeApps(list) {
  for (const a of list || []) {
    if (a.name) appNames.set(a.exe, a.name);
    if (a.icon) {
      iconCache.set(a.exe.toLowerCase(), a.icon);
      if (a.path) iconCache.set(a.path.toLowerCase(), a.icon);
    }
  }
}

function capsEl(str, { to = false, big = false, pop = false } = {}) {
  const wrap = h('span', { class: 'caps' });
  for (const c of K.caps(str)) {
    wrap.append(h('span', { class: `kc${to ? ' to' : ''}${big ? ' big' : ''}${pop ? ' kc-in' : ''}` }, c.t, c.s ? h('small', { text: c.s }) : null));
  }
  return wrap;
}

function autoName(r) {
  const a = r.action;
  if (a.type === 'keys') return K.plain(a.keys);
  if (a.type === 'launch') return `Open ${appName(a.target)}`;
  if (a.type === 'text') return 'Types text';
  return 'Does nothing';
}
const ruleName = (r) => r.name || autoName(r);

function scopeText(scope) {
  const names = (scope.apps || []).map(appName);
  const list = names.length > 2 ? `${names.slice(0, 2).join(', ')} +${names.length - 2}` : names.join(', ');
  if (scope.mode === 'only' && names.length) return `Only in ${list}`;
  if (scope.mode === 'except' && names.length) return `Everywhere except ${list}`;
  return 'Everywhere';
}

// ------------------------------------------------------------------ swap (what you press ⇄ what it does)

const REVERSED = ' (reversed)';
const canSwap = (r) => r?.action?.type === 'keys' && !!r.action.keys && !!r.trigger;
function swappedName(name) {
  if (!name) return '';
  return name.endsWith(REVERSED) ? name.slice(0, -REVERSED.length) : (name + REVERSED).slice(0, 60);
}
/** The same rule with the keys you press and the keys it sends trading places. */
function swapped(r) {
  if (!canSwap(r)) return null;
  return { ...clone(r), name: swappedName(r.name), trigger: r.action.keys, action: { type: 'keys', keys: r.trigger } };
}
/** Why a swapped rule couldn't work ('' = fine). */
function swapProblem(sw) {
  const { err } = analyze(sw);
  return err.trigger || err.keys || K.reservedNote(sw.trigger) || '';
}
/** Another switched-on rule that fires on the same keys in the same apps. */
function clashFor(r, list = rules()) {
  return list.find((x) => x.id !== r.id && x.enabled && K.overlaps(x.trigger, r.trigger) && scopesOverlap(x.scope, r.scope));
}

// ------------------------------------------------------------------ boot

async function boot() {
  const st = await invoke('get_state');
  S.config = st.config;
  S.status = st.status;
  { const b = $('.titlebar .brand'); if (b) b.dataset.ver = String(S.status?.version || '').split('.').slice(0, 2).join('.'); }
  K.setMac(PLAT() === 'mac');
  $('#app').classList.toggle('mac', PLAT() === 'mac');
  if (PLAT() === 'mac' && $('#find-kbd')) $('#find-kbd').textContent = '⌘ F';
  S.stats = st.stats || S.stats;
  S.templates = st.templates || [];
  setSoundsEnabled(S.config.settings.sounds);
  setSoundParts(S.config.settings.soundParts);
  setSoundVolume(S.config.settings.soundVolume ?? 25);
  await restoreProgress();
  const newTab = st.upgraded && rules().find((r) => r.trigger === 'LAlt+T' && r.action.keys === 'LCtrl+T');
  if (newTab) markFresh(newTab.id);

  $('#btn-settings').innerHTML = icon('gear');
  $('#btn-about').innerHTML = `${icon('info')}<span>About</span>`;
  $('#btn-soon').innerHTML = `${icon('sparkle')}<span>Coming soon</span>`;
  paintPurr();
  paintDock();
  $('#cat-switch').innerHTML = `${icon('star')}<span>Dress up</span>`;
  $('#cat-switch').title = 'Outfits, and making your own cat';
  $('#cat-switch').setAttribute('aria-label', 'Dress up your cat');
  $('#btn-min').innerHTML = icon('minus');
  $('#btn-close').innerHTML = icon('x');
  $('#ico-search').outerHTML = icon('search');
  $('#btn-new').innerHTML = `${icon('plus')}<span>New shortcut</span>`;
  $('#btn-select').innerHTML = `${icon('select')}<span>Select</span>`;
  $('.master .knob').innerHTML = icon('paw');

  hero = new Mascot($('#cushion'), { size: 148, track: true, name: cat(), keyboard: true, look: myLook() });
  applyLook();
  renderAll();
  wire();
  await invoke('ui_ready').catch(() => {});
  takeAdjust();
  setTimeout(() => checkUpdates(true), 4000);
  setInterval(() => { if (UPD.state !== 'ready' && UPD.state !== 'installing') checkUpdates(true); }, 3 * 60 * 60 * 1000);
  // The training game's own sound switch now lives with the other sound switches.
  if (readLS('catkey.train.sound') === 0 && typeof S.config.settings.soundParts?.training !== 'boolean') setSoundPart('training', false);
  try { localStorage.removeItem('catkey.train.sound'); } catch { /* fine */ }

  if (S.status.firstRun) {
    // A new install opens on the welcome (see welcomeCard).
    WELCOME.on = true;
    permsLoad().then(() => setView('perms'));
    setTimeout(() => toast(rules().length
      ? `${cat()} brought your ${rules().length} shortcuts over. They already work everywhere!`
      : `Welcome! Pick shortcuts from the Library or make your own, and ${cat()} runs them in every app.`, { ms: 6000 }), 500);
  }
  if (newTab) {
    setTimeout(() => toast('New: Alt + T opens a new tab. Want it the other way round? Click the arrow on its card to swap.', { ms: 10000 }), 900);
  }
  if (S.status.configReset) {
    toast('Your settings file was damaged, so Cat Key started fresh (a copy was kept).', { kind: 'warn', ms: 8000 });
  }
  setTimeout(() => libData().then(() => { renderTabs(); if (S.view === 'library') renderLibrary(); syncCoachDict(); }).catch(() => {}), 400);
  PURR.on = await invoke('purr_state').catch(() => false);
  paintPurr();
  coachStats().then(() => { checkRankUp(); if (S.view === 'warrior') renderWarrior(); });
  setInterval(() => { if (!document.hidden) coachStats(true).then(() => { checkRankUp(); if (S.view === 'warrior' && !document.activeElement?.closest?.('#warrior input')) renderWarrior(); refreshCoachPage(); }); }, 30000);
  setInterval(refreshStatus, 6000);
  setInterval(async () => {
    if (document.hidden) return;
    S.stats = await invoke('get_stats').catch(() => S.stats);
    renderHero();
    for (const r of rules()) {
      const el = document.querySelector(`.card[data-id="${CSS.escape(r.id)}"] .uses b`);
      if (el) el.textContent = fmtCount(S.stats.perRule?.[r.id] || 0);
    }
  }, 20000);
}

async function refreshStatus() {
  if (document.hidden) return;
  const st = await invoke('get_status').catch(() => null);
  if (!st) return;
  const key = (x) => JSON.stringify([x.powertoysRunning, x.grabAndMove, x.admin, x.engineRunning, x.startup, x.problems]);
  const changed = key(st) !== key(S.status);
  S.status = st;
  if (changed) {
    renderBanners();
    renderTitle();
    renderList();
    // A slip in one settings row mustn't leave you stuck on the last page: say what broke.
  if (SETTINGS_OPEN) {
    try { renderSettings(); } catch (e) {
      console.error(e);
      invoke('page_log', { msg: `settings page ${S.view}: ${e?.message || e}` }).catch(() => {});
      $('#prefs-page').replaceChildren(h('section', { class: 'panel' }, h('h2', { text: 'This page tripped' }), h('p', { class: 'hint', text: `Something in it went wrong (${e?.message || e}). The other pages work; an update will fix this one.` })));
    }
  }
  }
}

// The look: a surface (black by default) and an accent (the cat's own colour, unless picked).
const lookNow = () => ({ surface: 'black', accent: 'cat', reduceMotion: false, motion: 'smooth', ...(S.config.settings.look || {}) });
function surfaceNow() {
  const sf = lookNow().surface;
  if (sf === 'auto') return matchMedia('(prefers-color-scheme: dark)').matches ? 'black' : 'light';
  return SURFACES.some(([id]) => id === sf) ? sf : 'black';
}
function catAccent(c = myCat()) {
  return c?.pal?.ac || HOUSE_ACCENT[c?.theme || 'mochi'] || HOUSE_ACCENT.mochi;
}
function accentNow() {
  const a = lookNow().accent;
  return /^#[0-9a-f]{6}$/i.test(a || '') ? a : catAccent();
}
function applyLook() {
  const surf = surfaceNow();
  const dark = surf !== 'light';
  const app = $('#app');
  app.classList.toggle('dark', dark);
  app.classList.toggle('light', !dark);
  for (const [id] of SURFACES) app.classList.toggle(`surf-${id}`, id === surf);
  app.classList.toggle('calm', !!lookNow().reduceMotion);
  const theme = myCat().theme || 'mochi';
  for (const k of SKINS) app.classList.toggle(k.id, k.id === theme);
  const vars = lookVars(accentNow(), surf, myCat().pal);
  applyVars(app, vars);
  // Liquid glass: the window shows what's behind it, blurred, and the page only tints it.
  // Where Windows' transparency effects are off, a nearly solid tint stands in.
  const glass = surf === 'glass';
  document.documentElement.classList.toggle('glassy', glass);
  if (glass || applyLook.glass) {
    applyLook.glass = glass;
    invoke('glass_here', { on: glass, radius: 12 }).then((ok) => app.classList.toggle('glass-solid', glass && !ok)).catch(() => app.classList.toggle('glass-solid', glass));
  }
  document.body.style.background = glass ? 'transparent' : vars['--bg'];
  document.documentElement.style.colorScheme = dark ? 'dark' : 'light';
  hero?.setLook(myLook());
  hero?.setName(cat());
  E?.mini?.setLook(myLook());
  renderCatStrip();
  shareUi(dark, theme, vars);
  // The parts drawn by Windows itself (the animated pointers) take the accent from here.
  const look = lookNow();
  if (look.ac !== vars['--ac']) S.config = { ...S.config, settings: { ...S.config.settings, look: { ...look, ac: vars['--ac'] } } };
  syncPawColors();
}

// The paw prints and the paw pointer wear the cat's colours: fur, outline, toe beans.
const SKIN_PAWS = { mochi: ['#FFF7F0', '#6B4A5E', '#FFB8D2'], kuro: ['#2D2638', '#0E0A14', '#FF8FBF'], tora: ['#FFB36B', '#7A3E12', '#FFC1B0'], sora: ['#CFDBF1', '#43506E', '#FFC0D9'] };
function pawColors(look = myLook()) {
  const base = SKIN_PAWS[look.skin] || SKIN_PAWS.mochi;
  const c = look.colors || {};
  // Fur and outline from the cat, toe beans in the accent: switch cats and the paws follow.
  return [c.fur || base[0], c.line || base[1], accentNow() || c.ear || base[2]];
}
function syncPawColors() {
  const p = S.config.settings.paws || {};
  if (!p.on && !p.cursor) return;
  const colors = pawColors();
  if (JSON.stringify(colors) !== JSON.stringify(p.colors || [])) commitSettings({ paws: { ...p, colors } });
}
function setPaws(patch) {
  const paws = { on: true, cursor: false, style: 9, ...(S.config.settings.paws || {}), ...patch, colors: pawColors() };
  return commitSettings({ paws });
}

// ------------------------------------------------------------------ the app switcher

const SPOTS = [
  ['top-left', 'Top-left corner'], ['top', 'Middle of the top edge'], ['top-right', 'Top-right corner'],
  ['left', 'Middle of the left edge'], ['right', 'Middle of the right edge'],
  ['bottom-left', 'Bottom-left corner'], ['bottom-right', 'Bottom-right corner'],
];
const switcherNow = () => ({ on: false, spot: 'bottom-left,bottom-right', delayMs: 150, bow: true, peek: 'paw', summon: 'auto', ...(S.config.settings.switcher || {}) });
// The paw switcher's own key: it comes up in the middle of the screen, wide.
const SUMMON_KEYS = {
  windows: [['auto', 'The Windows key, on its own'], ['ctrl+space', 'Ctrl + Space'], ['alt+space', 'Alt + Space'], ['ctrl+alt+space', 'Ctrl + Alt + Space'], ['ctrl+shift+space', 'Ctrl + Shift + Space'], ['off', 'No key']],
  mac: [['auto', '⌘ Space'], ['alt+space', '⌥ Space'], ['ctrl+space', '⌃ Space'], ['cmd+alt+space', '⌘ ⌥ Space'], ['ctrl+alt+space', '⌃ ⌥ Space'], ['off', 'No key']],
};
const summonOn = () => (switcherNow().summon || 'auto') !== 'off';
const summonIsWin = () => PLAT() !== 'mac' && ['auto', 'win'].includes(switcherNow().summon || 'auto');
function summonRow(mac) {
  const cur = switcherNow().summon || 'auto';
  const opts = SUMMON_KEYS[mac ? 'mac' : 'windows'];
  const name = (opts.find(([v]) => v === cur) || opts[0])[1];
  return settingRow('Cat Spot: its own key',
    cur === 'off' ? 'No key brings it up: only the corners do.'
      : `Press ${name.replace(', on its own', '').replace(/^The /, 'the ')} and Cat Spot opens wide in the middle of the screen: your open apps as tiles. Press an app’s letter or number to jump to it (give an app its own key for good from its tile), use the arrow keys and Enter, or just start typing to search apps, settings, files and folders like a Start menu. Esc, a click elsewhere or the key again puts it away.${mac && cur === 'auto' ? ' Cat Key takes ⌘ Space from Spotlight for this: if Spotlight still opens too, turn its shortcut off in System Settings → Keyboard → Keyboard Shortcuts → Spotlight, or pick another key here.' : ''}${!mac && cur === 'auto' ? (LINUX() ? ' Your desktop never sees that press on its own, so its own menu or overview doesn’t open; combos with the Super key still go to your desktop.' : ' Windows never sees that press, so its own Start can’t open; combos like Win + E still go to Windows, and the cat’s eye on the Cat Taskbar still opens Cat Start.') : ''}`,
    h('select', { class: 'keysel', 'aria-label': 'The switcher’s key', onchange: (e) => setSwitcher({ summon: e.target.value }).then(() => toast(e.target.value === 'off' ? 'No key for Cat Spot.' : `Press ${(opts.find(([v]) => v === e.target.value) || opts[0])[1].replace(', on its own', '')} for Cat Spot.`)) },
      ...opts.map(([v, l]) => h('option', { value: v, selected: v === cur, text: l }))));
}
function setSwitcher(patch) {
  return commitSettings({ switcher: { ...switcherNow(), ...patch } }).then((r) => { if ('peek' in patch) applyLook(); return r; });
}
/** What's already in that spot, so nobody is surprised. */
function spotNote(spot, mac) {
  const notes = mac
    ? { 'top-left': 'The Apple menu stays clickable: the panel opens just below it.', top: 'Rest in the middle of the menu bar.',
      'top-right': 'Your menu bar icons stay clickable: it waits for the pointer to rest.', left: 'Rest on the middle of the left edge.',
      right: 'Rest on the middle of the right edge.', 'bottom-left': 'Rest in the bottom-left corner.', 'bottom-right': 'Rest in the bottom-right corner.' }
    : { 'top-left': 'A quiet corner: nothing much lives there.', top: 'The Cat Island lives in the middle of the top edge: with the island on, pick another spot.',
      'top-right': 'Close buttons live there: a quick click still closes, it only opens when the pointer rests.',
      left: 'Rest on the middle of the left edge.', right: 'Rest on the middle of the right edge.',
      'bottom-left': 'Start lives there: a quick click still opens Start.', 'bottom-right': 'Show desktop lives there: a quick click still works.' };
  return notes[spot] || '';
}
/** The spots in the setting: one ("top-left") or several ("top-left,bottom-right"). */
const spotList = (v) => [...new Set(String(v || 'bottom-left,bottom-right').split(',').map((x) => x.trim()).filter((x) => SPOTS.some(([id]) => id === x)))];
const CORNERS = ['top-left', 'top-right', 'bottom-left', 'bottom-right'];
/** Tap spots on and off: it opens from any of them (at least one stays). */
function spotPicker(cur, mac, onPick) {
  const on = spotList(cur);
  const box = h('div', { class: `spotpick${mac ? ' mac' : ''}`, role: 'group', 'aria-label': 'Where the pointer rests' },
    h('span', { class: 'sp-screen', 'aria-hidden': 'true' }, h('span', { class: 'sp-bar' })));
  for (const [id, label] of SPOTS) {
    const lit = on.includes(id);
    box.append(h('button', { type: 'button', class: `sp-dot sp-${id}`, role: 'checkbox', 'aria-checked': String(lit), title: lit ? `${label} (tap to take it away)` : `${label} (tap to add it)`, 'aria-label': label,
      html: lit ? icon('paw') : '', onclick: () => {
        const next = lit ? on.filter((x) => x !== id) : [...on, id];
        if (next.length) onPick(SPOTS.map(([v]) => v).filter((v) => next.includes(v)).join(','));
      } }));
  }
  return box;
}

/** Cat Key's own tools, for a shortcut's "Open app". */
const CAT_TOOLS = {
  'catkey://switch': { name: 'App switcher', sub: 'Your open windows, with the keys' },
  'catkey://start': { name: 'Cat Start', sub: 'Your apps, recent files and search (press again to close)' },
  'catkey://finder': { name: 'Cat Finder', sub: 'Your files, the cat way' },
  'catkey://hub': { name: 'The CatGPT app', sub: 'Its own window: what you made, your terminals and your AI chats' },
  'catkey://hub/terminal': { name: 'CatGPT terminal', sub: 'The CatGPT app, on your terminals (Claude Code and Codex too)' },
  'catkey://drift': { name: 'Drift', sub: 'The window in front becomes a bubble floating on the screen (click it to bring the window back)' },
  'catkey://catgpt': { name: 'CatGPT', sub: 'Opens CatGPT on the island: screenshot, draw, record, send to Claude or ChatGPT' },
  'catkey://catgpt/shot': { name: 'CatGPT screenshot', sub: 'Straight into the basket' },
  'catkey://catgpt/draw': { name: 'CatGPT canvas', sub: 'Draw and write on the screen' },
  'catkey://catgpt/record': { name: 'CatGPT recording', sub: 'Start or stop a very light recording' },
  'catkey://island': { name: 'Cat Island', sub: 'Open it (press again to close)' },
  'catkey://island/ai': { name: 'Cat Island: CatGPT', sub: 'Screenshot, draw, record, ask Claude or ChatGPT' },
  'catkey://island/music': { name: 'Cat Island: music', sub: 'What’s playing, play and skip' },
  'catkey://island/amb': { name: 'Cat Island: ambience', sub: 'The purr, rain, a fire, waves…' },
  'catkey://island/shelf': { name: 'Cat Island: shelf', sub: 'Files, links and text you put there' },
  'catkey://island/clips': { name: 'Cat Island: copies', sub: 'What you copied, to copy again' },
  'catkey://island/timer': { name: 'Cat Island: focus timer', sub: 'Start, pause or stop' },
  'catkey://island/pc': { name: 'Cat Island: computer', sub: 'How hard your computer works' },
};

/** The Cat Dock and the cat walk dress like the app: the same cat, theme and sounds. */
function shareUi(dark, skin, vars = null) {
  const s = S.config.settings;
  try {
    const now = JSON.stringify({ id: myCat().id, look: myLook(), skin, dark, vars, surface: surfaceNow(), peek: switcherNow().peek, calm: !!lookNow().reduceMotion, motion: lookNow().motion || 'smooth', pal: myCat().pal || null, name: cat(), sounds: s.sounds !== false, soundParts: s.soundParts || {}, soundVolume: s.soundVolume ?? 25 });
    if (localStorage.getItem('catkey.ui.now') === now) return;
    localStorage.setItem('catkey.ui.now', now);
    // Every other window (Cat Start, Cat Finder, the taskbar, the island…) dresses again now.
    window.__TAURI__?.event.emit('ck://look', null).catch(() => {});
  } catch { /* the Dock keeps its last look */ }
}

function renderAll() {
  renderTitle();
  renderHero();
  renderBanners();
  renderTabs();
  renderFilters();
  renderList();
  renderSuggestions();
  renderTemplates();
  applyView();
}

// ------------------------------------------------------------------ tabs: your shortcuts | templates

// The sidebar: the app's own pages on top, then every setting on a page of its own, with a
// search that finds any setting from anywhere. Pages that belong together show as tabs.
const SECTIONS = [
  { id: 'profile', label: 'Profile', ic: 'user', pages: [['warrior', 'Your profile', 'user']] },
  { id: 'shortcuts', label: 'Shortcut Manager', ic: 'keyboard', pages: [['shortcuts', 'Your shortcuts', 'keyboard'], ['templates', 'Templates', 'layers']] },
  { id: 'library', label: 'Shortcut Library', ic: 'book', pages: [['library', 'Shortcut packs', 'book'], ['ai', 'Cat Builder', 'wand']] },
  { id: 'train', label: 'Shortcut Trainer', ic: 'target', pages: [['train', 'Trainer', 'target']] },
  { id: 'catgpt', label: 'CatGPT', ic: 'chat', pages: [['catgpt', 'CatGPT', 'chat']] },
  { id: 'perms', label: 'Permissions', ic: 'shield', pages: [['perms', 'Permissions', 'shield']] },
];
// The sidebar, grouped: your profile on top, then the shortcuts, the AI, what's on your
// desktop, how it looks and sounds, and the app itself.
const SIDE_GROUPS = [
  ['Shortcuts', ['shortcuts', 'library', 'train', 'coach']],
  ['AI', ['catgpt']],
  ['Desktop', ['island', 'catspot', 'appdock', 'drift', 'widgets', 'wallpaper', 'switcher']],
  ['Look & sound', ['appearance', 'pointer', 'sounds', 'ambience']],
  ['App', ['general', 'data', 'checkup', 'about']],
];
const SETTINGS_NAV = [
  ['general', 'General', 'sliders', 'Startup, admin apps, the pause key, nap zones and updates.'],
  ['appearance', 'Appearance', 'palette', 'Your cat, the background and the accent colour that every Cat Key window wears.'],
  ['island', 'Cat Island', 'island', 'A little black notch with cat ears, hanging from the top of your screen: what’s playing, ambience, your shelf, what you copied, the focus timer and how hard your computer works.'],
  ['catspot', 'Cat Spot', 'search', 'Press the Windows key (⌘ Space on a Mac): your apps with their keys, the island’s tools, what’s playing and the timer, and a search for apps, files, settings and the web.'],
  ['appdock', 'Cat Taskbar', 'dockbar', 'In the Windows taskbar’s place: Start (a cat’s eye), your apps with a cat’s ears and tail, then the network, sound, battery and clock. Slide along it and the icons rise in a wave.'],
  ['drift', 'Drift', 'drift', 'Tuck any window away as a little bubble floating on your screen, and click the bubble to get it back. Handy for a window you need often but not all the time. Drift is in beta: it may not always work yet.'],
  ['widgets', 'Widgets', 'widgets', 'On your desktop: the date and time in big letters, a calendar, how hard your computer works, the focus timer and a to-do list. Drag them anywhere.'],
  ['wallpaper', 'Live wallpaper', 'image', 'A living wallpaper behind your desktop icons: our paintings of the meme cats (one follows your cat), any picture brought to life with rain, glow and grain, or any video you like (Lively’s 4K cat videos, say).'],
  ['ambience', 'Ambience', 'waves', 'Sounds to work to: the purr, rain, a storm, a fire, wind, waves and a summer night. Mix as many as you like.'],
  ['switcher', 'App Switcher', 'paw', 'Rest the pointer in a corner, or on the paw, and your open windows show up.'],
  ['pointer', 'Pointer & Paws', 'select', 'Animated pointers, and the paw prints where you click, right-click and scroll.'],
  ['sounds', 'Sounds', 'sound', 'How loud Cat Key is, every sound it makes, and the cat keyboard.'],
  ['coach', 'Shortcut Coach', 'sparkle', 'Notices when you do something the long way, and shows you its shortcut.'],
  ['data', 'Data & Backups', 'folder', 'Import, export, backups and where Cat Key keeps things.'],
  ['checkup', 'Checkup', 'stethoscope', 'Is everything working? Try a shortcut and see what Cat Key hears.'],
  ['about', 'About', 'info', 'Who makes Cat Key, support, and what’s coming.'],
];
const SECTIONS_FOOT = SETTINGS_NAV.map(([id, label, ic]) => ({ id, label, ic, pages: id === 'about' ? [['about', 'About', 'info'], ['whatsnew', 'What’s new', 'news'], ['support', 'Support Me', 'heart'], ['soon', 'Coming soon', 'sparkle']] : [[id, label, ic]] }));
const PREFS = ['general', 'appearance', 'island', 'catspot', 'appdock', 'drift', 'widgets', 'wallpaper', 'ambience', 'switcher', 'pointer', 'sounds', 'data', 'checkup', 'search'];
/** Things the cat does for you (in the sidebar above the settings). */
const TOOLS = ['island', 'catspot', 'appdock', 'drift', 'widgets', 'wallpaper', 'ambience', 'switcher'];
// Old page names (links, saved views) still land somewhere sensible.
/** Parts still being finished: they wear a Beta tag (in the sidebar and on their page). */
const BETA = new Set(['drift']);
const VIEW_ALIAS = { settings: 'general', styling: 'appearance', features: 'island', dock: 'island', profile: 'warrior' };
const sectionOf = (view) => [...SECTIONS, ...SECTIONS_FOOT].find((sec) => sec.pages.some(([id]) => id === view)) || (view === 'search' ? { id: 'search', pages: [['search']] } : SECTIONS[0]);
let FIND = '';

/** Linux: the parts that come to Linux later stay out of the sidebar and search. */
const LINUX = () => S.status?.platform === 'linux';
const LINUX_LATER = new Set(['appdock', 'drift', 'widgets', 'wallpaper', 'coach']);
const WIN_KEY = () => (LINUX() ? 'Super key' : 'Windows key');

/** On a Mac the Cat Taskbar is the Cat Dock (in the Dock's place). On Linux the Windows key is the
 *  Super key, and the parts that come later leave the sidebar. */
function platformLabels() {
  if (!platformLabels.done && LINUX()) {
    platformLabels.done = true;
    for (const g of SIDE_GROUPS) g[1] = g[1].filter((id) => !LINUX_LATER.has(id));
    for (let i = SETTINGS_NAV.length - 1; i >= 0; i--) if (LINUX_LATER.has(SETTINGS_NAV[i][0])) SETTINGS_NAV.splice(i, 1);
    for (const list of [TOOLS, PREFS]) for (let i = list.length - 1; i >= 0; i--) if (LINUX_LATER.has(list[i])) list.splice(i, 1);
    const spot = SETTINGS_NAV.find(([id]) => id === 'catspot');
    if (spot) spot[3] = 'Press the Super key (the one with the Windows logo): your apps with their keys, the island’s tools, what’s playing and the timer, and a search for apps, files, settings and the web.';
    SUMMON_KEYS.windows[0][1] = 'The Super key, on its own';
    return;
  }
  if (platformLabels.done || PLAT() !== 'mac') return;
  platformLabels.done = true;
  const nav = SETTINGS_NAV.find(([id]) => id === 'appdock');
  nav[1] = 'Cat Dock';
  nav[3] = 'In the Dock’s place: the cat’s nose opens Cat Start, then your apps with a cat’s ears and tail, and the litter box for the Bin. Slide along it and the icons rise in a wave.';
  for (const sec of SECTIONS_FOOT) if (sec.id === 'appdock') { sec.label = 'Cat Dock'; sec.pages = [['appdock', 'Cat Dock', sec.ic]]; }
}

function renderSide() {
  platformLabels();
  const box = $('#side');
  if (!box) return;
  const hadFocus = document.activeElement?.id === 'side-find';
  box.textContent = '';
  const cur = sectionOf(S.view).id;
  const item = (sec) => h('button', { class: 'side-item', type: 'button', 'aria-current': cur === sec.id ? 'page' : null, title: sec.label,
    onclick: () => { FIND = ''; setView(sec.pages[0][0]); } }, h('span', { class: 'ic', html: icon(sec.ic) }), h('span', { class: 'lbl', text: sec.label }),
    BETA.has(sec.id) ? h('span', { class: 'beta', text: 'Beta' }) : null);
  const find = h('input', { id: 'side-find', type: 'search', placeholder: 'Search settings', autocomplete: 'off', spellcheck: 'false', value: FIND, 'aria-label': 'Search settings',
    oninput: (e) => { FIND = e.target.value; if (FIND.trim()) { if (S.view !== 'search') setView('search'); else renderSettings(); } else if (S.view === 'search') setView('general'); },
    onkeydown: (e) => { if (e.key === 'Escape') { FIND = ''; e.target.value = ''; if (S.view === 'search') setView('general'); } } });
  const on = S.config.enabled;
  const all = Object.fromEntries([...SECTIONS, ...SECTIONS_FOOT].map((sec) => [sec.id, sec]));
  const silent = S.config.settings.sounds === false;
  box.append(
    supportPin(),
    h('label', { class: 'side-find' }, h('span', { class: 'ic', html: icon('search') }), find),
    item(all.profile),
    permsItem(item(all.perms)),
    ...SIDE_GROUPS.flatMap(([label, ids]) => [h('div', { class: 'side-label', text: label }), ...ids.map((id) => all[id]).filter(Boolean).map(item)]),
    h('div', { class: 'side-gap' }),
    sideUpdate(),
    h('div', { class: 'side-row' },
      h('button', { class: `side-sleep${on ? '' : ' asleep'}`, type: 'button', role: 'switch', 'aria-checked': String(on), title: on ? `Put ${cat()} to sleep: the shortcuts and everything chosen in Sleep’s choices nap` : `Wake ${cat()} up`, onclick: () => setMaster(!S.config.enabled) },
        h('span', { class: 'lbl', text: on ? `${cat()} is awake` : `${cat()} is asleep` }),
        h('span', { class: 'switch', 'aria-checked': String(on) }, h('span', { class: 'knob' }))),
      h('button', { class: 'side-mini', type: 'button', title: 'What sleeps with the cat', 'aria-label': 'What sleeps with the cat', html: icon('more'), onclick: (e) => sleepMenu(e.currentTarget) })),
    h('div', { class: 'side-row' },
      h('button', { class: 'side-mini wide quit', type: 'button', title: 'Quit Cat Key: everything stops until you open it again', html: `${icon('power')}<span>Quit Cat Key</span>`, onclick: quitApp })));
  if (hadFocus) { const f = $('#side-find'); f.focus(); f.setSelectionRange(f.value.length, f.value.length); }
  renderTitleBits(silent);
}

/** The title bar's own buttons beside the purr: Support, and Cat Key's sounds (Silent). */
function renderTitleBits(silent = S.config.settings.sounds === false) {
  const sb = $('#btn-silent');
  if (sb) {
    sb.innerHTML = `${icon(silent ? 'mute' : 'sound')}<span>${silent ? 'Silent' : 'Sounds'}</span>`;
    sb.classList.toggle('on', silent);
    sb.setAttribute('aria-pressed', String(silent));
    sb.title = silent ? 'Cat Key is silent: press for its sounds again' : 'Silence Cat Key’s own sounds (clicks, switching, the cat’s voice, the cat keyboard). The purr and ambience keep playing.';
    sb.onclick = () => commitSettings({ sounds: silent });
  }
  const sp = $('#btn-support');
  if (sp && !sp.dataset.ready) {
    sp.dataset.ready = '1';
    sp.innerHTML = `${icon('heart')}<span>Support Me</span>`;
    sp.onclick = () => { supHide(true); FIND = ''; setView('support'); };
    supHover(sp, 'below');
  }
  sp?.setAttribute('aria-pressed', String(S.view === 'support'));
}

/** Support, pinned at the top of the sidebar (and in the title bar): rest on it for the ways
 *  to support Cat Key; click it for the Support page (and who makes it). */
function supportPin() {
  const pin = h('button', { class: 'sup-pin', type: 'button', 'aria-current': S.view === 'support' ? 'page' : null, title: 'Support Cat Key', onclick: () => { supHide(true); FIND = ''; setView('support'); } },
    h('span', { class: 'ic', html: icon('heart') }),
    h('span', { class: 'txt' }, h('b', { text: 'Support Me' }), h('span', { class: 'by', text: `by ${AUTHOR.name}` })));
  supHover(pin, 'side');
  return h('div', { class: 'side-sup' }, pin);
}

// The ways to support Cat Key, shown beside whichever Support button the pointer rests on. It
// lives on the page itself (not inside the sidebar), so nothing clips it or makes the sidebar scroll.
const SUP = { pop: null, t: 0, at: null };
function supPop() {
  if (SUP.pop?.isConnected) return SUP.pop;
  SUP.pop = h('div', { class: 'sup-pop', role: 'menu', onpointerenter: () => clearTimeout(SUP.t), onpointerleave: () => supHide() },
    h('b', { text: 'Support Cat Key' }),
    h('span', { class: 'hint', text: 'Free and open source. If it saves you time, buy the cat a coffee:' }),
    ...SUPPORT_WAYS.map((w) => h('button', { class: 'sup-way', type: 'button', role: 'menuitem', onclick: (e) => { e.stopPropagation(); supHide(true); invoke('open_link', { url: w.url }).catch((err) => toast(String(err), { kind: 'warn' })); } },
      h('span', { class: 'ic', html: icon(w.icon) }), h('span', { class: 'txt' }, h('b', { text: w.title }), h('span', { text: w.sub })))),
    h('span', { class: 'hint sup-follow', text: `Follow ${AUTHOR.name}:` }),
    socialTiles(SOCIALS),
    h('span', { class: 'hint sup-follow', text: APP_SOCIALS.length ? 'Follow Cat Key:' : 'Cat Key’s own pages: on the way' }),
    APP_SOCIALS.length ? socialTiles(APP_SOCIALS) : null);
  layer().append(SUP.pop);
  return SUP.pop;
}
function socialTiles(list) {
  return h('div', { class: 'sup-socials' }, ...list.map((x) => h('button', { class: 'sup-soc', type: 'button', role: 'menuitem', title: `${x.title} · ${x.sub}`, 'aria-label': `${x.title}, ${x.sub}`,
    onclick: (e) => { e.stopPropagation(); supHide(true); invoke('open_link', { url: x.url }).catch((err) => toast(String(err), { kind: 'warn' })); } },
  h('span', { class: 'mk', text: x.mark }), h('span', { class: 'nm', text: x.title }))));
}
function supShow(anchor, where) {
  clearTimeout(SUP.t);
  const pop = supPop();
  SUP.at = anchor;
  const r = anchor.getBoundingClientRect();
  const w = pop.offsetWidth || 250;
  const left = where === 'side' ? r.left : Math.max(8, Math.min(window.innerWidth - w - 8, r.right - w));
  pop.style.left = `${Math.round(left)}px`;
  pop.style.top = `${Math.round(r.bottom + 6)}px`;
  pop.classList.add('show');
  anchor.closest('.side-sup')?.classList.add('hot');
}
function supHide(now) {
  clearTimeout(SUP.t);
  const go = () => { SUP.pop?.classList.remove('show'); document.querySelectorAll('.side-sup.hot').forEach((e) => e.classList.remove('hot')); };
  if (now) go(); else SUP.t = setTimeout(go, 220);
}
function supHover(el, where) {
  el.addEventListener('pointerenter', () => supShow(el, where));
  el.addEventListener('pointerleave', () => supHide());
  el.addEventListener('focus', () => supShow(el, where));
  el.addEventListener('blur', () => setTimeout(() => { if (!SUP.pop?.contains(document.activeElement)) supHide(); }, 0));
}

const SLEEP_PARTS = [
  ['island', 'The Cat Island'], ['taskbar', 'The Cat Taskbar and Cat Start'], ['widgets', 'Widgets'], ['wallpaper', 'The live wallpaper'],
  ['switcher', 'The app switcher'], ['paws', 'Paw prints and the cat pointer'], ['coach', 'Shortcut Coach tips'],
  ['keySounds', 'The cat keyboard'], ['ambience', 'Ambience (back on when it wakes)'],
];
const sleepNow = () => ({ island: true, taskbar: true, widgets: true, wallpaper: true, switcher: true, paws: true, coach: true, dock: true, keySounds: true, ambience: true, ...(S.config.settings.sleep || {}) });
/** Sleep's choices: the shortcuts always nap with the cat; everything else does unless kept awake. */
function sleepMenu(anchor) {
  const z = sleepNow();
  showPop(anchor, h('div', { class: 'pop sleep-pop' },
    h('b', { text: `When ${cat()} sleeps` }),
    h('p', { class: 'hint', text: 'The shortcuts always nap. Everything ticked naps too; untick what should stay awake.' }),
    ...SLEEP_PARTS.map(([k, label]) => h('label', { class: 'sleep-check' },
      h('input', { type: 'checkbox', checked: z[k] !== false, onchange: (e) => commitSettings({ sleep: { ...sleepNow(), [k]: e.target.checked } }) }), h('span', { text: label })))));
}

async function quitApp() {
  if (!(await confirmBox('Quit Cat Key?', `Your shortcuts, ${cat()}, the island, the taskbar and widgets all stop until you open Cat Key again. To just hide this window, use the × at the top.`, 'Quit'))) return;
  invoke('quit_app').catch(() => {});
}

/** The update button, always in the sidebar: checks GitHub, and installs the new version in one click. */
function sideUpdate() {
  const st = UPD.state;
  const ready = st === 'ready';
  const busy = st === 'checking' || st === 'installing';
  const label = ready ? `Update to ${UPD.info.latest}` : st === 'installing' ? (UPD.phase === 'restart' ? 'Opening the new one…' : 'Downloading…') : st === 'checking' ? 'Checking…'
    : st === 'latest' ? `Up to date · ${S.status.version || ''}` : 'Check for updates';
  return h('button', { class: `side-item side-upd${ready ? ' ready' : ''}`, type: 'button', disabled: busy,
    title: ready ? `Cat Key ${UPD.info.latest} is out (you have ${UPD.info.current}). Click to install it; Cat Key opens again by itself.` : 'Look for a new version of Cat Key',
    onclick: () => (ready ? installUpdate() : checkUpdates(false)) },
    h('span', { class: `ic${busy ? ' spin' : ''}`, html: icon(ready ? 'sparkle' : 'refresh') }), h('span', { text: label }));
}

function renderTabs() {
  const box = $('#tabs');
  box.textContent = '';
  renderSide();
  const sec = sectionOf(S.view);
  box.hidden = sec.pages.length < 2;
  const libN = L.data ? libPacks().filter((p) => p._origin !== 'community').length : null;
  const counts = { shortcuts: rules().length, templates: allTemplates().length, library: libN };
  for (const [id, label, ic] of sec.pages) {
    const n = counts[id];
    box.append(h('button', { class: 'tab', type: 'button', role: 'tab', 'aria-selected': String(S.view === id), onclick: () => setView(id) },
      h('span', { class: 'ic', html: icon(ic) }), h('span', { text: label }), n == null ? null : h('span', { class: 'count', text: String(n) })));
  }
}

const VIEW_BOX = { shortcuts: '#list', library: '#library', templates: '#templates', ai: '#aihelp', train: '#train', warrior: '#warrior', coach: '#coach-page', catgpt: '#catgpt-page', perms: '#perms-page', about: '#about-page', support: '#about-page', whatsnew: '#about-page', soon: '#soon-page', ...Object.fromEntries(PREFS.map((p) => [p, '#prefs-page'])) };
// A line under the page's name for the pages that have none of their own: what it's for.
const PAGE_LEDE = {
  shortcuts: () => `Your own shortcuts: the keys you press, and what ${cat()} does then (another key, an app, a website, a folder, some text). Switch one off any time, or make a new one.`,
  warrior: () => `You and ${cat()}: the shortcuts you use, the time they save you, your streak and your rank. Every shortcut you use earns XP and dresses ${cat()} up.`,
};
function applyView() {
  for (const v of Object.keys(VIEW_BOX)) $('#app').classList.toggle(`view-${v}`, S.view === v);
  const lede = $('#page-lede');
  if (lede) { const t = PAGE_LEDE[S.view]?.(); lede.hidden = !t; lede.textContent = t || ''; }
  if (S.view !== 'shortcuts' && SEL.on) setSelecting(false);
  if (S.view === 'library') renderLibrary();
  if (S.view === 'ai') { if (!L.data) libData().then(renderAI); renderAI(); }
  if (S.view === 'train') renderTrain();
  if (S.view !== 'train') { trainStop(); typingStop(); }
  if (S.view === 'warrior') renderWarrior();
  if (S.view === 'about') renderAbout();
  if (S.view === 'support') renderSupport();
  if (S.view === 'whatsnew') renderWhatsNew();
  if (S.view === 'coach') renderCoach();
  if (S.view === 'catgpt') renderCatGPT();
  if (S.view === 'perms') renderPerms();
  permBanner();
  $('#btn-about')?.setAttribute('aria-pressed', String(S.view === 'about'));
  $('#btn-soon')?.setAttribute('aria-pressed', String(S.view === 'soon'));
  if (S.view === 'soon') renderSoon();
  const wasPrefs = SETTINGS_OPEN;
  SETTINGS_OPEN = PREFS.includes(S.view);
  for (const sec of [...SECTIONS, ...SECTIONS_FOOT]) $('#app').classList.toggle(`sec-${sec.id}`, sectionOf(S.view).id === sec.id);
  if (SETTINGS_OPEN) renderSettings();
  else if (wasPrefs) { if (REC?.kind === 'pause') stopRecording(); settingMinis.forEach((m) => m.destroy()); settingMinis = []; $('#prefs-page').textContent = ''; }
}

function setView(v) {
  v = VIEW_ALIAS[v] || v;
  if (S.view === v) return;
  S.view = v;
  sounds.pop();
  renderTabs();
  applyView();
  const scroll = $('#scroll');
  const gap = $('#tabs').getBoundingClientRect().top - scroll.getBoundingClientRect().top;
  if (gap < 0) scroll.scrollTo({ top: scroll.scrollTop + gap - 12, behavior: reduced() ? 'auto' : 'smooth' });
  if (!reduced()) $(VIEW_BOX[v] || '#list').animate([{ opacity: 0, transform: 'translateY(10px)' }, { opacity: 1, transform: 'none' }], { duration: 280, easing: 'cubic-bezier(.22,1,.36,1)' });
}

function renderTitle() {
  $('#admin-badge').hidden = !S.status.admin || LINUX();
}

const fmtCount = (n) => (n >= 10000 ? `${Math.round(n / 1000)}k` : n >= 1000 ? `${(n / 1000).toFixed(1).replace(/\.0$/, '')}k` : String(n));

function renderHero() {
  const on = S.config.enabled;
  const active = rules().filter((r) => r.enabled).length;
  const bubble = $('#bubble');
  const text = on ? (active ? `Mrrp! ${active} shortcut${active === 1 ? ' is' : 's are'} purring.` : `${cat()} is ready for shortcuts.`) : `Zzz… ${cat()} is napping.`;
  if (bubble.dataset.text !== text) {
    bubble.dataset.text = text;
    bubble.textContent = text;
    bubble.classList.remove('swap');
    void bubble.offsetWidth;
    bubble.classList.add('swap');
  }
  $('#sub').textContent = !on
    ? 'Every key works like normal until you wake ' + cat() + ' up.'
    : PLAT() === 'mac'
      ? (active ? `Your shortcuts work in every app. Press one anywhere and ${cat()} taps along.` : `Pick shortcuts from the Library or make your own, and ${cat()} runs them in every app.`)
      : rules().some((r) => r.source === STARTER || (r.trigger === 'LAlt+C' && r.action?.keys === 'LCtrl+C'))
        ? 'Alt now works like ⌘ on a Mac, in every app. Press one anywhere and ' + cat() + ' taps along.'
        : (active ? `Your shortcuts work in every app. Press one anywhere and ${cat()} taps along.` : `Pick shortcuts from the Library or make your own, and ${cat()} runs them in every app.`);
  const master = $('#master');
  master.setAttribute('aria-checked', String(on));
  master.querySelector('.switch').setAttribute('aria-checked', String(on));
  $('#master-label').textContent = on ? 'Awake' : 'Napping';
  paintParts();
  $('#chip-today').innerHTML = `${icon('paw')}<b class="tick">${fmtCount(S.stats.today || 0)}</b> remaps today`;
  $('#chip-on').innerHTML = `${icon('keyboard')}${active} of ${rules().length} on`;
  $('#app').classList.toggle('napping', !on);
  hero.setMood(on ? 'awake' : 'nap');
  const xp = xpBreakdown();
  const r = rankFor(xp.total);
  $('#hero-profile').replaceChildren(
    h('span', { class: 'hp-rank' }, h('span', { html: icon('star'), style: { display: 'inline-flex' } }), h('b', { text: r.name })),
    h('span', { class: 'hp-bar', 'aria-hidden': 'true' }, h('span', { style: { width: `${r.pct}%` } })),
    h('span', { class: 'hp-xp', text: `${xp.total.toLocaleString()} XP` }),
    h('span', { class: 'hp-go', text: 'Your profile ›' }));
}

/** The fun part, one click from the top: pick another cat right next to her. */
// Every cat, right under the hero cat: click one and it's yours (no picker to open).
const STRIP = { key: '', minis: [] };
// A cat shown right beside another, out of its own group (Wa Wa Wa next to Khalid: one
// look at him, near the front where everyone sees him).
const BESIDE = { wawa: 'khalid' };
function catButtons(size, cls, minis, after) {
  const me = myCat();
  const out = [];
  const all = allCats();
  for (const [g, label] of CAT_GROUPS) {
    const cats = [];
    for (const c of all.filter((k) => catGroup(k) === g && !(BESIDE[k.id] && all.some((t) => t.id === BESIDE[k.id])))) {
      cats.push(c, ...all.filter((k) => BESIDE[k.id] === c.id));
    }
    if (!cats.length) continue;
    out.push({ group: g, label, cats: cats.map((c) => {
      const mini = h('span', { class: 'mini' });
      const b = h('button', { class: `${cls}${c.id === me.id ? ' on' : ''}`, type: 'button', role: 'radio', 'data-cat': c.id, title: c.tag ? `${c.full} · ${c.tag}` : c.full, 'aria-checked': String(c.id === me.id), 'aria-label': c.full,
        onclick: () => chooseCat(c).then(() => { floatHearts($('#cushion')); after?.(c); }) },
        mini, h('span', { class: 'nm', text: catTitle(c) }));
      minis.push(new Mascot(mini, { size, look: myLook(c) }));
      return b;
    }) });
  }
  return out;
}
function renderCatStrip() {
  const el = $('#cat-strip');
  if (!el || typeof allCats !== 'function') return;
  const me = myCat();
  const key = allCats().map((c) => `${c.id}:${JSON.stringify(myLook(c).gear || [])}`).join(',');
  if (key === STRIP.key && el.querySelector('.cs-row')) {
    for (const b of el.querySelectorAll('[data-cat]')) { const on = b.dataset.cat === me.id; b.classList.toggle('on', on); b.setAttribute('aria-checked', String(on)); }
    el.querySelector('.cs-cat.on')?.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'smooth' });
    renderCatSync(el);
    return;
  }
  STRIP.key = key;
  STRIP.minis.forEach((m) => m.destroy());
  STRIP.minis = [];
  el.textContent = '';
  const row = h('div', { class: 'cs-row' });
  catButtons(46, 'cs-cat', STRIP.minis).forEach((grp, i) => {
    if (i) row.append(h('span', { class: 'cs-group', title: grp.label, 'aria-hidden': 'true' }));
    row.append(...grp.cats);
  });
  row.append(h('button', { class: 'cs-more', type: 'button', html: `${icon('wand')}<span>Make your own</span>`, onclick: () => { W.editor = true; setView('warrior'); setTimeout(() => $('#wr-cats')?.scrollIntoView({ behavior: 'smooth', block: 'start' }), 300); } }));
  row.addEventListener('wheel', (e) => { if (Math.abs(e.deltaY) > Math.abs(e.deltaX)) { e.preventDefault(); row.scrollLeft += e.deltaY; } }, { passive: false });
  el.append(row);
  renderCatSync(el);
  requestAnimationFrame(() => row.querySelector('.cs-cat.on')?.scrollIntoView({ block: 'nearest', inline: 'center' }));
}

/** Beside the cats: "Sync wallpaper". On, your cat's painting is the wallpaper and changes
 *  with your cat; off, the wallpaper stays as it is when you change cats. */
function renderCatSync(el) {
  let b = el.querySelector('.cs-sync');
  if (!b) {
    b = h('button', { class: 'cs-sync', type: 'button', role: 'switch', onclick: () => {
      if (wallSynced()) {
        setWall({ source: `art:${catArtId()}` }).then(() => toast('The wallpaper stays as it is when you change cats.'));
      } else {
        setWall({ on: true, source: 'art:cat' }).then(() => toast(`${catTitle(myCat())}’s painting is your wallpaper now. Change cats and it changes too.`));
      }
    } });
    el.append(b);
  }
  const on = wallSynced();
  b.classList.toggle('on', on);
  b.setAttribute('aria-checked', String(on));
  b.title = on ? 'Your cat’s painting is the wallpaper, and changes when you change cats. Press to keep the wallpaper as it is.' : 'Make your cat’s painting the wallpaper, changing with your cat';
  b.innerHTML = `${icon('image')}<span>Sync wallpaper</span><span class="switch small" aria-hidden="true"><span class="knob"></span></span>`;
  b.querySelector('.switch').setAttribute('aria-checked', String(on));
}

function catQuickPicker(anchor) {
  const me = myCat();
  const grid = h('div', { class: 'qp-grid' });
  for (const [g, label] of CAT_GROUPS) {
    const cats = allCats().filter((c) => catGroup(c) === g);
    if (!cats.length) continue;
    for (const c of cats) {
      const mini = h('span', { class: 'mini' });
      grid.append(h('button', { class: `qp-cat${c.id === me.id ? ' on' : ''}`, type: 'button', title: c.tag ? `${c.full} · ${c.tag}` : c.full, 'aria-pressed': String(c.id === me.id),
        onclick: () => { closePop(); chooseCat(c).then(() => { hero?.knead(1400); floatHearts($('#cushion')); }); } },
        mini, h('span', { class: 'nm', text: catTitle(c) })));
      new Mascot(mini, { size: 58, look: myLook(c) });
    }
  }
  showPop(anchor, h('div', { class: 'pop qp' },
    h('div', { class: 'qp-head' }, h('b', { text: 'Pick your cat' }), h('span', { class: 'hint', text: 'Just the look: your rank and stats stay yours.' })),
    grid,
    h('div', { class: 'qp-foot' },
      h('button', { class: 'btn small', type: 'button', html: `${icon('star')}<span>Dress up</span>`, onclick: () => { closePop(); setView('warrior'); setTimeout(() => $('.wardrobe')?.scrollIntoView({ behavior: 'smooth', block: 'center' }), 300); } }),
      h('button', { class: 'btn small', type: 'button', html: `${icon('wand')}<span>Make your own</span>`, onclick: () => { closePop(); W.editor = true; setView('warrior'); setTimeout(() => $('#wr-cats')?.scrollIntoView({ behavior: 'smooth', block: 'start' }), 300); } }))));
}

function checkupRows() {
  const rows = checkupRowsFor();
  if (typeof PULSE !== 'undefined' && PULSE.deaf) {
    rows.unshift({ level: 'bad', title: `${cat()} can’t hear your keyboard`, desc: PLAT() === 'mac'
      ? 'macOS stopped handing keys to Cat Key. Quit Cat Key and open it again; if it keeps happening, press Allow above or use Report a problem.'
      : 'Windows stopped handing keys to Cat Key, so shortcuts, recording and training can’t work. Usually another keyboard program or an app running as administrator is in the way. Quit Cat Key and open it again; if it keeps happening, use Report a problem.',
      actions: [['Wake it up', () => invoke('keyboard_pulse', { refresh: true, typed: 0 }).then(() => { PULSE.deaf = false; toast('Woken up. Try a shortcut.'); refreshStatusNow(); })]] });
  }
  return rows;
}
function checkupRowsFor() {
  if (PLAT() === 'mac') return macCheckupRows();
  const st = S.status;
  const s = S.config.settings;
  const rows = [];
  const kbPerm = LINUX() ? (PERMS.list || []).find((p) => p.id === 'keyboard') : null;
  if (st.engineRunning === false && LINUX() && (!kbPerm || kbPerm.state !== 'on')) {
    // Linux: the keyboard waits for its permission (the banner on top asks for it), and starts by
    // itself once it's allowed.
    rows.push({ level: 'warn', title: 'The keyboard waits for keyboard access', desc: 'Your shortcuts, remapped keys and the Super key for Cat Spot start the moment it’s allowed. Allow asks for your password once.', actions: [['Allow', () => invoke('permission_allow', { id: 'keyboard' }).catch(() => {})]] });
  } else if (st.engineRunning === false) {
    rows.push({ level: 'bad', title: 'The keyboard engine isn’t running', desc: 'Your shortcuts are off until Cat Key restarts.', actions: [['Restart Cat Key', () => invoke('restart_app')]] });
  } else {
    rows.push({ level: 'ok', title: 'Keyboard engine is running', desc: 'Every shortcut is handled the moment you press it.' });
  }
  // Linux: starting at sign-in; admin mode and PowerToys are Windows things.
  if (LINUX()) {
    rows.push(s.launchAtStartup
      ? { level: 'ok', title: 'Starts when you sign in', desc: 'Wakes up quietly when you sign in to your desktop.' }
      : { level: 'info', title: 'Doesn’t start when you sign in', desc: 'After a restart you’d have to open Cat Key yourself.', actions: [['Turn on', () => commitSettings({ launchAtStartup: true }).then(() => setTimeout(refreshStatusNow, 400))]] });
    return rows;
  }
  if (!s.launchAtStartup) {
    rows.push({ level: 'info', title: 'Doesn’t start with Windows', desc: 'After a restart you’d have to open Cat Key yourself.', actions: [['Turn on', () => commitSettings({ launchAtStartup: true }).then(() => setTimeout(refreshStatusNow, 800))]] });
  } else if (st.startup === 'blocked') {
    rows.push({ level: 'warn', title: 'Windows switched Cat Key off in Startup apps', desc: 'Find Cat Key in that list and switch it on, so it wakes up every time you sign in.', actions: [['Open Startup apps', () => invoke('open_system_page', { page: 'startup' }).catch((e) => toast(String(e), { kind: 'err' }))]] });
  } else if (st.startup === 'missing') {
    rows.push({ level: 'warn', title: 'Start with Windows isn’t set up yet', desc: 'One click and Cat Key wakes up quietly every time you sign in.', actions: [['Fix it', async () => {
      try { await invoke('repair_startup'); toast('Fixed. Cat Key now starts with Windows.'); } catch (e) { toast(`Couldn’t fix it: ${e}`, { kind: 'err' }); }
      refreshStatusNow();
    }]] });
  } else {
    rows.push({ level: 'ok', title: 'Starts with Windows', desc: 'Wakes up quietly in the tray when you sign in.' });
  }
  if (st.admin) {
    rows.push({ level: 'ok', title: 'Works in admin apps too', desc: 'Running as administrator, so Task Manager and admin terminals get your shortcuts.' });
  } else if (s.adminMode) {
    rows.push({ level: 'warn', crucial: true, title: 'Admin mode is on, but this copy runs normally', desc: 'Give permission once more so shortcuts reach apps running as administrator.', actions: [['Allow', () => setAdmin(true)]] });
  } else {
    rows.push({ level: 'warn', crucial: true, title: 'Cat Key isn’t running as administrator', desc: 'Windows keeps apps running as administrator (Task Manager, admin terminals, some games and installers) apart, so your shortcuts, the Windows key and Cat Start don’t reach them. Allow once and they do.', actions: [['Allow', () => setAdmin(true)]] });
  }
  if (st.powertoysRunning) {
    rows.push({ level: 'bad', title: 'PowerToys Keyboard Manager is on: switch it off', desc: 'It changes the same keys as Cat Key, so a press can be handled twice: an error sound, or a shortcut you have to press twice. In PowerToys, open Keyboard Manager and turn it off. Your shortcuts already live here.', actions: [
      ['Open PowerToys', () => invoke('open_system_page', { page: 'powertoys' }).catch((e) => toast(String(e), { kind: 'warn' }))],
      ['Import its shortcuts', importPowerToys],
    ] });
  } else {
    rows.push({ level: 'ok', title: 'No other remapper is fighting for your keys', desc: 'Cat Key has the keyboard to itself.' });
  }
  if (st.grabAndMove) {
    rows.push({ level: 'warn', title: 'PowerToys Grab And Move listens to Alt too', desc: 'It holds Alt back for a moment to see whether you drag a window. Cat Key copes with that now, but for the smoothest Alt shortcuts set Grab And Move to the Windows key: PowerToys → Grab And Move → Activation key.', actions: [
      ['Open PowerToys', () => invoke('open_system_page', { page: 'powertoys' }).catch((e) => toast(String(e), { kind: 'warn' }))],
    ] });
  }
  return rows;
}

/** When Allow was last pressed for the keyboard (Mac), to say more if it didn't take. */
let macKeyTried = 0;
/** The Mac's checkup: the permission that lets Cat Key use the keyboard, where it runs from, login. */
function macCheckupRows() {
  const st = S.status;
  const s = S.config.settings;
  const rows = [];
  const page = (p) => () => invoke('open_system_page', { page: p }).catch((e) => toast(String(e), { kind: 'err' }));
  const allow = (what) => async () => {
    if (what === 'keyboard') { macKeyTried = Date.now(); setTimeout(() => { refreshStatusNow(); }, 9000); }
    try {
      const ok = await invoke('mac_allow', { what });
      toast(ok ? 'Allowed. Thank you!' : what === 'keyboard'
        ? 'Switch on Cat Key in the list macOS just opened. Your shortcuts start by themselves.'
        : 'Switch on Cat Key in the list macOS just opened, then choose Quit & Reopen.', { ms: 10000 });
    } catch (e) { toast(String(e), { kind: 'err' }); }
    setTimeout(refreshStatusNow, 1500);
  };
  if (st.tempPlace) {
    rows.push({ level: 'warn', crucial: true, title: 'Move Cat Key to Applications first', desc: 'It’s running from the disk image or Downloads, where macOS forgets its permissions. Drag Cat Key into Applications and open it from there.' });
  }
  if (!st.keyboardAllowed && macKeyTried && Date.now() - macKeyTried > 8000) {
    // Allow didn't take: an old Cat Key's switch is still in the list (macOS won't let an app clear it by itself every time).
    rows.push({ level: 'bad', title: 'Let Cat Key use the keyboard', desc: 'Still not allowed: the Cat Key switch in that list belongs to an older copy. In Privacy & Security → Accessibility, click Cat Key, press the − button under the list to remove it, then press Allow here again and switch the new Cat Key on. Still off? Restart Cat Key.', actions: [['Open Accessibility', page('accessibility')], ['Allow', allow('keyboard')], ['Restart Cat Key', () => invoke('restart_app')]] });
  } else if (!st.keyboardAllowed) {
    rows.push({ level: 'bad', title: 'Let Cat Key use the keyboard', desc: 'macOS needs your OK in Privacy & Security → Accessibility. Press Allow, then switch on Cat Key in the list. Already switched on? That switch belongs to the version before this update, which macOS no longer accepts: Allow clears it and asks again.', actions: [['Allow', allow('keyboard')], ['Open Accessibility', page('accessibility')]] });
  } else if (st.engineRunning === false) {
    rows.push({ level: 'warn', title: 'The keyboard is starting', desc: 'Allowed. If it stays like this, quit Cat Key and open it again.', actions: [['Restart Cat Key', () => invoke('restart_app')]] });
  } else {
    rows.push({ level: 'ok', title: 'Keyboard engine is running', desc: 'Allowed in Privacy & Security. Every shortcut is handled the moment you press it.' });
  }
  if (st.screenAllowed === false) {
    rows.push({ level: 'info', title: 'CatGPT can’t see your screen yet', desc: 'Screenshots, the canvas and recordings need Privacy & Security → Screen & System Audio Recording. Press Allow, switch on Cat Key, then choose Quit & Reopen. Already on from an earlier version? Allow clears that old switch and asks again.', actions: [['Allow', allow('screen')]] });
  } else if (st.screenAllowed) {
    rows.push({ level: 'ok', title: 'CatGPT can see your screen', desc: 'Allowed in Screen & System Audio Recording, for screenshots, the canvas and recordings.' });
  }
  if (!s.launchAtStartup) {
    rows.push({ level: 'info', title: 'Doesn’t open at login', desc: 'After a restart you’d have to open Cat Key yourself.', actions: [['Turn on', () => commitSettings({ launchAtStartup: true }).then(() => setTimeout(refreshStatusNow, 800))]] });
  } else if (st.startup === 'missing') {
    rows.push({ level: 'warn', title: 'Open at login isn’t set up yet', desc: 'One click and Cat Key opens quietly every time you log in.', actions: [['Fix it', async () => {
      try { await invoke('repair_startup'); toast('Fixed. Cat Key now opens at login.'); } catch (e) { toast(`Couldn’t fix it: ${e}`, { kind: 'err' }); }
      refreshStatusNow();
    }]] });
  } else {
    rows.push({ level: 'ok', title: 'Opens at login', desc: 'Wakes up quietly in the menu bar when you log in.' });
  }
  return rows;
}

function checkupEl(rows) {
  const list = h('div', { class: 'checkup-list' });
  for (const r of rows) {
    const ic = r.level === 'ok' ? 'check' : r.level === 'info' ? 'info' : 'warn';
    list.append(h('div', { class: `check-row ${r.level}` },
      h('span', { class: 'check-ico', html: icon(ic) }),
      h('div', { class: 'txt' }, h('div', { class: 't1', text: r.title }), r.desc ? h('div', { class: 't2', text: r.desc }) : null),
      r.actions ? h('div', { class: 'acts' }, ...r.actions.map(([label, fn], i) =>
        h('button', { class: `btn small${i === 0 && r.level !== 'ok' ? ' strong' : ''}`, type: 'button', text: label, onclick: fn }))) : null));
  }
  return list;
}

// A box that shows exactly what reaches an app when you press a shortcut here.
function testPadEl() {
  const seen = [];
  const log = h('div', { class: 'pad-log' });
  const keyName = (e) => {
    const c = e.code || '';
    if (/^Key[A-Z]$/.test(c)) return c.slice(3);
    if (/^Digit\d$/.test(c)) return c.slice(5);
    if (/^F\d{1,2}$/.test(c)) return c;
    const map = { Escape: 'Esc', ArrowLeft: '←', ArrowRight: '→', ArrowUp: '↑', ArrowDown: '↓', ' ': 'Space' };
    return map[e.key] || e.key;
  };
  const show = () => {
    log.textContent = '';
    if (!seen.length) { log.append(h('span', { class: 'hint', text: 'Nothing pressed yet.' })); return; }
    for (const x of seen.slice(-3).reverse()) {
      log.append(h('div', { class: `pad-row ${x.kind}` }, h('b', { text: x.combo }), h('span', { text: x.note })));
    }
  };
  const pad = h('div', { class: 'pad', tabindex: '0', role: 'textbox', 'aria-label': 'Test pad. Click, then press a shortcut' },
    h('div', { class: 'pad-hint', html: `${icon('keyboard')}<span>Click here, then press one of your shortcuts${PLAT() === 'mac' ? '' : ', like Alt + C'}</span>` }), log);
  pad.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && !e.ctrlKey && !e.altKey && !e.shiftKey && !e.metaKey) { pad.blur(); return; } // Esc still closes Settings
    e.preventDefault();
    e.stopPropagation();
    if (['Control', 'Alt', 'Shift', 'Meta', 'AltGraph'].includes(e.key)) return;
    const mods = [e.metaKey && 'Win', e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift'].filter(Boolean);
    const key = keyName(e);
    const combo = [...mods, key].join(' + ');
    const trig = [...mods, key.length === 1 ? key.toUpperCase() : key].join('+');
    const caught = S.config.enabled && rules().some((r) => r.enabled && K.overlaps(r.trigger, trig));
    const x = caught
      ? { kind: 'bad', combo, note: 'slipped through unchanged' }
      : { kind: mods.length ? 'ok' : 'plain', combo, note: mods.length ? 'reached the app' : '' };
    if (e.repeat) return;
    seen.push(x);
    show();
  });
  pad.addEventListener('keyup', (e) => { e.preventDefault(); e.stopPropagation(); });
  show();
  return h('div', { class: 'padwrap' }, pad,
    h('p', { class: 'hint', style: { margin: '0' }, text: PLAT() === 'mac' ? 'Press a shortcut here and you see what your apps get instead, once.' : 'Press Alt + C here and you should see Ctrl + C, once. Alt + Q closes this window, just like everywhere else.' }));
}

// Key log: what Cat Key sees and sends, to understand a shortcut that misbehaves.
const KEYLOG = { on: false, lines: [], timer: null, synced: false };

function keyLogPaint() {
  const pre = $('#keylog-lines');
  if (pre) {
    pre.textContent = KEYLOG.lines.length ? KEYLOG.lines.join('\n') : 'Nothing logged yet.';
    pre.scrollTop = pre.scrollHeight;
  }
  const btn = $('#keylog-toggle');
  if (btn) {
    btn.innerHTML = KEYLOG.on ? `${icon('block')}<span>Stop key log</span>` : `${icon('keyboard')}<span>Start key log</span>`;
    btn.classList.toggle('strong', !KEYLOG.on);
  }
  $('#keylog-dot')?.classList.toggle('on', KEYLOG.on);
}

async function keyLogPoll() {
  const r = await invoke('key_log_take').catch(() => null);
  if (!r) return;
  if (r.lines?.length) {
    KEYLOG.lines.push(...r.lines);
    if (KEYLOG.lines.length > 3000) KEYLOG.lines.splice(0, KEYLOG.lines.length - 3000);
  }
  if (KEYLOG.on !== r.on) KEYLOG.on = r.on;
  if (!KEYLOG.on && KEYLOG.timer) { clearInterval(KEYLOG.timer); KEYLOG.timer = null; }
  keyLogPaint();
}

async function keyLogToggle() {
  const on = !KEYLOG.on;
  if (on) KEYLOG.lines = [];
  await invoke('key_log', { on }).catch(() => {});
  KEYLOG.on = on;
  if (on && !KEYLOG.timer) KEYLOG.timer = setInterval(keyLogPoll, 300);
  await keyLogPoll();
  if (on) toast('Key log is on. Use the shortcut that misbehaves, then come back and save the log.', { ms: 6000 });
}

function keyLogEl() {
  if (!KEYLOG.synced) {
    KEYLOG.synced = true;
    keyLogPoll().then(() => { if (KEYLOG.on && !KEYLOG.timer) KEYLOG.timer = setInterval(keyLogPoll, 300); });
  }
  const el = h('div', { class: 'keylog' },
    h('div', { class: 'row-between' },
      h('div', { class: 'keylog-title' }, h('span', { id: 'keylog-dot', class: `rec-dot${KEYLOG.on ? ' on' : ''}` }), h('b', { text: 'Key log' })),
      h('div', { class: 'keylog-btns' },
        h('button', { class: 'btn small', type: 'button', text: 'Copy', onclick: async () => {
          try { await navigator.clipboard.writeText(KEYLOG.lines.join('\n')); toast('Copied the key log.'); } catch { toast('Couldn’t copy. Use Save instead.', { kind: 'warn' }); }
        } }),
        h('button', { class: 'btn small', type: 'button', text: 'Save…', onclick: async () => {
          try { if (await invoke('save_text', { name: 'CatKey key log.txt', text: KEYLOG.lines.join('\r\n') })) toast('Saved.'); } catch (e) { toast(String(e), { kind: 'err' }); }
        } }),
        h('button', { class: 'btn small ghost', type: 'button', text: 'Clear', onclick: () => { KEYLOG.lines = []; keyLogPaint(); } }))),
    h('pre', { id: 'keylog-lines', class: 'keylog-lines' }),
    h('button', { id: 'keylog-toggle', class: 'btn small', type: 'button', onclick: keyLogToggle }),
    h('p', { class: 'hint', style: { margin: '0' }, text: 'Shows every key Cat Key sees, what it did and what it sent. Turn it on, use the shortcut that misbehaves in the app where it happens, then come back and save. It records everything you type while it’s on (so don’t type passwords) and stops by itself after 10 minutes.' }));
  requestAnimationFrame(keyLogPaint);
  return el;
}

async function refreshStatusNow() {
  const st = await invoke('get_status').catch(() => null);
  if (!st) return;
  S.status = st;
  renderBanners();
  renderTitle();
  if (SETTINGS_OPEN) renderSettings();
}

// What Cat Key needs to work. Crucial ones (running as administrator, the keyboard engine,
// another remapper fighting for the keys, macOS's keyboard permission) stay at the top of
// every page and the island says so now and then, until they're fixed: they can't be
// hidden. Everything else (start with Windows and the like) waits quietly in Checkup.
const NAG = { said: '', at: 0 };
function renderBanners() {
  const box = $('#banners');
  box.textContent = '';
  const crucial = checkupRows().filter((r) => r.crucial || r.level === 'bad');
  if (!crucial.length) { NAG.said = ''; return; }
  const one = crucial.length === 1 ? crucial[0] : null;
  box.append(h('section', { class: 'nag', role: 'alert' },
    h('span', { class: 'nag-ic', html: icon('warn') }),
    h('div', { class: 'txt' },
      h('b', { text: one ? one.title : `${crucial.length} things need fixing for ${cat()} to work everywhere` }),
      h('span', { text: one ? one.desc : crucial.map((r) => r.title).join(' · ') })),
    h('div', { class: 'acts' },
      ...(crucial[0].actions || []).slice(0, 2).map(([label, fn], i) => h('button', { class: `btn small${i ? '' : ' strong'}`, type: 'button', text: label, onclick: fn })),
      h('button', { class: 'btn small ghost', type: 'button', text: 'Checkup', title: 'Everything Cat Key checks', onclick: () => setView('checkup') }))));
  // The island says it too: when it's new, then every 20 minutes until it's fixed.
  const key = crucial.map((r) => r.title).join('|');
  if (key !== NAG.said || Date.now() - NAG.at > 20 * 60 * 1000) {
    NAG.said = key;
    NAG.at = Date.now();
    window.__TAURI__?.event.emit('ck://island-note', { kind: 'warn', text: `${crucial[0].title}. Open Cat Key to fix it.` }).catch(() => {});
  }
}
// Keep saying it while it's not fixed, even when nothing else changes.
setInterval(() => { if (NAG.said && Date.now() - NAG.at > 20 * 60 * 1000) renderBanners(); }, 60 * 1000);

// ------------------------------------------------------------------ list

function matches(r, q) {
  if (!q) return true;
  const a = r.action;
  const hay = [ruleName(r), K.plain(r.trigger), r.trigger, a.keys ? K.plain(a.keys) : '', a.target || '', a.text || '', appName(a.target || ''), ...(r.scope.apps || []), ...(r.scope.apps || []).map(appName), scopeText(r.scope)]
    .join(' ').toLowerCase();
  return q.split(/\s+/).every((w) => hay.includes(w));
}

function visibleRules() {
  const q = S.query.trim().toLowerCase();
  if (S.collection != null && !rules().some((r) => (r.source || '') === S.collection)) S.collection = null;
  return rules().filter((r) => {
    if (S.collection != null && (r.source || '') !== S.collection) return false;
    const perApp = r.scope.mode === 'only' && r.scope.apps.length > 0;
    if (S.filter === 'global' && perApp) return false;
    if (S.filter === 'apps' && !perApp) return false;
    return matches(r, q);
  });
}

function renderFilters() {
  const all = rules();
  const perApp = all.filter((r) => r.scope.mode === 'only' && r.scope.apps.length).length;
  const items = [['all', 'All', all.length], ['global', 'Everywhere', all.length - perApp], ['apps', 'Per app', perApp]];
  const box = $('#filters');
  box.textContent = '';
  for (const [id, label, n] of items) {
    box.append(h('button', { type: 'button', 'aria-pressed': String(S.filter === id), onclick: () => { S.filter = id; renderFilters(); renderList(); } },
      label, h('span', { class: 'count', text: String(n) })));
  }
}

function cardFor(r) {
  const el = h('div', { class: 'card', role: 'listitem', 'data-id': r.id });
  fillCard(el, r);
  return el;
}

function fillCard(el, r) {
  el.textContent = '';
  el.classList.toggle('off', !r.enabled);
  el.classList.toggle('fresh', S.fresh.has(r.id));
  const a = r.action;
  let to;
  if (a.type === 'keys') to = h('span', { class: 'to' }, capsEl(a.keys, { to: true }));
  else if (a.type === 'launch') to = h('span', { class: 'to launch-to' }, appIcon(a.target, 'appbig'), h('span', { text: appName(a.target) }));
  else if (a.type === 'text') to = h('span', { class: 'to text-to' }, h('span', { class: 'tag-ico', html: icon('text') }), h('span', { text: `“${a.text.replace(/\s+/g, ' ')}”` }));
  else to = h('span', { class: 'to text-to' }, h('span', { class: 'tag-ico', html: icon('block') }), h('span', { text: 'Blocked' }));

  const perApp = r.scope.mode !== 'all' && r.scope.apps.length;
  const problem = S.status.problems?.[r.id];
  const arrowSvg = '<svg viewBox="0 0 40 16" width="40" height="16" aria-hidden="true"><circle class="dot" cx="4" cy="8" r="1.9" fill="currentColor" opacity=".45"/><circle class="dot" cx="11" cy="8" r="1.9" fill="currentColor" opacity=".75"/><path d="M17 8h17M29 3l5 5-5 5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/></svg>';
  const arrow = canSwap(r)
    ? h('button', { class: 'arrow swap', type: 'button', title: `Swap them: ${K.plain(a.keys)} would do ${K.plain(r.trigger)}`,
        'aria-label': `Swap ${ruleName(r)} so ${K.plain(a.keys)} does ${K.plain(r.trigger)}`,
        onclick: (e) => { e.stopPropagation(); swapRule(r); }, onkeydown: (e) => e.stopPropagation() },
      h('span', { class: 'go', html: arrowSvg }), h('span', { class: 'sw', html: icon('swap') }))
    : h('span', { class: 'arrow', html: arrowSvg });
  const picked = SEL.on && SEL.ids.has(r.id);
  el.classList.toggle('picked', picked);
  const open = (e) => (SEL.on ? toggleSelect(r, e) : openEditor(r));
  const main = h('div', { class: 'card-main', role: 'button', tabindex: '0', 'aria-label': SEL.on ? `Select ${ruleName(r)}` : `Edit ${ruleName(r)}`, 'aria-pressed': SEL.on ? String(picked) : null, onclick: open,
    onkeydown: (e) => { if (e.target === e.currentTarget && (e.key === 'Enter' || e.key === ' ')) { e.preventDefault(); open(e); } } },
    SEL.on ? h('span', { class: `pick${picked ? ' on' : ''}`, 'aria-hidden': 'true', html: picked ? icon('check') : '' }) : null,
    h('span', { class: 'from' }, capsEl(r.trigger)),
    arrow,
    to,
    h('span', { class: 'meta' },
      h('span', { class: 'name' }, h('span', { text: ruleName(r) }),
        S.fresh.has(r.id) ? h('em', { class: 'pill new', text: 'new' }) : null,
        problem ? h('em', { class: 'pill warn', title: problem, text: 'needs a fix' }) : null),
      h('span', { class: 'scope' },
        perApp ? appIcon(r.scope.apps[0]) : h('span', { html: icon('globe') , style: { display: 'inline-flex', width: '14px' } }),
        h('span', { text: scopeText(r.scope) }))));
  const uses = h('span', { class: 'uses', title: 'Times used' }, h('span', { html: icon('paw'), style: { display: 'inline-flex' } }), h('b', { text: fmtCount(S.stats.perRule?.[r.id] || 0) }));
  const sw = h('button', { class: 'switch', type: 'button', role: 'switch', 'aria-checked': String(r.enabled), 'aria-label': `${r.enabled ? 'Turn off' : 'Turn on'} ${ruleName(r)}`,
    onclick: (e) => { e.stopPropagation(); toggleRule(r.id); } }, h('span', { class: 'knob', html: icon('paw') }));
  const more = h('button', { class: 'more', type: 'button', 'aria-label': `More for ${ruleName(r)}`, html: icon('more'), onclick: (e) => { e.stopPropagation(); ruleMenu(e.currentTarget, r); } });
  el.append(main, uses, sw, more);
}

// ------------------------------------------------------------------ collections

// What you add from the Library (or a template) comes in as a collection: named after the
// pack, switched on or off in one go, each shortcut still yours to change. The Library's
// pack itself never changes.
function collectionName(src) {
  if (!src) return 'Your own';
  const t = S.templates.find((x) => x.id === src);
  if (src === STARTER) return 'Mac keys';
  if (t) return t.name;
  const p = (L.data ? libPacks() : []).find((x) => x.id === src) || (S.config.packs || []).find((x) => x.id === src);
  if (p) return p.name;
  return src.replace(/^(builtin|lib|pack)-/, '').replace(/[-_]+/g, ' ').replace(/^./, (c) => c.toUpperCase());
}
function collections() {
  const by = new Map();
  for (const r of rules()) {
    const k = r.source || '';
    if (!by.has(k)) by.set(k, []);
    by.get(k).push(r);
  }
  return [...by.entries()].map(([src, list]) => ({ src, name: collectionName(src), list, on: list.filter((r) => r.enabled).length }));
}
async function setCollection(src, on) {
  await commit({ ...S.config, rules: rules().map((r) => ((r.source || '') === src ? { ...r, enabled: on } : r)) });
  sounds[on ? 'on' : 'off']?.();
}
async function removeCollection(c) {
  if (!(await confirmBox(`Remove “${c.name}”?`, `Its ${c.list.length} shortcut${c.list.length === 1 ? '' : 's'} leave your list. The Library still has it: add it again any time.`, 'Remove', true))) return;
  const before = rules();
  await commit({ ...S.config, rules: before.filter((r) => (r.source || '') !== c.src) });
  if (S.collection === c.src) S.collection = null;
  toast(`Removed “${c.name}”.`, { ms: 8000, action: { label: 'Undo', fn: () => commit({ ...S.config, rules: before }) } });
}
const MAC_KEYS_NO = 'catkey.macKeysOffer';
function renderCollections() {
  const box = $('#collections');
  if (!box) return;
  box.textContent = '';
  const all = collections();
  // A new computer starts with no shortcuts: offer the Mac keys (Alt works like ⌘), once.
  const hasMac = rules().some((r) => r.source === STARTER);
  let offerOff = false;
  try { offerOff = localStorage.getItem(MAC_KEYS_NO) === '1'; } catch { /* show it */ }
  const starter = S.templates.find((t) => t.id === STARTER);
  if (PLAT() !== 'mac' && starter && !hasMac && !offerOff && rules().length < 6) {
    box.append(h('section', { class: 'mac-offer' },
      h('span', { class: 'mo-keys' }, kcaps('Alt+C'), h('span', { class: 'mo-eq', text: '=' }), h('span', { class: 'mo-cmd', text: '⌘ C' })),
      h('div', { class: 'txt' }, h('b', { text: 'Coming from a Mac?' }), h('span', { text: `Alt works like ⌘: Alt + C copies, Alt + V pastes, Alt + W closes a tab… ${starter.rules.length} shortcuts, as one collection you can switch off any time.` })),
      h('div', { class: 'acts' },
        h('button', { class: 'btn small strong', type: 'button', text: 'Use Mac keys', onclick: (e) => addTemplate(starter, e.currentTarget) }),
        h('button', { class: 'btn small ghost', type: 'button', text: 'No thanks', onclick: () => { try { localStorage.setItem(MAC_KEYS_NO, '1'); } catch { /* fine */ } renderCollections(); } }))));
  }
  if (!all.length || (all.length === 1 && !all[0].src)) return;
  const chip = (c) => h('div', { class: `coll${S.collection === c.src ? ' on' : ''}${c.on ? '' : ' off'}` },
    h('button', { class: 'coll-name', type: 'button', title: S.collection === c.src ? 'Show every shortcut again' : `Show only “${c.name}”`,
      onclick: () => { S.collection = S.collection === c.src ? null : c.src; renderList(); renderCollections(); } },
      h('span', { text: c.name }), h('span', { class: 'n', text: c.on === c.list.length ? String(c.list.length) : `${c.on}/${c.list.length}` })),
    switchEl(c.on > 0, `${c.name}: switch all of it on or off`, () => setCollection(c.src, c.on === 0)),
    c.src ? h('button', { class: 'coll-more', type: 'button', title: `Remove “${c.name}”`, 'aria-label': `Remove ${c.name}`, html: icon('x'), onclick: () => removeCollection(c) }) : null);
  box.append(h('div', { class: 'coll-row' }, h('span', { class: 'coll-label', text: 'Collections' }), ...all.map(chip)));
}

// ------------------------------------------------------------------ groups

// The list can be grouped two ways. "Keys": by what you press, the ⌥ ones together, the
// ⌃ ⇧ ones together, and so on. "What it does": a fixed set of kinds, the job behind each
// shortcut, so you can find the ones for copying, for windows, for sound… "Off": as added.
const GROUP_KEY = 'catkey.listGroup';
const FOLD_KEY = 'catkey.listFolded';
const groupMode = () => { try { const v = localStorage.getItem(GROUP_KEY); return ['keys', 'kind', 'off'].includes(v) ? v : 'keys'; } catch { return 'keys'; } };
const folded = () => { try { return new Set(JSON.parse(localStorage.getItem(FOLD_KEY) || '[]')); } catch { return new Set(); } };
function setFolded(set) { try { localStorage.setItem(FOLD_KEY, JSON.stringify([...set])); } catch { /* private window */ } }

/** The kinds, always these, in this order: [id, name, what's in it]. */
const KINDS = [
  ['clip', 'Fetch & Drop', 'Copy, cut and paste'],
  ['edit', 'Claw Edits', 'Undo, redo, select, delete and style text'],
  ['type', 'Meow Lines', 'Text Cat Key types for you'],
  ['open', 'Pounce', 'Open apps, websites, folders and Cat Key’s tools'],
  ['files', 'Paperwork', 'New, open, save and print'],
  ['wins', 'Den Hopping', 'Windows, tabs and desktops: switch, close, arrange'],
  ['move', 'Prowl', 'Find, scroll, zoom and jump around a page'],
  ['media', 'Purr', 'Sound, music and brightness'],
  ['sys', 'Cat Nap', 'Lock, sleep, screenshots and the system'],
  ['block', 'Hiss', 'Keys switched off'],
  ['other', 'Odd Tricks', 'Everything else'],
];

// What a key combo does, by the keys it sends: the main modifier is ⌘ on a Mac, Ctrl on Windows.
const KIND_BY_KEYS = {
  clip: ['P+C', 'P+X', 'P+V', 'P+Shift+V', 'P+Alt+Shift+V', 'Win+V', 'P+Insert', 'Shift+Insert', 'Shift+Delete'],
  edit: ['P+Z', 'P+Y', 'P+Shift+Z', 'P+A', 'P+B', 'P+I', 'P+U', 'P+Backspace', 'P+Delete', 'Alt+Backspace', 'Alt+Delete', 'Backspace', 'Delete', 'P+D', 'P+Slash', 'P+E'],
  files: ['P+S', 'P+Shift+S', 'P+O', 'P+P', 'P+N', 'P+Alt+S'],
  wins: ['P+T', 'P+W', 'P+Shift+T', 'P+Shift+W', 'P+Tab', 'P+Shift+Tab', 'Alt+Tab', 'Alt+Shift+Tab', 'Alt+F4', 'P+Q', 'P+M', 'P+H', 'P+Shift+N', 'P+Backtick', 'P+F4',
    'Win+Up', 'Win+Down', 'Win+Left', 'Win+Right', 'Win+D', 'Win+M', 'Win+Tab', 'Ctrl+Win+Left', 'Ctrl+Win+Right', 'Ctrl+Win+D', 'Ctrl+Win+F4', 'Ctrl+Up', 'Ctrl+Down', 'Ctrl+Left', 'Ctrl+Right',
    'P+Ctrl+F', 'P+1', 'P+2', 'P+3', 'P+4', 'P+5', 'P+6', 'P+7', 'P+8', 'P+9', 'P+PageUp', 'P+PageDown', 'P+Alt+Left', 'P+Alt+Right'],
  move: ['P+F', 'P+G', 'P+Shift+G', 'P+L', 'P+K', 'P+R', 'P+Shift+R', 'F5', 'P+Equals', 'P+Minus', 'P+0', 'P+Shift+Equals', 'Alt+Left', 'Alt+Right', 'P+LBracket', 'P+RBracket',
    'P+Left', 'P+Right', 'P+Up', 'P+Down', 'Alt+Up', 'Alt+Down', 'Home', 'End', 'PageUp', 'PageDown', 'P+Home', 'P+End', 'Left', 'Right', 'Up', 'Down', 'Esc', 'F3', 'F6',
    'BrowserBack', 'BrowserForward', 'BrowserRefresh', 'BrowserHome', 'BrowserSearch', 'P+Shift+Left', 'P+Shift+Right', 'Alt+Shift+Left', 'Alt+Shift+Right', 'Shift+Left', 'Shift+Right'],
  media: ['VolumeMute', 'VolumeUp', 'VolumeDown', 'MediaPlayPause', 'MediaNext', 'MediaPrev', 'MediaStop', 'F1', 'F2', 'F10', 'F11', 'F12'],
  sys: ['PrintScreen', 'Win+Shift+S', 'Win+L', 'Win+I', 'Win+R', 'Win+X', 'Win+A', 'Win+N', 'Win+Period', 'Win+Shift+3', 'Win+Shift+4', 'Win+Shift+5', 'Ctrl+Win+Q', 'Ctrl+Win+Space', 'Win+Space', 'Sleep', 'Ctrl+Alt+Delete', 'Ctrl+Shift+Esc', 'Win+Alt+Esc'],
};
const KIND_WORDS = [
  ['clip', /\b(copy|copies|cut|paste|clipboard)\b/],
  ['edit', /\b(undo|redo|select|delete|erase|bold|italic|underline|strike|format|comment|duplicate|indent|outdent|word|line)\b/],
  ['files', /\b(save|print|new (doc|file|document)|open file|export|import)\b/],
  ['wins', /\b(tab|tabs|window|windows|close|quit|minimi[sz]e|maximi[sz]e|full ?screen|switch|desktop|snap|hide app|space)\b/],
  ['move', /\b(find|search|scroll|zoom|address|back|forward|refresh|reload|jump|go to|top|bottom|start|end|page|next|previous)\b/],
  ['media', /\b(volume|mute|play|pause|track|music|song|brightness|sound)\b/],
  ['sys', /\b(lock|sleep|screenshot|screen ?shot|settings|shut ?down|restart|log ?out|emoji|spotlight|run|task manager|notification)\b/],
  ['open', /\b(open|launch|start)\b/],
];
function keysPattern(keys) {
  const sc = K.parse(keys);
  const main = PLAT() === 'mac' ? 'Win' : 'Ctrl';
  const parts = [];
  if (sc.mods[main]) parts.push('P');
  for (const f of ['Ctrl', 'Win', 'Alt', 'Shift']) if (f !== main && sc.mods[f]) parts.push(f);
  parts.push(sc.key);
  return parts.join('+');
}
function kindOf(r) {
  const a = r.action || {};
  if (a.type === 'block') return 'block';
  if (a.type === 'text') return 'type';
  if (a.type === 'launch') return 'open';
  const name = ruleName(r).toLowerCase();
  if (a.type === 'keys' && a.keys) {
    const p = keysPattern(a.keys);
    for (const [k, list] of Object.entries(KIND_BY_KEYS)) if (list.includes(p)) return k;
  }
  for (const [k, re] of KIND_WORDS) if (re.test(name)) return k;
  return 'other';
}

// By what you press: one group per set of modifiers, the fewest first.
const MOD_ORDER = () => (PLAT() === 'mac' ? ['Win', 'Alt', 'Ctrl', 'Shift'] : ['Ctrl', 'Alt', 'Shift', 'Win']);
function pressGroup(r) {
  const sc = K.parse(r.trigger);
  const mods = MOD_ORDER().filter((f) => sc.mods[f]);
  if (!mods.length) return { id: 'k:none', name: 'Single keys', sub: 'No modifier held', rank: [0] };
  const mac = PLAT() === 'mac';
  const word = { Win: mac ? '⌘ Command' : 'Win', Alt: mac ? '⌥ Option' : 'Alt', Ctrl: mac ? '⌃ Control' : 'Ctrl', Shift: mac ? '⇧ Shift' : 'Shift' };
  return { id: `k:${mods.join('+')}`, name: mods.map((f) => word[f]).join(' + '), sub: mods.length === 1 ? 'Held with one key' : 'Held together with one key',
    rank: [mods.length, ...mods.map((f) => MOD_ORDER().indexOf(f))] };
}
const keyOrder = (r) => { const k = K.parse(r.trigger).key || ''; return (/^[A-Z]$/.test(k) ? '0' : /^\d$/.test(k) ? '1' : '2') + k; };
function cmpRank(a, b) { for (let i = 0; i < Math.max(a.length, b.length); i++) { const d = (a[i] ?? -1) - (b[i] ?? -1); if (d) return d; } return 0; }

/** The list in groups: [{ id, name, sub, rules }], or one unnamed group when grouping is off. */
function groupedRules(list) {
  const mode = groupMode();
  if (mode === 'off' || !list.length) return [{ id: '', rules: list }];
  if (mode === 'kind') {
    const by = new Map(KINDS.map(([id, name, sub]) => [id, { id: `t:${id}`, name, sub, rules: [] }]));
    for (const r of list) by.get(kindOf(r)).rules.push(r);
    const out = [...by.values()].filter((g) => g.rules.length);
    for (const g of out) g.rules.sort((a, b) => cmpRank(pressGroup(a).rank, pressGroup(b).rank) || keyOrder(a).localeCompare(keyOrder(b)));
    return out;
  }
  const by = new Map();
  for (const r of list) {
    const g = pressGroup(r);
    if (!by.has(g.id)) by.set(g.id, { ...g, rules: [] });
    by.get(g.id).rules.push(r);
  }
  const out = [...by.values()].sort((a, b) => cmpRank(a.rank, b.rank));
  for (const g of out) g.rules.sort((a, b) => keyOrder(a).localeCompare(keyOrder(b)) || ruleName(a).localeCompare(ruleName(b)));
  return out;
}

function renderGrouping() {
  const box = $('#grouping');
  if (!box) return;
  box.textContent = '';
  const mode = groupMode();
  const set = (v) => { try { localStorage.setItem(GROUP_KEY, v); } catch { /* private window */ } renderGrouping(); renderList(); };
  box.append(h('span', { class: 'gl', text: 'Group' }),
    h('div', { class: 'seg soft mini', role: 'group', 'aria-label': 'Group the shortcuts' },
      ...[['keys', 'Keys', 'By what you press: the ones held with the same keys together'], ['kind', 'What it does', 'By the job behind each shortcut: copying, windows, sound…'], ['off', 'Off', 'One list, in the order you added them']]
        .map(([v, t, title]) => h('button', { type: 'button', 'aria-pressed': String(mode === v), title, text: t, onclick: () => set(v) }))));
  if (mode !== 'off') {
    const groups = groupedRules(visibleRules()).filter((g) => g.id);
    const f = folded();
    const allShut = groups.length && groups.every((g) => f.has(g.id));
    box.append(h('button', { class: 'link', type: 'button', text: allShut ? 'Open all' : 'Fold all',
      onclick: () => { const n = folded(); for (const g of groups) { if (allShut) n.delete(g.id); else n.add(g.id); } setFolded(n); renderGrouping(); renderList(); } }));
  }
}

function renderList() {
  renderCollections();
  renderGrouping();
  const box = $('#list');
  const list = visibleRules();
  $('#list-head').classList.toggle('none', !list.length);
  const before = new Map();
  for (const el of box.children) if (el.dataset.id) before.set(el.dataset.id, el.getBoundingClientRect().top);
  const existing = new Map([...box.querySelectorAll('.card')].map((e) => [e.dataset.id, e]));
  const keep = new Set();
  const frag = [];
  box.querySelectorAll('.grp').forEach((g) => g.remove());
  const shut = folded();
  const searching = !!S.query.trim();
  for (const g of groupedRules(list)) {
    const closed = !!g.id && shut.has(g.id) && !searching;
    if (g.id) {
      frag.push(h('button', { class: `grp${closed ? ' shut' : ''}`, type: 'button', 'aria-expanded': String(!closed), 'data-grp': g.id,
        onclick: () => { const n = folded(); if (n.has(g.id)) n.delete(g.id); else n.add(g.id); setFolded(n); renderGrouping(); renderList(); } },
        h('span', { class: 'chev', html: icon('chev') }), h('b', { text: g.name }), h('span', { class: 'sub', text: g.sub }), h('span', { class: 'count', text: String(g.rules.length) })));
    }
    if (closed) continue;
    for (const r of g.rules) {
      let el = existing.get(r.id);
      if (el) fillCard(el, r);
      else el = cardFor(r);
      keep.add(r.id);
      frag.push(el);
    }
  }
  for (const [id, el] of existing) if (!keep.has(id)) el.remove();
  box.querySelector('.empty')?.remove();
  frag.forEach((el) => box.append(el));
  if (!list.length) {
    const empty = h('div', { class: 'empty' });
    const m = h('div', { class: 'mascot-mini' });
    empty.append(m);
    new Mascot(m, { size: 84, look: myLook() }).setMood(rules().length ? 'awake' : 'nap');
    empty.append(h('div', { text: rules().length ? `No shortcut matches “${S.query}”. ${cat()} looked everywhere.` : `No shortcuts yet. Press New shortcut to teach ${cat()} one.` }));
    box.append(empty);
  }
  if (reduced()) return;
  for (const el of box.querySelectorAll('.card')) {
    const id = el.dataset.id;
    const top = el.getBoundingClientRect().top;
    if (before.has(id)) {
      const dy = before.get(id) - top;
      if (Math.abs(dy) > 1) el.animate([{ transform: `translateY(${dy}px)` }, { transform: 'none' }], { duration: 320, easing: 'cubic-bezier(.22,1,.36,1)' });
    } else if (before.size) {
      el.animate([{ opacity: 0, transform: 'translateY(8px) scale(.98)' }, { opacity: 1, transform: 'none' }], { duration: 320, easing: 'cubic-bezier(.34,1.3,.64,1)' });
    }
  }
}

function suggestionList() {
  const t = S.templates.find((x) => x.id === 'builtin-mac-more');
  return t ? t.rules.filter((r) => r.action.type === 'keys').map((r) => [r.trigger, r.action.keys, r.name]) : SUGGESTIONS;
}

function renderSuggestions() {
  const box = $('#suggest');
  box.textContent = '';
  const have = rules().map((r) => r.trigger);
  const list = suggestionList().filter(([from]) => !have.some((t) => K.overlaps(t, from))).slice(0, 6);
  if (!list.length) return;
  box.append(h('div', { class: 'row-between' },
    h('h2', { html: icon('sparkle') }, h('span', { text: `${cat()} suggests` })),
    h('button', { class: 'link', type: 'button', text: 'See all templates', onclick: () => setView('templates') })));
  const row = h('div', { class: 'row' });
  for (const [from, to, name] of list) {
    row.append(h('button', { class: 'sg', type: 'button', onclick: (e) => addSuggestion(from, to, name, e.currentTarget) },
      h('span', { class: 'p', html: icon('plus') }), K.plain(from), h('span', { 'aria-hidden': 'true', text: '→', style: { color: 'var(--mu)' } }),
      h('span', { class: 'to', text: K.plain(to) }), h('span', { class: 'nm', text: name })));
  }
  box.append(row);
}

function markFresh(id) {
  S.fresh.add(id);
  setTimeout(() => {
    S.fresh.delete(id);
    const el = document.querySelector(`.card[data-id="${CSS.escape(id)}"]`);
    const r = rules().find((x) => x.id === id);
    if (el && r) fillCard(el, r);
  }, 6000);
}

async function addSuggestion(from, to, name, btn) {
  const r = { id: newId(), enabled: true, name, trigger: from, action: { type: 'keys', keys: to }, scope: { mode: 'all', apps: [] } };
  const rect = btn.getBoundingClientRect();
  confetti(rect.left + rect.width / 2, rect.top);
  markFresh(r.id);
  await commit({ ...S.config, rules: [...rules(), r] });
  sounds.pop();
  toast(`Added ${K.plain(from)} → ${K.plain(to)}`);
  document.querySelector(`.card[data-id="${CSS.escape(r.id)}"]`)?.scrollIntoView({ behavior: reduced() ? 'auto' : 'smooth', block: 'nearest' });
}

// ------------------------------------------------------------------ saving

let saving = Promise.resolve();
function commit(next) {
  S.config = next;
  renderAll();
  saving = saving.then(async () => {
    try {
      const saved = await invoke('save_config', { config: next });
      if (S.config === next) S.config = saved;
      S.status = await invoke('get_status').catch(() => S.status);
      renderTitle();
    } catch (e) {
      toast(`Couldn’t save: ${e}`, { kind: 'err', ms: 7000 });
    }
  });
  return saving;
}
// Every part of Cat Key has its own sound switch; "sounds" mutes them all.
const soundParts = () => ({ ...PART_DEFAULTS, ...(S.config.settings.soundParts || {}) });
function setSoundPart(id, on) {
  return commitSettings({ soundParts: { ...soundParts(), [id]: !!on } });
}
const SOUND_PART_TEXT = [
  ['ui', 'Clicks', 'A soft paw tap when you click a button or switch pages.'],
  ['cat', 'The cat’s voice', 'A little mew now and then, a chirp when something turns on, and a purr when you pet the cat.'],
  ['training', 'Training game', 'A boing for a right answer, a sad mew for a wrong one, and a cheer when a round ends.'],
  ['tips', 'Coach tips', 'One soft mrrp when a tip pops up. Off unless you want it.'],
  ['tools', 'Cat Island', 'A soft tap when the island catches what you copy or drop, and a meow when a focus timer ends.'],
];
function previewSound(id) {
  if (id === 'ui') sounds.pop();
  else if (id === 'cat') sounds.mew();
  else if (id === 'training') trainSounds.boing();
  else if (id === 'tips') sounds.tip();
  else if (id === 'tools') sounds.caught();
}

function commitSettings(patch) {
  const next = { ...S.config, settings: { ...S.config.settings, ...patch } };
  const p = commit(next);
  applyLook();
  setSoundsEnabled(next.settings.sounds);
  setSoundParts(next.settings.soundParts);
  setSoundVolume(next.settings.soundVolume ?? 25);
  if (SETTINGS_OPEN) renderSettings();
  return p;
}

function toggleRule(id) {
  const next = rules().map((r) => (r.id === id ? { ...r, enabled: !r.enabled } : r));
  const now = next.find((r) => r.id === id).enabled;
  now ? sounds.on() : sounds.off();
  commit({ ...S.config, rules: next });
}

async function setMaster(on) {
  on ? sounds.on() : sounds.off();
  S.config = { ...S.config, enabled: on };
  renderHero();
  renderList();
  await invoke('set_enabled', { enabled: on }).catch((e) => toast(String(e), { kind: 'err' }));
}

function deleteRule(id) {
  const idx = rules().findIndex((r) => r.id === id);
  if (idx < 0) return;
  const removed = rules()[idx];
  const el = document.querySelector(`.card[data-id="${CSS.escape(id)}"]`);
  const finish = () => {
    commit({ ...S.config, rules: rules().filter((r) => r.id !== id) });
    toast(`Deleted “${ruleName(removed)}”`, {
      ms: 6500,
      action: { label: 'Undo', fn: () => { const list = [...rules()]; list.splice(Math.min(idx, list.length), 0, removed); markFresh(removed.id); commit({ ...S.config, rules: list }); } },
    });
  };
  if (el && !reduced()) {
    el.animate([{ opacity: 1, transform: 'none' }, { opacity: 0, transform: 'translateX(24px) scale(.97)' }], { duration: 220, easing: 'ease-in' }).onfinish = finish;
  } else finish();
}

function swapRule(r) {
  const sw = swapped(r);
  if (!sw) { toast('Only shortcuts that press keys can be swapped.', { kind: 'warn' }); return; }
  const problem = swapProblem(sw);
  if (problem) { toast(`Can’t swap this one. ${problem}`, { kind: 'warn', ms: 6000 }); return; }
  sounds.pop();
  commit({ ...S.config, rules: rules().map((x) => (x.id === r.id ? sw : x)) });
  const main = document.querySelector(`.card[data-id="${CSS.escape(r.id)}"] .card-main`);
  if (main && !reduced()) main.animate([{ transform: 'perspective(700px) rotateX(75deg)', opacity: 0.15 }, { transform: 'none', opacity: 1 }], { duration: 440, easing: 'cubic-bezier(.34,1.3,.64,1)' });
  const undo = { label: 'Undo', fn: () => commit({ ...S.config, rules: rules().map((x) => (x.id === r.id ? r : x)) }) };
  const clash = sw.enabled ? clashFor(sw) : null;
  if (clash) toast(`Swapped. “${ruleName(clash)}” also uses ${K.plain(sw.trigger)}, and the one higher in the list wins.`, { kind: 'warn', ms: 8000, action: undo });
  else toast(`Swapped: ${K.plain(sw.trigger)} now does ${K.plain(sw.action.keys)}.`, { ms: 6000, action: undo });
}

function duplicateRule(r) {
  const copy = { ...clone(r), id: newId(), enabled: false, name: r.name ? `${r.name} (copy)` : '' };
  const list = [...rules()];
  list.splice(list.findIndex((x) => x.id === r.id) + 1, 0, copy);
  markFresh(copy.id);
  commit({ ...S.config, rules: list });
  toast('Duplicated. The copy is off until you change its keys.');
}

// ------------------------------------------------------------------ events from Rust

function onFired(id) {
  S.stats.today = (S.stats.today || 0) + 1;
  if (id) S.stats.perRule[id] = (S.stats.perRule[id] || 0) + 1;
  const tick = $('#chip-today .tick');
  if (tick) {
    tick.textContent = fmtCount(S.stats.today);
    tick.classList.remove('bump');
    void tick.offsetWidth;
    tick.classList.add('bump');
  }
  hero.react();
  if (!id) return;
  const card = document.querySelector(`.card[data-id="${CSS.escape(id)}"]`);
  if (!card) return;
  const b = card.querySelector('.uses b');
  if (b) b.textContent = fmtCount(S.stats.perRule[id]);
  card.classList.add('fired');
  const name = card.querySelector('.name');
  if (name && !name.querySelector('.hot')) name.append(h('em', { class: 'pill hot', text: 'just now' }));
  clearTimeout(S.firedTimers.get(id));
  S.firedTimers.set(id, setTimeout(() => {
    card.classList.remove('fired');
    card.querySelector('.pill.hot')?.remove();
  }, 1400));
}

function wire() {
  $('#btn-settings').onclick = openSettings;
  $('#btn-about').onclick = openAbout;
  $('#btn-soon').onclick = () => { if (SETTINGS_OPEN) closeSettings(); setView('soon'); requestAnimationFrame(() => $('#tabs')?.scrollIntoView({ behavior: reduced() ? 'auto' : 'smooth', block: 'start' })); };
  $('#btn-purr').onclick = () => setPurr(!PURR.on);
  // The Dock moved, or its purr player changed the volume.
  // How an update is getting on: downloading, unpacking, opening the new version.
  backend.listen('ck://update-progress', (e) => {
    const ph = String(e.payload || '');
    if (ph === 'blocked') { toast('The last update couldn’t replace Cat Key. On a Mac, switch Cat Key on in System Settings → Privacy & Security → App Management, then update again.', { kind: 'warn', ms: 14000 }); return; }
    if (ph === 'failed') return; // the install call itself says why
    UPD.state = 'installing'; UPD.phase = ph; redrawUpdates();
  });
  backend.listen('ck://update', (e) => {
    if (UPD.state === 'installing') return;
    UPD.info = e.payload; UPD.state = 'ready'; redrawUpdates();
    toast(`Cat Key ${e.payload.latest} is out.`, { action: { label: 'Update now', fn: installUpdate }, ms: 12000 });
  });
  backend.listen('ck://settings', (e) => {
    if (!e.payload) return;
    S.config = { ...S.config, settings: { ...S.config.settings, dock: e.payload.dock, purrVolume: e.payload.purrVolume, ambience: e.payload.ambience, rec: e.payload.rec, catSpot: e.payload.catSpot ?? S.config.settings.catSpot, appDock: e.payload.appDock ?? S.config.settings.appDock } };
    if (SETTINGS_OPEN) renderSettings();
    if (S.view === 'catgpt') renderCatGPT();
  });
  $('#cat-switch').onclick = () => { setView('warrior'); setTimeout(() => $('.wardrobe')?.scrollIntoView({ behavior: 'smooth', block: 'center' }), 300); };
  $('#hero-profile').onclick = () => setView('warrior');
  $('#btn-purr').oncontextmenu = (e) => { e.preventDefault(); purrMenu(e.currentTarget); };
  backend.listen('ck://purr', (e) => { PURR.on = !!e.payload; paintPurr(); });
  backend.listen('ck://ambience', (e) => ambApply(e.payload));
  ambienceRefresh();
  backend.listen('ck://coach-tip', () => { coachStats(true).then(() => { if (S.view === 'warrior') renderWarrior(); refreshCoachPage(); }); });
  // A tip's Ignore was pressed: keep this window's copy of the list in step.
  backend.listen('ck://coach-muted', (e) => {
    S.config = { ...S.config, settings: { ...S.config.settings, coachMuted: Array.isArray(e.payload) ? e.payload : [] } };
    if (S.view === 'warrior') renderWarrior();
    refreshCoachPage();
  });
  // A tip's Adjust was pressed: open a new shortcut for it.
  backend.listen('ck://coach-adjust', takeAdjust);
  // An AI app sent a pack through Cat Key's connection.
  backend.listen('ck://inbox', () => takeInbox());
  backend.listen('ck://catgpt', (e) => {
    if (CG.info) CG.info.items = e.payload || [];
    const ids = new Set((e.payload || []).map((i) => i.id));
    for (const id of [...CG.sel]) if (!ids.has(id)) CG.sel.delete(id);
    renderTabs();
    if (S.view === 'catgpt') renderCatGPT();
  });
  backend.listen('ck://catgpt-note', (e) => { toast(String(e.payload)); cgLoad(true).then(() => { if (S.view === 'catgpt') renderCatGPT(); }); });
  backend.listen('ck://catgpt-open', () => { cgLoad(true).finally(() => setView('catgpt')); });
  backend.listen('ck://perms', (e) => { PERMS.list = e.payload || []; renderSide(); permBanner(); if (S.view === 'perms') renderPerms(); });
  permsLoad().then(() => { renderSide(); permBanner(); });
  // Files dropped on the window while CatGPT is open go into its basket.
  backend.listen('tauri://drag-drop', (e) => {
    const paths = e.payload?.paths || [];
    if (S.view !== 'catgpt' || !paths.length) return;
    cgDo('catgpt_add_files', { paths }, `${paths.length} file${paths.length > 1 ? 's' : ''} in the basket.`);
  });
  setTimeout(takeInbox, 600);
  // Every click gets a soft paw tap (and now and then a little mew).
  document.addEventListener('click', (e) => { if (e.target.closest?.('button, [role="button"], summary, label')) clickSound(); }, true);
  $('#btn-min').onclick = () => invoke('window_minimize');
  $('#btn-close').onclick = () => invoke('window_close');
  $('#btn-new').onclick = () => openEditor(null);
  $('#btn-select').onclick = () => setSelecting(!SEL.on);
  $('#master').onclick = () => setMaster(!S.config.enabled);
  $('#parts-chip').onclick = toggleDrawer;
  $('#cushion').onclick = () => {
    if (!S.config.enabled) {
      setMaster(true);
      return;
    }
    hero.knead(1800);
    sounds.knead();
    floatHearts($('#cushion'));
    const lines = ['Making biscuits… 🐾', 'Purrrrr…', 'Mrrp!', 'Hehe, that tickles!', '*knead knead knead*', 'Nya~', 'More pets, please.', `${cat()} approves.`];
    const bubble = $('#bubble');
    bubble.textContent = lines[Math.floor(Math.random() * lines.length)];
    bubble.classList.remove('swap');
    void bubble.offsetWidth;
    bubble.classList.add('swap');
    clearTimeout(bubble.timer);
    bubble.timer = setTimeout(() => { bubble.dataset.text = ''; renderHero(); }, 2200);
  };
  const search = $('#search');
  search.addEventListener('input', () => { S.query = search.value; renderList(); });
  $('#scrim').onclick = () => { if (E) closeEditor(); else if (PK) closePack(); else if (SETTINGS_OPEN) closeSettings(); };

  backend.listen('ck://fired', (e) => onFired(e.payload));
  backend.listen('ck://goto', (e) => { if (typeof e.payload === 'string') { FIND = ''; setView(e.payload); } });
  // Cat Start or Cat Finder: "give it keys". A new shortcut that already opens it.
  let newRuleAt = 0;
  backend.listen('ck://new-rule', (e) => {
    const { target, name } = e.payload || {};
    if (!target || performance.now() - newRuleAt < 2500) return;
    newRuleAt = performance.now();
    const had = rules().find((r) => r.action?.type === 'launch' && (r.action.target || '').trim().replace(/\/$/, '').toLowerCase() === target.toLowerCase());
    if (had) { openEditor(had); return; }
    FIND = ''; setView('shortcuts');
    openEditor({ id: newId(), enabled: true, name: name || '', trigger: '', action: { type: 'launch', target, args: '' }, scope: { mode: 'all', apps: [] } }, { isNew: true });
  });
  backend.listen('ck://enabled', (e) => { S.config = { ...S.config, enabled: !!e.payload }; renderHero(); renderList(); });
  backend.listen('ck://error', (e) => toast(String(e.payload), { kind: 'err', ms: 7000 }));
  backend.listen('ck://record', (e) => {
    const { phase, shortcut } = e.payload || {};
    if (!REC) return;
    const target = REC;
    if (phase === 'update') { domRecStop(); target.onUpdate?.(shortcut); } // the engine hears the keys: it records
    else if (phase === 'done') { domRecStop(); REC = null; target.onDone?.(shortcut); }
    else if (phase === 'cancel') { if (DOMREC) return; REC = null; target.onCancel?.(); toast('Stopped listening. Nothing was pressed.', { kind: 'warn' }); }
  });

  matchMedia('(prefers-color-scheme: dark)').addEventListener('change', applyLook);
  document.addEventListener('visibilitychange', () => $('#app').classList.toggle('hidden-doc', document.hidden));
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      if (closePop()) return;
      if (DIALOG) { DIALOG(false); return; }
      if (E) { closeEditor(); return; }
      if (PK) { closePack(); return; }
      if (SETTINGS_OPEN) { closeSettings(); return; }
      if (SEL.on) { setSelecting(false); return; }
    }
    if (TR.on) return; // training: the keys belong to the drill
    // The app's own shortcuts use the system's command key: Ctrl on Windows, ⌘ on a Mac.
    const cmdKey = PLAT() === 'mac' ? e.metaKey && !e.ctrlKey : e.ctrlKey && !e.metaKey;
    if (SEL.on && cmdKey && e.key.toLowerCase() === 'a' && !E && !DIALOG && !/^(INPUT|TEXTAREA)$/.test(document.activeElement?.tagName)) {
      e.preventDefault(); visibleRules().forEach((r) => SEL.ids.add(r.id)); renderList(); renderBulkBar(); return;
    }
    const ctrl = cmdKey && !e.altKey;
    // In a text box, Ctrl keys do what they do in any text box (copy, paste, undo, select all…).
    const typingHere = /^(INPUT|TEXTAREA)$/.test(document.activeElement?.tagName) && document.activeElement?.id !== 'search';
    if (typingHere && !(E && ctrl && e.key.toLowerCase() === 's')) return;
    if (ctrl && e.key.toLowerCase() === 'f' && !E && !PK && !SETTINGS_OPEN && !DIALOG) {
      e.preventDefault();
      if (S.view === 'library') { $('#lib-search')?.focus(); return; }
      setView('shortcuts'); search.focus(); search.select();
    }
    if (ctrl && e.key.toLowerCase() === 'n' && !E && !PK && !SETTINGS_OPEN && !DIALOG) { e.preventDefault(); openEditor(null); }
    if (ctrl && e.key.toLowerCase() === 's' && E) { e.preventDefault(); saveEditor(); }
  });
}

// ------------------------------------------------------------------ recording

async function startRecording(target) {
  await stopRecording();
  REC = target;
  // The keyboard engine records keys anywhere, and keeps them from reaching anything else
  // while it does. This window listens to its own keys too, so recording still works if the
  // engine can't hear the keyboard right now (Windows stopped calling it, or a Mac before
  // Accessibility is allowed): whichever hears the shortcut first fills it in.
  domRecStart({ alone: S.status?.engineRunning === false || (PLAT() === 'mac' && S.status?.keyboardAllowed === false) });
  try {
    await invoke('start_recording');
  } catch (err) {
    if (!DOMREC) { REC = null; toast(String(err), { kind: 'err' }); }
  }
}
async function stopRecording() {
  domRecStop();
  if (!REC) return;
  const t = REC;
  REC = null;
  t.onCancel?.();
  await invoke('stop_recording').catch(() => {});
}

// Is the keyboard engine hearing anything? Keys typed into this window also pass the
// keyboard hook first. If several arrive here and the hook heard none, Windows (or macOS)
// stopped handing keys to Cat Key: put the hook in again, once a minute at most, and say so.
const PULSE = { typed: 0, calls: null, last: 0, deaf: false };
window.addEventListener('keydown', () => { PULSE.typed += 1; }, true);
setInterval(async () => {
  if (!window.__TAURI__ || document.hidden || !S.config?.enabled) return;
  if (PLAT() === 'mac' && S.status?.keyboardAllowed === false) return;
  const typed = PULSE.typed;
  let calls;
  try { calls = await invoke('keyboard_pulse', { refresh: false, typed }); } catch { return; }
  if (PULSE.calls == null || typed < 4) { PULSE.calls = calls; PULSE.typed = 0; return; }
  const heard = calls !== PULSE.calls;
  PULSE.calls = calls;
  PULSE.typed = 0;
  if (heard) { if (PULSE.deaf) { PULSE.deaf = false; refreshStatusNow(); } return; }
  if (Date.now() - PULSE.last < 60000) { PULSE.deaf = true; refreshStatusNow(); return; }
  PULSE.last = Date.now();
  PULSE.calls = await invoke('keyboard_pulse', { refresh: true, typed }).catch(() => calls);
  toast(`${cat()} wasn’t hearing your keyboard, so I woke it up. If shortcuts still don’t work, use Report a problem.`, { kind: 'warn', ms: 9000 });
}, 2500);

// Key names from the window's own key events, the same as the engine's ("LWin+LShift+Space").
const DOM_MODS = { ShiftLeft: 'LShift', ShiftRight: 'RShift', ControlLeft: 'LCtrl', ControlRight: 'RCtrl', AltLeft: 'LAlt', AltRight: 'RAlt', MetaLeft: 'LWin', MetaRight: 'RWin', OSLeft: 'LWin', OSRight: 'RWin' };
const DOM_KEYS = { Escape: 'Esc', Backquote: 'Backtick', Equal: 'Equals', BracketLeft: 'LBracket', BracketRight: 'RBracket', ContextMenu: 'Menu', ArrowLeft: 'Left', ArrowRight: 'Right', ArrowUp: 'Up', ArrowDown: 'Down', NumpadMultiply: 'NumMultiply', NumpadAdd: 'NumAdd', NumpadSubtract: 'NumSubtract', NumpadDecimal: 'NumDecimal', NumpadDivide: 'NumDivide', NumpadEnter: 'Enter', AudioVolumeMute: 'VolumeMute', AudioVolumeDown: 'VolumeDown', AudioVolumeUp: 'VolumeUp', MediaTrackNext: 'MediaNext', MediaTrackPrevious: 'MediaPrev', MediaPlayPause: 'MediaPlayPause', MediaStop: 'MediaStop' };
const DOM_SAME = new Set(['Home', 'End', 'PageUp', 'PageDown', 'Insert', 'Delete', 'Enter', 'Tab', 'Space', 'Backspace', 'CapsLock', 'PrintScreen', 'Pause', 'ScrollLock', 'NumLock', 'Minus', 'Backslash', 'Semicolon', 'Quote', 'Comma', 'Period', 'Slash', 'IntlBackslash']);
function domKeyName(code) {
  if (DOM_MODS[code]) return DOM_MODS[code];
  if (DOM_KEYS[code]) return DOM_KEYS[code];
  if (DOM_SAME.has(code) || /^F\d{1,2}$/.test(code)) return code;
  const m = /^Key([A-Z])$/.exec(code) || /^Digit(\d)$/.exec(code);
  if (m) return m[1];
  const n = /^Numpad(\d)$/.exec(code);
  return n ? `Num${n[1]}` : '';
}
let DOMREC = null;
function domRecStop() {
  if (!DOMREC) return;
  window.removeEventListener('keydown', DOMREC.down, true);
  window.removeEventListener('keyup', DOMREC.up, true);
  clearTimeout(DOMREC.timer);
  DOMREC = null;
}
function domRecStart({ alone = true } = {}) {
  domRecStop();
  const held = {}; // Win/Ctrl/Alt/Shift -> 'L' | 'R'
  let lastMod = '';
  let presses = 0;
  const mods = () => ({ Win: held.Win || '', Ctrl: held.Ctrl || '', Alt: held.Alt || '', Shift: held.Shift || '' });
  const end = (fn) => {
    const t = REC;
    domRecStop();
    REC = null;
    invoke('stop_recording').catch(() => {});
    if (t) fn(t);
  };
  const down = (e) => {
    if (!REC) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.repeat) return;
    const name = domKeyName(e.code);
    if (!name) return;
    clearTimeout(DOMREC?.timer);
    const m = /^(L|R)(Win|Ctrl|Alt|Shift)$/.exec(name);
    if (m) {
      held[m[2]] = m[1];
      lastMod = name;
      presses += 1;
      REC.onUpdate?.(K.format({ mods: mods(), key: '' }));
      return;
    }
    // A Mac sends no key-up for a key pressed with ⌘, so the first regular key finishes it.
    const shortcut = K.format({ mods: mods(), key: name });
    end((t) => t.onDone?.(shortcut));
  };
  const up = (e) => {
    if (!REC) return;
    e.preventDefault();
    e.stopPropagation();
    const m = /^(L|R)(Win|Ctrl|Alt|Shift)$/.exec(domKeyName(e.code));
    if (!m || !held[m[2]]) return; // a key held from before recording started
    delete held[m[2]];
    if (!Object.keys(held).length) end((t) => t.onDone?.(presses === 1 ? lastMod : null));
  };
  window.addEventListener('keydown', down, true);
  window.addEventListener('keyup', up, true);
  // On its own (the engine can't listen at all), stop after a while like the engine would.
  DOMREC = { down, up, timer: alone ? setTimeout(() => end((t) => { t.onCancel?.(); toast('Stopped listening. Nothing was pressed.', { kind: 'warn' }); }), 10000) : 0 };
}

// ------------------------------------------------------------------ editor

function scopesOverlap(a, b) {
  const A = a.mode === 'all' || !a.apps.length ? null : a;
  const B = b.mode === 'all' || !b.apps.length ? null : b;
  if (!A || !B) return true;
  if (A.mode === 'only' && B.mode === 'only') return A.apps.some((x) => B.apps.includes(x));
  if (A.mode === 'only' && B.mode === 'except') return A.apps.some((x) => !B.apps.includes(x));
  if (A.mode === 'except' && B.mode === 'only') return B.apps.some((x) => !A.apps.includes(x));
  return true;
}

function analyze(d) {
  const err = {};
  const notes = [];
  const t = d.trigger;
  const tp = K.parse(t);
  if (!t) err.trigger = 'Press the keys you want to use.';
  else if (K.hasMods(t) && K.isModifierName(tp.key)) err.trigger = 'Add a regular key too, not just Ctrl, Alt, Shift or Win.';
  const a = d.action;
  if (a.type === 'keys') {
    if (!a.keys) err.keys = 'Record what it should press.';
    else if ((K.hasMods(t) || K.hasMods(a.keys)) && K.isModifierName(K.parse(a.keys).key)) err.keys = 'The result needs a regular key, like Ctrl + C.';
  }
  if (a.type === 'launch' && !(a.target || '').trim()) err.launch = 'Pick an app, file, folder or link to open.';
  if (a.type === 'text' && !(a.text || '')) err.text = 'Type what it should write.';
  if (d.scope.mode !== 'all' && !d.scope.apps.length) err.scope = 'Add at least one app, or pick Everywhere.';
  if (t && !err.trigger) {
    if (!K.hasMods(t) && a.type !== 'launch' && /^([A-Z0-9]|Space|Enter|Backspace|Tab)$/.test(tp.key)) {
      notes.push(['warn', `This changes the ${K.keyLabel(tp.key)} key itself, so it also applies while you type.`]);
    }
    if (!K.hasMods(t) && ['launch', 'text'].includes(a.type) && /^[A-Z0-9]$/.test(tp.key)) {
      notes.push(['warn', 'A single letter or number would fire while you type. Add Alt or Ctrl to it.']);
    }
    const reserved = K.reservedNote(t);
    if (reserved) notes.push(['bad', reserved]);
    const m = tp.mods;
    if (m.Alt && m.Shift && !m.Ctrl && !m.Win) notes.push(['info', `Alt + Shift on its own switches your keyboard language. With ${K.keyLabel(tp.key)} added it's a normal shortcut, and your language stays put.`]);
    const pause = S.config.settings.pauseHotkey;
    if (pause && K.overlaps(pause, t)) notes.push(['warn', 'This is also your pause hotkey, which wins.']);
    if (PLAT() === 'mac' && S.status?.keyboardAllowed === false) notes.push(['warn', 'Cat Key can’t use the keyboard yet, so this shortcut waits until you press Allow in the checkup (Privacy & Security → Accessibility).']);
    for (const r of rules()) {
      if (r.id === d.id || !r.enabled || !K.overlaps(r.trigger, t) || !scopesOverlap(r.scope, d.scope)) continue;
      const mineSpecific = d.scope.mode === 'only';
      const theirsSpecific = r.scope.mode === 'only';
      const nm = `“${ruleName(r)}”`;
      if (mineSpecific && !theirsSpecific) notes.push(['info', `In ${d.scope.apps.map(appName).join(', ')} this replaces ${nm}. App-only shortcuts win over everywhere ones.`]);
      else if (!mineSpecific && theirsSpecific) notes.push(['info', `${nm} still wins inside ${r.scope.apps.map(appName).join(', ')}.`]);
      else notes.push(['warn', `${nm} already uses ${K.plain(t)}. The one higher in the list wins.`]);
    }
  }
  return { err, notes };
}

function openEditor(rule, { isNew = !rule } = {}) {
  if (SETTINGS_OPEN) closeSettings();
  if (PK) closePack();
  const d = rule ? clone(rule) : { id: newId(), enabled: true, name: '', trigger: '', action: { type: 'keys', keys: '' }, scope: { mode: 'all', apps: [] } };
  d.scope = d.scope || { mode: 'all', apps: [] };
  d.scope.apps = d.scope.apps || [];
  E = {
    d, isNew, err: {}, rec: null, live: '', manual: { trigger: false, keys: false }, apps: null,
    mem: { keys: d.action.keys || '', launch: { target: d.action.target || '', args: d.action.args || '' }, text: d.action.text || '' },
  };
  const sheet = $('#editor');
  sheet.hidden = false;
  sheet.textContent = '';
  const mini = h('div', { class: 'mini' });
  sheet.append(
    h('div', { class: 'sheet-head' }, mini,
      h('div', { style: { flex: '1', minWidth: '0' } },
        h('h1', { id: 'ed-title', text: E.isNew ? `Teach ${cat()} a new shortcut` : 'Edit shortcut' }),
        h('p', { text: E.isNew ? `Press keys the way you normally would. ${cat()} remembers them.` : `Change anything. ${cat()} picks it up the moment you save.` })),
      h('button', { class: 'tbtn', 'aria-label': 'Close', html: icon('x'), onclick: closeEditor })),
    h('div', { class: 'sheet-body', id: 'ed-body' },
      h('div', { class: 'step' },
        h('div', { class: 'step-title' }, h('span', { class: 'n', text: '1' }), 'When I press'),
        h('div', { id: 'ed-trigger', class: 'step', style: { gap: '10px' } })),
      h('div', { class: 'swaprow', id: 'ed-swaprow' }),
      h('div', { class: 'step' },
        h('div', { class: 'step-title' }, h('span', { class: 'n', text: '2' }), 'Cat Key will…'),
        h('div', { class: 'seg soft modes', role: 'group', 'aria-label': 'Action', id: 'ed-modes' }),
        h('div', { id: 'ed-panel' })),
      h('div', { class: 'step' },
        h('div', { class: 'step-title' }, h('span', { class: 'n', text: '3' }), 'Where'),
        h('div', { id: 'ed-scope', class: 'step', style: { gap: '10px' } })),
      h('label', { class: 'label' }, h('span', {}, 'Name ', h('span', { class: 'opt', text: '(optional, shown on the card)' })),
        h('input', { class: 'field', id: 'ed-name', type: 'text', maxlength: '60', placeholder: autoName(d), value: d.name || '',
          oninput: (e) => { E.d.name = e.target.value; },
          onkeydown: (e) => { if (e.key === 'Enter') saveEditor(); } })),
      h('div', { id: 'ed-notes', class: 'step', style: { gap: '8px' } })),
    h('div', { class: 'sheet-foot' },
      E.isNew ? null : h('button', { class: 'btn ghost danger', html: `${icon('trash')}<span>Delete</span>`, onclick: () => { const id = E.d.id; closeEditor(); deleteRule(id); } }),
      h('span', { class: 'spacer' }),
      h('button', { class: 'btn ghost', text: 'Cancel', onclick: closeEditor }),
      h('button', { class: 'btn primary', id: 'ed-save', html: `${icon('check')}<span>Save shortcut</span>`, onclick: saveEditor })));
  E.mini = new Mascot(mini, { size: 76, look: myLook() });
  renderRecorderSection('trigger');
  renderModes();
  renderPanel();
  renderScope();
  renderNotes();
  $('#scrim').classList.add('on');
  requestAnimationFrame(() => sheet.classList.add('on'));
  if (E.isNew) setTimeout(() => E && !E.d.trigger && startRec('trigger'), 380);
}

async function closeEditor() {
  if (!E) return;
  await stopRecording();
  const sheet = $('#editor');
  sheet.classList.remove('on');
  $('#scrim').classList.remove('on');
  E.mini?.destroy();
  E = null;
  setTimeout(() => { if (!E) { sheet.hidden = true; sheet.textContent = ''; } }, 300);
}

function valueOf(kind) {
  return kind === 'trigger' ? E.d.trigger : E.d.action.keys || '';
}
function setValue(kind, v) {
  if (kind === 'trigger') E.d.trigger = v;
  else { E.d.action.keys = v; E.mem.keys = v; }
  E.err[kind] = null;
}

function recorderEl(kind) {
  const listening = E.rec === kind;
  const value = valueOf(kind);
  const isTo = kind === 'keys';
  const big = kind === 'trigger';
  const btn = h('button', {
    type: 'button', class: `recorder${isTo ? ' small' : ''}${listening ? ' listening' : ''}${E.err[kind] ? ' error' : ''}`,
    'aria-label': listening ? 'Stop listening' : 'Record keys',
    onclick: () => (listening ? stopRec() : startRec(kind)),
  });
  if (listening && E.live) btn.append(capsEl(E.live, { to: isTo, big }), h('span', { class: 'tag', text: 'Let go to finish' }));
  else if (listening) btn.append(h('span', { class: 'placeholder' }, h('span', { class: 'dot' }), 'Listening… press your shortcut'), h('span', { class: 'tag', text: 'Click to stop' }));
  else if (value) btn.append(capsEl(value, { to: isTo, big, pop: E.justRecorded === kind }), h('span', { class: 'tag', html: `${icon('refresh')}<span>Record again</span>` }));
  else btn.append(h('span', { class: 'placeholder', html: `${icon('keyboard')}<span>Click, then press the keys</span>` }));
  return btn;
}

/** Said wherever keys are recorded: when Cat Key listens, and what it never does. */
function recPrivacyEl(listening) {
  return h('div', { class: `rec-privacy${listening ? ' on' : ''}`, html: `${icon('lock')}<span>${listening
    ? 'Listening only until you let go. Nothing you type is saved or sent anywhere.'
    : 'Cat Key only records keys while this box is listening. It never saves or sends what you type.'}</span>` });
}

function renderRecorderSection(kind) {
  if (!E) return;
  const box = kind === 'trigger' ? $('#ed-trigger') : $('#ed-keys');
  if (!box) return;
  box.textContent = '';
  box.append(recorderEl(kind));
  if (kind === 'trigger' || E.rec === kind) box.append(recPrivacyEl(E.rec === kind));
  box.append(h('div', { class: 'row-between' },
    h('span', { class: 'hint', text: kind === 'trigger' ? (PLAT() === 'mac' ? 'macOS keeps ⌘ Tab for itself.' : 'Windows keeps Win + L and Ctrl + Alt + Del for itself.') : (PLAT() === 'mac' ? 'What your apps will see instead.' : 'What Windows will see instead.') }),
    h('button', { class: 'link', type: 'button', 'aria-expanded': String(E.manual[kind]), text: E.manual[kind] ? 'Hide fine-tuning' : 'Fine-tune by hand',
      onclick: () => { E.manual[kind] = !E.manual[kind]; renderRecorderSection(kind); } })));
  if (E.manual[kind]) box.append(manualEl(kind));
  if (E.err[kind]) box.append(h('div', { class: 'err', role: 'alert', text: E.err[kind] }));
  E.justRecorded = null;
  renderSwapRow();
}

function renderSwapRow() {
  const box = $('#ed-swaprow');
  if (!box || !E) return;
  box.textContent = '';
  if (E.d.action.type !== 'keys') return;
  const ready = !!E.d.trigger && !!E.d.action.keys;
  box.append(h('span', { class: 'line' }),
    h('button', { class: 'swapbtn', type: 'button', disabled: ready ? null : true, onclick: swapInEditor,
      title: ready ? `Swap them: ${K.plain(E.d.action.keys)} would do ${K.plain(E.d.trigger)}` : 'Record both sides first, then you can swap them' },
      h('span', { class: 'ic', html: icon('swap') }), h('span', { text: 'Swap' })),
    h('span', { class: 'line' }));
}

function swapInEditor() {
  if (!E || E.d.action.type !== 'keys') return;
  if (E.rec) stopRec();
  const t = E.d.trigger;
  E.d.trigger = E.d.action.keys || '';
  E.d.action.keys = t || '';
  E.mem.keys = E.d.action.keys;
  if (E.d.name) { E.d.name = swappedName(E.d.name); $('#ed-name').value = E.d.name; }
  E.err.trigger = null;
  E.err.keys = null;
  sounds.pop();
  E.mini?.react(700);
  renderRecorderSection('trigger');
  renderRecorderSection('keys');
  renderNotes();
  $('#ed-name').placeholder = autoName(E.d);
  if (reduced()) return;
  const ease = 'cubic-bezier(.22,1,.36,1)';
  $('#ed-swaprow .ic')?.animate([{ transform: 'rotate(0deg)' }, { transform: 'rotate(180deg)' }], { duration: 440, easing: 'cubic-bezier(.34,1.3,.64,1)' });
  $('#ed-trigger .recorder')?.animate([{ transform: 'translateY(34px)', opacity: 0.25 }, { transform: 'none', opacity: 1 }], { duration: 400, easing: ease });
  $('#ed-keys .recorder')?.animate([{ transform: 'translateY(-34px)', opacity: 0.25 }, { transform: 'none', opacity: 1 }], { duration: 400, easing: ease });
}

function manualEl(kind) {
  const sc = K.parse(valueOf(kind));
  const row = h('div', { class: 'manual' });
  const update = () => { setValue(kind, K.format(sc)); renderRecorderSection(kind); renderNotes(); };
  for (const f of K.FAMILIES) {
    const on = !!sc.mods[f];
    const chip = h('span', { class: `modchip${on ? ' on' : ''}` },
      h('button', { type: 'button', 'aria-pressed': String(on), text: f, onclick: () => { sc.mods[f] = on ? '' : 'A'; update(); } }));
    if (on) {
      const sel = h('select', { 'aria-label': `${f} side`, onchange: (e) => { sc.mods[f] = e.target.value; update(); } },
        ...[['A', 'Either'], ['L', 'Left'], ['R', 'Right']].map(([v, l]) => h('option', { value: v, selected: sc.mods[f] === v ? '' : null, text: l })));
      chip.append(sel);
    }
    row.append(chip);
  }
  row.append(h('span', { class: 'plus', text: '+' }));
  const keySel = h('select', { class: 'keysel', 'aria-label': 'Key', onchange: (e) => { sc.key = e.target.value; update(); } },
    h('option', { value: '', text: 'Pick a key…' }),
    ...K.KEY_GROUPS.map(([label, keys]) => h('optgroup', { label }, ...keys.map((k) => h('option', { value: k, selected: sc.key === k ? '' : null, text: K.keyLabel(k) + (K.isModifierName(k) ? ` (${k[0] === 'L' ? 'left' : 'right'})` : '') })))));
  row.append(keySel);
  return row;
}

function startRec(kind) {
  if (!E) return;
  E.rec = kind;
  E.live = '';
  E.mini?.setMood('listen');
  renderRecorderSection(kind);
  startRecording({
    onUpdate: (s) => { if (!E) return; E.live = s; renderRecorderSection(kind); },
    onDone: (s) => {
      if (!E) return;
      E.rec = null;
      E.live = '';
      E.mini?.setMood('awake');
      if (s) {
        setValue(kind, s);
        E.justRecorded = kind;
        sounds.pop();
        E.mini?.react(900);
        if (kind === 'trigger' && E.d.action.type === 'keys' && !E.d.action.keys) {
          renderRecorderSection(kind);
          renderNotes();
          setTimeout(() => E && E.rec === null && !E.d.action.keys && startRec('keys'), 450);
          return;
        }
      } else {
        toast(PLAT() === 'mac' ? 'Add a regular key too, like ⌘ C.' : 'Add a regular key too, like Alt + C.', { kind: 'warn' });
      }
      renderRecorderSection(kind);
      renderNotes();
    },
    onCancel: () => { if (!E) return; E.rec = null; E.live = ''; E.mini?.setMood('awake'); renderRecorderSection(kind); },
  });
}
const stopRec = () => stopRecording();

function renderModes() {
  const box = $('#ed-modes');
  box.textContent = '';
  for (const [type, label, ic] of [['keys', 'Press keys', 'keyboard'], ['launch', 'Open app', 'launch'], ['text', 'Type text', 'text'], ['block', 'Block it', 'block']]) {
    box.append(h('button', { type: 'button', 'aria-pressed': String(E.d.action.type === type), html: `${icon(ic)}<span>${label}</span>`, onclick: () => setMode(type) }));
  }
}

function setMode(type) {
  const a = E.d.action;
  if (a.type === type) return;
  if (E.rec === 'keys') stopRec();
  if (a.type === 'keys') E.mem.keys = a.keys || '';
  if (a.type === 'launch') E.mem.launch = { target: a.target || '', args: a.args || '' };
  if (a.type === 'text') E.mem.text = a.text || '';
  if (type === 'keys') E.d.action = { type, keys: E.mem.keys };
  else if (type === 'launch') E.d.action = { type, ...E.mem.launch };
  else if (type === 'text') E.d.action = { type, text: E.mem.text };
  else E.d.action = { type: 'block' };
  sounds.pop();
  renderModes();
  renderPanel();
  renderSwapRow();
  renderNotes();
  $('#ed-name').placeholder = autoName(E.d);
}

function renderPanel() {
  const box = $('#ed-panel');
  box.textContent = '';
  const a = E.d.action;
  if (a.type === 'keys') {
    box.append(h('div', { class: 'panel step', id: 'ed-keys', style: { gap: '10px' } }));
    renderRecorderSection('keys');
  } else if (a.type === 'launch') {
    const panel = h('div', { class: 'panel box' });
    const picked = h('div', { class: 'picked' });
    const fillPicked = () => {
      picked.textContent = '';
      if (a.target) {
        picked.append(h('span', { class: 'appbig' }, appIcon(a.target, 'appbig-img')),
          h('span', { class: 'who' }, h('b', { text: appName(a.target) }), h('span', { text: CAT_TOOLS[a.target.toLowerCase()]?.sub || a.target })));
      } else {
        picked.append(h('span', { class: 'appbig', html: icon('launch') }),
          h('span', { class: 'who' }, h('b', { text: 'Nothing picked yet' }), h('span', { text: 'Pick a running app, browse, or paste a link below.' })));
      }
      picked.append(h('button', { class: 'btn small', type: 'button', text: 'Browse…', onclick: async () => {
        const p = await invoke('pick_program').catch(() => null);
        if (p) { primeApps([{ exe: p.exe, name: p.name, path: p.path, icon: p.icon }]); setTarget(p.path); }
      } }));
    };
    const targetInput = h('input', { class: 'field', type: 'text', placeholder: 'C:\\Path\\app.exe, a folder, or https://…', value: a.target || '',
      oninput: (e) => { a.target = e.target.value; E.mem.launch.target = a.target; E.err.launch = null; fillPicked(); } });
    const setTarget = (t) => { a.target = t; E.mem.launch.target = t; E.err.launch = null; targetInput.value = t; fillPicked(); renderNotes(); $('#ed-name').placeholder = autoName(E.d); };
    fillPicked();
    const grid = h('div', { class: 'apps-grid' }, h('span', { class: 'hint', text: 'Looking around…' }));
    const tools = h('div', { class: 'apps-grid' }, ...Object.entries(CAT_TOOLS).map(([t, tool]) =>
      h('button', { class: 'app-tile', type: 'button', title: tool.sub, 'aria-pressed': String(a.target === t), onclick: () => setTarget(t) },
        appIcon(t, 'letter-or-img'), h('span', { class: 'nm', text: tool.name }))));
    panel.append(picked, h('div', { class: 'hint', style: { fontWeight: '800' }, text: 'Running now' }), grid,
      h('div', { class: 'hint', style: { fontWeight: '800' }, text: 'Cat Key tools' }), tools,
      h('label', { class: 'label' }, 'Program, file, folder or link', targetInput),
      h('label', { class: 'label' }, h('span', {}, 'Open with ', h('span', { class: 'opt', text: '(optional)' })),
        h('input', { class: 'field', type: 'text', placeholder: 'Extra arguments, e.g. a folder path', value: a.args || '', oninput: (e) => { a.args = e.target.value; E.mem.launch.args = a.args; } })));
    box.append(panel);
    const fill = (apps) => {
      grid.textContent = '';
      if (!apps.length) grid.append(h('span', { class: 'hint', text: 'No windows open right now. Use Browse instead.' }));
      for (const app of apps.slice(0, 12)) {
        grid.append(h('button', { class: 'app-tile', type: 'button', title: app.path, onclick: () => setTarget(app.path) },
          appIcon(app.path || app.exe, 'letter-or-img'), h('span', { class: 'nm', text: app.name || appName(app.exe) })));
      }
      grid.querySelectorAll('.letter-or-img').forEach((e) => { e.style.width = '26px'; e.style.height = '26px'; e.style.borderRadius = '7px'; });
    };
    if (E.apps) fill(E.apps);
    else invoke('running_apps').then((apps) => { primeApps(apps); if (E) { E.apps = apps; fill(apps); } }).catch(() => fill([]));
  } else if (a.type === 'text') {
    box.append(h('label', { class: 'label panel' }, 'Text to type',
      h('textarea', { class: 'field', rows: '3', maxlength: '4000', placeholder: 'Thanks! I’ll get back to you today.',
        oninput: (e) => { a.text = e.target.value; E.mem.text = a.text; E.err.text = null; } }, a.text || ''),
      h('span', { class: 'hint', text: 'Typed into whatever app is in front. Enter starts a new line.' })));
  } else {
    box.append(h('div', { class: 'note panel' }, h('span', { html: icon('block') }),
      h('span', { text: 'Nothing happens when you press it. Handy for keys you hit by accident, like Insert or F1.' })));
  }
  const errKey = a.type === 'keys' ? null : a.type === 'launch' ? 'launch' : a.type === 'text' ? 'text' : null;
  if (errKey && E.err[errKey]) box.append(h('div', { class: 'err', role: 'alert', text: E.err[errKey], style: { marginTop: '8px' } }));
}

function renderScope() {
  const box = $('#ed-scope');
  box.textContent = '';
  const s = E.d.scope;
  const seg = h('div', { class: 'seg soft', role: 'group', 'aria-label': 'Where', style: { alignSelf: 'flex-start', flexWrap: 'wrap' } });
  for (const [mode, label] of [['all', 'Everywhere'], ['only', 'Only in…'], ['except', 'Everywhere except…']]) {
    seg.append(h('button', { type: 'button', 'aria-pressed': String(s.mode === mode), text: label, onclick: () => {
      s.mode = mode;
      E.err.scope = null;
      renderScope();
      renderNotes();
      if (mode !== 'all' && !s.apps.length) setTimeout(() => $('#ed-addapp')?.click(), 60);
    } }));
  }
  box.append(seg);
  if (s.mode !== 'all') {
    const list = h('div', { class: 'applist' });
    for (const exe of s.apps) {
      list.append(h('span', { class: 'appchip' }, appIcon(exe), appName(exe),
        h('button', { class: 'x', type: 'button', 'aria-label': `Remove ${exe}`, html: icon('x'), onclick: () => { s.apps = s.apps.filter((x) => x !== exe); renderScope(); renderNotes(); } })));
    }
    list.append(h('button', { class: 'btn dashed', id: 'ed-addapp', type: 'button', html: `${icon('plus')}<span>Add app</span>`,
      onclick: (e) => appPicker(e.currentTarget, { title: 'Pick an app', exclude: s.apps, onPick: (app) => {
        if (!s.apps.includes(app.exe)) s.apps.push(app.exe);
        E.err.scope = null;
        renderScope();
        renderNotes();
      } }) }));
    box.append(list);
    box.append(h('span', { class: 'hint', text: s.mode === 'only' ? 'App-only shortcuts win over everywhere ones.' : 'Everywhere except these apps.' }));
  }
  if (E.err.scope) box.append(h('div', { class: 'err', role: 'alert', text: E.err.scope }));
}

function renderNotes() {
  if (!E) return;
  const box = $('#ed-notes');
  box.textContent = '';
  const { notes } = analyze(E.d);
  const seen = new Set();
  for (const [kind, text] of notes) {
    if (seen.has(text)) continue;
    seen.add(text);
    box.append(h('div', { class: `note${kind === 'warn' ? ' warn' : kind === 'bad' ? ' bad' : ''}`, role: 'note' },
      h('span', { html: icon(kind === 'info' ? 'info' : 'warn') }), h('span', { text })));
  }
}

async function saveEditor() {
  if (!E) return;
  if (E.rec) await stopRec();
  const { err } = analyze(E.d);
  E.err = err;
  if (Object.keys(err).length) {
    renderRecorderSection('trigger');
    if (E.d.action.type === 'keys') renderRecorderSection('keys');
    else renderPanel();
    renderScope();
    sounds.off();
    const first = $('#ed-body .err');
    first?.scrollIntoView({ behavior: reduced() ? 'auto' : 'smooth', block: 'center' });
    return;
  }
  const d = clone(E.d);
  d.name = (d.name || '').trim();
  if (d.scope.mode === 'all') d.scope.apps = [];
  if (d.action.type === 'launch') { d.action.target = d.action.target.trim(); d.action.args = (d.action.args || '').trim(); }
  const isNew = E.isNew;
  const list = isNew ? [...rules(), d] : rules().map((r) => (r.id === d.id ? d : r));
  const btn = $('#ed-save').getBoundingClientRect();
  confetti(btn.left + btn.width / 2, btn.top);
  sounds.saved();
  markFresh(d.id);
  await closeEditor();
  await commit({ ...S.config, rules: list });
  toast(isNew ? `${cat()} learned ${K.plain(d.trigger)}!` : 'Saved. It works right away.');
  hero.react(1300);
  document.querySelector(`.card[data-id="${CSS.escape(d.id)}"]`)?.scrollIntoView({ behavior: reduced() ? 'auto' : 'smooth', block: 'nearest' });
}

// ------------------------------------------------------------------ templates

const STARTER = 'builtin-starter';
const allTemplates = () => [...S.templates, ...(S.config.templates || [])];
/** "LCtrl+C" and "Ctrl+C" send the same keys (a plain Ctrl goes out as the left one). */
const sideless = (x) => String(x || '').split('+').map((t) => t.replace(/^L(Ctrl|Alt|Shift|Win)$/, '$1')).join('+');
const actKey = (a) => [a.type, sideless(a.keys), a.target || '', a.args || '', a.text || ''].join('\u0001');
const scopeKey = (s) => `${s?.mode || 'all'}:${[...(s?.apps || [])].sort().join(',')}`;
/** Same keys, same result, same apps (on/off and name don't matter). */
const sameRule = (a, b) => (a.trigger === b.trigger || K.overlaps(a.trigger, b.trigger)) && actKey(a.action) === actKey(b.action) && scopeKey(a.scope) === scopeKey(b.scope);
const inList = (x) => rules().some((r) => sameRule(r, x));

/** A template's shortcuts as they'd be added (swapped when Reverse is on). */
function tplRules(t) {
  return S.tplReversed.has(t.id) ? t.rules.map((r) => swapped(r) || r) : t.rules;
}

function templateCard(t) {
  const list = tplRules(t);
  const have = list.filter(inList).length;
  const missing = list.length - have;
  const rev = S.tplReversed.has(t.id);
  const open = S.tplOpen.has(t.id) || list.length <= 6;
  const shown = open ? list : list.slice(0, 5);
  const rows = h('div', { class: 'tpl-rules' }, ...shown.map((x) => {
    const has = inList(x);
    return h('div', { class: `tpl-rule${has ? ' has' : ''}` },
      h('span', { class: 'from' }, capsEl(x.trigger)),
      h('span', { class: 'mini-arrow', 'aria-hidden': 'true', text: '→' }),
      h('span', { class: 'to' }, x.action.type === 'keys' ? capsEl(x.action.keys, { to: true }) : h('span', { class: 'nm', text: autoName(x) })),
      h('span', { class: 'nm', title: ruleName(x), text: ruleName(x) }),
      h('span', { class: 'tick', title: has ? 'Already in your list' : '', html: has ? icon('check') : '' }));
  }));
  const more = list.length > 6
    ? h('button', { class: 'link', type: 'button', text: open ? 'Show fewer' : `Show all ${list.length}`, onclick: () => { open ? S.tplOpen.delete(t.id) : S.tplOpen.add(t.id); renderTemplates(); } })
    : null;
  const primary = missing === 0
    ? h('span', { class: 'in-list', html: `${icon('check')}<span>All in your list</span>` })
    : h('button', { class: 'btn strong small', type: 'button', html: `${icon('plus')}<span>${have ? `Add ${missing} missing` : list.length === 1 ? 'Add it' : `Add all ${list.length}`}</span>`, onclick: (e) => addTemplate(t, e.currentTarget) });
  const remove = have ? h('button', { class: 'btn ghost small', type: 'button', text: missing ? `Remove ${have}` : 'Remove from my list', onclick: () => removeTemplateRules(t) }) : null;
  const reverse = t.rules.some(canSwap)
    ? h('button', { class: `chipbtn${rev ? ' on' : ''}`, type: 'button', 'aria-pressed': String(rev),
        title: rev ? 'Showing it reversed: what you press and what it does trade places' : 'Flip the whole template: what you press and what it does trade places',
        onclick: () => { rev ? S.tplReversed.delete(t.id) : S.tplReversed.add(t.id); sounds.pop(); renderTemplates(); } },
      h('span', { html: icon('swap'), style: { display: 'inline-flex' } }), rev ? 'Reversed' : 'Reverse')
    : null;
  const badge = t.builtin ? h('span', { class: 'lock', title: 'Comes with Cat Key, so it can’t be changed or deleted.', html: `${icon('lock')}<span>Built-in</span>` }) : null;
  return h('article', { class: `tpl${t.id === STARTER ? ' starter' : ''}`, 'data-id': t.id },
    h('div', { class: 'tpl-head' },
      h('span', { class: 'tpl-ico', html: icon(t.id === STARTER ? 'paw' : t.builtin ? 'sparkle' : 'layers') }),
      h('div', { class: 'txt' },
        h('div', { class: 't1' }, h('span', { class: 'display', text: t.name }), badge),
        h('div', { class: 't2', text: t.description || `${t.rules.length} shortcut${t.rules.length === 1 ? '' : 's'}` })),
      t.builtin ? null : h('button', { class: 'more', type: 'button', 'aria-label': `More for ${t.name}`, html: icon('more'), onclick: (e) => templateMenu(e.currentTarget, t) })),
    rows, more,
    h('div', { class: 'tpl-foot' }, reverse,
      list.some((x) => x.action.type === 'keys') ? h('button', { class: 'chipbtn', type: 'button', title: 'Practise this set in Train yourself', onclick: () => {
        const p = selfPacks().find((x) => x.id === `tpl-${t.id}`);
        if (p) { setView('train'); startTrain(p); } else toast('This set has too few key shortcuts to train on.', { kind: 'warn' });
      } }, h('span', { html: icon('target'), style: { display: 'inline-flex' } }), 'Train') : null,
      h('span', { class: 'spacer' }), remove, primary));
}

function renderTemplates() {
  const box = $('#templates');
  box.textContent = '';
  box.append(h('div', { class: 'tpl-intro' },
    h('div', { class: 'txt' },
      h('h2', { class: 'display', text: 'Templates' }),
      h('p', { class: 'hint', text: `Ready-made sets of shortcuts. Add a whole set in one click, or flip it with Reverse first. The built-in ones are always here, ${cat()} won’t let them be deleted.` })),
    h('div', { class: 'lib-actions' },
      h('button', { class: 'btn strong', type: 'button', html: `${icon('wand')}<span>Make your own with AI</span>`, onclick: () => makeWithAI('remap') }),
      h('button', { class: 'btn', type: 'button', html: `${icon('layers')}<span>Save my shortcuts as a template</span>`, onclick: saveAsTemplate }))));
  box.append(youDontNeed());
  const grid = h('div', { class: 'tpl-grid' });
  for (const t of allTemplates()) grid.append(templateCard(t));
  box.append(grid);
}

async function addTemplate(t, btn) {
  const fresh = [];
  let clashes = 0;
  for (const x of tplRules(t)) {
    if (inList(x)) continue;
    // It comes in as a collection named after the template (switch it on or off in one go).
    const r = { ...clone(x), id: newId(), source: x.source || t.id };
    // Keys you already use stay yours: the template's copy comes in switched off.
    r.enabled = !clashFor(r, [...rules(), ...fresh]);
    if (!r.enabled) clashes++;
    fresh.push(r);
  }
  if (!fresh.length) return;
  if (btn) { const rc = btn.getBoundingClientRect(); confetti(rc.left + rc.width / 2, rc.top); }
  fresh.forEach((r) => markFresh(r.id));
  sounds.saved();
  await commit({ ...S.config, rules: [...rules(), ...fresh] });
  hero.react(1300);
  const n = fresh.length;
  const msg = `Added ${n} shortcut${n === 1 ? '' : 's'} from “${t.name}”.` +
    (clashes ? ` ${clashes} ${clashes === 1 ? 'is' : 'are'} switched off because you already use ${clashes === 1 ? 'its keys' : 'their keys'}.` : '');
  toast(msg, { kind: clashes ? 'warn' : 'ok', ms: 8000, action: { label: 'Undo', fn: () => commit({ ...S.config, rules: rules().filter((r) => !fresh.some((f) => f.id === r.id)) }) } });
}

function removeTemplateRules(t) {
  const list = tplRules(t);
  const before = rules();
  const keep = before.filter((r) => !list.some((x) => sameRule(r, x)));
  const n = before.length - keep.length;
  if (!n) return;
  sounds.off();
  commit({ ...S.config, rules: keep });
  toast(`Removed ${n} shortcut${n === 1 ? '' : 's'} from your list. “${t.name}” is still here.`, { ms: 8000, action: { label: 'Undo', fn: () => commit({ ...S.config, rules: before }) } });
}

const shortDate = () => new Date().toLocaleDateString(undefined, { month: 'short', day: 'numeric' });

async function saveAsTemplate() {
  const n = rules().length;
  if (!n) { toast('Add a shortcut first, then save your list as a template.', { kind: 'warn' }); return; }
  const name = await promptBox('Save as a template', `Keeps a copy of your ${n} shortcut${n === 1 ? '' : 's'}, so you can bring them back in one click.`, `My shortcuts · ${shortDate()}`, 'Save template');
  if (!name) return;
  const t = { id: `t${newId().slice(1)}`, name, description: `${n} shortcut${n === 1 ? '' : 's'}, saved ${shortDate()}.`, builtin: false, rules: rules().map((r) => ({ ...clone(r), id: newId() })) };
  sounds.saved();
  await commit({ ...S.config, templates: [...(S.config.templates || []), t] });
  toast(`Saved “${name}”. It’s in Templates.`);
}

function templateMenu(anchor, t) {
  showPop(anchor, h('div', { class: 'pop', role: 'menu' },
    menuItem('edit', 'Rename', () => renameTemplate(t)),
    menuItem('refresh', 'Replace with my current shortcuts', () => refillTemplate(t)),
    h('div', { class: 'sep' }),
    menuItem('trash', 'Delete template', () => deleteTemplate(t), 'danger')));
}

const updateTemplate = (id, change) => commit({ ...S.config, templates: (S.config.templates || []).map((x) => (x.id === id ? change(x) : x)) });

async function renameTemplate(t) {
  const name = await promptBox('Rename template', 'Give it a name you’ll recognise.', t.name, 'Rename');
  if (name && name !== t.name) updateTemplate(t.id, (x) => ({ ...x, name }));
}

async function refillTemplate(t) {
  const n = rules().length;
  if (!(await confirmBox(`Replace “${t.name}”?`, `It will hold your current ${n} shortcut${n === 1 ? '' : 's'} instead of the ones it has now.`, 'Replace'))) return;
  updateTemplate(t.id, (x) => ({ ...x, description: `${n} shortcut${n === 1 ? '' : 's'}, saved ${shortDate()}.`, rules: rules().map((r) => ({ ...clone(r), id: newId() })) }));
  toast(`“${t.name}” now holds your current shortcuts.`);
}

function deleteTemplate(t) {
  const before = S.config.templates || [];
  commit({ ...S.config, templates: before.filter((x) => x.id !== t.id) });
  toast(`Deleted the template “${t.name}”. Your shortcuts weren’t touched.`, { ms: 7000, action: { label: 'Undo', fn: () => commit({ ...S.config, templates: before }) } });
}

// ------------------------------------------------------------------ popovers, menus, dialogs, toasts

let POP = null;
function closePop() {
  if (!POP) return false;
  POP.remove();
  POP = null;
  document.removeEventListener('pointerdown', onOutside, true);
  return true;
}
function onOutside(e) {
  if (POP && !POP.contains(e.target)) closePop();
}
function showPop(anchor, pop) {
  closePop();
  POP = pop;
  layer().append(pop);
  const r = anchor.getBoundingClientRect();
  const w = pop.offsetWidth;
  const left = Math.max(8, Math.min(window.innerWidth - w - 8, r.right - w));
  let top = r.bottom + 6;
  if (top + pop.offsetHeight > window.innerHeight - 8) top = Math.max(56, r.top - pop.offsetHeight - 6);
  pop.style.left = `${left}px`;
  pop.style.top = `${top}px`;
  setTimeout(() => document.addEventListener('pointerdown', onOutside, true), 0);
  pop.querySelector('button, input')?.focus();
}

const menuItem = (ic, text, fn, cls = '') => h('button', { class: `item ${cls}`, type: 'button', role: 'menuitem', onclick: () => { closePop(); fn(); } }, h('span', { html: icon(ic) }), h('span', { class: 'nm', text }));

function ruleMenu(anchor, r) {
  const item = menuItem;
  showPop(anchor, h('div', { class: 'pop', role: 'menu' },
    item('edit', 'Edit', () => openEditor(r)),
    canSwap(r) ? item('swap', `Swap: ${K.plain(r.action.keys)} does ${K.plain(r.trigger)}`, () => swapRule(r)) : null,
    item('copy', 'Duplicate', () => duplicateRule(r)),
    item(r.enabled ? 'moon' : 'paw', r.enabled ? 'Turn off' : 'Turn on', () => toggleRule(r.id)),
    h('div', { class: 'sep' }),
    item('trash', 'Delete', () => deleteRule(r.id), 'danger')));
}

async function appPicker(anchor, { title, onPick, exclude = [] }) {
  const pop = h('div', { class: 'pop', role: 'menu', style: { width: '320px' } }, h('div', { class: 'head', text: title }));
  const list = h('div', {}, h('div', { class: 'head', text: 'Looking for open apps…' }));
  const input = h('input', { class: 'field', type: 'text', placeholder: 'or type a name, e.g. chrome.exe', 'aria-label': 'App name' });
  const add = () => { const v = input.value.trim(); if (!v) return; let exe = v.split(/[\\/]/).pop().toLowerCase(); if (!exe.includes('.')) exe += '.exe'; closePop(); onPick({ exe }); };
  input.addEventListener('keydown', (e) => { if (e.key === 'Enter') add(); });
  pop.append(list, h('div', { class: 'sep' }),
    h('button', { class: 'item', type: 'button', onclick: async () => {
      closePop();
      const p = await invoke('pick_program').catch(() => null);
      if (p) { primeApps([{ exe: p.exe, name: p.name, path: p.path, icon: p.icon }]); onPick(p); }
    } }, h('span', { html: icon('folder') }), h('span', { class: 'nm', text: 'Browse for an app…' })),
    h('div', { class: 'type' }, input, h('button', { class: 'btn small', type: 'button', text: 'Add', onclick: add })));
  showPop(anchor, pop);
  input.focus();
  const apps = await invoke('running_apps').catch(() => []);
  primeApps(apps);
  if (POP !== pop) return;
  list.textContent = '';
  const usable = apps.filter((a) => !exclude.includes(a.exe));
  if (!usable.length) list.append(h('div', { class: 'head', text: 'No other open apps right now.' }));
  for (const a of usable) {
    list.append(h('button', { class: 'item', type: 'button', role: 'menuitem', title: a.path, onclick: () => { closePop(); onPick(a); } },
      appIcon(a.path || a.exe), h('span', { class: 'nm', text: a.name || appName(a.exe) }), h('span', { class: 'ex', text: a.exe })));
  }
}

let DIALOG = null;
function confirmBox(title, text, okLabel = 'OK', danger = false) {
  return new Promise((resolve) => {
    const scrim = h('div', { class: 'dialog-scrim' });
    const box = h('div', { class: 'dialog', role: 'alertdialog', 'aria-modal': 'true' },
      h('h2', { text: title }), h('p', { text }),
      h('div', { class: 'row' },
        h('button', { class: 'btn ghost', text: 'Cancel', onclick: () => done(false) }),
        h('button', { class: `btn ${danger ? '' : 'primary'}`, style: danger ? { background: 'var(--bad)', color: '#fff', borderColor: 'transparent' } : null, text: okLabel, onclick: () => done(true) })));
    const done = (v) => { scrim.remove(); box.remove(); DIALOG = null; resolve(v); };
    DIALOG = done;
    scrim.onclick = () => done(false);
    layer().append(scrim, box);
    box.querySelector('.btn.ghost').focus();
  });
}

function promptBox(title, text, value = '', okLabel = 'Save') {
  return new Promise((resolve) => {
    const scrim = h('div', { class: 'dialog-scrim' });
    const input = h('input', { class: 'field', type: 'text', maxlength: '40', value, 'aria-label': title, style: { width: '100%', marginBottom: '18px' } });
    const done = (v) => { scrim.remove(); box.remove(); DIALOG = null; resolve(v); };
    const ok = () => done(input.value.trim() || null);
    const box = h('div', { class: 'dialog', role: 'dialog', 'aria-modal': 'true' },
      h('h2', { text: title }), h('p', { text }), input,
      h('div', { class: 'row' },
        h('button', { class: 'btn ghost', type: 'button', text: 'Cancel', onclick: () => done(null) }),
        h('button', { class: 'btn primary', type: 'button', text: okLabel, onclick: ok })));
    input.addEventListener('keydown', (e) => { if (e.key === 'Enter') ok(); });
    DIALOG = (yes) => (yes ? ok() : done(null));
    scrim.onclick = () => done(null);
    layer().append(scrim, box);
    input.focus();
    input.select();
  });
}

function toast(text, { kind = 'ok', action = null, ms = 3800 } = {}) {
  const box = $('#toasts');
  const t = h('div', { class: `toast ${kind}`, role: 'status' },
    h('span', { html: icon(kind === 'ok' ? 'paw' : kind === 'warn' ? 'info' : 'warn'), style: { display: 'inline-flex' } }),
    h('span', { text }));
  const dismiss = () => { if (!t.isConnected) return; t.classList.add('out'); setTimeout(() => t.remove(), 260); };
  if (action) t.append(h('button', { class: 'btn small', type: 'button', text: action.label, onclick: () => { action.fn(); dismiss(); } }));
  box.append(t);
  while (box.children.length > 3) box.firstElementChild.remove();
  setTimeout(dismiss, ms);
}

function confetti(x, y) {
  if (reduced()) return;
  for (let i = 0; i < 7; i++) {
    const p = h('span', { class: 'confetti', html: icon('paw') });
    p.style.left = `${x - 8}px`;
    p.style.top = `${y - 8}px`;
    layer().append(p);
    const ang = (-90 + (i - 3) * 22 + (Math.random() * 14 - 7)) * (Math.PI / 180);
    const dist = 60 + Math.random() * 50;
    p.animate([
      { transform: 'translate(0,0) scale(.6) rotate(0deg)', opacity: 1 },
      { transform: `translate(${Math.cos(ang) * dist}px, ${Math.sin(ang) * dist}px) scale(1) rotate(${Math.random() * 120 - 60}deg)`, opacity: 0 },
    ], { duration: 750 + Math.random() * 250, easing: 'cubic-bezier(.22,1,.36,1)' }).onfinish = () => p.remove();
  }
}

// ------------------------------------------------------------------ PowerToys import

async function importPowerToys() {
  try {
    const res = await invoke('import_powertoys');
    S.config = res.config;
    renderAll();
    if (res.added) toast(`Imported ${res.added} new shortcut${res.added === 1 ? '' : 's'} from PowerToys. Now turn its Keyboard Manager off.`, { ms: 7000 });
    else toast(`All ${res.found} PowerToys shortcuts are already here. Now turn its Keyboard Manager off.`, { ms: 7000 });
  } catch (e) {
    toast(String(e), { kind: 'warn', ms: 6000 });
  }
}

// ------------------------------------------------------------------ settings

let SETTINGS_OPEN = false;
let settingMinis = [];

function openSettings(page = 'general') {
  if (E) closeEditor();
  page = VIEW_ALIAS[page] || page;
  setView(PREFS.includes(page) ? page : 'general');
}

/** Settings are pages now: nothing slides away. Finishes a pause-hotkey recording. */
async function closeSettings() {
  if (REC?.kind === 'pause') await stopRecording();
}

// ---- cat keyboard sounds: every key mews in its own voice, shortcuts get soft clicks
const KS_DEFAULT = { on: true, volume: 50, perKey: {}, system: true, systemVolume: 35 };
const keySounds = () => ({ ...KS_DEFAULT, ...(S.config.settings.keySounds || {}) });
const setKeySounds = (p) => commitSettings({ keySounds: { ...keySounds(), ...p } });
const KS_ROWS = ['1234567890', 'QWERTYUIOP', 'ASDFGHJKL', 'ZXCVBNM'];
const KS_SPECIAL = [[0x08, 'Backspace'], [0x0D, 'Enter'], [0x20, 'Space']];
let ksPicked = null;
const volWord = (v) => (v === 0 ? 'Off' : v < 30 ? 'Soft' : v < 45 ? 'A little soft' : v <= 60 ? 'Medium' : v <= 80 ? 'Loud' : 'Very loud');

function keySoundsEl() {
  const k = keySounds();
  const box = h('div', { class: 'ks' });
  const vol = h('input', { type: 'range', min: '0', max: '100', step: '5', value: String(k.volume), class: 'range', 'aria-label': 'Cat keyboard volume',
    onchange: (e) => { const v = Number(e.target.value); invoke('key_sound_preview', { vk: 0x41, volume: v }).catch(() => {}); setKeySounds({ volume: v }); } });
  const sysVol = h('input', { type: 'range', min: '0', max: '100', step: '5', value: String(k.systemVolume), class: 'range', 'aria-label': 'Copy and paste sounds volume',
    onchange: (e) => { const v = Number(e.target.value); invoke('key_sound_preview', { vk: 0, volume: v }).catch(() => {}); setKeySounds({ systemVolume: v }); } });
  const keyBtn = (vk, label, wide) => {
    const own = k.perKey[String(vk)];
    return h('button', { type: 'button', class: `ks-key${wide ? ' wide' : ''}${own !== undefined ? ' own' : ''}${ksPicked === vk ? ' on' : ''}`,
      'aria-pressed': String(ksPicked === vk), title: own !== undefined ? `${label}: ${volWord(own)}` : `${label}: same as every key`, text: label,
      onclick: () => { ksPicked = ksPicked === vk ? null : vk; invoke('key_sound_preview', { vk, volume: own ?? k.volume }).catch(() => {}); refreshKs(); } });
  };
  const board = h('div', { class: 'ks-board', role: 'group', 'aria-label': 'Pick a key to set its own volume' },
    ...KS_ROWS.map((row) => h('div', { class: 'ks-row' }, ...[...row].map((c) => keyBtn(c.charCodeAt(0), c)))),
    h('div', { class: 'ks-row' }, ...KS_SPECIAL.map(([vk, l]) => keyBtn(vk, l, true))));
  let picked = null;
  if (ksPicked !== null) {
    const name = KS_SPECIAL.find(([v]) => v === ksPicked)?.[1] || String.fromCharCode(ksPicked);
    const own = k.perKey[String(ksPicked)];
    picked = h('div', { class: 'ks-picked' },
      h('b', { text: `${name}` }),
      h('input', { type: 'range', min: '0', max: '100', step: '5', value: String(own ?? k.volume), class: 'range', 'aria-label': `Volume for ${name}`,
        onchange: (e) => { const v = Number(e.target.value); invoke('key_sound_preview', { vk: ksPicked, volume: v }).catch(() => {}); setKeySounds({ perKey: { ...k.perKey, [String(ksPicked)]: v } }); } }),
      own !== undefined ? h('button', { class: 'link', type: 'button', text: 'Same as every key', onclick: () => { const p = { ...k.perKey }; delete p[String(ksPicked)]; setKeySounds({ perKey: p }); } }) : null);
  }
  function refreshKs() { box.replaceWith(keySoundsEl()); }
  box.append(
    settingRow('Cat keyboard', `Every key you press makes a tiny mew, each key in its own voice. Enter gets a whole meow.`,
      switchEl(k.on, 'Cat keyboard', () => setKeySounds({ on: !k.on }))),
    h('div', { class: `ks-more${k.on ? '' : ' muted'}` },
      settingRow('Volume', volWord(k.volume), vol),
      h('div', { class: 'row-between' }, h('span', { class: 'hint', text: 'Pick a key to give it a volume of its own (0 makes it quiet).' }),
        h('div', { class: 'row', style: { gap: '6px' } },
          h('button', { class: 'btn small', type: 'button', text: 'Every key on', onclick: () => { ksPicked = null; setKeySounds({ perKey: {}, volume: keySounds().volume || 50 }); } }),
          h('button', { class: 'btn small', type: 'button', text: 'Every key quiet', onclick: () => { ksPicked = null; setKeySounds({ perKey: {}, volume: 0 }); toast('Every key is quiet. Pick a key to give just that one a sound.'); } }))),
      board, picked),
    settingRow('Copy, paste & more', 'A soft click for copy, paste, cut, undo, redo, save, select all and new or closed tabs.',
      switchEl(k.system, 'Copy and paste sounds', () => setKeySounds({ system: !k.system }))),
    k.system ? settingRow('Their volume', volWord(k.systemVolume), sysVol) : null);
  return box;
}

function settingRow(title, desc, control) {
  return h('div', { class: 'setting' }, h('div', { class: 'txt' }, h('div', { class: 't1', text: title }), h('div', { class: 't2', text: desc })), control);
}
function switchEl(on, label, fn) {
  return h('button', { class: 'switch', type: 'button', role: 'switch', 'aria-checked': String(!!on), 'aria-label': label, onclick: fn }, h('span', { class: 'knob', html: icon('paw') }));
}

let pauseListening = false;

function renderSettings() {
  const d = $('#prefs-page');
  if (!d) return;
  const page = PREFS.includes(S.view) ? S.view : 'settings';
  settingMinis.forEach((m) => m.destroy());
  settingMinis = [];
  d.textContent = '';
  const s = S.config.settings;
  const end = { mode: 'walk', walk: true, spin: true, motion: true, sound: true, ...(s.dock?.end || {}) };

  const me = myCat();
  const holder = h('span', {});
  // Your cat now, and every cat beneath it: click one and it's yours.
  const pick = h('div', { class: 'ap-cats', role: 'radiogroup', 'aria-label': 'Pick your cat' });
  for (const grp of catButtons(60, 'qp-cat', settingMinis, () => renderSettings())) pick.append(h('div', { class: 'cat-shelf', text: grp.label }), ...grp.cats);
  const skins = h('div', { class: 'cat-pick' },
    h('div', { class: 'cat-now' }, holder,
      h('div', { class: 'txt' }, h('b', { text: me.full || me.name }), h('span', { class: 'hint', text: `${rankFor(xpBreakdown().total).name} · ${xpBreakdown().total.toLocaleString()} XP` })),
      h('button', { class: 'btn small', type: 'button', html: `${icon('star')}<span>Dress up</span>`, onclick: () => { closeSettings(); setView('warrior'); } })),
    h('p', { class: 'hint', text: 'Click a cat below and it’s yours: the app, the island, the switcher and your paw prints all take its colour. Your rank and stats stay yours.' }),
    pick);
  settingMinis.push(new Mascot(holder, { size: 74, look: myLook() }));

  const pauseCtl = h('div', { style: { display: 'flex', gap: '6px', alignItems: 'center' } });
  if (pauseListening) pauseCtl.append(h('button', { class: 'btn small dashed', type: 'button', onclick: () => stopRecording() }, h('span', { class: 'dot', style: { width: '9px', height: '9px', borderRadius: '5px', background: 'var(--ac)', animation: 'blink 1s infinite' } }), 'Press keys…'));
  else if (s.pauseHotkey) pauseCtl.append(capsEl(s.pauseHotkey), h('button', { class: 'tbtn', 'aria-label': 'Clear pause hotkey', html: icon('x'), onclick: () => commitSettings({ pauseHotkey: null }) }));
  else pauseCtl.append(h('button', { class: 'btn small dashed', type: 'button', onclick: recordPause }, h('span', { style: { width: '9px', height: '9px', borderRadius: '5px', background: 'var(--ac)', display: 'inline-block' } }), 'Record'));

  const nap = h('div', { class: 'applist' });
  for (const exe of s.excludedApps) {
    nap.append(h('span', { class: 'appchip' }, appIcon(exe), appName(exe),
      h('button', { class: 'x', type: 'button', 'aria-label': `Remove ${exe}`, html: icon('x'), onclick: () => commitSettings({ excludedApps: s.excludedApps.filter((x) => x !== exe) }) })));
  }
  nap.append(h('button', { class: 'btn dashed', type: 'button', html: `${icon('plus')}<span>Add app</span>`,
    onclick: (e) => appPicker(e.currentTarget, { title: `Where should ${cat()} nap?`, exclude: s.excludedApps, onPick: (app) => commitSettings({ excludedApps: [...s.excludedApps, app.exe] }) }) }));

  const mac = PLAT() === 'mac';
  const adminDesc = S.status.admin
    ? 'On. Cat Key is running as administrator, so shortcuts also work in Task Manager and admin terminals.'
    : 'Runs as administrator so shortcuts also work in Task Manager and admin terminals. Windows asks you once.';

  d.append(
    h('div', { class: 'drawer-head' }, h('h1', { id: 'st-title', text: 'Settings' }), h('button', { class: 'tbtn', 'aria-label': 'Close settings', html: icon('x'), onclick: closeSettings })),
    h('div', { class: 'drawer-body' },
      h('section', { style: { gap: '0' } }, h('h2', { text: 'Quick settings', style: { marginBottom: '4px' } }),
        mac
          ? settingRow('Swap ⌘ and Control', '⌘ works as Control and Control as ⌘, in every app, like Ctrl and Alt sit on a Windows keyboard. Off unless you turn it on.',
            switchEl(!!s.swapAltCtrl, 'Swap Command and Control', () => commitSettings({ swapAltCtrl: !s.swapAltCtrl }).then(() => toast(!s.swapAltCtrl ? 'Swapped: ⌘ is Control and Control is ⌘ now.' : '⌘ and Control are back where they were.'))))
          : settingRow('Swap Alt and Ctrl', 'Alt works as Ctrl and Ctrl as Alt, in every app, like the ⌘ and Control keys on a Mac. Off unless you turn it on.',
            switchEl(!!s.swapAltCtrl, 'Swap Alt and Ctrl', () => commitSettings({ swapAltCtrl: !s.swapAltCtrl }).then(() => toast(!s.swapAltCtrl ? 'Swapped: Alt is Ctrl and Ctrl is Alt now.' : 'Alt and Ctrl are back where they were.'))))),
      h('section', {}, h('div', { class: 'row-between' }, h('h2', { text: 'Checkup' }),
        h('button', { class: 'link', type: 'button', text: 'Check again', onclick: () => { refreshStatusNow(); toast(`${cat()} checked everything again.`); } })),
        checkupEl(checkupRows())),
      h('section', {}, h('h2', { text: 'Try a shortcut' }), testPadEl()),
      h('section', {}, h('h2', { text: 'Your cat' }), skins),
      h('section', { style: { gap: '0' } }, h('h2', { text: 'How it behaves', style: { marginBottom: '4px' } }),
        mac
          ? settingRow('Open at login', 'Wakes up quietly in the menu bar when you log in.', switchEl(s.launchAtStartup, 'Open at login', () => commitSettings({ launchAtStartup: !s.launchAtStartup }).then(() => setTimeout(refreshStatusNow, 900))))
          : LINUX() ? settingRow('Start when you sign in', 'Wakes up quietly when you sign in to your desktop.', switchEl(s.launchAtStartup, 'Start when you sign in', () => commitSettings({ launchAtStartup: !s.launchAtStartup }).then(() => setTimeout(refreshStatusNow, 900))))
          : settingRow('Start with Windows', 'Wakes up quietly in the tray when you sign in.', switchEl(s.launchAtStartup, 'Start with Windows', () => commitSettings({ launchAtStartup: !s.launchAtStartup }).then(() => setTimeout(refreshStatusNow, 900)))),
        mac || LINUX() ? null : settingRow('Work in admin apps', adminDesc, switchEl(s.adminMode, 'Work in admin apps', () => setAdmin(!s.adminMode))),
        settingRow('Pause hotkey', 'One shortcut that pauses every remap. Handy for games.', pauseCtl)),
      h('section', { style: { gap: '0' } }, h('h2', { text: 'Sounds', style: { marginBottom: '4px' } }),
        settingRow('All sounds', 'One switch for every sound Cat Key makes. Each part also has its own, below.',
          switchEl(s.sounds, 'All sounds', () => { const on = !s.sounds; commitSettings({ sounds: on }); if (on) sounds.on(); })),
        settingRow('Volume', 'How loud every Cat Key sound is: clicks, the cat, tips, the island and the cat keyboard. 25% keeps them subtle (ambience has its own volume, above).',
          h('div', { class: 'amb-ctl' }, h('input', { type: 'range', min: '0', max: '100', step: '5', value: String(s.soundVolume ?? 25), class: 'range', 'aria-label': 'Sound volume',
            oninput: (e) => setSoundVolume(Number(e.target.value)),
            onchange: (e) => { commitSettings({ soundVolume: Number(e.target.value) }); sounds.pop(); } }),
            h('span', { class: 'hint', style: { width: '38px', textAlign: 'right' }, text: `${s.soundVolume ?? 25}%` }))),
        h('div', { class: `sound-parts${s.sounds ? '' : ' muted'}`, title: s.sounds ? null : 'All sounds are off' },
          ...SOUND_PART_TEXT.map(([id, title, desc]) => settingRow(title, desc,
            switchEl(soundParts()[id], title, () => { const on = !soundParts()[id]; setSoundPart(id, on); if (on && s.sounds) previewSound(id); })))),
        keySoundsEl()),
      mac || LINUX() ? null : h('section', { style: { gap: '0' } }, h('h2', { text: 'Alt+Tab', style: { marginBottom: '4px' } }),
        settingRow('Cat Key’s own Alt+Tab',
          'Hold Alt and press Tab: your open windows in one small row in the middle of the screen. Tab walks along it (Shift+Tab or ← walks back), let go of Alt to switch, Esc puts it away. Off, Alt+Tab is Windows’ own.',
          switchEl(switcherNow().altTab !== false, 'Cat Key’s own Alt+Tab', () => setSwitcher({ altTab: switcherNow().altTab === false }))),
        switcherNow().altTab === false ? null : h('div', { class: 'at-pick', role: 'radiogroup', 'aria-label': 'What the Alt+Tab row shows' },
          ...[[false, 'Icons only', 'One slim row: the apps’ icons and the name of the one you’re on.'], [true, 'Icons and a preview', 'The same row, with a live look at the window you’re on above it.']].map(([pv, label, sub]) =>
            h('button', { class: 'at-opt', type: 'button', role: 'radio', 'aria-checked': String((switcherNow().altTabPeek !== false) === pv), onclick: () => setSwitcher({ altTabPeek: pv }) },
              h('span', { class: `at-mini${pv ? ' pv' : ''}`, 'aria-hidden': 'true' }, pv ? h('span', { class: 'at-mini-peek' }) : null,
                h('span', { class: 'at-mini-row' }, ...[0, 1, 2, 3, 4].map((i) => h('i', { class: i === 1 ? 'on' : '' })))),
              h('b', { text: label }), h('span', { class: 'hint', text: sub })))),
        switcherNow().altTab === false ? null : settingRow('Glass row', 'The row is a sheet of frosted glass: your screen shows through it, blurred. Heads-up: blurring makes the graphics card work a little harder while the row is up, and it needs “Transparency effects” on in Windows.',
          switchEl(!!switcherNow().altTabGlass, 'Glass row', () => setSwitcher({ altTabGlass: !switcherNow().altTabGlass }).then(() => { if (switcherNow().altTabGlass) toast('Glass on. It costs the graphics card a little while the row is up.'); }))),
        switcherNow().altTab === false ? null : settingRow('Three-finger swipe on the trackpad',
          'Swipe left or right with three fingers and Cat Key’s row comes up; keep sliding to move along it, lift your fingers to switch. While this is on, Windows’ own three-finger swipe steps aside (up and down still show all windows and the desktop). Windows takes that change when you next sign in, so sign out and back in once; turning this off gives Windows its swipe back (again from your next sign-in).',
          switchEl(switcherNow().altTabSwipe !== false, 'Three-finger swipe on the trackpad', () => setSwitcher({ altTabSwipe: switcherNow().altTabSwipe === false })))),
      h('section', { style: { gap: '0' } }, h('h2', { text: 'App switcher', style: { marginBottom: '4px' } }),
        settingRow(mac ? 'Rest in a corner to switch apps' : 'Rest in a corner to switch windows',
          mac ? `Rest the pointer in a corner and ${cat()} shows your open apps right there. Click one to bring it to the front. Move away and it goes. It never takes the keyboard.`
            : `Rest the pointer in a corner and ${cat()} shows your open windows right there, newest first. Click one to jump to it, middle-click to close it. Move away and it goes. It never takes the keyboard.`,
          switchEl(!!switcherNow().on, 'App switcher', () => setSwitcher({ on: !switcherNow().on }).then(() => { if (switcherNow().on) toast(spotList(switcherNow().spot).length > 1 ? 'Rest the pointer in any of your spots.' : `Rest the pointer in the ${SPOTS.find(([v]) => v === spotList(switcherNow().spot)[0])?.[1].toLowerCase() || 'corner'}.`); }))),
        h('div', { class: 'spot-row' },
          spotPicker(switcherNow().spot, mac, (spot) => setSwitcher({ spot })),
          h('div', { class: 'spot-side' },
            h('b', { text: spotList(switcherNow().spot).length > 1 ? `${spotList(switcherNow().spot).length} spots` : SPOTS.find(([v]) => v === spotList(switcherNow().spot)[0])?.[1] || 'Top-left corner' }),
            h('span', { class: 'hint', text: spotList(switcherNow().spot).length > 1 ? 'Tap the spots on the little screen to add or take away. It opens from whichever one the pointer rests in, and grows out of it.' : `${spotNote(spotList(switcherNow().spot)[0], mac)} Tap more spots to open it from several.` }),
            h('div', { class: 'seg soft', role: 'group', 'aria-label': 'Which spots' },
              h('button', { type: 'button', 'aria-pressed': String(spotList(switcherNow().spot).length === 1), text: 'One spot', onclick: () => setSwitcher({ spot: spotList(switcherNow().spot)[0] || 'top-left' }) }),
              h('button', { type: 'button', 'aria-pressed': String(CORNERS.every((c) => spotList(switcherNow().spot).includes(c)) && spotList(switcherNow().spot).length === 4), text: 'Every corner', onclick: () => setSwitcher({ spot: CORNERS.join(',') }) })),
            h('div', { class: 'seg soft', role: 'group', 'aria-label': 'How long the pointer rests first' },
              ...[[0, 'Instant'], [150, 'Quick'], [300, 'Calm'], [600, 'Slow']].map(([v, l]) => h('button', { type: 'button', 'aria-pressed': String((switcherNow().delayMs ?? 150) === v), text: l,
                title: v ? `Opens after the pointer rests for ${v / 1000} s` : 'Opens as soon as the pointer gets there', onclick: () => setSwitcher({ delayMs: v }) }))))),
        h('div', { class: 'row-between', style: { paddingTop: '10px' } },
          h('button', { class: 'btn small', type: 'button', html: `${icon('paw')}<span>Try it</span>`, onclick: () => invoke('switch_try').catch((e) => toast(String(e), { kind: 'warn' })) }),
          h('span', { class: 'hint', text: 'Want it on a key? Make a shortcut that opens “App switcher”.' })),
        settingRow('A bit of cat at the spot', switcherNow().peek === 'tail'
          ? `The curve of ${cat()}’s back peeks in from the screen’s edge right where the switcher opens, with its tail curling out. Hover it and the tail swishes, and the switcher slides out.`
          : `${cat()}’s paw presses in from the screen’s edge right where the switcher opens: the palm, with its toe beans in your accent colour. Hover it and the paw presses in, and the switcher slides out.`,
          h('div', { class: 'amb-ctl' },
            h('div', { class: 'seg soft', role: 'group', 'aria-label': 'Which bit of cat' }, ...[['paw', 'Paw'], ['tail', 'Tail']].map(([v, l]) =>
              h('button', { type: 'button', 'aria-pressed': String((switcherNow().peek || 'paw') === v), text: l, onclick: () => setSwitcher({ peek: v }) }))),
            switchEl(switcherNow().bow !== false, 'A bit of cat at the spot', () => setSwitcher({ bow: switcherNow().bow === false }))))),
      h('section', { style: { gap: '0' } }, h('h2', { text: 'Paws', style: { marginBottom: '4px' } }),
        settingRow('Paw prints where I click', `A little paw print in ${cat()}’s colours appears beside the pointer when you click, steps along when you drag, and fades at once. Clicks go straight through it, and it stays out of games and films.`,
          switchEl(!!s.paws?.on, 'Paw prints where I click', () => setPaws({ on: !s.paws?.on }).then(() => { if (!s.paws?.on) invoke('paws_try').catch(() => {}); }))),
        mac ? null : settingRow('Cat-paw pointer', `Your pointer becomes an arrow in ${cat()}’s fur with a paw print. Your own pointer comes back the moment you turn it off or quit Cat Key.`,
          switchEl(!!s.paws?.cursor && !(s.paws?.style >= 4), 'Cat-paw pointer', () => setPaws({ cursor: !(s.paws?.cursor && !(s.paws?.style >= 4)), style: 0 }))),
        h('div', { class: 'row-between', style: { paddingTop: '10px' } },
          h('button', { class: 'btn small', type: 'button', html: `${icon('paw')}<span>Try the paws</span>`, onclick: () => invoke('paws_try').catch((e) => toast(String(e), { kind: 'warn' })) }),
          h('span', { class: 'hint', text: 'A print appears next to your pointer.' }))),
      h('section', { style: { gap: '0' } }, h('h2', { text: 'Copies, timer and computer', style: { marginBottom: '4px' } }),
        settingRow('Keep what I copy', 'The island lists what you copy, so you can copy it again. It stays on this computer, and what password managers copy is never kept.',
          switchEl(s.dock?.clipboard !== false, 'Keep what I copy', () => setDock(!!s.dock?.on, { clipboard: s.dock?.clipboard === false, quiet: true }))),
        settingRow('Remember it after a restart', 'Off: the list is forgotten when Cat Key closes. On: it’s saved in your data folder (clips.json).',
          switchEl(!!s.dock?.keepClips, 'Remember copies after a restart', () => setDock(!!s.dock?.on, { keepClips: !s.dock?.keepClips, quiet: true }))),
        settingRow('How hard my computer works', `Processor, memory, graphics and heat, read every 2 seconds with the system’s own counters, on the island’s computer card. ${cat()}’s eyes get serious when it works hard.`,
          switchEl(s.dock?.vitals !== false, 'Show how hard my computer works', () => setDock(!!s.dock?.on, { vitals: s.dock?.vitals === false, quiet: true }))),
        settingRow('When a focus timer ends', end.mode === 'spin' ? `${cat()} spins in the middle of your screen, singing its own little song, then stretches.`
          : end.mode === 'shuffle' ? 'A different ending each time: the cat walk or the spinning cat.' : `${cat()} walks along the bottom of your screen with a message.`,
          h('div', { class: 'seg soft', role: 'group', 'aria-label': 'Ending' }, ...[['walk', 'Cat walk'], ['spin', 'Spinning cat'], ['shuffle', 'Shuffle']].map(([v, l]) =>
            h('button', { type: 'button', 'aria-pressed': String(end.mode === v), text: l, onclick: () => setDock(!!s.dock?.on, { end: { ...end, mode: v }, quiet: true }) })))),
        settingRow('Moving cats', 'Off: the cat just shows up with its message, nothing moves.',
          switchEl(end.motion !== false, 'Moving cats', () => setDock(!!s.dock?.on, { end: { ...end, motion: end.motion === false }, quiet: true }))),
        settingRow('Its sound', 'The ending’s own sound. Cat Key’s sounds (and their “Tools” part) need to be on too.',
          switchEl(end.sound !== false, 'Ending sound', () => setDock(!!s.dock?.on, { end: { ...end, sound: end.sound === false }, quiet: true }))),
        h('div', { class: 'row-between', style: { paddingTop: '10px' } },
          h('button', { class: 'btn small', type: 'button', html: `${icon('paw')}<span>Try the ending</span>`, onclick: () => invoke('walk_test', { kind: end.mode === 'shuffle' ? null : end.mode }).catch((e) => toast(String(e), { kind: 'warn' })) }),
          h('span', { class: 'hint', text: 'Clicks go straight through it.' }))),
      h('section', {}, h('h2', { text: 'Nap zones' }),
        h('p', { class: 'hint', style: { margin: '0', fontSize: '13px' }, text: `${cat()} naps while these apps are in front, so every key works as normal there.` }), nap),
      h('section', {}, h('h2', { text: 'Your shortcuts' }),
        h('div', { class: 'grid2' },
          mac ? null : h('button', { class: 'btn', type: 'button', html: `${icon('down')}<span>Import from PowerToys</span>`, onclick: importPowerToys }),
          h('button', { class: 'btn', type: 'button', html: `${icon('folder')}<span>Import…</span>`, title: 'A Cat Key setup, a pack, an AI answer or a PowerToys file', onclick: importFile }),
          h('button', { class: 'btn', type: 'button', html: `${icon('up')}<span>Export my setup…</span>`, title: 'Everything: shortcuts, templates, saved packs and settings. Works on a Mac too.', onclick: exportProfile }),
          h('button', { class: 'btn', type: 'button', html: `${icon('refresh')}<span>Restore defaults</span>`, onclick: async () => {
            const n = S.templates.find((t) => t.id === STARTER)?.rules.length || 12;
            if (!(await confirmBox('Restore the starter shortcuts?', `This replaces your shortcut list with the starter set (${n} Alt shortcuts). Settings and templates stay as they are.`, 'Restore', true))) return;
            S.config = await invoke('restore_defaults');
            renderAll();
            toast('Starter shortcuts are back.');
          } })),
        h('p', { class: 'hint', style: { margin: '2px 0 0' } }, 'Moving to another PC or a Mac? “Export my setup” makes one file with your shortcuts, templates, packs and settings.')),
      dataSection()),
    h('div', { class: 'drawer-foot' },
      h('span', {}, `Cat Key ${S.status.version || ''} · `, h('button', { class: 'link', type: 'button', text: 'About', onclick: openAbout })),
      h('button', { class: 'btn small', type: 'button', text: 'Quit Cat Key', onclick: async () => {
        if (await confirmBox('Quit Cat Key?', 'Your shortcuts stop working until Cat Key starts again.', 'Quit', true)) invoke('quit_app');
      } })));
  // Every page keeps its own sections; search keeps whatever matches, from every page.
  const PAGES = {
    general: ['Quick settings', 'How it behaves', 'Nap zones', 'Updates'],
    appearance: ['Preview', 'Your cat', 'Background', 'Accent colour', 'Motion'],
    island: ['Cat Island', 'Copies, timer and computer'],
    catspot: ['Cat Spot', 'Cat Spot’s tools', 'Your own keys'],
    switcher: ['Alt+Tab', 'App switcher'],
    pointer: ['Pointer', 'Paws'],
    appdock: ['Cat Taskbar', 'Cat Dock', 'taskbar'],
    widgets: ['Widgets'],
    drift: ['Drift'],
    wallpaper: ['Live wallpaper'],
    ambience: ['Ambience'],
    sounds: ['Sounds'],
    data: ['Your shortcuts', 'Your data and backups'],
    checkup: ['Checkup', 'Try a shortcut'],
  };
  const body = $('.drawer-body', d);
  body.append(updatesBlock('h2'), ...lookSections(), pointerSection(), islandSection(), ...catSpotSections(), appDockSection(), driftSection(), widgetsSection(), wallpaperSection(), ambienceSection());
  const pageOf = (title) => Object.keys(PAGES).find((k) => PAGES[k].includes(title));
  const q = FIND.trim().toLowerCase();
  // Each section in its page's order, so the pages read top to bottom the same way every time.
  const sections = [...body.children].sort((x, y) => {
    const tx = $('h2', x)?.textContent || '', ty = $('h2', y)?.textContent || '';
    const px = page === 'search' ? Object.keys(PAGES).indexOf(pageOf(tx)) : 0, py = page === 'search' ? Object.keys(PAGES).indexOf(pageOf(ty)) : 0;
    return px - py || ((PAGES[pageOf(tx)] || []).indexOf(tx) - (PAGES[pageOf(ty)] || []).indexOf(ty));
  });
  body.textContent = '';
  let found = 0;
  for (const sec of sections) {
    const title = $('h2', sec)?.textContent || '';
    const home = pageOf(title);
    if (page !== 'search') { if (home === page) body.append(sec); continue; }
    if (!home || title === 'Preview') continue;
    const hit = (el) => el.textContent.toLowerCase().includes(q);
    if (!hit($('h2', sec))) {
      const rows = [...sec.querySelectorAll('.setting')];
      const keep = rows.filter(hit);
      if (!keep.length) continue;
      for (const r of rows) if (!keep.includes(r)) r.remove();
      for (const el of [...sec.children]) if (el.tagName !== 'H2' && !el.matches('.setting') && !el.querySelector('.setting')) el.remove();
      found += keep.length;
    } else found += 1;
    const nav = SETTINGS_NAV.find(([id]) => id === home);
    $('h2', sec).append(h('button', { class: 'in-page', type: 'button', text: nav[1], title: `Open ${nav[1]}`, onclick: () => { FIND = ''; setView(home); } }));
    body.append(sec);
  }
  const nav = SETTINGS_NAV.find(([id]) => id === page);
  $('#st-title', d).textContent = page === 'search' ? `“${FIND.trim()}”` : nav?.[1] || 'Settings';
  if (BETA.has(page)) $('#st-title', d).append(h('span', { class: 'beta big', text: 'Beta', title: 'Still being finished: it may not always work yet' }));
  $('.drawer-head .tbtn', d)?.remove();
  $('.drawer-head', d).prepend(h('div', { class: 'eyebrow', text: page === 'search' ? 'Search' : TOOLS.includes(page) ? 'Tools' : 'Settings' }));
  $('.drawer-head', d).append(h('p', { class: 'hint', text: page === 'search'
    ? (found ? `${found} match${found === 1 ? '' : 'es'}. Change them right here, or open their page.` : 'Nothing matches. Try another word, like “sound”, “paw” or “startup”.')
    : nav?.[3] || '' }));
  if (page !== 'general') $('.drawer-foot', d)?.remove();
}

// ---- The Cat Island
const islandNow = () => ({ on: true, style: 'notch', slim: true, music: true, hideFullscreen: true, ears: true, opensOn: 'last', volume: true, notices: true, ...(S.config.settings.island || {}) });
const setIsland = (p) => commitSettings({ island: { ...islandNow(), ...p } });
const driftNow = () => ({ on: true, dots: true, opacity: 94, size: 'm', button: 'always', open: 'there', ...(S.config.settings.drift || {}) });
const setDrift = (p) => commitSettings({ drift: { ...driftNow(), ...p } });
function driftSection() {
  const d = driftNow();
  const mac = PLAT() === 'mac';
  const seg = (label, cur, opts, fn) => h('div', { class: 'seg soft', role: 'group', 'aria-label': label },
    ...opts.map(([v, l]) => h('button', { type: 'button', 'aria-pressed': String(cur === v), text: l, onclick: () => fn(v) })));
  const keysRow = settingRow('A shortcut too (optional)', 'Not needed: the button on each window does the same. Keys for it, if you like them.',
    h('button', { class: 'btn small', type: 'button', html: `${icon('keyboard')}<span>Give it keys</span>`, onclick: () => invoke('tool_keys_set', { tool: 'drift', name: 'Drift the window in front' }).catch(() => {}) }));
  invoke('tool_keys', { tool: 'drift' }).then((k) => { const t = keysRow.querySelector('.t2'); if (t && k?.length) t.textContent = `${k.map((x) => K.plain(x)).join(' or ')} turns the window in front into a bubble too.`; }).catch(() => {});
  const op = h('input', { type: 'range', class: 'range', min: '30', max: '100', step: '2', value: String(d.opacity), 'aria-label': 'How solid the bubbles are',
    onchange: (e) => setDrift({ opacity: Number(e.target.value) }) });
  // How to use it: a little window with its Drift button, then the bubble it becomes.
  const demo = h('div', { class: 'drift-demo', 'aria-hidden': 'true' },
    h('div', { class: 'dd-win' },
      h('div', { class: 'dd-bar' }, h('span', { class: 'dd-title' }), h('span', { class: 'dd-btn' }, h('i'), 'Drift'), h('span', { class: 'dd-caps' }, h('b'), h('b'), h('b'))),
      h('div', { class: 'dd-body' }, h('span'), h('span'), h('span'))),
    h('span', { class: 'dd-arrow', html: icon('chev') }),
    h('div', { class: 'dd-bub' }, h('span', { class: 'dd-ic', html: icon('folder') })));
  const step = (n, t, d2) => h('li', {}, h('b', { class: 'dd-n', text: String(n) }), h('div', {}, h('b', { text: t }), h('span', { text: d2 })));
  const how = h('div', { class: 'drift-how' }, demo,
    h('ol', { class: 'dd-steps' },
      step(1, 'Find the Drift button', mac ? 'A small Drift button with a bubble sits at the top of the window you’re in (faded until you point at it).' : 'A small Drift button with a bubble sits on the top bar of the window you’re in, just left of its – ▢ ✕ buttons (faded until you point at it).'),
      step(2, 'Click Drift', mac ? 'The app flies into a bubble floating on your screen. Drag it anywhere, or throw it: it swims.' : 'The window flies into a bubble floating over everything (its taskbar button stays). Drag it anywhere, or throw it: it swims.'),
      step(3, 'Click the bubble', mac ? 'The app flies back out: where it was, or next to the bubble (your pick below; right-click a bubble for the other). Open it from the Dock or Cmd+Tab instead and the bubble goes by itself.' : 'The window flies back out: where it was, or next to the bubble (your pick below; right-click a bubble for the other). Open it from the taskbar or Alt+Tab instead and the bubble goes by itself.')));
  return h('section', { style: { gap: '0' } }, h('h2', { text: 'Drift', style: { marginBottom: '4px' } }),
    how,
    settingRow('Drift', 'On: windows can become bubbles. Off: no button, and every bubble comes back.',
      switchEl(d.on, 'Drift', () => setDrift({ on: !d.on }))),
    settingRow('The Drift button on windows', mac ? 'The little button at the top of the window you’re in. Off: only a shortcut drifts a window.' : 'The little button on the top bar of the window you’re in, just left of its buttons. Never over full-screen apps. Off: only a shortcut drifts a window.',
      switchEl(d.dots !== false, 'The Drift button on windows', () => setDrift({ dots: d.dots === false }))),
    d.dots !== false ? settingRow('When the button shows', 'Always: faded on the window you’re in, and lit when you point at its top. When I point: only while the pointer is on the window’s top bar.',
      seg('When the button shows', d.button === 'hover' ? 'hover' : 'always', [['always', 'Always'], ['hover', 'When I point']], (v) => setDrift({ button: v }))) : null,
    settingRow('Clicking a bubble', 'Where the window comes back: where it was, at its own size, or next to the bubble, on the side with the most room. (Right-click a bubble for the other one.)',
      seg('Clicking a bubble', d.open === 'beside' ? 'beside' : 'there', [['there', 'Where it was'], ['beside', 'Next to the bubble']], (v) => setDrift({ open: v }))),
    settingRow('Bubble size', 'They take your cat’s colour, on black glass.',
      seg('Bubble size', d.size, [['s', 'Small'], ['m', 'Medium'], ['l', 'Large']], (v) => setDrift({ size: v }))),
    settingRow('How solid', 'From see-through to solid. A bubble is solid while you point at it.', op),
    settingRow('Bring them all back', 'Every bubble turns back into its window. (They also come back when Cat Key quits, and if it ever stops by surprise, the next start brings them back.)',
      h('button', { class: 'btn small', type: 'button', text: 'Bring all back', onclick: () => invoke('drift_all_back').catch(() => {}) })),
    keysRow);
}
// ------------------------------------------------------------------ Cat Spot
// Its own page: the key that opens it, which of its tools and cards show, and the keys you
// gave things (kept in the settings file, so they last through updates and new installs).
const SPOT_TOOLS = () => [
  ['ocr', 'Copy text', 'Text off the screen (OCR)'], ['shot', 'Screenshot', 'The whole screen'], ['shot-area', 'Area shot', 'Drag around a part'],
  ['record', 'Record', 'The whole screen'], ['record-area', 'Record area', 'Just a part'], ['draw', 'Draw', 'On the screen'],
  ['desktop', 'Desktop', 'Show the desktop'], ['files', PLAT() === 'mac' ? 'Finder' : 'File Explorer', 'Your files and folders'],
  PLAT() === 'mac' ? null : ['music', 'What’s playing', 'The song, with play, pause and skip'], ['timer', 'Focus timer', '5, 15, 25 or 50 minutes, pause and stop'],
].filter(Boolean);
const spotNow = () => S.config.settings.catSpot || { keys: {}, hidden: [] };
const setSpot = (patch) => commitSettings({ catSpot: { ...spotNow(), ...patch } });
function catSpotSections() {
  const mac = PLAT() === 'mac';
  const sp = spotNow();
  const hidden = new Set(sp.hidden || []);
  const keys = Object.entries(sp.keys || {}).sort((a, b) => String(a[1].key).localeCompare(String(b[1].key)));
  const toolName = (id) => SPOT_TOOLS().find(([t]) => t === id)?.[1] || { finder: 'Cat Finder', toggle: 'Play or pause', next: 'Next song', prev: 'Previous song' }[id] || id;
  return [
    h('section', { style: { gap: '0' } }, h('h2', { text: 'Cat Spot', style: { marginBottom: '4px' } }),
      h('p', { class: 'hint', style: { margin: '0 0 8px' }, text: mac
        ? 'Press ⌘ Space and Cat Spot opens in the middle of the screen: your apps with their keys, the island’s tools on top, and a search for apps, folders, files, settings and the web. Give anything a key of its own from the little key in its corner (it’s pinned to the Cat Dock too).'
        : LINUX() ? 'Press the Super key and Cat Spot opens in the middle of the screen: your apps with their keys, the island’s tools on top, and a search for apps, folders, files, settings and the web. Give anything a key of its own from the little key in its corner.'
        : 'Press the Windows key and Cat Spot opens in the middle of the screen: your apps with their keys, the island’s tools on top, and a search for apps, folders, files, settings and the web. Give anything a key of its own from the little key in its corner (it’s pinned to the Cat Taskbar too).' }),
      summonRow(mac)),
    h('section', { style: { gap: '0' } }, h('h2', { text: 'Cat Spot’s tools', style: { marginBottom: '4px' } }),
      h('p', { class: 'hint', style: { margin: '0 0 8px' }, text: 'What shows at the top of Cat Spot. Hidden ones can still be found by searching, and keep their keys.' }),
      ...SPOT_TOOLS().map(([id, label, sub]) => settingRow(label, sub, switchEl(!hidden.has(id), label, () => {
        const next = new Set(hidden);
        if (next.has(id)) next.delete(id); else next.add(id);
        setSpot({ hidden: [...next] });
      })))),
    h('section', { style: { gap: '0' } }, h('h2', { text: 'Your own keys', style: { marginBottom: '4px' } }),
      h('p', { class: 'hint', style: { margin: '0 0 8px' }, text: 'Keys you set yourself (they show filled in your cat’s colour in Cat Spot). The others are automatic: the pinned apps get 1, 2, 3… in the taskbar’s order, then the other open ones; a key you set never moves.' }),
      keys.length
        ? h('div', { class: 'spot-keys' }, ...keys.map(([k, o]) => h('div', { class: 'spot-key' },
          h('kbd', { class: 'spot-kbd', text: o.key }),
          h('span', { class: 'spot-what' }, h('b', { text: o.act ? toolName(o.act) : (o.name || o.path.split(/[\\/]/).pop() || k) }), h('small', { text: o.act ? 'Cat Spot tool' : /^shell:appsfolder\\/i.test(o.path) ? 'App from the Microsoft Store (its key lasts through its updates)' : o.path })),
          // Only this key goes: the settings window never saves its copy of your keys over Cat Spot's.
          h('button', { class: 'btn small', type: 'button', text: 'Remove', onclick: () => invoke('spot_set_key', { id: k, entry: null }).then((keys) => { S.config.settings.catSpot = { ...spotNow(), keys: keys || {} }; renderSettings(); }).catch((e) => toast(String(e), { kind: 'err' })) }))))
        : h('p', { class: 'hint', text: 'None yet. In Cat Spot, click the little key in the corner of an app, a tool or a search result and press a letter or a number.' })),
  ];
}

function islandSection() {
  const is = islandNow();
  const mac = PLAT() === 'mac';
  const seg = (label, cur, opts, fn) => h('div', { class: 'seg soft', role: 'group', 'aria-label': label },
    ...opts.map(([v, l]) => h('button', { type: 'button', 'aria-pressed': String(cur === v), text: l, onclick: () => fn(v) })));
  return h('section', { style: { gap: '0' } }, h('h2', { text: 'Cat Island', style: { marginBottom: '4px' } }),
    settingRow('Show the Cat Island', 'A little black notch at the top of the screen. Resting, it shows the song that’s playing, the ambience, a running timer, or what you just copied. Rest the pointer on it and it opens: CatGPT, music, ambience, the shelf, your copies, the focus timer and your computer. Clicks anywhere around it go straight through, and it only takes the keyboard while you type in one of its boxes.',
      switchEl(is.on, 'Show the Cat Island', () => setIsland({ on: !is.on }))),
    settingRow('Shape', 'Notch hangs from the top edge of the screen, with the ears and a tail dangling below it. Island floats just under the edge, ears up.',
      seg('Shape', is.style, [['notch', 'Notch'], ['island', 'Island']], (v) => setIsland({ style: v }))),
    mac ? settingRow('Eyes and clock beside the notch', is.beside ? 'On: resting, the island reaches a little past each side of the notch to show the cat’s eyes and the time (only where the menu bar has room).' : 'Off: resting, the island is exactly as wide as the notch, so it never covers anything in the menu bar.',
      switchEl(!!is.beside, 'Eyes and clock beside the notch', () => setIsland({ beside: !is.beside }))) : null,
    settingRow('Slim over full windows', 'When the window in front is maximized, the island shrinks to a thin strip so it never covers tabs or a title bar. Point at the strip and it opens.',
      switchEl(is.slim !== false, 'Slim over full windows', () => setIsland({ slim: is.slim === false }))),
    settingRow('Cat ears, paws and tail', `Big ears that flick now and then, ${cat()}’s front paws draped over the edge (they make biscuits while it purrs), and a tail that swishes.`,
      switchEl(is.ears !== false, 'Cat ears, paws and tail', () => setIsland({ ears: is.ears === false }))),
    settingRow('What’s playing', mac ? 'Music shows on Windows for now.' : 'The song from Spotify, a browser or any music app, with play, skip and scrub, read from Windows’ own media controls.',
      switchEl(is.music !== false, 'What’s playing', () => setIsland({ music: is.music === false }))),
    settingRow('Notifications on the island', mac ? 'What your apps tell you, in a list on the island, and new ones pop up on it. macOS shows them to Cat Key once it has Full Disk Access.' : 'What your apps tell you, in a list on the island, and new ones pop up on it. To have them only here, turn on Do not disturb in Windows: they still reach the island.',
      switchEl(is.notices !== false, 'Notifications on the island', () => setIsland({ notices: is.notices === false }))),
    mac ? null : settingRow('Volume on the island', 'The volume keys show the volume on the island, in your cat’s colour, instead of Windows’ own box. While the island is hidden (a game or a film), Windows shows its box as usual.',
      switchEl(is.volume !== false, 'Volume on the island', () => setIsland({ volume: is.volume === false }))),
    settingRow('Step aside for games and films', 'Hides while something fills the whole screen.',
      switchEl(is.hideFullscreen !== false, 'Step aside for games and films', () => setIsland({ hideFullscreen: is.hideFullscreen === false }))),
    settingRow('When it opens', 'The card it opens on: the one you left it on, or always the music.',
      seg('When it opens', is.opensOn, [['last', 'Last card'], ['music', 'Music']], (v) => setIsland({ opensOn: v }))),
    h('p', { class: 'hint', style: { margin: '12px 0 0' }, text: 'Open it, or one of its cards, with a shortcut too: make a shortcut that opens “Cat Island” (Shortcut Manager → New shortcut → Open app → Cat Key tools).' }));
}

// ---- The Cat Dock: your apps in a bar along an edge of the screen (Windows)
const appDockNow = () => ({ on: true, edge: 'bottom', pinned: [], magnify: true, wave: 'swell', attach: 'notch', size: 100, hide: 'maximized', running: true, tiles: true, replace: true, autohide: false, winKey: true, tray: true, winNumbers: true, finder: true, desktop: true, windowsPins: false, ...(S.config.settings.appDock || {}) });
const setAppDock = (p) => commitSettings({ appDock: { ...appDockNow(), ...p } });
function appDockSection() {
  const d = appDockNow();
  const mac = PLAT() === 'mac';
  const seg = (label, cur, opts, fn) => h('div', { class: 'seg soft', role: 'group', 'aria-label': label },
    ...opts.map(([v, l]) => h('button', { type: 'button', 'aria-pressed': String(cur === v), text: l, onclick: () => fn(v) })));
  const pins = h('div', { class: 'applist' });
  for (const p of d.pinned || []) {
    pins.append(h('span', { class: 'appchip' }, appIcon(p.path), p.name || appName(p.path),
      h('button', { class: 'x', type: 'button', 'aria-label': `Take ${p.name} off the dock`, html: icon('x'), onclick: () => setAppDock({ pinned: d.pinned.filter((x) => x.path !== p.path) }) })));
  }
  pins.append(h('button', { class: 'btn dashed', type: 'button', html: `${icon('plus')}<span>Add app</span>`,
    onclick: (e) => appPicker(e.currentTarget, { title: mac ? 'Keep which app on the Cat Dock?' : 'Keep which app on the Cat Taskbar?', exclude: [],
      onPick: (a) => { if (!a.path) { toast('Pick an app from the list (Cat Key needs to know where it lives).', { kind: 'warn' }); return; } setAppDock({ pinned: [...(d.pinned || []).filter((x) => x.path.toLowerCase() !== a.path.toLowerCase()), { path: a.path, name: a.name || appName(a.exe) }] }); } }) }));
  const rep = d.replace !== false;
  if (mac) {
    const tuck = d.autohide ? 'always' : d.hide;
    return h('section', { style: { gap: '0' } }, h('h2', { text: 'Cat Dock', style: { marginBottom: '4px' } }),
      settingRow('Show the Cat Dock', 'A black dock with a cat’s ears and tail: the cat’s nose opens Cat Start, then Cat Finder and CatGPT, your apps, the song and timer, and the litter box at the end (the Bin: drop files on it to throw them away). Click an app to open it or bring it forward; click the one you’re in and it hides. Drop files on an app to open them with it. Right-click for more; drag your apps to put them in order.',
        switchEl(d.on, 'Show the Cat Dock', () => setAppDock({ on: !d.on }))),
      settingRow('In the Dock’s place', rep ? 'Apple’s Dock hides itself while the Cat Dock is on (its own “Automatically hide and show the Dock”, with a long wait so it never pops up). Turn this off, or quit Cat Key, and Apple’s Dock comes straight back as it was.' : 'Off: Apple’s Dock stays, and the Cat Dock sits just above it.',
        switchEl(rep, 'In the Dock’s place', () => setAppDock({ replace: !rep }))),
      settingRow('Tuck it away', tuck === 'always' ? 'Hidden until you point at the edge of the screen.' : tuck === 'never' ? 'Always there, and windows keep clear of it: maximized, filled or tiled windows stop at the top of the bar, like on Windows.' : 'A Mac keeps no room for a dock, so when the app you’re in has a window over it, it slides away. Point at the edge of the screen and it comes back.',
        seg('Tuck it away', tuck, [['maximized', 'When covered'], ['always', 'Always'], ['never', 'Never']], (v) => setAppDock({ hide: v, autohide: false }))),
      catStartKeysRow(),
      settingRow('Cat Finder button', 'A folder with cat’s ears next to the cat’s nose opens Cat Finder (right-click it for Finder and Downloads).',
        switchEl(d.finder !== false, 'Cat Finder button', () => setAppDock({ finder: d.finder === false }))),
      settingRow('The tail shows the desktop', 'Click the cat’s tail at the end and every app hides; click it again and they come back.',
        switchEl(d.desktop !== false, 'The tail shows the desktop', () => setAppDock({ desktop: d.desktop === false }))),
      settingRow('Where', 'Along the bottom of the screen, or upright against the left or right edge.',
        seg('Where', d.edge, [['bottom', 'Bottom'], ['left', 'Left'], ['right', 'Right']], (v) => setAppDock({ edge: v }))),
      settingRow('The wave', 'Icons rise as the pointer slides along the dock, the one under it most.',
        switchEl(d.magnify !== false, 'The wave', () => setAppDock({ magnify: d.magnify === false }))),
      settingRow('Shape', 'Notch: it sits on the screen\u2019s edge, its corners curving into it. Island: it floats just off the edge, rounded all round.',
        seg('Shape', d.attach || 'notch', [['notch', 'Notch'], ['island', 'Island']], (v) => setAppDock({ attach: v }))),
    settingRow('Size', `How big it is: ${d.size || 100}%. Its icons, its height and the room kept for it all follow.`,
      h('div', { class: 'size-row' },
        h('input', { type: 'range', class: 'range', min: '70', max: '160', step: '5', value: String(d.size || 100), 'aria-label': 'Size of the bar',
          oninput: (e) => { const t = e.target.closest('.setting')?.querySelector('.t2'); if (t) t.textContent = `How big it is: ${e.target.value}%. Its icons, its height and the room kept for it all follow.`; },
          onchange: (e) => setAppDock({ size: Number(e.target.value) }) }),
        (d.size || 100) !== 100 ? h('button', { class: 'link', type: 'button', text: 'Usual size', onclick: () => setAppDock({ size: 100 }) }) : null)),
      d.magnify === false ? null : settingRow('How the wave moves', 'Swell: the bar itself swells up around the icon under the pointer, its edge rising like a wave. Lift: the icons rise up out of the bar.',
        seg('How the wave moves', d.wave || 'swell', [['swell', 'Swell'], ['lift', 'Lift']], (v) => setAppDock({ wave: v }))),
      settingRow('Open apps too', 'Apps you have open show up after your own, with a paw print under them. Off: only your apps.',
        switchEl(d.running !== false, 'Open apps too', () => setAppDock({ running: d.running === false }))),
      settingRow('Song and timer', 'What’s playing (with play and pause) and a running focus timer, as little tiles after your apps.',
        switchEl(d.tiles !== false, 'Song and timer', () => setAppDock({ tiles: d.tiles === false }))),
      h('div', { class: 'setting', style: { display: 'block' } }, h('div', { class: 't1', text: 'Your apps', style: { marginBottom: '8px' } }),
        h('p', { class: 'hint', style: { margin: '0 0 10px' }, text: 'Kept apps stay on the dock when they’re closed: click one to open it. Right-click any app on the dock to keep it there or take it off. Too many for the dock? It scrolls: two fingers on the trackpad, dragging, or resting near either end.' }),
        pins,
        h('button', { class: 'btn ghost', type: 'button', style: { marginTop: '10px' }, html: `${icon('down')}<span>Bring over the apps in Apple’s Dock</span>`,
          onclick: () => setAppDock({ windowsPins: false }).then(() => toast('Bringing over the apps in Apple’s Dock…')) })));
  }
  return h('section', { style: { gap: '0' } }, h('h2', { text: 'Cat Taskbar', style: { marginBottom: '4px' } }),
    settingRow('Show the Cat Taskbar', 'A black bar with a cat’s ears and tail: Start (a cat’s eye that blinks: click it for Cat Start), your apps, then the network, sound, battery and the clock. Click an app to open it or bring it to the front (clicked again, its next window, or it tucks away). Right-click for more; drag your apps to put them in order.',
      switchEl(d.on, 'Show the Cat Taskbar', () => setAppDock({ on: !d.on }))),
    settingRow('In the taskbar’s place', rep ? 'Windows’ taskbar stays out of sight while the Cat Taskbar is on, and windows maximize right up to the top of the bar, with its ears over them. Turn this off, or quit Cat Key, and the Windows taskbar comes straight back, just as it was.' : 'Off: the Cat Taskbar floats over the screen as a dock, and the Windows taskbar stays.',
      switchEl(rep, 'In the taskbar’s place', () => setAppDock({ replace: !rep }))),
    rep ? (() => {
      const tuck = d.autohide ? 'always' : d.hide === 'covered' ? 'covered' : 'never';
      return settingRow('Tuck it away', tuck === 'always' ? 'Hidden until you point at the edge of the screen, then gone again the moment the pointer leaves it. Windows get the whole screen.'
        : tuck === 'covered' ? 'While a maximized window is in front, it slides away and that window gets the whole screen. Point at the edge and it comes straight back; over the desktop and smaller windows it stays.'
          : 'Always there, with its own room: windows maximize right up to the top of the bar (it still steps aside for a game or a full-screen video).',
      seg('Tuck it away', tuck, [['covered', 'Over full windows'], ['always', 'Always'], ['never', 'Never']], (v) => setAppDock(v === 'always' ? { autohide: true } : { autohide: false, hide: v })));
    })() : null,
    rep ? settingRow('The Windows key opens Cat Start', summonIsWin() ? 'The Windows key brings up the paw switcher now (App Switcher → Bring it up with a key). Pick another key there and this one decides again. The cat’s eye on the Cat Taskbar always opens Cat Start.' : d.winKey !== false ? 'Press the Windows key on its own and Cat Start opens: your pinned apps, recent files, every app and search, under a cat’s eye. Shortcuts like Win + E still go to Windows.' : 'Off: the Windows key opens Windows’ own Start. The cat’s eye on the Cat Taskbar still opens Cat Start.',
      switchEl(d.winKey !== false, 'The Windows key opens Cat Start', () => setAppDock({ winKey: d.winKey === false }))) : null,
    rep ? settingRow('Windows key + a number', d.winNumbers !== false ? 'Win + 1 opens (or switches to) the first app on the Cat Taskbar, Win + 2 the second, and so on to Win + 0 for the tenth, like Windows’ own taskbar.' : 'Off: Win + a number goes to Windows.',
      switchEl(d.winNumbers !== false, 'Windows key + a number', () => setAppDock({ winNumbers: d.winNumbers === false }))) : null,
    rep ? settingRow('Tray icons', d.tray !== false ? 'The little icons apps keep in the tray (chat apps, cloud drives, game launchers…) sit on the Cat Taskbar: the ones Windows shows on its taskbar right there, the rest behind the ^. Click, right-click and double-click work as usual. Windows keeps its own copy of every one, so nothing is lost if you turn this off.' : 'Off: the ^ shows Windows’ own taskbar for a moment, for its tray icons.',
      switchEl(d.tray !== false, 'Tray icons', () => setAppDock({ tray: d.tray === false }))) : null,
    rep ? settingRow('Cat Finder button', 'A folder with cat’s ears next to Start opens Cat Finder (right-click it for File Explorer).',
      switchEl(d.finder !== false, 'Cat Finder button', () => setAppDock({ finder: d.finder === false }))) : null,
    rep ? settingRow('The tail shows the desktop', 'Click the cat’s tail at the right end and every window steps aside; click it again and they come back.',
      switchEl(d.desktop !== false, 'The tail shows the desktop', () => setAppDock({ desktop: d.desktop === false }))) : null,
    settingRow('Where', 'Along the bottom of the screen, or upright against the left or right edge.',
      seg('Where', d.edge, [['bottom', 'Bottom'], ['left', 'Left'], ['right', 'Right']], (v) => setAppDock({ edge: v }))),
    rep ? null : settingRow('Tuck it away', d.hide === 'always' ? 'Hidden until you point at the edge of the screen.' : d.hide === 'never' ? 'Always there.' : 'While a window is maximized or a game fills the screen, it slides out of the way. Point at the edge and it comes back.',
      seg('Tuck it away', d.hide, [['maximized', 'Over full windows'], ['always', 'Always'], ['never', 'Never']], (v) => setAppDock({ hide: v }))),
    settingRow('The wave', 'Icons rise as the pointer slides along the bar, the one under it most.',
      switchEl(d.magnify !== false, 'The wave', () => setAppDock({ magnify: d.magnify === false }))),
    settingRow('Shape', 'Notch: it sits on the screen\u2019s edge, its corners curving into it. Island: it floats just off the edge, rounded all round.',
      seg('Shape', d.attach || 'notch', [['notch', 'Notch'], ['island', 'Island']], (v) => setAppDock({ attach: v }))),
    settingRow('Size', `How big it is: ${d.size || 100}%. Its icons, its height and the room kept for it all follow.`,
      h('div', { class: 'size-row' },
        h('input', { type: 'range', class: 'range', min: '70', max: '160', step: '5', value: String(d.size || 100), 'aria-label': 'Size of the bar',
          oninput: (e) => { const t = e.target.closest('.setting')?.querySelector('.t2'); if (t) t.textContent = `How big it is: ${e.target.value}%. Its icons, its height and the room kept for it all follow.`; },
          onchange: (e) => setAppDock({ size: Number(e.target.value) }) }),
        (d.size || 100) !== 100 ? h('button', { class: 'link', type: 'button', text: 'Usual size', onclick: () => setAppDock({ size: 100 }) }) : null)),
    d.magnify === false ? null : settingRow('How the wave moves', 'Swell: the bar itself swells up around the icon under the pointer, its edge rising like a wave. Lift: the icons rise up out of the bar.',
      seg('How the wave moves', d.wave || 'swell', [['swell', 'Swell'], ['lift', 'Lift']], (v) => setAppDock({ wave: v }))),
    settingRow('Open apps too', 'Apps you have open show up after your own, with a paw print under them. Off: only your apps.',
      switchEl(d.running !== false, 'Open apps too', () => setAppDock({ running: d.running === false }))),
    settingRow('Song and timer', 'What’s playing (with play and pause) and a running focus timer, as little tiles after your apps.',
      switchEl(d.tiles !== false, 'Song and timer', () => setAppDock({ tiles: d.tiles === false }))),
    h('div', { class: 'setting', style: { display: 'block' } }, h('div', { class: 't1', text: 'Your apps', style: { marginBottom: '8px' } }),
      h('p', { class: 'hint', style: { margin: '0 0 10px' }, text: 'Pinned apps stay on the bar when they’re closed: click one to open it. Right-click any app on the bar to keep it there or take it off. Too many for the bar? It scrolls: the wheel, two fingers on a trackpad, dragging, or resting near either end.' }),
      pins,
      rep ? h('button', { class: 'btn ghost', type: 'button', style: { marginTop: '10px' }, html: `${icon('down')}<span>Bring over the apps pinned to Windows’ taskbar</span>`,
        onclick: () => setAppDock({ windowsPins: false }).then(() => toast('Bringing over your Windows taskbar’s apps…')) }) : null));
}

// ---- Desktop widgets (Windows)
const WIDGET_KINDS = [
  ['clock', 'Date and time', 'A cat clock whose eyes follow your pointer, or the date and time in big letters, in your colour.'],
  ['calendar', 'Calendar', 'This month, today marked with a paw, and the week number.'],
  ['computer', 'Your computer', 'Processor, graphics and memory, with a little line of the last two minutes.'],
  ['timer', 'Focus timer', 'Start a focus timer right from the desktop (the same one the island has).'],
  ['todo', 'To do', 'Your to-do list: add, tick off, clear. It’s kept in your data folder (todo.json).'],
];
const widgetsNow = () => ({ on: true, clock: 'tail', color: 'accent', items: [], locked: false, ...(S.config.settings.widgets || {}) });
const CLOCK_NOTES = {
  cat: 'A black cat’s head: its eyes follow your pointer and blink, the pupils open wide at night, and the time is written in strokes like a cat’s tail, with two toe beans keeping the seconds.',
  big: 'The day number in huge letters, with the weekday, month and time beside it.',
  clock: 'The time, very large, with the date under it.',
  minimal: 'The time and date, quiet.',
  eye: 'Small: the time and date beside a little see-through cat’s eye that watches your pointer and blinks now and then.',
  tail: 'The time in big letters with a cat’s tail curling off the last number (it swishes now and then), and the date centred under it.',
  line: 'Small: the time and date on one line, with a paw between them.',
};
const setWidgets = (p) => commitSettings({ widgets: { ...widgetsNow(), ...p } });
function widgetsSection() {
  const w = widgetsNow();
  const mac = PLAT() === 'mac';
  void mac;
  const item = (k) => w.items.find((i) => i.kind === k);
  const seg = (label, cur, opts, fn) => h('div', { class: 'seg soft', role: 'group', 'aria-label': label },
    ...opts.map(([v, l]) => h('button', { type: 'button', 'aria-pressed': String(cur === v), text: l, onclick: () => fn(v) })));
  const COLORS = [['accent', accentNow(), 'Your cat’s colour'], ['white', '#F5F5F6', 'White'], ['#FFD166', '#FFD166', 'Gold'], ['#5EE3B0', '#5EE3B0', 'Mint'], ['#6EC3FF', '#6EC3FF', 'Sky'], ['#B79CFF', '#B79CFF', 'Lilac']];
  return h('section', { style: { gap: '0' } }, h('h2', { text: 'Widgets', style: { marginBottom: '4px' } }),
    settingRow('Widgets on the desktop', 'They sit on your desktop, under every window, and come forward when you look at the desktop. Drag any of them where you like.',
      switchEl(w.on, 'Widgets on the desktop', () => setWidgets({ on: !w.on }))),
    ...WIDGET_KINDS.map(([k, title, desc]) => settingRow(title, desc,
      switchEl(!!item(k)?.on, title, () => setWidgets({ items: w.items.map((i) => (i.kind === k ? { ...i, on: !i.on } : i)) })))),
    settingRow('Date and time style', CLOCK_NOTES[w.clock] || CLOCK_NOTES.tail,
      h('div', { style: { display: 'flex', flexDirection: 'column', gap: '6px', alignItems: 'flex-end' } },
        seg('Big clocks', w.clock, [['tail', 'Tail'], ['cat', 'Cat clock'], ['big', 'Big date'], ['clock', 'Big time'], ['minimal', 'Minimal']], (v) => setWidgets({ clock: v })),
        seg('Small clocks', w.clock, [['eye', 'Little eye'], ['line', 'One line']], (v) => setWidgets({ clock: v })))),
    settingRow('Lock the widgets', w.locked ? 'Locked: the mouse can’t move them. Their buttons (the timer, the to-do list) still work. Turn this off to move them again.' : 'Off: drag any widget where you like.',
      switchEl(!!w.locked, 'Lock the widgets', () => setWidgets({ locked: !w.locked }))),
    settingRow('Colour', 'For the date and time, today on the calendar and the timer.',
      h('div', { class: 'acc-row', role: 'radiogroup', 'aria-label': 'Widget colour' }, ...COLORS.map(([v, c, t]) =>
        h('button', { class: 'acc-sw', type: 'button', role: 'radio', 'aria-checked': String(w.color === v), title: t, style: { '--c': c }, onclick: () => setWidgets({ color: v }) })))));
}

// ---- Live wallpaper (Windows): our paintings (one follows your cat), or your own videos and pictures
// Our paintings, for the wallpaper (assets/art). The meme cats each have their own.
// Each cat's own painting, in the order the cats line up (Mochi, the warriors, the meme cats,
// the house cats), then the four big ones with the whole crew at the end.
const WALL_CAT_SUB = {
  sonbol: 'In his helmet, under an orange moon.',
  khalid: 'In his wrap, over a misty valley.',
  khidir: 'With his shield, at a glowing gate.',
  yaqub: 'In the desert, under a full moon.',
  ismail: 'In his red cape, among the blossoms.',
  usman: 'Reading old scrolls by lamplight.',
  jasmine: 'In a field of white flowers.',
  mochi: 'Typing on a glowing pink keyboard.',
  teary: 'Thumbs up, in the rain.',
  wawa: 'Singing under a UFO.',
  kuro: 'Swinging on the moon over a sleeping town.',
  tora: 'In the bamboo, with a tiger’s shadow.',
  sora: 'Riding a paper plane above the clouds.',
  puddle: 'Sailing his bed across a moonlit room.',
  salad: 'Not impressed by the salad.',
  ace: 'Flying out of the clouds at sunrise.',
  boss: 'Coffee in paw, over the city at night.',
  cashmere: 'On a yacht, in a rain of banknotes.',
  nerd: 'In a magic library full of stars.',
  tutu: 'A pirouette on the big stage.',
  frost: 'Under the northern lights.',
  duke: 'Tea on the balcony, fireworks behind.',
  kufi: 'On an old rooftop, lanterns below.',
  paladin: 'Sword up at the castle gate.',
  wrench: 'On his hot rod in the garage.',
  yell: 'Shouting into the mic, on stage.',
  math: 'Lost in the equations.',
  getin: 'Door open: get in.',
  typer: 'Typing late, code in his eyes.',
  hood: 'In his hoodie, in a neon alley.',
  burrito: 'Wrapped up by the fire.',
  bricky: 'Building a castle of bricks.',
  patch: 'Smug on a red throne.',
  polite: 'A very polite tea party.',
  gasp: 'Gasping at shooting stars.',
  judge: 'Order in the court.',
  pout: 'Pouting under a little umbrella.',
  grin: 'Grinning under cherry blossoms.',
  neon: 'Glowing on a cyber rooftop.',
  stare: 'Staring through the rain.',
  happy: 'Jumping for joy in a glowing meadow.',
  beanie: 'Cocoa in a snowy café window.',
};
const WALL_ART = [
  ...CAT_GROUPS.flatMap(([g]) => CATS.filter((c) => catGroup(c) === g && WALL_CAT_SUB[c.id]).map((c) => [c.id, '', WALL_CAT_SUB[c.id]])),
  ['moon', 'Rooftop moon', 'A caped cat on a roof, the city and the rain below.'],
  ['crew', 'The crew', 'The meme cats in their capes, over a neon city.'],
  ['squad', 'Super squad', 'Flying over the city, one on a keyboard.'],
  ['memes', 'Meme parade', 'The meme cats on stage, confetti flying.'],
];
const artTitle = (id) => WALL_ART.find(([k]) => k === id)?.[1] || (() => { const c = CATS.find((k) => k.id === id); return c ? catTitle(c) : id; })();
const catArtId = () => (WALL_CAT_SUB[myCat().id] ? myCat().id : 'crew');
const WALL = { files: null, busy: '' };
// The 3D scenes are gone (they kept the graphics card busy): a wallpaper that was one follows your cat now.
const wallNow = () => { const w = { on: false, source: 'art:cat', quality: 'auto', pauseCovered: true, pauseFocus: false, rain: true, life: true, grain: true, ...(S.config.settings.wallpaper || {}) }; if (/^scene:/.test(w.source)) w.source = 'art:cat'; return w; };
/** Your cat's painting is the wallpaper, and it changes when you change cats. */
const wallSynced = () => { const w = wallNow(); return w.on && w.source === 'art:cat'; };
const setWall = (p) => commitSettings({ wallpaper: { ...wallNow(), ...p } });
async function wallFiles(force) {
  if (WALL.files && !force) return WALL.files;
  WALL.files = (await invoke('wallpaper_files').catch(() => null)) || [];
  if (S.view === 'wallpaper') renderSettings();
  return WALL.files;
}
// Whether the wallpaper really is on the desktop, checked while this page is open.
function wallStatus(el, on) {
  const say = (st) => {
    const by = st?.by || 'Another wallpaper app';
    const [kind, text] = !on ? ['', '']
      : st?.state === 'covered' ? ['warn', `${by} is covering it. Pause or quit ${by}, then pick a wallpaper here again.`]
      : st?.state === 'no-layer' ? ['warn', 'Windows didn’t give it a place behind your icons. Restart Windows Explorer (or sign out and in), then turn it on again.']
      : st?.state === 'starting' ? ['', 'Starting…']
      : st?.state === 'showing' ? ['ok', 'On your desktop now.']
      : ['', ''];
    el.className = `wall-status${kind ? ` ${kind}` : ''}`;
    el.textContent = text;
    el.hidden = !text;
  };
  if (!on) return say(null);
  const tick = async () => {
    if (!el.isConnected) return;
    say(await invoke('wallpaper_status').catch(() => null));
    setTimeout(tick, 2000);
  };
  tick();
}
function wallpaperSection() {
  const w = wallNow();
  if (!WALL.files) wallFiles();
  const seg = (label, cur, opts, fn) => h('div', { class: 'seg soft', role: 'group', 'aria-label': label },
    ...opts.map(([v, l]) => h('button', { type: 'button', 'aria-pressed': String(cur === v), text: l, onclick: () => fn(v) })));
  const pick = (source) => setWall({ source, on: true });
  const card = (src, title, sub, img) => h('button', { class: `wall-card${w.source === src ? ' on' : ''}`, type: 'button', onclick: () => pick(src) },
    h('span', { class: 'wall-thumb' }, h('img', { src: img, alt: '' })), h('b', { text: title }), h('span', { class: 'hint', text: sub }));
  const mine = (WALL.files || []).map((f) => h('div', { class: `wall-file${w.source === `file:${f.name}` ? ' on' : ''}` },
    h('button', { class: 'wall-file-main', type: 'button', onclick: () => pick(`file:${f.name}`) }, h('span', { class: 'ic', html: icon(f.video ? 'video' : 'image') }), h('span', { class: 'nm', text: f.name }), h('span', { class: 'hint', text: `${(f.bytes / 1048576).toFixed(1)} MB` })),
    h('button', { class: 'tbtn', type: 'button', title: 'Remove', 'aria-label': `Remove ${f.name}`, html: icon('trash'), onclick: async () => { await invoke('wallpaper_remove', { name: f.name }).catch((e) => toast(String(e), { kind: 'warn' })); if (w.source === `file:${f.name}`) setWall({ source: 'art:cat' }); wallFiles(true); } })));
  const link = h('input', { class: 'field', type: 'url', placeholder: 'https://… a link straight to an .mp4 or .webm', style: { width: '380px', maxWidth: '100%' } });
  const add = async (fn, label) => {
    WALL.busy = label; renderSettings();
    try { const name = await fn(); if (name) { await setWall({ source: `file:${name}`, on: true }); toast(`${name} is your wallpaper now.`); } }
    catch (e) { toast(String(e), { kind: 'warn', ms: 8000 }); }
    WALL.busy = ''; wallFiles(true);
  };
  const status = h('div', { class: 'wall-status', role: 'status', 'aria-live': 'polite' });
  wallStatus(status, w.on);
  return h('section', { style: { gap: '0' } }, h('h2', { text: 'Live wallpaper', style: { marginBottom: '4px' } }),
    settingRow('Live wallpaper', 'Plays behind your desktop icons, where the wallpaper is. Turned off, your own wallpaper comes straight back.',
      switchEl(w.on, 'Live wallpaper', () => setWall({ on: !w.on }))),
    status,
    h('div', { class: 'setting', style: { display: 'block' } },
      h('div', { class: 't1', text: 'Our paintings', style: { marginBottom: '4px' } }),
      h('div', { class: 't2', text: 'Every cat has its own painting, each from its meme. Pick “Follows your cat” and the wallpaper changes when you change cats (a cat you built gets the crew). Pick one painting to keep it whatever your cat is.' }),
      h('div', { class: 'wall-grid' },
        card('art:cat', 'Follows your cat', `Now: ${artTitle(catArtId())}`, `assets/art/thumbs/${catArtId()}.webp`),
        ...WALL_ART.map(([id, , sub]) => card(`art:${id}`, artTitle(id), sub, `assets/art/thumbs/${id}.webp`)))),
    h('div', { class: 'setting', style: { display: 'block' } },
      h('div', { class: 't1', text: 'Your videos and pictures', style: { marginBottom: '4px' } }),
      h('div', { class: 't2', text: 'Any MP4, WebM or MOV video (it loops, without sound) or a picture. A picture comes to life: a slow drift, its lights breathing, rain falling over it and a little grain. Lively’s gallery has lovely 4K cat ones: download one, then add it here.' }),
      h('div', { class: 'wall-files' }, ...mine),
      h('div', { class: 'row', style: { gap: '8px', marginTop: '10px', flexWrap: 'wrap' } },
        h('button', { class: 'btn small strong', type: 'button', disabled: !!WALL.busy, html: `${icon('plus')}<span>${WALL.busy === 'file' ? 'Adding…' : 'Add a file'}</span>`, onclick: () => add(() => invoke('wallpaper_pick'), 'file') }),
        h('button', { class: 'btn small', type: 'button', html: `${icon('link')}<span>Lively’s gallery</span>`, onclick: () => invoke('open_link', { url: 'https://www.livelywallpaper.app/live-wallpapers/4/' }).catch(() => {}) }),
        h('button', { class: 'btn small', type: 'button', html: `${icon('folder')}<span>Open the folder</span>`, onclick: () => invoke('wallpaper_open_folder').catch(() => {}) })),
      h('div', { class: 'row', style: { gap: '8px', marginTop: '8px' } }, link,
        h('button', { class: 'btn small', type: 'button', disabled: !!WALL.busy, text: WALL.busy === 'link' ? 'Downloading…' : 'Download', onclick: () => link.value.trim() && add(() => invoke('wallpaper_download', { url: link.value.trim() }), 'link') }))),
    settingRow('Sharpness', 'For living pictures. Sharper looks finer and works the graphics card a little harder.',
      seg('Sharpness', w.quality, [['high', 'Sharp'], ['auto', 'Balanced'], ['low', 'Light']], (v) => setWall({ quality: v }))),
    settingRow('Bring pictures to life', 'Your pictures drift slowly, their lights breathe and flicker, and rain falls over them. Off: they stay still.', switchEl(w.life !== false, 'Bring pictures to life', () => setWall({ life: w.life === false }))),
    settingRow('Rain', 'Rain falling over pictures brought to life.', switchEl(w.rain !== false, 'Rain', () => setWall({ rain: w.rain === false }))),
    settingRow('Film grain', 'A subtle grain over pictures brought to life, like film.', switchEl(w.grain !== false, 'Film grain', () => setWall({ grain: w.grain === false }))),
    settingRow('Pause behind full windows', 'While a window is maximized or a game fills the screen, the wallpaper stops, so it never takes the graphics card from you.',
      switchEl(w.pauseCovered !== false, 'Pause behind full windows', () => setWall({ pauseCovered: w.pauseCovered === false }))),
    settingRow('Pause while an app is in front', 'Stops the rain and every other motion whenever any app’s window is in front, not only a full one: it moves only while you’re on the desktop.',
      switchEl(!!w.pauseFocus, 'Pause while an app is in front', () => setWall({ pauseFocus: !w.pauseFocus }))));
}

// ---- Ambience: the purr, rain, a storm, a fire, wind, waves and a summer night
const AMB_TEXT = [
  ['purr', 'Purr', 'Your cat, purring. The warm one, and the one the paw button and the tray start.'],
  ['rain', 'Rain', 'Rain on the window: a soft hiss with drops ticking all around.'],
  ['storm', 'Storm', 'A downpour, with thunder rolling in from far away now and then.'],
  ['fire', 'Fireplace', 'A warm fire: crackles, a little hiss and the odd pop.'],
  ['wind', 'Wind', 'Air through a gap in the window, rising and falling in gusts.'],
  ['waves', 'Waves', 'Waves rolling up a beach and fizzing back out.'],
  ['night', 'Summer night', 'Crickets near and far, a breath of wind, and an owl now and then.'],
];
const AMB = { layers: [], volume: 80 };
const ambLayer = (id) => AMB.layers.find((l) => l.id === id) || { id, on: false, level: id === 'purr' ? (S.config.settings.purrVolume ?? 45) : (S.config.settings.ambience?.levels?.[id] ?? 50) };
function ambApply(st) {
  if (!st || !Array.isArray(st.layers)) return;
  AMB.layers = st.layers; AMB.volume = st.volume;
  $$('.amb-row').forEach((row) => {
    const l = ambLayer(row.dataset.id);
    row.classList.toggle('on', !!l.on);
    const sw = $('.switch', row); if (sw) sw.setAttribute('aria-checked', String(!!l.on));
  });
}
async function ambienceRefresh() { ambApply(await invoke('ambience_state').catch(() => null)); }
function ambienceSection() {
  const row = ([id, title, desc]) => {
    const l = ambLayer(id);
    const range = h('input', { type: 'range', min: '0', max: '100', step: '5', value: String(l.level), class: 'range', 'aria-label': `${title} volume`,
      oninput: (e) => invoke('ambience_set', { id, level: Number(e.target.value) }).catch(() => {}),
      onchange: (e) => invoke('ambience_set', { id, level: Number(e.target.value), save: true }).catch(() => {}) });
    const sw = switchEl(l.on, title, async () => {
      const st = await invoke('ambience_set', { id, on: !ambLayer(id).on }).catch(() => null);
      ambApply(st);
      if (id === 'purr') { PURR.on = !!st?.layers?.[0]?.on; paintPurr(); }
    });
    return h('div', { class: `setting amb-row${l.on ? ' on' : ''}`, 'data-id': id },
      h('span', { class: 'amb-ic', html: icon(id === 'purr' ? 'purr' : id) }),
      h('div', { class: 'txt' }, h('div', { class: 't1', text: title }), h('div', { class: 't2', text: desc })),
      h('div', { class: 'amb-ctl' }, range, sw));
  };
  const master = h('input', { type: 'range', min: '0', max: '100', step: '5', value: String(AMB.volume ?? S.config.settings.ambience?.volume ?? 80), class: 'range', 'aria-label': 'Ambience volume',
    oninput: (e) => invoke('ambience_volume', { volume: Number(e.target.value) }).catch(() => {}),
    onchange: (e) => invoke('ambience_volume', { volume: Number(e.target.value), save: true }).catch(() => {}) });
  return h('section', { style: { gap: '0' } }, h('h2', { text: 'Ambience', style: { marginBottom: '4px' } }),
    h('p', { class: 'hint', style: { margin: '0 0 6px' }, text: 'Sounds to work to. Mix as many as you like (rain and the purr is a classic). They keep playing with the window closed, and you can also play them from the Cat Island. Everything but the purr is made as it plays, so nothing ever loops.' }),
    ...AMB_TEXT.map(row),
    settingRow('Mix volume', 'All the ambience sounds together.', h('div', { class: 'amb-ctl' }, master,
      h('button', { class: 'btn small', type: 'button', text: 'Stop all', onclick: async () => { ambApply(await invoke('ambience_stop').catch(() => null)); PURR.on = false; paintPurr(); } }))));
}

// ---- Appearance: the cat, the surface and the accent, chosen separately
const ACCENTS = ['#FF8CC6', '#B79CFF', '#6EC3FF', '#5EE3B0', '#FFD166', '#FFA963', '#FF6B6B', '#FFFFFF'];
function setLook(patch) {
  return commitSettings({ look: { ...lookNow(), ...patch } });
}
function lookSections() {
  const look = lookNow();
  const surf = surfaceNow();
  const follow = !/^#[0-9a-f]{6}$/i.test(look.accent || '');
  const mac = PLAT() === 'mac';
  // A live preview in the colours you'd get: the cat, a note, a switch and a paw.
  const pv = h('div', { class: 'look-preview', 'aria-hidden': 'true' });
  const pvCat = h('span', { class: 'lp-cat' });
  pv.append(h('div', { class: 'lp-glow' }), pvCat,
    h('div', { class: 'lp-side' },
      h('div', { class: 'lp-bubble', text: `Mrrp! ${cat()} is ready.` }),
      h('div', { class: 'lp-row' }, h('span', { class: 'switch', 'aria-checked': 'true' }, h('span', { class: 'knob', html: icon('paw') })), h('span', { class: 'lp-pill', text: 'Ctrl C' }), h('span', { class: 'lp-paw', html: icon('paw') }))));
  settingMinis.push(new Mascot(pvCat, { size: 96, look: myLook() }));
  const tile = (id, label) => h('button', { class: `surf-tile surf-${id}`, type: 'button', role: 'radio', 'aria-checked': String(look.surface === id),
    onclick: () => setLook({ surface: id }).then(() => { if (id === 'glass') toast('Liquid glass is on. Heads-up: it makes your graphics card work harder.', { kind: 'warn' }); }) },
    h('span', { class: 'sw' }, h('span', { class: 'sw-bar' }), h('span', { class: 'sw-dot' })), h('b', { text: label }));
  const swatch = (c) => h('button', { class: 'acc-sw', type: 'button', role: 'radio', 'aria-checked': String(!follow && look.accent.toLowerCase() === c.toLowerCase()), title: c, style: { '--c': c }, onclick: () => setLook({ accent: c }) });
  const custom = h('input', { type: 'color', class: 'acc-custom', value: accentNow(), title: 'Any colour', 'aria-label': 'Pick any accent colour', onchange: (e) => setLook({ accent: e.target.value }) });
  return [
    h('section', { class: 'look-pv-sec' }, h('h2', { text: 'Preview' }), pv),
    h('section', {}, h('h2', { text: 'Background' }),
      h('p', { class: 'hint', text: 'Behind everything Cat Key shows: this window, the Cat Island, the switcher and tips. Black is the default.' }),
      h('div', { class: 'surf-grid', role: 'radiogroup', 'aria-label': 'Background' },
        ...SURFACES.map(([id, label]) => tile(id, label)), tile('auto', mac ? 'Match macOS' : 'Match Windows')),
      h('p', { class: `hint glass-note${look.surface === 'glass' ? ' on' : ''}`, html: `${icon('warn')}<span><b>Liquid glass</b> shows your screen through Cat Key, blurred and lit like glass${mac ? ' (Apple\u2019s own Liquid Glass on macOS 26 and later)' : ''}. It looks best, and it costs the most: your computer works harder to draw it, so a slow or busy machine may feel it. ${mac ? '' : 'The island and the Cat Taskbar read the screen just behind them to draw their glass, so while it\u2019s on they stay out of screenshots, recordings and screen sharing.'} ${mac ? '' : 'It needs \u201cTransparency effects\u201d on in Windows\u2019 settings.'}</span>` })),
    h('section', { style: { gap: '0' } }, h('h2', { text: 'Accent colour', style: { marginBottom: '4px' } }),
      settingRow('Follow my cat', `Every cat brings its own colour: switch cats and the whole app, the island, the switcher’s paw, tips and your paw prints change with it. ${follow ? `Now: ${cat()}’s colour.` : ''}`,
        switchEl(follow, 'Follow my cat', () => setLook({ accent: follow ? accentNow() : 'cat' }))),
      h('div', { class: `acc-row${follow ? ' muted' : ''}`, role: 'radiogroup', 'aria-label': 'Accent colour' }, ...ACCENTS.map(swatch), custom)),
    h('section', { style: { gap: '0' } }, h('h2', { text: 'Motion', style: { marginBottom: '4px' } }),
      settingRow('How things open', 'The Cat Island, Cat Start and the switchers. Smooth: a quick, soft morph that grows out of where it was and comes into focus. Springy: a bouncy spring that overshoots a little.',
        h('div', { class: 'seg soft', role: 'group', 'aria-label': 'How things open' }, ...[['smooth', 'Smooth'], ['springy', 'Springy']].map(([v, l]) =>
          h('button', { type: 'button', 'aria-pressed': String((look.motion || 'smooth') === v), text: l, onclick: () => setLook({ motion: v }) })))),
      settingRow('Calm motion', 'No bouncing or springs: things fade instead. Your system’s own “reduce motion” setting is always respected too.',
        switchEl(!!look.reduceMotion, 'Calm motion', () => setLook({ reduceMotion: !look.reduceMotion })))),
  ];
}

// ---- Features: the cat's tools that aren't settings of their own
function featureCard(title, desc, actions) {
  return h('section', { class: 'feat-card' }, h('h2', { text: title }), h('p', { class: 'hint', text: desc }), h('div', { class: 'row' }, ...actions));
}
function featureExtras() {
  return [
    featureCard('CatGPT', `Ask about anything on your screen from any app: screenshots, drawings, recordings and notes go to Claude or ChatGPT in one go.`,
      [h('button', { class: 'btn small', type: 'button', html: `${icon('chat')}<span>Open CatGPT</span>`, onclick: () => setView('catgpt') })]),
    featureCard('Screenshots & recordings', 'Take them from CatGPT on the island. Then press Edit on one in the basket to draw on it, trim a video, or draw on a video while it plays.',
      [h('button', { class: 'btn small', type: 'button', html: `${icon('edit')}<span>Open the basket</span>`, onclick: () => setView('catgpt') })]),
  ];
}

// ---- Styling: the pointer and the retro screen
let CURSOR_STYLES = null;
function pointerSection() {
  const s = S.config.settings;
  const paws = s.paws || {};
  const mac = PLAT() === 'mac';
  const cur = paws.style >= 4 ? paws.style : paws.cursor ? 'paw' : 'normal';
  const grid = h('div', { class: 'cur-grid', role: 'radiogroup', 'aria-label': 'Pointer' });
  const pick = (v) => setPaws(v === 'normal' ? { cursor: false, style: 0 } : v === 'paw' ? { cursor: true, style: 0 } : { cursor: false, style: v });
  const tile = (v, name, note, img) => h('button', { class: 'cur-tile', type: 'button', role: 'radio', 'aria-checked': String(cur === v), disabled: mac && v !== 'normal',
    onclick: () => pick(v) }, img || h('span', { class: 'cur-ic', html: icon(v === 'paw' ? 'paw' : 'select') }), h('b', { text: name }), h('span', { class: 'hint', text: note }));
  grid.append(tile('normal', 'Normal', 'Your own'), tile('paw', 'Paw arrow', `${cat()}’s colours`));
  for (const c of CURSOR_STYLES || []) grid.append(tile(c.style, c.name, 'Moves when you click', h('img', { src: c.png, alt: '', width: 48, height: 48, class: 'cur-img' })));
  if (!CURSOR_STYLES) invoke('cursor_styles').then((list) => { CURSOR_STYLES = list || []; if (S.view === 'pointer') renderSettings(); }).catch(() => { CURSOR_STYLES = []; });
  return h('section', {}, h('h2', { text: 'Pointer' }),
    h('p', { class: 'hint', text: mac ? 'macOS doesn’t let apps change the pointer everywhere, so these are for Windows.' : 'Every pointer has its own little animation when you left-click, right-click and let go. Your own pointer comes back when you pick Normal or quit Cat Key.' }),
    grid);
}

function stylingExtras() {
  return [pointerSection()];
}

// Who makes Cat Key and where to find them: author.js, in one place.
const ME = AUTHOR;

// ---- updates: Cat Key looks once a day and can install the new version itself
const UPD = { state: 'idle', info: null, error: '', phase: '' };
async function checkUpdates(quiet) {
  UPD.state = 'checking'; UPD.error = ''; redrawUpdates();
  try {
    UPD.info = await invoke('update_check');
    UPD.state = UPD.info?.newer ? 'ready' : 'latest';
  } catch (e) {
    UPD.state = 'error'; UPD.error = String(e);
  }
  redrawUpdates();
  if (!quiet) toast(UPD.state === 'ready' ? `Cat Key ${UPD.info.latest} is out.` : UPD.state === 'latest' ? 'You have the newest Cat Key.' : `Couldn’t check: ${UPD.error}`, UPD.state === 'error' ? { kind: 'warn' } : undefined);
}
async function installUpdate() {
  if (UPD.state === 'installing') return;
  UPD.state = 'installing'; UPD.phase = 'download'; redrawUpdates();
  toast(`Getting Cat Key ${UPD.info?.latest || ''}… ${cat()} will be right back.`);
  try { await invoke('update_install'); } catch (e) { UPD.state = 'error'; UPD.error = String(e); redrawUpdates(); toast(`The update didn’t work: ${e}`, { kind: 'warn' }); }
}
function updatesLine() {
  const v = S.status.version || '';
  switch (UPD.state) {
    case 'checking': return ['Looking for a new version…', null];
    case 'ready': return [`Cat Key ${UPD.info.latest} is ready (you have ${UPD.info.current}).`, h('button', { class: 'btn primary small', type: 'button', text: 'Update now', onclick: installUpdate })];
    case 'installing': return [UPD.phase === 'restart' ? 'Got it. Cat Key closes now and opens again as the new version…' : UPD.phase === 'unpack' ? 'Downloaded. Unpacking…' : 'Downloading the new version… (a minute at most; no need to click again)', null];
    case 'latest': return [`You have the newest version (${v}).`, null];
    case 'error': return [`Couldn’t check: ${UPD.error}`, null];
    default: return [`Version ${v}.`, null];
  }
}
function updatesBlock(tag = 'h3') {
  const [text, action] = updatesLine();
  const s = S.config.settings;
  return h('section', { class: `about-block upd-block${tag === 'h2' ? ' in-settings' : ''}` }, h(tag, { text: 'Updates' }),
    h('div', { class: 'row-between' }, h('span', { class: 'hint upd-text', text }),
      action || h('button', { class: 'btn small', type: 'button', disabled: UPD.state === 'checking' || UPD.state === 'installing', text: 'Check for updates', onclick: () => checkUpdates(false) })),
    settingRow('Update by itself', 'Looks for a new version when Cat Key starts, when you open its window again, when the computer wakes up, and every few hours. When there is one, it installs it the next time you step away for a few minutes, and opens again by itself. The Update button in the sidebar does it right away.',
      switchEl(s.autoUpdate !== false, 'Update by itself', () => commitSettings({ autoUpdate: s.autoUpdate === false }))));
}
function redrawUpdates() {
  for (const el of document.querySelectorAll('.upd-block')) el.replaceWith(updatesBlock(el.classList.contains('in-settings') ? 'h2' : 'h3'));
  $('.side-upd')?.replaceWith(sideUpdate());
}

// ---- report a problem: a new GitHub issue with the words filled in, checked by you before it's sent
function reportBlock() {
  const text = h('textarea', { class: 'report-text', rows: '4', placeholder: 'What happened? What did you expect?', 'aria-label': 'What happened' });
  const withLog = h('input', { type: 'checkbox', checked: true });
  const send = async () => {
    const what = text.value.trim();
    if (!what) { text.focus(); toast('Write a few words about what happened first.'); return; }
    let body = `### What happened\n${what}\n\n### Computer\nCat Key ${S.status.version || '?'} on ${PLAT() === 'mac' ? 'macOS' : 'Windows'}\n`;
    if (withLog.checked) {
      const log = await invoke('log_tail', { lines: 40 }).catch(() => '');
      if (log) body += `\n<details><summary>Cat Key log (what the app did, never what you typed)</summary>\n\n\`\`\`\n${log.slice(-5000)}\n\`\`\`\n</details>\n`;
    }
    const title = what.split('\n')[0].slice(0, 80);
    const url = `https://github.com/${REPO}/issues/new?labels=bug&title=${encodeURIComponent(title)}&body=${encodeURIComponent(body)}`;
    invoke('open_link', { url }).then(() => toast('GitHub is open: check it and press “Create”.')).catch((e) => toast(String(e), { kind: 'warn' }));
  };
  return h('section', { class: 'about-block' }, h('h3', { text: 'Report a problem' }),
    h('p', { class: 'hint', text: 'Tell us what went wrong. GitHub opens with your words filled in, so you can check them before sending.' }),
    text,
    h('label', { class: 'report-log' }, withLog, 'Add Cat Key’s log (what the app did, never what you typed)'),
    h('div', {}, h('button', { class: 'btn primary', type: 'button', text: 'Open on GitHub', onclick: send })));
}

/** Open the About page from anywhere (the top bar, Settings) and bring it into view. */
function openAbout() {
  if (SETTINGS_OPEN) closeSettings();
  setView('about');
  requestAnimationFrame(() => $('#tabs')?.scrollIntoView({ behavior: reduced() ? 'auto' : 'smooth', block: 'start' }));
}

/** Support: the ways to support Cat Key, and who makes it (GitHub, X). The heart pinned at
 *  the top of the sidebar opens it. */
function renderSupport() {
  const box = $('#about-page');
  if (!box) return;
  ABOUT_CAT?.destroy();
  box.textContent = '';
  const go = (url) => () => invoke('open_link', { url }).catch((e) => toast(String(e), { kind: 'warn' }));
  const link = (ic, title, sub, url) => h('button', { class: 'about-link', type: 'button', title: url.replace('https://', ''), onclick: go(url) },
    h('span', { class: 'ic', html: icon(ic) }), h('span', { class: 'txt' }, h('b', { text: title }), h('span', { text: sub })));
  const holder = h('span', { class: 'about-cat' });
  box.append(
    h('div', { class: 'about-hero' }, holder,
      h('div', { class: 'txt' },
        h('h2', { class: 'display', text: 'Support Cat Key' }),
        h('p', { class: 'hint', text: `Cat Key is free and open source, made by ${ME.name}. If it saves you time, buy the cat a coffee: it keeps new things coming.` }))),
    h('section', { class: 'about-block' }, h('h3', { text: 'Buy the cat a coffee' }),
      h('div', { class: 'about-links' }, ...SUPPORT_WAYS.map((w) => link(w.icon, w.title, w.sub, w.url)))),
    h('section', { class: 'about-block' }, h('h3', { text: `Made by ${ME.name}` }),
      h('p', { class: 'hint', text: 'Follow along for what’s next, or say hi.' }),
      h('div', { class: 'about-links' },
        ...SOCIALS.map((x) => link(x.icon, x.title, x.sub, x.url)),
        link('globe', 'Website', ME.site.replace('https://', '').replace(/\/$/, ''), ME.site),
        link('star', 'Star Cat Key on GitHub', 'It helps other people find it', `https://github.com/${REPO}`))),
    h('section', { class: 'about-block' }, h('h3', { text: 'Cat Key’s own pages' }),
      APP_SOCIALS.length ? h('div', { class: 'about-links' }, ...APP_SOCIALS.map((x) => link(x.icon, x.title, x.sub, x.url)))
        : h('p', { class: 'hint about-soon', text: 'Cat Key’s own social pages (and a Discord server) are on the way. They’ll show up right here, under Obsessionist’s.' })));
  ABOUT_CAT = new Mascot(holder, { size: 104, look: myLook() });
}

/** About: who makes Cat Key and where to find them. Its own page, opened from the top bar. */
let ABOUT_CAT = null;
function renderAbout() {
  const box = $('#about-page');
  if (!box) return;
  ABOUT_CAT?.destroy();
  box.textContent = '';
  const go = (url) => () => invoke('open_link', { url }).catch((e) => toast(String(e), { kind: 'warn' }));
  const link = (ic, title, sub, url) => h('button', { class: 'about-link', type: 'button', title: url.replace('https://', ''), onclick: go(url) },
    h('span', { class: 'ic', html: icon(ic) }), h('span', { class: 'txt' }, h('b', { text: title }), h('span', { text: sub })));
  const holder = h('span', { class: 'about-cat' });
  box.append(
    h('div', { class: 'about-hero' }, holder,
      h('div', { class: 'txt' },
        h('h2', { class: 'display', text: 'Cat Key' }),
        h('span', { class: 'about-ver', text: `Version ${S.status.version || ''}`.trim() }),
        h('p', { class: 'hint', text: 'The app that makes you use shortcuts: every shortcut of every app in one place, a game that trains your hands, a coach that catches the long way, and a cat that levels up with you. Free.' }),
        h('span', { class: 'about-by' }, 'Built by ', h('button', { class: 'link', type: 'button', text: ME.name, onclick: () => setView('support') })))),
    updatesBlock(),
    reportBlock(),
    h('section', { class: 'about-block' }, h('h3', { text: 'Cat Key' }),
      h('div', { class: 'about-links' },
        link('globe', 'Website', ME.site.replace('https://', '').replace(/\/$/, ''), ME.site),
        link('star', 'Cat Key on GitHub', 'Code, downloads and the store', `https://github.com/${REPO}`),
        link('sparkle', 'What’s new', 'Every version and what changed', `https://github.com/${REPO}/releases`),
        link('up', 'Share a pack', 'Post your shortcuts to the store', `https://github.com/${REPO}/issues/new?template=share-a-pack.yml`),
        link('info', 'All reported problems', 'Issues on GitHub', `https://github.com/${REPO}/issues`))),
    h('section', { class: 'about-block' }, h('h3', { text: 'Community' }),
      h('p', { class: 'hint about-soon', text: 'A Discord server and Cat Key’s social pages are on the way, and gadgets to go with the app. They’ll show up right here.' })));
  ABOUT_CAT = new Mascot(holder, { size: 104, look: myLook() });
}

// ------------------------------------------------------------------ What's new: every version, a line or two each

let NEWS = null;
async function news() {
  if (!NEWS) NEWS = await fetch('whatsnew.json').then((r) => r.json()).catch(() => []);
  return NEWS;
}
const newsDate = (d) => { try { return new Date(`${d}T12:00:00`).toLocaleDateString([], { day: 'numeric', month: 'short', year: 'numeric' }); } catch { return d; } };
async function renderWhatsNew() {
  const box = $('#about-page');
  if (!box) return;
  const list = await news();
  if (S.view !== 'whatsnew') return;
  box.textContent = '';
  const mine = String(S.status?.version || '');
  box.append(h('div', { class: 'wn-head' },
    h('h2', { class: 'display', text: 'What’s new' }),
    h('p', { class: 'hint', text: 'Every version of Cat Key, newest first. Tap one to see what changed.' })));
  const rows = h('div', { class: 'wn-list' });
  list.forEach((v, i) => {
    const here = v.version === mine;
    const d = h('details', { class: `wn${here ? ' here' : ''}`, open: i === 0 || here ? true : null },
      h('summary', {},
        h('span', { class: 'wn-chev', html: icon('chev') }),
        h('b', { text: `Cat Key ${v.version}` }),
        here ? h('span', { class: 'wn-you', text: 'You have this' }) : null,
        h('span', { class: 'wn-date', text: newsDate(v.date) })),
      h('ul', {}, ...v.lines.map((l) => h('li', { text: l }))));
    rows.append(d);
  });
  box.append(rows);
}
/** Once after an update: what changed, in a note with a way to the full list. */
async function saidWhatsNew() {
  const v = String(S.status?.version || '');
  if (!v) return;
  let seen = null;
  try { seen = localStorage.getItem('catkey.seenVersion'); localStorage.setItem('catkey.seenVersion', v); } catch { return; }
  if (!seen || seen === v) return;
  const it = (await news()).find((x) => x.version === v);
  const line = it?.lines?.[0];
  toast(line ? `Updated to ${v}: ${line.length > 90 ? `${line.slice(0, 88)}…` : line}` : `Updated to ${v}.`, { ms: 12000, action: { label: 'What’s new', fn: () => { if (SETTINGS_OPEN) closeSettings(); setView('whatsnew'); } } });
}

// ------------------------------------------------------------------ Coming soon: the gadgets


function renderSoon() {
  const box = $('#soon-page');
  if (!box) return;
  box.textContent = '';
  // A render (with a second one, in use, on hover) or a drawing.
  const card = (art, kicker, title, text, points) => h('section', { class: 'soon-card' },
    Array.isArray(art)
      ? h('div', { class: 'soon-art soon-photo', role: 'img', 'aria-label': `Concept render: ${title}`, style: `--img: url(assets/${art[0]}); --img2: url(assets/${art[1]})` })
      : h('div', { class: 'soon-art', html: art }),
    h('div', { class: 'soon-txt' },
      h('span', { class: 'soon-kick', text: kicker }),
      h('h3', { class: 'display', text: title }),
      h('p', { text }),
      h('ul', {}, ...points.map((p) => h('li', { text: p })))));
  box.append(
    h('div', { class: 'soon-hero' },
      h('h2', { class: 'display', text: 'Coming soon' }),
      h('p', { class: 'hint', text: `Cat Key is growing past the screen. These are the gadgets on the drawing board: they know your shortcuts, and they wear ${cat()}.` })),
    card(['soon-ring.webp', 'soon-ring-hand.webp'], 'Concept · Wearable', 'The cat-tail ring',
      'A slim ring with a cat tail running round the outside of the band, flush, nothing sticking out. Touch the tip of the tail with your thumb and it’s as if the pointer rested on the switcher’s paw: your apps pop out, and any key takes you to one.',
      ['No reaching for the mouse to switch apps', 'Your own switcher keys work with it: tap, then A', 'For Windows and Mac, like Cat Key']),
    card(['soon-pad.webp', 'soon-pad-desk.webp'], 'Concept · Desk', 'The paw pad',
      'Ten keys for your desk, each with a tiny screen. Every key opens something, and shows what it opens (its icon, live): your apps, following the keys you give them in the switcher, and CatGPT on its own key.',
      ['Ten apps (or Cat Key’s own tools) one press away', 'CatGPT on a key: a screenshot straight to Claude or ChatGPT', 'Changes the moment you give an app a new key']),
    h('section', { class: 'soon-foot' },
      h('p', { class: 'hint', text: 'These are concept designs, not something you can buy yet. Want one? Follow along and you’ll hear first.' }),
      h('div', { class: 'row' },
        h('button', { class: 'btn small strong', type: 'button', html: `${icon('link')}<span>Follow on X</span>`, onclick: () => invoke('open_link', { url: ME.x }).catch((e) => toast(String(e), { kind: 'warn' })) }),
        h('button', { class: 'btn small', type: 'button', html: `${icon('star')}<span>Star Cat Key on GitHub</span>`, onclick: () => invoke('open_link', { url: `https://github.com/${REPO}` }).catch((e) => toast(String(e), { kind: 'warn' })) }))));
}

function recordPause() {
  pauseListening = true;
  renderSettings();
  startRecording({
    kind: 'pause',
    onUpdate: () => {},
    onDone: (sc) => {
      pauseListening = false;
      if (!sc || !K.hasMods(sc)) {
        toast('Use at least one of Ctrl, Alt, Shift or Win with a key.', { kind: 'warn' });
        renderSettings();
        return;
      }
      commitSettings({ pauseHotkey: sc });
      toast(`${K.plain(sc)} now pauses and wakes ${cat()}.`);
    },
    onCancel: () => { pauseListening = false; if (SETTINGS_OPEN) renderSettings(); },
  });
}

async function setAdmin(on) {
  if (on && !S.status.admin) {
    toast('Windows will ask for permission. Cat Key restarts as administrator.', { ms: 5000 });
  }
  try {
    const res = await invoke('set_admin_mode', { enabled: on });
    if (res === 'saved') {
      S.config = { ...S.config, settings: { ...S.config.settings, adminMode: on } };
      if (SETTINGS_OPEN) renderSettings();
      renderBanners();
      if (!on && S.status.admin) {
        toast('Admin mode off. It takes effect when Cat Key restarts.', { ms: 8000, action: { label: 'Restart now', fn: () => invoke('restart_normal') } });
      }
      setTimeout(refreshStatusNow, 900);
    }
  } catch (e) {
    const msg = String(e);
    toast(msg === 'cancelled' ? 'No problem, Cat Key stays in normal mode.' : `Couldn’t switch: ${msg}`, { kind: msg === 'cancelled' ? 'ok' : 'err' });
    if (SETTINGS_OPEN) renderSettings();
  }
}

boot().then(() => setTimeout(() => saidWhatsNew().catch(() => {}), 1800)).catch((e) => {
  document.body.append(h('pre', { style: { color: '#fff', padding: '20px', whiteSpace: 'pre-wrap' }, text: `Cat Key UI failed to start:\n${e?.stack || e}` }));
  invoke('ui_ready').catch(() => {});
});

// ------------------------------------------------------------------ library: ready-made packs (apps, switching OS, yours, community)

const PLAT = () => (S.status.platform === 'mac' ? 'mac' : 'windows');
const LIB_CATS = [
  ['all', 'Everything'], ['switch', 'Switching OS'], ['system', 'System'], ['video', 'Video & motion'], ['audio', 'Music & audio'], ['design', 'Design & photo'],
  ['3d', '3D'], ['code', 'Code'], ['browser', 'Browsers'], ['work', 'Work & notes'], ['mine', 'Yours'], ['community', 'Community'],
];
const L = { data: null, loading: null, cat: 'all', q: '', community: null, communityState: 'idle' };
const REPO = AUTHOR.repo;
const COMMUNITY_INDEX = `https://raw.githubusercontent.com/${REPO}/main/library/community/index.json`;
const SHARE_PACK_URL = `https://github.com/${REPO}/issues/new?template=share-a-pack.yml`;
/** Packs that only make sense on one system: they don't travel to the other one. */
const SWITCHERS = new Set(['mac-on-windows', 'windows-on-mac']);

function libData() {
  if (L.data) return Promise.resolve(L.data);
  L.loading ||= import('./library/data.js').then((m) => {
    L.data = { APPS: m.APPS, PACKS: m.PACKS };
    for (const a of Object.values(m.APPS)) for (const exe of a.windows || []) if (!appNames.has(exe)) appNames.set(exe, a.name.replace(/ \(.*\)$/, ''));
    return L.data;
  });
  return L.loading;
}

/** "Mod+Shift+T" -> "Ctrl+Shift+T" here (Win+Shift+T, i.e. ⌘⇧T, on a Mac). */
function combo(str, plat = PLAT()) {
  if (!str) return '';
  const map = { Mod: plat === 'mac' ? 'Win' : 'Ctrl', Opt: 'Alt', Option: 'Alt', Cmd: 'Win', Command: 'Win', Control: 'Ctrl' };
  return String(str).split('+').map((t) => map[t] || t).join('+');
}
const packFits = (p, plat = PLAT()) => !p.platform || p.platform === 'both' || p.platform === plat;
const itemFits = (it, plat = PLAT()) => !it.platform || it.platform === 'both' || it.platform === plat;
const isRemap = (p) => p.kind !== 'cheatsheet';

function appIds(ref) {
  const plat = PLAT();
  const apps = L.data?.APPS || {};
  const out = [];
  for (const x of [].concat(ref || [])) {
    if (typeof x !== 'string' || !x.trim()) continue;
    if (x.startsWith('app:')) out.push(...(apps[x.slice(4)]?.[plat] || []));
    else out.push(x.trim().toLowerCase());
  }
  return [...new Set(out)];
}
function packApps(p) {
  if (p.apps && typeof p.apps === 'object' && !Array.isArray(p.apps)) return appIds(p.apps[PLAT()] || []);
  if (p.app && L.data?.APPS[p.app]) return appIds(`app:${p.app}`);
  return [];
}
function packAppName(p) {
  return (p.app && L.data?.APPS[p.app]?.name) || (typeof p.app === 'string' ? p.app : '') || '';
}
function itemScope(p, it) {
  if (it.only) return { mode: 'only', apps: appIds(it.only) };
  if (it.except) return { mode: 'except', apps: appIds(it.except) };
  const apps = packApps(p);
  return apps.length ? { mode: 'only', apps } : { mode: 'all', apps: [] };
}
function packItems(p) {
  const out = [];
  (p.sections || []).forEach((s, si) => (s.items || []).forEach((it, ii) => { if (itemFits(it)) out.push({ s, si, it, ii, key: `${si}:${ii}` }); }));
  return out;
}
function itemRule(p, it) {
  let action;
  if (it.does) action = { type: 'keys', keys: combo(it.does) };
  else if (it.launch) action = { type: 'launch', target: it.launch, args: it.args || '' };
  else if (it.text != null) action = { type: 'text', text: String(it.text) };
  else action = { type: 'block' };
  return { id: newId(), enabled: true, name: it.name || '', trigger: combo(it.press), action, scope: itemScope(p, it), source: p.id || '' };
}
const itemKeys = (it) => combo(PLAT() === 'mac' && it.mac ? it.mac : it.keys);
/** Rules from this pack already in the list. */
function packHave(p) {
  if (!isRemap(p)) return [];
  const list = packItems(p).map((x) => itemRule(p, x.it));
  return rules().filter((r) => (p.id && r.source === p.id) || list.some((x) => sameRule(r, x)));
}

function libPacks() {
  if (!L.data) return [];
  const mine = (S.config.packs || []).map((p) => ({ ...p, _origin: 'mine' }));
  const built = L.data.PACKS.map((p) => ({ ...p, _origin: 'builtin' }));
  const comm = (L.community || []).map((p) => ({ ...p, _origin: 'community' }));
  return [...mine, ...built, ...comm].filter((p) => packFits(p));
}
function libMatches(p, q) {
  if (!q) return true;
  const hay = [p.name, p.description, packAppName(p), ...(p.tags || []), ...packItems(p).map((x) => x.it.name)].join(' ').toLowerCase();
  return q.split(/\s+/).every((w) => hay.includes(w));
}

function libTile(p, cls = 'lib-ico') {
  const exe = packApps(p)[0];
  if (exe && PLAT() === 'windows' && p.category !== 'switch') return appIcon(exe, cls);
  const ic = p._origin === 'self' ? 'keyboard' : p._origin === 'template' ? 'layers' : p._origin === 'coach' ? 'target'
    : p.category === 'switch' ? 'swap' : p._origin === 'mine' ? 'paw' : p.kind === 'cheatsheet' ? 'keyboard' : 'sparkle';
  return h('span', { class: `${cls} glyph`, html: icon(ic) });
}

function libCard(p) {
  const items = p._summary ? [] : packItems(p);
  const favs = items.filter((x) => x.it.fav).length;
  const have = p._summary ? 0 : packHave(p).length;
  const n = p._summary ? p.count || 0 : items.length;
  const meta = [`${n} shortcut${n === 1 ? '' : 's'}`];
  if (favs) meta.push(`${favs} pro pick${favs === 1 ? '' : 's'}`);
  const badge = (t, cls = '') => h('span', { class: `lib-badge ${cls}`, text: t });
  return h('article', { class: `lib-card${have ? ' has' : ''}`, tabindex: '0', role: 'button', 'aria-label': `Open ${p.name}`,
    onclick: () => openPackFrom(p), onkeydown: (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); openPackFrom(p); } } },
    h('div', { class: 'lib-top' }, libTile(p),
      h('div', { class: 'lib-badges' },
        badge(isRemap(p) ? 'Remap' : 'Cheat sheet', isRemap(p) ? 'remap' : ''),
        p._origin === 'mine' ? badge('Yours', 'mine') : p._origin === 'community' ? badge('Community', 'comm') : badge('Comes with Cat Key', 'builtin'),
        p.platform === 'mac' ? badge('Mac') : p.platform === 'windows' ? badge('Windows') : null)),
    h('div', { class: 'lib-name display', text: p.name }),
    h('div', { class: 'lib-desc', text: p.description || '' }),
    h('div', { class: 'lib-meta' }, h('span', { text: meta.join(' · ') }),
      have ? h('span', { class: 'lib-have', html: `${icon('check')}<span>${have} in your list</span>` }) : null),
    p._origin === 'community' ? h('div', { class: 'lib-by' },
      h('span', { text: p.author ? `by @${p.author}` : 'shared by the community' }),
      h('button', { class: 'heart', type: 'button', title: 'Love it on GitHub (opens the pack’s page)', 'aria-label': `Love ${p.name}`,
        onclick: (e) => { e.stopPropagation(); if (p.issue) invoke('open_link', { url: `https://github.com/${REPO}/issues/${p.issue}` }).catch(() => {}); } },
        h('span', { text: '♥' }), h('b', { text: String(p.likes || 0) }))) : null);
}

function renderLibrary() {
  const box = $('#library');
  if (!box) return;
  if (!L.data) {
    box.textContent = '';
    box.append(h('p', { class: 'hint', text: 'Opening the library…' }));
    libData().then(() => { renderLibrary(); renderTabs(); }).catch((e) => toast(`Couldn’t open the library: ${e}`, { kind: 'err' }));
    return;
  }
  const keepFocus = document.activeElement?.id === 'lib-search';
  box.textContent = '';
  box.append(h('div', { class: 'tpl-intro' },
    h('div', { class: 'txt' },
      h('h2', { class: 'display', text: 'Shortcut Library' }),
      h('p', { class: 'hint', text: `Ready-made shortcuts for the apps you use and for switching between Mac and Windows. Open one, tick what you want, add it. ${cat()} keeps every app’s own shortcuts as they are, and only adds yours on top.` })),
    h('div', { class: 'lib-actions' },
      h('button', { class: 'btn strong', type: 'button', html: `${icon('wand')}<span>Make your own with AI</span>`, onclick: () => makeWithAI('cheatsheet') }),
      h('button', { class: 'btn', type: 'button', html: `${icon('folder')}<span>Import…</span>`, onclick: importFile }),
      h('button', { class: 'btn', type: 'button', html: `${icon('link')}<span>Paste a share code</span>`, onclick: pasteShareCode }))));
  box.append(yourAppsCard());
  box.append(youDontNeed());
  const search = h('input', { id: 'lib-search', class: 'field', type: 'search', placeholder: 'Search apps, packs or actions (e.g. “ripple”, “Figma”)', value: L.q, autocomplete: 'off', spellcheck: 'false',
    oninput: (e) => { L.q = e.target.value; renderLibGrid(); } });
  const cats = h('div', { class: 'cats', role: 'group', 'aria-label': 'Categories' });
  for (const [id, label] of LIB_CATS) {
    cats.append(h('button', { type: 'button', class: 'cat', 'aria-pressed': String(L.cat === id), text: label,
      onclick: () => { L.cat = id; if (id === 'community' && !L.community) loadCommunity(); renderLibrary(); } }));
  }
  box.append(h('div', { class: 'lib-tools' }, h('label', { class: 'search' }, h('span', { html: icon('search') }), search), cats));
  box.append(h('div', { id: 'lib-grid', class: 'lib-grid' }));
  renderLibGrid();
  if (keepFocus) { search.focus(); search.setSelectionRange(search.value.length, search.value.length); }
}

// ------------------------------------------------------------------ Your apps: what's installed, what has a pack, and the rest via AI

const SCAN = { apps: null, busy: false, open: false, pick: new Set(), q: '' };
const SCAN_MAX = 6;
const idMatch = (pat, id) => { const p = String(pat).toLowerCase(); return p.endsWith('*') ? id.startsWith(p.slice(0, -1)) : p === id; };
function packsFor(exe) {
  const id = String(exe).toLowerCase();
  return libPacks().filter((p) => packApps(p).some((pat) => idMatch(pat, id)));
}
async function scanApps() {
  if (SCAN.busy) return;
  SCAN.open = true;
  if (!SCAN.apps) {
    SCAN.busy = true;
    renderAppsCard();
    const [inst, run] = await Promise.all([invoke('installed_apps').catch(() => []), invoke('running_apps').catch(() => [])]);
    const seen = new Map();
    for (const a of [...(inst || []), ...(run || [])]) {
      if (!a?.exe || seen.has(a.exe) || /^catkey\.exe$|^com\.masterfully\.catkey$/.test(a.exe)) continue;
      seen.set(a.exe, { exe: a.exe, name: a.name || appName(a.exe), path: a.path || '' });
    }
    SCAN.apps = [...seen.values()].sort((a, b) => a.name.localeCompare(b.name));
    SCAN.busy = false;
  }
  renderAppsCard();
}
function renderAppsCard() {
  const old = $('#apps-card');
  if (old) old.replaceWith(yourAppsCard());
}
function yourAppsCard() {
  const card = h('section', { class: `apps-card${SCAN.open ? ' open' : ''}`, id: 'apps-card', 'aria-label': 'Your apps' });
  if (!SCAN.open || SCAN.busy) {
    card.append(h('div', { class: 'apps-head' }, h('span', { class: 'ic', html: icon('search') }),
      h('div', { class: 'txt' }, h('b', { text: 'Your apps' }),
        h('span', { class: 'hint', text: SCAN.busy ? ` ${cat()} is looking through your apps…` : ' See which of your apps already have shortcuts here, and get the rest, even rare apps, from an AI.' })),
      h('button', { class: 'btn small strong', type: 'button', disabled: SCAN.busy, html: `${icon('search')}<span>${SCAN.busy ? 'Looking…' : SCAN.apps ? 'Show my apps' : 'Scan my apps'}</span>`, onclick: scanApps })));
    return card;
  }
  const apps = SCAN.apps || [];
  const ready = [];
  const rest = [];
  for (const a of apps) { const ps = packsFor(a.exe); (ps.length ? ready : rest).push({ ...a, packs: ps }); }
  for (const exe of [...SCAN.pick]) if (!rest.some((a) => a.exe === exe)) SCAN.pick.delete(exe);
  card.append(h('div', { class: 'apps-head' }, h('span', { class: 'ic', html: icon('search') }),
    h('div', { class: 'txt' }, h('b', { text: 'Your apps' }),
      h('span', { class: 'hint', text: ` ${apps.length} on this ${PLAT() === 'mac' ? 'Mac' : 'PC'} · ${ready.length} with shortcuts here` })),
    h('button', { class: 'link', type: 'button', text: 'Scan again', onclick: () => { SCAN.apps = null; scanApps(); } }),
    h('button', { class: 'tbtn', type: 'button', 'aria-label': 'Hide your apps', title: 'Hide', html: icon('x'), onclick: () => { SCAN.open = false; renderAppsCard(); } })));
  if (!apps.length) {
    card.append(h('p', { class: 'hint', text: 'No apps found. Open the apps you use and scan again: running apps are listed too.' }));
    return card;
  }
  if (ready.length) {
    card.append(h('div', { class: 'apps-sub', text: 'Ready here: open one to add or train its shortcuts' }),
      h('div', { class: 'apps-ready' }, ...ready.map((a) => h('button', { class: 'app-chip', type: 'button', title: a.packs.map((p) => p.name).join(' · '),
        onclick: () => openPack(a.packs[0], { origin: a.packs[0]._origin }) }, appIcon(a.path || a.exe), h('span', { text: a.name }),
        a.packs.length > 1 ? h('span', { class: 'n', text: String(a.packs.length) }) : null))));
  }
  if (rest.length) {
    const q = SCAN.q.trim().toLowerCase();
    const shown = rest.filter((a) => !q || a.name.toLowerCase().includes(q) || a.exe.includes(q));
    const n = SCAN.pick.size;
    const grid = h('div', { class: 'apps-pick', role: 'group', 'aria-label': 'Apps without shortcuts here' },
      ...shown.map((a) => h('label', { class: `app-pick${SCAN.pick.has(a.exe) ? ' on' : ''}`, title: a.path || a.exe },
        h('input', { type: 'checkbox', class: 'cb', checked: SCAN.pick.has(a.exe), onchange: (e) => {
          if (e.target.checked && SCAN.pick.size >= SCAN_MAX) { e.target.checked = false; toast(`${SCAN_MAX} at a time keeps the answers good. Ask for these first.`, { kind: 'warn' }); return; }
          if (e.target.checked) SCAN.pick.add(a.exe); else SCAN.pick.delete(a.exe);
          renderAppsCard();
        } }), appIcon(a.path || a.exe), h('span', { class: 'nm', text: a.name }))));
    if (!shown.length) grid.append(h('p', { class: 'hint', text: `No app matches “${SCAN.q}”.` }));
    card.append(h('div', { class: 'apps-sub' }, h('span', { text: `No shortcuts here yet (${rest.length}): tick up to ${SCAN_MAX} and an AI looks theirs up` }),
      h('input', { class: 'field apps-q', id: 'apps-q', type: 'search', placeholder: 'Find an app', value: SCAN.q, autocomplete: 'off', spellcheck: 'false',
        oninput: (e) => { SCAN.q = e.target.value; renderAppsCard(); const f = $('#apps-q'); if (f) { f.focus(); f.setSelectionRange(f.value.length, f.value.length); } } })),
      grid,
      h('div', { class: 'apps-foot' },
        h('button', { class: 'btn small strong', type: 'button', disabled: !n, html: `${icon('wand')}<span>${n ? `Ask an AI for ${n === 1 ? 'its' : 'their'} shortcuts (${n})` : 'Tick the apps you want'}</span>`,
          onclick: () => askAiForApps(rest.filter((a) => SCAN.pick.has(a.exe))) }),
        n ? h('button', { class: 'link', type: 'button', text: 'Clear', onclick: () => { SCAN.pick.clear(); renderAppsCard(); } }) : null,
        h('span', { class: 'hint', text: 'Only the app names go in the request.' })));
  }
  return card;
}
/** Send the ticked apps to the Cat Builder: one request, one pack per app. */
function askAiForApps(list) {
  if (!list.length) return;
  setAiKind('cheatsheet');
  AI.multi = list.map((a) => ({ name: a.name, exe: a.exe, path: a.path }));
  AI.plat = PLAT();
  setView('ai');
  renderAI();
}

function renderLibGrid() {
  const grid = $('#lib-grid');
  if (!grid) return;
  grid.textContent = '';
  const q = L.q.trim().toLowerCase();
  let list = libPacks().filter((p) => libMatches(p, q));
  if (L.cat === 'mine') list = list.filter((p) => p._origin === 'mine');
  else if (L.cat === 'community') list = list.filter((p) => p._origin === 'community');
  else if (L.cat !== 'all') list = list.filter((p) => p.category === L.cat && p._origin !== 'community');
  for (const p of list) grid.append(libCard(p));
  if (L.cat === 'community' || L.cat === 'all') grid.append(communityCard());
  if (L.cat === 'mine' && !list.length) {
    grid.append(h('div', { class: 'lib-empty' }, h('b', { text: 'Nothing here yet.' }),
      h('span', { text: ' Packs you import, get as a share code or make with Cat Builder show up here.' }),
      h('button', { class: 'btn small strong', type: 'button', html: `${icon('wand')}<span>Make one with Cat Builder</span>`, onclick: () => setView('ai') })));
  } else if (!list.length && L.cat !== 'community') {
    grid.append(h('div', { class: 'lib-empty' }, h('b', { text: `No pack matches “${L.q}”.` }),
      h('span', { text: ' Make one in a minute: describe it, and any AI writes it for you.' }),
      h('button', { class: 'btn small strong', type: 'button', html: `${icon('wand')}<span>Make it with Cat Builder</span>`, onclick: () => { AI.want = L.q; setView('ai'); } })));
  }
}

function communityCard() {
  const st = L.communityState;
  const text = st === 'loading' ? 'Fetching packs shared by other people…'
    : st === 'error' ? 'Couldn’t reach the community library. Check your connection and try again.'
    : st === 'done' ? (L.community?.length ? `${L.community.length} pack${L.community.length === 1 ? '' : 's'} shared by people like you.` : 'No community packs yet. Yours could be the first!')
    : 'Packs shared by other Cat Key users, checked before they’re listed. Each shows who made it and how many ♥ it has.';
  return h('div', { class: 'lib-card comm-card' },
    h('div', { class: 'lib-top' }, h('span', { class: 'lib-ico glyph', html: icon('globe') })),
    h('div', { class: 'lib-name display', text: 'Community library' }),
    h('div', { class: 'lib-desc', text }),
    h('div', { class: 'lib-meta row' },
      st !== 'done' ? h('button', { class: 'btn small', type: 'button', text: st === 'loading' ? 'Loading…' : st === 'error' ? 'Try again' : 'Show them', onclick: loadCommunity }) : null,
      h('button', { class: 'btn small ghost', type: 'button', html: `${icon('up')}<span>Share yours</span>`, onclick: () => { L.cat = 'mine'; renderLibrary(); toast('Open one of your packs and press “Post to the store”.'); } })));
}

async function loadCommunity() {
  if (L.communityState === 'loading') return;
  L.communityState = 'loading';
  renderLibGrid();
  try {
    const res = await fetch(COMMUNITY_INDEX, { cache: 'no-store' });
    if (!res.ok) throw new Error(res.status);
    const idx = await res.json();
    L.community = (idx.packs || []).filter((p) => p && p.id && p.name && p.file)
      .map((p) => ({ ...p, likes: Math.max(0, Number(p.likes) || 0), issue: Number(p.issue) || 0, author: /^[A-Za-z0-9-]{1,39}$/.test(p.author || '') ? p.author : '', _summary: true, id: `community-${p.id}` }))
      .sort((a, b) => b.likes - a.likes || String(b.created || '').localeCompare(String(a.created || '')));
    L.communityState = 'done';
  } catch {
    L.communityState = 'error';
  }
  renderLibGrid();
}

async function openPackFrom(p) {
  if (!p._summary) return openPack(p, { origin: p._origin });
  try {
    const url = new URL(p.file, COMMUNITY_INDEX).href;
    const res = await fetch(url, { cache: 'no-store' });
    if (!res.ok) throw new Error(res.status);
    const { pack, problems } = checkPack(await res.json(), { keysOnly: true });
    pack.id = p.id;
    openPack(pack, { origin: 'community', problems });
  } catch (e) {
    toast(`Couldn’t open that pack (${e.message || e}).`, { kind: 'warn' });
  }
}

// ------------------------------------------------------------------ one pack: pick what to add

let PK = null;
function openPack(pack, { origin = 'builtin', problems = [] } = {}) {
  if (E) closeEditor();
  if (SETTINGS_OPEN) closeSettings();
  const items = packItems(pack);
  const sel = new Set();
  if (isRemap(pack)) {
    for (const x of items) {
      if (x.s.off || x.it.off) continue;
      // From outside Cat Key, a shortcut that opens a program or types text is never ticked for you.
      if (origin !== 'builtin' && (x.it.launch || x.it.text != null)) continue;
      const r = itemRule(pack, x.it);
      if (!inList(r)) sel.add(x.key);
    }
  }
  PK = { pack, origin, problems, sel, q: '', favOnly: false, last: null };
  const sheet = $('#packsheet');
  sheet.hidden = false;
  renderPack();
  $('#scrim').classList.add('on');
  requestAnimationFrame(() => sheet.classList.add('on'));
}

function closePack() {
  if (!PK) return;
  PK = null;
  const sheet = $('#packsheet');
  sheet.classList.remove('on');
  if (!E && !SETTINGS_OPEN) $('#scrim').classList.remove('on');
  setTimeout(() => { if (!PK) { sheet.hidden = true; sheet.textContent = ''; } }, 260);
}

function packClash(r) {
  return clashFor(r, rules());
}

function pkRow(x) {
  const { pack, sel } = PK;
  const it = x.it;
  if (!isRemap(pack)) {
    const keys = itemKeys(it);
    return h('div', { class: 'pk-row sheet-row' },
      h('span', { class: 'from' }, capsEl(keys)),
      h('span', { class: 'nm' }, it.fav ? h('span', { class: 'star', title: 'Pro pick', html: icon('star') }) : null, h('span', { text: it.name }),
        it.note ? h('small', { text: ` · ${it.note}` }) : null),
      h('button', { class: 'btn small ghost', type: 'button', title: 'Pick your own keys that do this',
        html: `${icon('edit')}<span>Use my keys</span>`, onclick: () => useMyKeys(pack, it) }));
  }
  const r = itemRule(pack, it);
  const has = inList(r);
  const clash = !has && packClash(r);
  const on = sel.has(x.key);
  let to;
  if (r.action.type === 'keys') to = capsEl(r.action.keys, { to: true });
  else if (r.action.type === 'launch') to = h('span', { class: 'nm', title: r.action.target, text: `Opens ${String(r.action.target).slice(0, 90)}` });
  else if (r.action.type === 'text') to = h('span', { class: 'nm', title: r.action.text, text: `Types: ${String(r.action.text).slice(0, 60)}` });
  else to = h('span', { class: 'nm', text: 'Does nothing (blocked)' });
  const status = has ? h('span', { class: 'pk-st ok', html: `${icon('check')}<span>In your list</span>` })
    : clash ? h('span', { class: 'pk-st warn', title: `You already use ${K.plain(r.trigger)} for “${ruleName(clash)}”. This one comes in switched off.`, html: `${icon('info')}<span>Keys in use</span>` })
    : null;
  const cb = h('input', { type: 'checkbox', class: 'cb', checked: on && !has, disabled: has, 'aria-label': `Add ${it.name}` });
  const row = h('label', { class: `pk-row${has ? ' has' : ''}${on && !has ? ' on' : ''}` },
    cb,
    h('span', { class: 'from' }, capsEl(r.trigger)),
    h('span', { class: 'mini-arrow', 'aria-hidden': 'true', text: '→' }),
    h('span', { class: 'to' }, to),
    h('span', { class: 'nm' }, it.fav ? h('span', { class: 'star', title: 'Pro pick', html: icon('star') }) : null,
      h('span', { text: it.name }), it.note ? h('small', { text: ` · ${it.note}` }) : null,
      r.scope.mode !== 'all' ? h('small', { class: 'sc', text: ` · ${scopeText(r.scope)}` }) : null),
    status);
  cb.addEventListener('click', (e) => {
    const keys = pkVisible().filter((y) => !inList(itemRule(pack, y.it))).map((y) => y.key);
    if (e.shiftKey && PK.last && keys.includes(PK.last)) {
      const [a, b] = [keys.indexOf(PK.last), keys.indexOf(x.key)].sort((m, n) => m - n);
      for (const k of keys.slice(a, b + 1)) (cb.checked ? sel.add(k) : sel.delete(k));
    } else if (cb.checked) sel.add(x.key);
    else sel.delete(x.key);
    PK.last = x.key;
    renderPack(true);
  });
  return row;
}

function pkVisible() {
  const { pack, q, favOnly } = PK;
  const words = q.trim().toLowerCase().split(/\s+/).filter(Boolean);
  return packItems(pack).filter((x) => (!favOnly || x.it.fav) && (!words.length || words.every((w) =>
    [x.it.name, x.it.note || '', x.s.name, K.plain(x.it.press ? combo(x.it.press) : itemKeys(x.it)), x.it.does ? K.plain(combo(x.it.does)) : ''].join(' ').toLowerCase().includes(w))));
}

function renderPack(keepScroll = false) {
  if (!PK) return;
  const { pack, origin, problems, sel } = PK;
  const sheet = $('#packsheet');
  const prevScroll = $('#pk-body')?.scrollTop || 0;
  const hadFocus = document.activeElement?.id === 'pk-search';
  sheet.textContent = '';
  const remap = isRemap(pack);
  const visible = pkVisible();
  const addable = visible.filter((x) => !inList(itemRule(pack, x.it)));
  const total = packItems(pack).length;
  const chosen = remap ? [...sel].length : 0;
  const have = packHave(pack);
  const appNm = packAppName(pack);
  const sources = (pack.sources || []).filter((s) => /^https:\/\//.test(s.url || ''));
  sheet.append(h('div', { class: 'sheet-head' },
    libTile(pack, 'pk-ico'),
    h('div', { style: { flex: '1', minWidth: '0' } },
      h('h1', { id: 'pk-title', text: pack.name }),
      h('p', { text: [pack.description, appNm && !pack.description?.includes(appNm) ? `Works in ${appNm}.` : ''].filter(Boolean).join(' ') })),
    h('button', { class: 'tbtn', 'aria-label': 'Close', html: icon('x'), onclick: closePack })));
  const search = h('input', { id: 'pk-search', class: 'field', type: 'search', placeholder: 'Find in this pack', value: PK.q, autocomplete: 'off',
    oninput: (e) => { PK.q = e.target.value; renderPack(true); } });
  const tools = h('div', { class: 'pk-tools' },
    h('label', { class: 'search' }, h('span', { html: icon('search') }), search),
    h('button', { class: `chipbtn${PK.favOnly ? ' on' : ''}`, type: 'button', 'aria-pressed': String(PK.favOnly), html: `${icon('star')}<span>Pro picks</span>`,
      onclick: () => { PK.favOnly = !PK.favOnly; renderPack(true); } }),
    remap ? h('button', { class: 'btn small ghost', type: 'button', text: 'Select all', onclick: () => { addable.forEach((x) => sel.add(x.key)); renderPack(true); } }) : null,
    remap ? h('button', { class: 'btn small ghost', type: 'button', text: 'Select none', onclick: () => { visible.forEach((x) => sel.delete(x.key)); renderPack(true); } }) : null);
  const body = h('div', { class: 'sheet-body', id: 'pk-body' }, tools);
  if (problems.length) {
    body.append(h('div', { class: 'pk-problems' }, h('b', { text: `${problems.length} line${problems.length === 1 ? '' : 's'} skipped:` }),
      h('ul', {}, ...problems.slice(0, 8).map((m) => h('li', { text: m }))), problems.length > 8 ? h('div', { text: `…and ${problems.length - 8} more.` }) : null));
  }
  if (!remap) body.append(h('p', { class: 'hint pk-hint', text: `These are ${appNm || 'the app'}’s own shortcuts: they already work. Learn them, or press “Use my keys” to do one with keys you like better.` }));
  const bySection = new Map();
  for (const x of visible) {
    if (!bySection.has(x.si)) bySection.set(x.si, []);
    bySection.get(x.si).push(x);
  }
  for (const [si, list] of bySection) {
    const s = pack.sections[si];
    const secAdd = list.filter((x) => !inList(itemRule(pack, x.it)));
    const allOn = remap && secAdd.length && secAdd.every((x) => sel.has(x.key));
    body.append(h('div', { class: 'pk-sec' },
      h('div', { class: 'pk-sec-head' },
        remap && secAdd.length ? h('input', { type: 'checkbox', class: 'cb', checked: allOn, 'aria-label': `Select all in ${s.name}`,
          onclick: (e) => { secAdd.forEach((x) => (e.target.checked ? sel.add(x.key) : sel.delete(x.key))); renderPack(true); } }) : null,
        h('b', { text: s.name }), h('span', { class: 'n', text: String(list.length) }),
        s.off ? h('span', { class: 'lib-badge', text: 'Optional' }) : null),
      s.note ? h('div', { class: 'pk-note', text: s.note }) : null,
      h('div', { class: 'pk-rows' }, ...list.map(pkRow))));
  }
  if (!visible.length) body.append(h('p', { class: 'hint', text: 'Nothing matches. Try another word.' }));
  if (sources.length) {
    body.append(h('div', { class: 'pk-sources' }, h('span', { text: 'Sources: ' }),
      ...sources.map((s, i) => [i ? ', ' : '', h('a', { href: '#', text: s.title || s.url, onclick: (e) => { e.preventDefault(); invoke('open_link', { url: s.url }).catch(() => {}); } })])));
  }
  const saved = origin === 'mine';
  const foot = h('div', { class: 'sheet-foot' },
    h('button', { class: 'btn ghost', type: 'button', title: 'Copy a code anyone can paste into Cat Key', html: `${icon('link')}<span>Share code</span>`, onclick: () => copyShareCode(pack) }),
    h('button', { class: 'btn ghost', type: 'button', html: `${icon('up')}<span>Export</span>`, onclick: () => exportPack(pack) }),
    origin !== 'builtin' && !saved ? h('button', { class: 'btn ghost', type: 'button', html: `${icon('down')}<span>Keep in my Library</span>`, onclick: () => savePack(pack) }) : null,
    saved ? h('button', { class: 'btn ghost danger', type: 'button', html: `${icon('trash')}<span>Remove from Library</span>`, onclick: () => deletePack(pack) }) : null,
    origin === 'mine' || origin === 'new' ? h('button', { class: 'btn ghost', type: 'button', title: 'Share it with everyone: it shows with your GitHub name', html: `${icon('globe')}<span>Post to the store</span>`, onclick: () => postPack(pack) }) : null,
    trainItems(pack).length ? h('button', { class: 'btn ghost', type: 'button', html: `${icon('target')}<span>Train</span>`, onclick: () => { closePack(); setView('train'); startTrain(pack); } }) : null,
    h('span', { class: 'spacer' }),
    remap && have.length ? h('button', { class: 'btn ghost', type: 'button', text: `Remove ${have.length} from my list`, onclick: () => removePackRules(pack) }) : null,
    remap
      ? h('button', { class: 'btn primary', id: 'pk-add', type: 'button', disabled: !chosen, html: `${icon('plus')}<span>${chosen ? `Add ${chosen} shortcut${chosen === 1 ? '' : 's'}` : 'Pick some to add'}</span>`, onclick: (e) => addFromPack(e.currentTarget) })
      : h('button', { class: 'btn primary', type: 'button', text: 'Done', onclick: closePack }));
  sheet.append(body, foot);
  if (remap) foot.prepend(h('span', { class: 'pk-count', text: `${chosen} of ${total} picked` }));
  if (keepScroll) $('#pk-body').scrollTop = prevScroll;
  if (hadFocus) { const s2 = $('#pk-search'); s2.focus(); s2.setSelectionRange(s2.value.length, s2.value.length); }
}

async function addFromPack(btn) {
  if (!PK) return;
  const { pack, sel } = PK;
  const fresh = [];
  let clashes = 0;
  for (const x of packItems(pack)) {
    if (!sel.has(x.key)) continue;
    const r = itemRule(pack, x.it);
    if (inList(r) || !r.trigger) continue;
    r.enabled = !clashFor(r, [...rules(), ...fresh]);
    if (!r.enabled) clashes++;
    fresh.push(r);
  }
  if (!fresh.length) return;
  if (btn) { const rc = btn.getBoundingClientRect(); confetti(rc.left + rc.width / 2, rc.top); }
  fresh.forEach((r) => markFresh(r.id));
  sounds.saved();
  closePack();
  await commit({ ...S.config, rules: [...rules(), ...fresh] });
  hero.react(1300);
  const n = fresh.length;
  toast(`Added ${n} shortcut${n === 1 ? '' : 's'} from “${pack.name}”.` + (clashes ? ` ${clashes} came in switched off: you already use those keys.` : ''),
    { kind: clashes ? 'warn' : 'ok', ms: 8000, action: { label: 'Undo', fn: () => commit({ ...S.config, rules: rules().filter((r) => !fresh.some((f) => f.id === r.id)) }) } });
}

function removePackRules(pack) {
  const before = rules();
  const gone = new Set(packHave(pack).map((r) => r.id));
  if (!gone.size) return;
  sounds.off();
  commit({ ...S.config, rules: before.filter((r) => !gone.has(r.id)) });
  renderPack(true);
  toast(`Removed ${gone.size} shortcut${gone.size === 1 ? '' : 's'} from “${pack.name}”.`, { ms: 8000, action: { label: 'Undo', fn: () => commit({ ...S.config, rules: before }) } });
}

function useMyKeys(pack, it) {
  const draft = { id: newId(), enabled: true, name: it.name, trigger: '', action: { type: 'keys', keys: itemKeys(it) }, scope: itemScope(pack, it), source: pack.id || '' };
  closePack();
  setTimeout(() => openEditor(draft, { isNew: true }), 120);
}

function stripPack(pack) {
  const out = {};
  for (const [k, v] of Object.entries(pack)) if (!k.startsWith('_')) out[k] = v;
  return { format: 'catkey-pack', version: 1, ...out };
}

async function savePack(pack) {
  const clean = stripPack(pack);
  if (!clean.id || L.data?.PACKS.some((p) => p.id === clean.id) || (S.config.packs || []).some((p) => p.id === clean.id)) clean.id = `my-${slug(clean.name)}-${Math.random().toString(36).slice(2, 6)}`;
  await commit({ ...S.config, packs: [...(S.config.packs || []), clean] });
  if (PK) { PK.pack = clean; PK.origin = 'mine'; renderPack(true); }
  toast(`“${clean.name}” is in your Library now (under Yours).`);
}

async function deletePack(pack) {
  if (!(await confirmBox(`Remove “${pack.name}” from your Library?`, 'Shortcuts you already added from it stay in your list.', 'Remove', true))) return;
  const before = S.config.packs || [];
  closePack();
  await commit({ ...S.config, packs: before.filter((p) => p.id !== pack.id) });
  toast(`Removed “${pack.name}”.`, { action: { label: 'Undo', fn: () => commit({ ...S.config, packs: before }) } });
}

const slug = (s) => String(s || 'pack').toLowerCase().normalize('NFKD').replace(/[^\w\s-]/g, '').trim().replace(/[\s_]+/g, '-').slice(0, 40) || 'pack';

async function exportPack(pack) {
  try {
    if (await invoke('save_text', { name: `${slug(pack.name)}.catkey.json`, text: JSON.stringify(stripPack(pack), null, 2) })) toast('Exported. Anyone can import that file into Cat Key.');
  } catch (e) { toast(String(e), { kind: 'err' }); }
}

// ------------------------------------------------------------------ share codes: a whole pack as one line of text

const b64url = (bytes) => { let s = ''; for (const b of bytes) s += String.fromCharCode(b); return btoa(s).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, ''); };
const unb64url = (s) => Uint8Array.from(atob(s.replace(/-/g, '+').replace(/_/g, '/') + '==='.slice((s.length + 3) % 4)), (c) => c.charCodeAt(0));
async function pipe(bytes, stream) { return new Uint8Array(await new Response(new Blob([bytes]).stream().pipeThrough(stream)).arrayBuffer()); }

async function shareCodeFor(obj) {
  const raw = new TextEncoder().encode(JSON.stringify(obj));
  return `CK1:${b64url(await pipe(raw, new CompressionStream('deflate-raw')))}`;
}
async function readShareCode(code) {
  const m = String(code).trim().match(/CK1:([A-Za-z0-9_-]+)/);
  if (!m) throw new Error('That isn’t a Cat Key share code (they start with CK1:).');
  const bytes = await pipe(unb64url(m[1]), new DecompressionStream('deflate-raw'));
  return new TextDecoder().decode(bytes);
}

async function copyShareCode(pack) {
  try {
    const code = await shareCodeFor(stripPack(pack));
    await navigator.clipboard.writeText(code);
    toast(`Share code copied (${code.length.toLocaleString()} characters). Paste it in a message; the other person pastes it into Cat Key.`, { ms: 7000 });
  } catch (e) { toast(`Couldn’t make a share code: ${e.message || e}`, { kind: 'err' }); }
}

async function pasteShareCode() {
  let text = '';
  try { text = await navigator.clipboard.readText(); } catch { /* ask instead */ }
  if (!/CK1:/.test(text)) text = await promptBox('Paste a share code', 'Share codes start with CK1:. Paste the whole thing.', '', 'Open') || '';
  if (!text) return;
  importText(text, 'share code');
}

// ------------------------------------------------------------------ importing anything: packs, AI answers, whole setups, PowerToys

const KEY_SET = new Set([...K.KEY_GROUPS.flatMap(([, ks]) => ks), 'Clear', 'Kana', 'Kanji', 'Convert', 'NonConvert', 'Select', 'Print', 'Execute', 'Help', 'Sleep', 'NumSeparator', 'LaunchMedia', 'BrowserStop', 'BrowserFavorites', 'Oem8', 'MediaStop']);
const KEY_ALIAS = { '[': 'LBracket', ']': 'RBracket', '\\': 'Backslash', '/': 'Slash', ',': 'Comma', '.': 'Period', '`': 'Backtick', '~': 'Backtick', '=': 'Equals', '-': 'Minus', ';': 'Semicolon', "'": 'Quote',
  plus: 'Equals', del: 'Delete', escape: 'Esc', esc: 'Esc', return: 'Enter', enter: 'Enter', space: 'Space', spacebar: 'Space', backspace: 'Backspace', tab: 'Tab', capslock: 'CapsLock', caps: 'CapsLock',
  pgup: 'PageUp', pageup: 'PageUp', pgdn: 'PageDown', pagedown: 'PageDown', home: 'Home', end: 'End', insert: 'Insert', ins: 'Insert', delete: 'Delete', forwarddelete: 'Delete',
  left: 'Left', right: 'Right', up: 'Up', down: 'Down', arrowleft: 'Left', arrowright: 'Right', arrowup: 'Up', arrowdown: 'Down', '←': 'Left', '→': 'Right', '↑': 'Up', '↓': 'Down',
  printscreen: 'PrintScreen', prtsc: 'PrintScreen', grave: 'Backtick', backquote: 'Backtick', tilde: 'Backtick', bracketleft: 'LBracket', leftbracket: 'LBracket', bracketright: 'RBracket', rightbracket: 'RBracket',
  comma: 'Comma', period: 'Period', dot: 'Period', slash: 'Slash', backslash: 'Backslash', minus: 'Minus', hyphen: 'Minus', equal: 'Equals', equals: 'Equals', semicolon: 'Semicolon', quote: 'Quote', apostrophe: 'Quote' };
const MOD_ALIAS = { mod: 'Mod', cmdorctrl: 'Mod', commandorcontrol: 'Mod', opt: 'Opt', option: 'Opt', '⌥': 'Opt', alt: 'Alt', cmd: 'Cmd', command: 'Cmd', '⌘': 'Cmd', meta: 'Win', super: 'Win', win: 'Win', windows: 'Win',
  ctrl: 'Ctrl', control: 'Ctrl', ctl: 'Ctrl', '⌃': 'Ctrl', shift: 'Shift', '⇧': 'Shift', lctrl: 'LCtrl', rctrl: 'RCtrl', lalt: 'LAlt', ralt: 'RAlt', lshift: 'LShift', rshift: 'RShift', lwin: 'LWin', rwin: 'RWin' };

/** Tidy one combo ("cmd + shift + [") into Cat Key's spelling ("Cmd+Shift+LBracket"). */
function tidyCombo(str) {
  if (typeof str !== 'string' || !str.trim()) return { error: 'empty keys' };
  let s = str.trim().replace(/\s*\+\s*/g, '+');
  let plusKey = false;
  if (/\+\+$/.test(s) || s === '+') { plusKey = true; s = s.replace(/\+?\+$/, ''); }
  if (/\s/.test(s)) return { error: `“${str}” looks like two shortcuts in a row; Cat Key takes one at a time` };
  const parts = s ? s.split('+') : [];
  let key = plusKey ? 'Equals' : parts.pop();
  const mods = [];
  for (const m of parts) {
    const mm = MOD_ALIAS[m.toLowerCase()];
    if (!mm) return { error: `“${m}” isn’t a modifier (use Mod, Opt, Shift, Ctrl…)` };
    if (!mods.includes(mm)) mods.push(mm);
  }
  if (/^[a-z0-9]$/i.test(key)) key = key.toUpperCase();
  else if (/^f([1-9]|1\d|2[0-4])$/i.test(key)) key = key.toUpperCase();
  else if (/^num(pad)?\s*\d$/i.test(key)) key = `Num${key.slice(-1)}`;
  else if (KEY_ALIAS[key] || KEY_ALIAS[key.toLowerCase()]) key = KEY_ALIAS[key] || KEY_ALIAS[key.toLowerCase()];
  else if (MOD_ALIAS[key.toLowerCase()] && !mods.length) key = { Ctrl: 'LCtrl', Alt: 'LAlt', Shift: 'LShift', Win: 'LWin', Cmd: 'LWin', Opt: 'LAlt' }[MOD_ALIAS[key.toLowerCase()]] || key;
  if (!KEY_SET.has(key)) return { error: `unknown key “${key}”` };
  return { value: [...mods, key].join('+') };
}

/** Read a pack from anywhere (file, share code, AI answer): keep what's usable, list what isn't. */
function checkPack(raw, { keysOnly = false } = {}) {
  const problems = [];
  const src = raw && typeof raw === 'object' ? raw : {};
  let sections = Array.isArray(src.sections) ? src.sections : [];
  if (!sections.length && Array.isArray(src.shortcuts || src.items)) sections = [{ name: 'Shortcuts', items: src.shortcuts || src.items }];
  const cheat = src.kind === 'cheatsheet' || (!src.kind && sections.some((s) => (s.items || []).some((i) => i && i.keys && !i.press)));
  const out = [];
  for (const [si, s] of sections.entries()) {
    const items = [];
    for (const [ii, it] of (Array.isArray(s?.items) ? s.items : []).entries()) {
      const at = `${s?.name || `Section ${si + 1}`}, line ${ii + 1}${it?.name ? ` (${it.name})` : ''}`;
      if (!it || typeof it !== 'object') { problems.push(`${at}: not a shortcut`); continue; }
      const x = { name: String(it.name || '').slice(0, 80) };
      const field = (k) => { const t = tidyCombo(it[k]); if (t.error) { problems.push(`${at}: ${t.error}`); return null; } return t.value; };
      if (cheat) {
        x.keys = field('keys'); if (!x.keys) continue;
        if (it.mac) { const t = tidyCombo(it.mac); if (!t.error) x.mac = t.value; }
      } else {
        x.press = field('press'); if (!x.press) continue;
        if (it.does != null) { x.does = field('does'); if (!x.does) continue; }
        // Packs from the store may only remap keys: never open a program or type text.
        else if (keysOnly && (it.launch || it.text != null)) { problems.push(`${at}: store packs can only remap keys, so this one was left out`); continue; }
        else if (it.launch) x.launch = String(it.launch);
        else if (it.text != null) x.text = String(it.text);
        else if (it.block) x.block = true;
        else { problems.push(`${at}: says what to press but not what it does`); continue; }
        if (x.does && x.does === x.press) { problems.push(`${at}: presses and does the same keys`); continue; }
      }
      if (!x.name) x.name = cheat ? K.plain(combo(x.keys)) : x.does ? `${K.plain(combo(x.press))} → ${K.plain(combo(x.does))}` : K.plain(combo(x.press));
      for (const k of ['only', 'except']) if (it[k]) x[k] = [].concat(it[k]).map(String);
      if (it.fav) x.fav = true;
      if (it.off) x.off = true;
      if (it.note) x.note = String(it.note).slice(0, 140);
      if (typeof it.demo === 'string' && it.demo.length <= 20000 && /<svg[\s>]/i.test(it.demo)) x.demo = it.demo;
      if (it.platform && ['windows', 'mac', 'both'].includes(it.platform)) x.platform = it.platform;
      items.push(x);
    }
    if (items.length) out.push({ name: String(s?.name || `Section ${si + 1}`).slice(0, 60), items, ...(s?.off ? { off: true } : {}), ...(s?.note ? { note: String(s.note).slice(0, 200) } : {}) });
  }
  const pack = {
    format: 'catkey-pack', version: 1,
    id: typeof src.id === 'string' && /^[a-z0-9-]{2,60}$/.test(src.id) ? src.id : '',
    name: String(src.name || 'Imported pack').slice(0, 60),
    kind: cheat ? 'cheatsheet' : 'remap',
    category: LIB_CATS.some(([c]) => c === src.category) ? src.category : 'work',
    platform: ['windows', 'mac', 'both'].includes(src.platform) ? src.platform : 'both',
    description: String(src.description || '').slice(0, 300),
    author: String(src.author || '').slice(0, 60),
    sections: out,
  };
  if (typeof src.app === 'string') pack.app = src.app.slice(0, 60);
  if (src.apps && typeof src.apps === 'object') pack.apps = { windows: [].concat(src.apps.windows || []).map(String), mac: [].concat(src.apps.mac || []).map(String) };
  if (Array.isArray(src.sources)) pack.sources = src.sources.filter((x) => x && /^https:\/\//.test(x.url || '')).slice(0, 12).map((x) => ({ title: String(x.title || x.url).slice(0, 120), url: x.url }));
  if (Array.isArray(src.tags)) pack.tags = src.tags.map(String).slice(0, 12);
  return { pack, problems };
}

/** Pull the JSON out of whatever was pasted: plain JSON, an AI answer with a ```json block, or a share code. */
async function parseAnything(text) {
  let t = String(text || '').trim();
  if (/CK1:[A-Za-z0-9_-]{8,}/.test(t)) t = await readShareCode(t);
  const fence = t.match(/```(?:json)?\s*([\s\S]*?)```/i);
  if (fence) t = fence[1].trim();
  try { return JSON.parse(t); } catch { /* try the outermost braces */ }
  const a = t.indexOf('{');
  const b = t.lastIndexOf('}');
  if (a >= 0 && b > a) return JSON.parse(t.slice(a, b + 1));
  throw new Error('There’s no Cat Key pack in there. Paste the whole answer, including the part in { }.');
}

async function importText(text, from = 'file') {
  let data;
  try { data = await parseAnything(text); } catch (e) { toast(e.message || String(e), { kind: 'warn', ms: 7000 }); return false; }
  if (Array.isArray(data) && data.some((x) => x && Array.isArray(x.sections))) data = { format: 'catkey-packs', packs: data };
  if (data && (data.format === 'catkey-packs' || (Array.isArray(data.packs) && !data.rules && !data.sections))) return importPackBundle(data.packs, from);
  if (data && (data.format === 'catkey-profile' || (Array.isArray(data.rules) && !data.sections))) return importProfile(data);
  if (data && (data.format === 'catkey-cat' || (data.colors && !data.sections && !data.rules))) return importCat(data);
  if (data && (data.remapKeys || data.remapShortcuts || data.properties?.remapKeys || data.properties?.remapShortcuts)) {
    try { return mergeRules(await invoke('powertoys_rules', { text: JSON.stringify(data) }), 'PowerToys'); } catch (e) { toast(String(e), { kind: 'warn' }); return false; }
  }
  const { pack, problems } = checkPack(data);
  if (!pack.sections.length) {
    toast(problems.length ? `Nothing usable in that ${from}: ${problems[0]}.` : `There are no shortcuts in that ${from}.`, { kind: 'warn', ms: 8000 });
    return false;
  }
  setView('library');
  openPack(pack, { origin: 'new', problems });
  return true;
}

/** Several packs in one answer (from "Your apps"): all of them go into the Library, under Yours. */
async function importPackBundle(list, from = 'answer') {
  const good = [];
  let empty = 0;
  for (const raw of Array.isArray(list) ? list : []) {
    const { pack } = checkPack(raw);
    if (pack.sections.length) good.push(pack); else empty++;
  }
  if (!good.length) { toast(`Nothing usable in that ${from}: no pack had shortcuts Cat Key can read.`, { kind: 'warn', ms: 8000 }); return false; }
  await libData().catch(() => null);
  const before = S.config.packs || [];
  const taken = new Set([...before.map((p) => p.id), ...(L.data?.PACKS || []).map((p) => p.id)]);
  const added = good.map((p) => {
    const c = stripPack(p);
    if (!c.id || taken.has(c.id)) c.id = `my-${slug(c.name)}-${Math.random().toString(36).slice(2, 6)}`;
    taken.add(c.id);
    return c;
  });
  await commit({ ...S.config, packs: [...before, ...added] });
  if (AI.multi) { AI.multi = null; SCAN.pick.clear(); }
  L.cat = 'mine';
  setView('library');
  renderLibrary();
  const names = added.map((p) => p.app || p.name);
  toast(`${added.length} new pack${added.length === 1 ? '' : 's'} in your Library, under Yours: ${names.join(', ')}.${empty ? ` ${empty} came back empty.` : ''}`,
    { ms: 9000, action: { label: 'Undo', fn: () => commit({ ...S.config, packs: before }).then(() => { if (S.view === 'library') renderLibrary(); }) } });
  return true;
}

async function importFile() {
  try {
    const f = await invoke('open_text_file');
    if (f) await importText(f.text, 'file');
  } catch (e) { toast(String(e), { kind: 'warn' }); }
}

async function mergeRules(incoming, label) {
  const fresh = [];
  let clashes = 0;
  for (const x of incoming || []) {
    const r = { ...clone(x), id: newId() };
    if (inList(r)) continue;
    r.enabled = r.enabled !== false && !clashFor(r, [...rules(), ...fresh]);
    if (!r.enabled) clashes++;
    fresh.push(r);
  }
  if (!fresh.length) { toast(`Nothing new from ${label}: you have all of it already.`); return false; }
  fresh.forEach((r) => markFresh(r.id));
  await commit({ ...S.config, rules: [...rules(), ...fresh] });
  setView('shortcuts');
  toast(`Added ${fresh.length} shortcut${fresh.length === 1 ? '' : 's'} from ${label}.` + (clashes ? ` ${clashes} came in switched off: you already use those keys.` : ''),
    { kind: clashes ? 'warn' : 'ok', ms: 8000, action: { label: 'Undo', fn: () => commit({ ...S.config, rules: rules().filter((r) => !fresh.some((f) => f.id === r.id)) }) } });
  return true;
}

// ------------------------------------------------------------------ whole setup (profile): move to another PC or Mac

function exportProfileData() {
  return {
    format: 'catkey-profile', version: 1, platform: PLAT(), app: `Cat Key ${S.status.version || ''}`.trim(), exported: new Date().toISOString().slice(0, 10),
    enabled: S.config.enabled, rules: rules(), templates: S.config.templates || [], packs: S.config.packs || [], settings: S.config.settings,
  };
}

async function exportProfile() {
  try {
    if (await invoke('save_text', { name: `Cat Key setup ${new Date().toISOString().slice(0, 10)}.json`, text: JSON.stringify(exportProfileData(), null, 2) })) {
      toast('Saved your whole setup. Import it on any PC or Mac with Cat Key.');
    }
  } catch (e) { toast(String(e), { kind: 'err' }); }
}

/** Windows' Ctrl is the Mac's ⌘ (Cat Key writes ⌘ as Win): swap the two families. */
function crossCombo(str) {
  return String(str || '').split('+').map((t) => t.replace(/^(L|R)?(Ctrl|Win)$/, (_, side, fam) => `${side || ''}${fam === 'Ctrl' ? 'Win' : 'Ctrl'}`)).join('+');
}
function crossApps(apps, to) {
  const from = to === 'mac' ? 'windows' : 'mac';
  const out = [];
  for (const a of apps || []) {
    const hit = Object.values(L.data?.APPS || {}).find((x) => (x[from] || []).some((y) => y.toLowerCase() === String(a).toLowerCase()));
    if (!hit || !(hit[to] || []).length) return null;
    out.push(...hit[to]);
  }
  return [...new Set(out)];
}

async function importProfile(data) {
  await libData().catch(() => {});
  const from = data.platform === 'mac' ? 'mac' : 'windows';
  const to = PLAT();
  let incoming = Array.isArray(data.rules) ? data.rules : [];
  let dropped = 0;
  if (from !== to) {
    const next = [];
    for (const r of incoming) {
      if (SWITCHERS.has(r.source)) { dropped++; continue; }
      const x = clone(r);
      x.trigger = crossCombo(x.trigger);
      if (x.action?.type === 'keys') x.action.keys = crossCombo(x.action.keys);
      if (x.action?.type === 'launch') { dropped++; continue; } // programs differ between systems
      if (x.scope?.mode !== 'all' && x.scope?.apps?.length) {
        const apps = crossApps(x.scope.apps, to);
        if (!apps) { dropped++; continue; }
        x.scope.apps = apps;
      }
      next.push(x);
    }
    incoming = next;
  }
  const tpls = (data.templates || []).filter((t) => t && !t.builtin);
  const packs = (data.packs || []).filter((p) => p && p.sections && !(S.config.packs || []).some((q) => q.id === p.id));
  const sys = from !== to ? ` It comes from a ${from === 'mac' ? 'Mac' : 'Windows PC'}, so ${cat()} translates ⌘ and Ctrl for this ${to === 'mac' ? 'Mac' : 'PC'}${dropped ? ` and leaves out ${dropped} that only make sense there` : ''}.` : '';
  const choice = await choiceBox('Import this setup?', `${incoming.length} shortcut${incoming.length === 1 ? '' : 's'}, ${tpls.length} template${tpls.length === 1 ? '' : 's'} and ${packs.length} saved pack${packs.length === 1 ? '' : 's'}.${sys}`,
    [['cancel', 'Cancel', 'ghost'], ['replace', 'Replace mine', ''], ['add', 'Add to mine', 'primary']]);
  if (!choice || choice === 'cancel') return false;
  const before = S.config;
  if (choice === 'replace') {
    const next = { ...S.config, rules: incoming.map((r) => ({ ...r, id: newId() })), templates: tpls, packs: [...(S.config.packs || []), ...packs] };
    if (data.settings && from === to) next.settings = { ...S.config.settings, ...data.settings };
    await commit(next);
    setView('shortcuts');
    toast(`Your setup is now the imported one (${next.rules.length} shortcuts).`, { ms: 8000, action: { label: 'Undo', fn: () => commit(before) } });
    return true;
  }
  const names = new Set((S.config.templates || []).map((t) => t.name.toLowerCase()));
  await commit({ ...S.config, templates: [...(S.config.templates || []), ...tpls.filter((t) => !names.has(String(t.name).toLowerCase())).map((t) => ({ ...t, id: '' }))], packs: [...(S.config.packs || []), ...packs] });
  return mergeRules(incoming, 'that setup');
}

function choiceBox(title, text, choices) {
  return new Promise((resolve) => {
    const scrim = h('div', { class: 'dialog-scrim' });
    const done = (v) => { scrim.remove(); box.remove(); DIALOG = null; resolve(v); };
    const box = h('div', { class: 'dialog', role: 'alertdialog', 'aria-modal': 'true' },
      h('h2', { text: title }), h('p', { text }),
      h('div', { class: 'row wrap' }, ...choices.map(([v, label, cls]) => h('button', { class: `btn ${cls}`, type: 'button', text: label, onclick: () => done(v) }))));
    DIALOG = (yes) => done(yes ? choices[choices.length - 1][0] : null);
    scrim.onclick = () => done(null);
    layer().append(scrim, box);
    box.querySelector('.btn.primary')?.focus();
  });
}

// ------------------------------------------------------------------ make a pack with any AI (Cat Key writes the request; you bring the AI)

const AI = { want: '', wants: {}, kind: 'cheatsheet', app: '', plat: null, catName: '', answer: '', showPrompt: false, context: true, waiting: false, seq: 0, poll: null, until: 0 };
/** Switch what's being made; each kind keeps its own description. */
function setAiKind(v) {
  if (AI.kind === v) return;
  AI.wants[AI.kind] = AI.want;
  AI.kind = v;
  AI.want = AI.wants[v] || '';
}
const AI_KINDS = [
  ['cheatsheet', 'book', 'Learn an app', 'Its real shortcuts, checked by the AI, ready to train'],
  ['remap', 'swap', 'Remap my keys', 'Your own keys for an app’s actions'],
  ['cat', 'paw', 'Design a new cat', 'A cat of your own: its name, colours and gear'],
];
const AI_IDEAS = {
  cheatsheet: [['The Blender shortcuts pros use most', 'Blender'], ['Premiere Pro: the editing shortcuts top editors use', 'Premiere Pro'],
    ['Unreal Engine: moving around and building levels fast', 'Unreal Engine'], ['Figma shortcuts I should know', 'Figma']],
  remap: [['Make DaVinci Resolve feel like Premiere Pro', 'DaVinci Resolve'], ['One-hand editing in CapCut: everything on the left side of the keyboard', 'CapCut'],
    ['Mac-style shortcuts inside Excel', 'Excel']],
  cat: [['A sleepy grey cat with round glasses'], ['A tiny black ninja cat with a red headband'], ['A golden royal cat with a crown and a purple cape'],
    ['A very sad cat with big teary eyes'], ['A grumpy white cat who is unimpressed by everything']],
};

function catPrompt() {
  const want = AI.want.trim() || 'Surprise me: a cute, original cat.';
  const name = AI.catName.trim();
  const gear = GEAR.map((g) => `${g.id} (${g.name})`).join(', ');
  const taken = [...new Set(CATS.flatMap((c) => [c.name, c.full]).filter(Boolean))].join(', ');
  return [
    'You are designing a new cat mascot for Cat Key, a keyboard-shortcut app whose mascot is a cute chibi cat. Cat Key imports the JSON you write and draws the cat from it.',
    '',
    '## The cat I want',
    want,
    name ? `Its name: ${name}` : 'Its name: pick a short, catchy one that fits it.',
    '',
    '## How to do it well',
    `1. The cat is new, so its name must be new too: not one of Cat Key\u2019s own cats (${taken}).`,
    '2. Pick colours that work together and look good on both a dark and a light background. Fur and chest need contrast, and the eyes should pop.',
    '3. "stripes": true adds tabby stripes in a darker shade of the fur. "muzzle": true gives a muzzle in the chest colour. "ears": "fold" gives folded (Scottish Fold) ears.',
    `4. Optional "gear" (at most 3 pieces, one per body part), only from this list: ${gear}.`,
    '5. Optional extra colours in "colors" (hex): line (outline), ear (inside of the ears), blush, nose, stripe, tip (tail tip), whisker.',
    '6. "theme" sets the app\u2019s accent colour: "mochi" (pink), "kuro" (purple), "tora" (orange) or "sora" (blue).',
    '',
    '## Output',
    'Reply with exactly one JSON code block and nothing after it:',
    '```json',
    JSON.stringify({ format: 'catkey-cat', version: 1, name: name || 'Pixel', full: `${name || 'Pixel'} the Brave`, tag: 'Your cat', theme: 'tora',
      colors: { fur: '#F6B26B', belly: '#FFF6EC', eye: '#4CAF50', collar: '#C0392B' }, stripes: true, muzzle: true, ears: 'normal', gear: ['band-red'] }, null, 2),
    '```',
  ].join('\n');
}

function aiPrompt() {
  if (AI.kind === 'cat') return catPrompt();
  if (AI.kind === 'cheatsheet' && AI.multi?.length) return appsPrompt();
  const plat = AI.plat || PLAT();
  const platText = plat === 'both' ? 'both Windows and macOS' : plat === 'mac' ? 'macOS' : 'Windows';
  const want = AI.want.trim() || (AI.kind === 'remap' ? 'Useful shortcuts for this app.' : 'The shortcuts professionals use most.');
  const app = AI.app.trim();
  const remap = AI.kind === 'remap';
  return [
    'You are helping me make a keyboard-shortcut pack for Cat Key, a keyboard-remapping app for Windows and macOS. Cat Key imports the JSON you write.',
    '',
    '## What I want',
    want,
    `App: ${app || '(not tied to one app: works everywhere)'}`,
    `Pack type: ${remap ? 'remap (my own keys that trigger the app’s existing shortcuts)' : 'cheatsheet (the app’s own default shortcuts, to learn and to build on)'}`,
    `Computer: ${platText}`,
    '',
    '## How to do it well',
    `1. Research first. Check ${app ? `${app}’s` : 'the'} official keyboard-shortcut documentation for the current version, then trusted sources pros use (official manuals and help pages, well-known cheat sheets). If you can browse the web, do it. Never invent a shortcut: if you aren’t sure a default exists in the current version, leave it out.`,
    remap
      ? '2. Each entry says what I press ("press") and which of the app’s REAL default shortcuts Cat Key should send ("does"). Cat Key can only trigger actions that already have a default shortcut, so every "does" must be a real default. Choose "press" keys that are easy to reach and don’t replace something important in the app. Single letters are fine for tools (Cat Key pauses them while I type in a text box).'
      : '2. List the app’s real default shortcuts ("keys"), grouped into clear sections (tools, editing, view…), about 25–60 entries: the ones professionals really use, not every menu item. Mark the 10–15 most valuable with "fav": true.',
    '3. Names are short and plain, like a menu item: "Split clip at playhead". Add a "note" only when it helps (under 12 words).',
    '4. Do your due diligence: check every shortcut against the official documentation for the current version, drop anything you can\u2019t confirm, and cite your sources in "sources".',
    '5. Demos: for the 8\u201312 entries marked "fav", add "demo": a tiny animated SVG showing what the action does in this app (a clip on a timeline splitting in two, a vertex of a 3D cube being copied, a layer being duplicated\u2026). It\u2019s a symbol of the action, not a picture of the app. Rules: viewBox="0 0 240 120", under 1,800 characters, simple shapes, animated with SMIL (<animate>, <animateTransform>, repeatCount="indefinite"), single quotes inside the SVG so the JSON stays valid; no scripts, no images, no links, no CSS, and at most two short words of text.',
    '',
    '## Output',
    'Reply with exactly one JSON code block and nothing after it. Use this format:',
    '```json',
    JSON.stringify({
      format: 'catkey-pack', version: 1, name: remap ? 'Premiere keys in DaVinci Resolve' : 'Blender essentials', kind: remap ? 'remap' : 'cheatsheet',
      platform: plat === 'both' ? 'both' : plat, app: app || 'App name', description: 'One sentence about what this pack does.',
      apps: { windows: ['resolve.exe'], mac: ['com.blackmagic-design.DaVinciResolve'] },
      sources: [{ title: 'Official keyboard shortcuts', url: 'https://example.com/shortcuts' }],
      sections: [{ name: 'Editing', items: remap
        ? [{ name: 'Split clip at playhead', press: 'Mod+K', does: 'Mod+B', fav: true }, { name: 'Ripple delete', press: 'Shift+Delete', does: 'Shift+Backspace', note: 'Closes the gap' }]
        : [{ name: 'Split clip at playhead', keys: 'Mod+B', fav: true, demo: "<svg viewBox='0 0 240 120' xmlns='http://www.w3.org/2000/svg'><rect x='20' y='45' width='200' height='30' rx='6' fill='#7C6CF0'/><line x1='120' y1='30' x2='120' y2='90' stroke='#FF6FAE' stroke-width='4'><animate attributeName='y2' values='30;90;90' dur='1.6s' repeatCount='indefinite'/></line></svg>" }, { name: 'Ripple delete', keys: 'Shift+Delete', mac: 'Shift+Backspace' }] }],
    }, null, 2),
    '```',
    '',
    ...keyNameRules(),
    ...(remap && AI.context ? aiContext() : []),
  ].join('\n');
}

/** How Cat Key spells keys: the same for every request. */
function keyNameRules() {
  return [
    '## Key names (exact spelling)',
    '- Modifiers: Mod = Ctrl on Windows and ⌘ Command on Mac. Opt = Alt on Windows and ⌥ Option on Mac. Shift. Ctrl = Control on both. In a Windows-only pack you may also use Alt and Win; in a Mac-only pack Cmd, Option and Control.',
    '- Keys: A–Z, 0–9, F1–F24, Esc, Tab, CapsLock, Space, Enter, Backspace (the Mac “delete” key), Delete (forward delete), Insert, Home, End, PageUp, PageDown, Left, Right, Up, Down, Backtick, Minus, Equals, LBracket, RBracket, Backslash, Semicolon, Quote, Comma, Period, Slash, Num0–Num9, NumAdd, NumSubtract, NumMultiply, NumDivide, NumDecimal, PrintScreen, MediaPlayPause, MediaNext, MediaPrev, VolumeUp, VolumeDown, VolumeMute.',
    '- Write one combo with "+", e.g. "Mod+Shift+LBracket". No sequences like "Ctrl+K Ctrl+S".',
    '- "platform": "both" only when every combo uses Mod / Opt / Ctrl / Shift and is the same on both systems; where the Mac key differs, add "mac": "<combo>" to that entry.',
    '- "apps": the app’s Windows .exe file name(s) and macOS bundle id(s), so the pack only acts inside that app. Leave it out for packs that work everywhere.',
    '- Optional per entry: "note", "fav": true, "off": true (not ticked by default).',
    '- Never use as "press": Win+L, Ctrl+Alt+Delete, Cmd+Option+Esc.',
  ];
}

/** Several apps from "Your apps" in one request: one cheat sheet per app, in one answer. */
function appsPrompt() {
  const plat = AI.plat === 'mac' ? 'mac' : 'windows';
  const idName = plat === 'mac' ? 'bundle id' : 'exe';
  const want = AI.want.trim() || 'The shortcuts professionals use most.';
  const first = AI.multi[0];
  return [
    'You are helping me make keyboard-shortcut packs for Cat Key, a keyboard-remapping app for Windows and macOS. Cat Key imports the JSON you write.',
    '',
    '## What I want',
    `A cheat sheet of each app’s own default shortcuts, one pack per app, for these apps on my ${plat === 'mac' ? 'Mac' : 'Windows PC'}:`,
    ...AI.multi.map((a) => `- ${a.name} (${idName}: ${a.exe})`),
    want,
    '',
    '## How to do it well',
    '1. Research each app first: its official keyboard-shortcut documentation for the current version, then trusted sources pros use (official manuals and help pages, well-known cheat sheets). If you can browse the web, do it. Never invent a shortcut: if you aren’t sure a default exists in the current version, leave it out. If you can’t find reliable shortcuts for an app at all, leave that app out instead of guessing.',
    '2. For each app, list its real default shortcuts ("keys"), grouped into clear sections (tools, editing, view…), about 15–40 entries: the ones professionals really use, not every menu item. Mark the 8–12 most valuable with "fav": true.',
    '3. Names are short and plain, like a menu item: "Split clip at playhead". Add a "note" only when it helps (under 12 words).',
    '4. Do your due diligence: check every shortcut against the official documentation for the current version, drop anything you can’t confirm, and cite your sources in each pack’s "sources".',
    `5. Give each pack "apps": { "${plat}": ["<the ${idName} above>"] } exactly as listed, so it only acts inside that app.`,
    '',
    '## Output',
    'Reply with exactly one JSON code block and nothing after it, with one pack per app in "packs":',
    '```json',
    JSON.stringify({ format: 'catkey-packs', version: 1, packs: [{
      format: 'catkey-pack', version: 1, name: `${first.name} essentials`, kind: 'cheatsheet', platform: plat, app: first.name,
      description: 'One sentence about what this pack covers.', apps: { [plat]: [first.exe] },
      sources: [{ title: 'Official keyboard shortcuts', url: 'https://example.com/shortcuts' }],
      sections: [{ name: 'Editing', items: [{ name: 'Undo', keys: 'Mod+Z', fav: true }, { name: 'Redo', keys: 'Mod+Shift+Z' }] }] }] }, null, 2),
    '```',
    '',
    ...keyNameRules(),
  ].join('\n');
}

/** What the AI should know about this computer: keys already taken. */
function aiContext() {
  const used = [...new Set(rules().filter((r) => r.enabled).map((r) => K.plain(r.trigger).replace(/ /g, '+')))].slice(0, 80);
  return used.length ? ['', '## Keys I already use with Cat Key (don’t use these as "press")', used.join(', ')] : [];
}

// Where a request can go. In the browser the whole request rides in the link; the Claude app takes it in its own
// link (claude://); the ChatGPT app and Gemini get it from the clipboard.
const enc = (q) => encodeURIComponent(q);
const AI_TARGETS = [
  { id: 'chatgpt-search', where: 'web', name: 'ChatGPT', label: 'ChatGPT with web search', link: (q) => `https://chatgpt.com/?hints=search&q=${enc(q)}`, home: 'https://chatgpt.com/', max: 12000,
    hint: 'Opens ChatGPT in your browser with web search on and sends the whole request.' },
  { id: 'chatgpt', where: 'web', name: 'ChatGPT', label: 'ChatGPT', link: (q) => `https://chatgpt.com/?q=${enc(q)}`, home: 'https://chatgpt.com/', max: 12000,
    hint: 'Opens ChatGPT in your browser and sends the whole request.' },
  { id: 'claude', where: 'web', name: 'Claude', label: 'Claude', link: (q) => `https://claude.ai/new?q=${enc(q)}`, home: 'https://claude.ai/new', max: 14000,
    hint: 'Opens Claude in your browser with the whole request typed in. Check it and press Enter.' },
  { id: 'perplexity', where: 'web', name: 'Perplexity', label: 'Perplexity', link: (q) => `https://www.perplexity.ai/search?q=${enc(q)}`, home: 'https://www.perplexity.ai/', max: 8000,
    hint: 'Opens Perplexity in your browser and sends the whole request.' },
  { id: 'gemini', where: 'web', name: 'Gemini', label: 'Gemini', home: 'https://gemini.google.com/app',
    hint: 'Opens Gemini in your browser. The request waits on your clipboard: paste it (Ctrl+V) and send it.' },
  { id: 'claude-app', where: 'app', name: 'Claude', label: 'Claude app', app: 'claude', deep: (q) => `claude://claude.ai/new?q=${enc(q)}`, max: 14000, web: 'claude',
    hint: 'Opens the Claude app on this computer with the whole request typed in. Check it and press Enter.' },
  { id: 'chatgpt-app', where: 'app', name: 'ChatGPT', label: 'ChatGPT app', app: 'chatgpt', web: 'chatgpt',
    hint: 'Opens the ChatGPT app on this computer. The request waits on your clipboard: paste it (Ctrl+V) and send it.' },
  { id: 'copy', where: 'copy', label: 'Copy the request', hint: 'Copies the whole request, so you can paste it into any AI.' },
  { id: 'file', where: 'file', label: 'Save as a file', hint: 'Saves the whole request as a text file you can drop into any AI chat.' },
];
const TARGET_KEY = 'catkey.ai.target';
function aiTarget() {
  let id = null;
  try { id = JSON.parse(localStorage.getItem(TARGET_KEY) || '{}')[AI.kind]; } catch { /* first time */ }
  id ||= AI.kind === 'cat' ? 'claude' : 'chatgpt-search';
  return AI_TARGETS.find((t) => t.id === id) || AI_TARGETS[0];
}
function setAiTarget(id) {
  try { const m = JSON.parse(localStorage.getItem(TARGET_KEY) || '{}'); m[AI.kind] = id; localStorage.setItem(TARGET_KEY, JSON.stringify(m)); } catch { /* not kept */ }
}
const targetIcon = (t) => icon(t.where === 'web' ? 'globe' : t.where === 'app' ? 'app' : t.where === 'copy' ? 'copy' : 'down');
const targetVerb = (t) => (t.where === 'web' ? `Open ${t.label}` : t.where === 'app' ? `Open the ${t.label}` : t.label);
const targetBadge = (t) => (AI.kind === 'cat' ? (t.name === 'Claude' ? 'Best for cats' : '') : (t.id === 'chatgpt-search' ? 'Searches the web' : ''));
function targetHint(t, q = aiPrompt()) {
  if (t.where === 'web' && t.link && t.link(q).length > t.max) return `Opens ${t.name} in your browser. This request is long, so it waits on your clipboard: paste it (Ctrl+V) and send it.`;
  return t.hint;
}

async function sendRequest(t = aiTarget()) {
  const q = aiPrompt();
  if (t.where === 'copy') {
    try { await navigator.clipboard.writeText(q); bridgeStart(); toast('Copied the whole request. Paste it into any AI.'); } catch { AI.showPrompt = true; renderAI(); toast('Couldn’t copy. Select the text below and copy it.', { kind: 'warn' }); }
    return;
  }
  if (t.where === 'file') {
    try { if (await invoke('save_text', { name: `Cat Builder request${AI.kind === 'cheatsheet' && AI.multi?.length ? ` - ${AI.multi.length} apps` : AI.kind !== 'cat' && AI.app ? ` - ${AI.app}` : ''}.txt`, text: q })) { bridgeStart(); toast('Saved. Drop it into your AI chat.'); } } catch (e) { toast(String(e), { kind: 'err' }); }
    return;
  }
  const ok = await confirmBox(`${targetVerb(t)}?`, `${targetHint(t, q)} When the answer is ready, click Copy on it: ${cat()} brings it back and sets it up.`, targetVerb(t));
  if (!ok) return;
  try { await navigator.clipboard.writeText(q); } catch { /* the link carries it */ }
  bridgeStart();
  try {
    if (t.where === 'app') {
      const deep = t.deep?.(q);
      const r = await invoke('open_ai_app', { app: t.app, link: deep && deep.length <= t.max ? deep : null });
      if (r === 'filled') toast(`${t.name} is open with your request typed in. Check it and press Enter.`, { ms: 8000 });
      else if (r === 'paste') toast(`${t.name} is opening. Paste the request (Ctrl+V) and send it.`, { ms: 10000 });
      else {
        toast(`The ${t.label} isn’t on this computer, so ${t.name} opens in your browser instead.`, { kind: 'warn', ms: 8000 });
        await openAiWeb(AI_TARGETS.find((x) => x.id === t.web), q);
      }
      return;
    }
    await openAiWeb(t, q);
  } catch (e) { toast(String(e), { kind: 'warn' }); }
}
async function openAiWeb(t, q) {
  const url = t.link?.(q);
  if (url && url.length <= t.max) await invoke('open_link', { url });
  else { await invoke('open_link', { url: t.home }); toast(`${t.name} is open. Paste the request (Ctrl+V) and send it.`, { ms: 10000 }); }
}
function targetMenu(anchor) {
  const cur = aiTarget();
  const row = (t) => h('button', { class: `item${t.id === cur.id ? ' on' : ''}`, type: 'button', role: 'menuitemradio', 'aria-checked': String(t.id === cur.id),
    onclick: () => { closePop(); setAiTarget(t.id); renderAI(); sendRequest(t); } },
    h('span', { html: targetIcon(t) }), h('span', { class: 'nm', text: t.label }), targetBadge(t) ? h('span', { class: 'best', text: targetBadge(t) }) : null);
  const group = (where) => AI_TARGETS.filter((t) => t.where === where).map(row);
  showPop(anchor, h('div', { class: 'pop ai-targets', role: 'menu', 'aria-label': 'Where to send the request' },
    h('div', { class: 'head', text: 'In your browser' }), ...group('web'),
    h('div', { class: 'sep' }), h('div', { class: 'head', text: 'Apps on this computer' }), ...group('app'),
    h('div', { class: 'sep' }), ...group('copy'), ...group('file')));
}

const partEl = (x) => h('span', { class: 'part', role: 'listitem' }, h('span', { class: 'ic', html: icon('check') }), h('span', { text: x }));

/** What goes into the request, shown before it's sent. */
function requestParts() {
  if (AI.kind === 'cheatsheet' && AI.multi?.length) {
    return ['Your words', `${AI.multi.length} app${AI.multi.length === 1 ? '' : 's'} from your ${AI.plat === 'mac' ? 'Mac' : 'PC'}`, 'Research the official docs', 'Due diligence and sources', 'Exact key names', 'One pack per app'];
  }
  if (AI.kind === 'cat') {
    const name = AI.catName.trim();
    return ['Your description', name ? `The name ${name}` : 'Pick a new name', 'Colour tips', `${GEAR.length} pieces of gear`, 'Names already taken', 'The format Cat Key reads'];
  }
  const parts = ['Your words', AI.app.trim() || 'Any app', AI.plat === 'both' ? 'Windows and Mac' : AI.plat === 'mac' ? 'Mac' : 'Windows',
    'Research the official docs', 'Due diligence and sources'];
  if (AI.kind === 'cheatsheet') parts.push('Animated demos');
  parts.push('Exact key names', 'The format Cat Key reads');
  if (AI.kind === 'remap' && AI.context) {
    const n = new Set(rules().filter((r) => r.enabled).map((r) => r.trigger)).size;
    if (n) parts.push(`${n} keys you already use`);
  }
  return parts;
}

/** The way back: while waiting, Cat Key watches the clipboard for a pack (only while waiting, and only for packs). */
async function bridgeStart() {
  bridgeStop();
  AI.waiting = true;
  AI.until = Date.now() + 15 * 60e3;
  AI.seq = await invoke('clipboard_seq').catch(() => 0);
  AI.poll = setInterval(bridgeTick, 1200);
  renderAI();
}
function bridgeStop() {
  clearInterval(AI.poll);
  AI.poll = null;
  if (AI.waiting) { AI.waiting = false; if (S.view === 'ai') renderAI(); }
}
async function bridgeTick() {
  if (!AI.waiting || Date.now() > AI.until) { bridgeStop(); return; }
  const seq = await invoke('clipboard_seq').catch(() => 0);
  if (!seq || seq === AI.seq) return;
  AI.seq = seq;
  const text = await invoke('read_clipboard').catch(() => null);
  if (!text || !/catkey-pack|catkey-cat|CK1:|"sections"\s*:/.test(text)) return;
  if (text.includes('Cat Key imports the JSON you write')) return; // that's the request itself, copied again
  bridgeStop();
  await invoke('focus_window').catch(() => {});
  sounds.saved();
  toast(`${cat()} caught the AI’s answer from your clipboard!`);
  await importText(text, 'answer');
}

function renderAI() {
  const box = $('#aihelp');
  if (!box) return;
  const hadFocus = document.activeElement?.id;
  box.textContent = '';
  if (!AI.plat) AI.plat = PLAT();
  const isCat = AI.kind === 'cat';
  box.append(h('div', { class: 'tpl-intro' }, h('div', { class: 'txt' },
    h('h2', { class: 'display', text: 'Cat Builder' }),
    h('p', { class: 'hint', text: `Make shortcuts for any app, or a whole new cat, with the AI you already use. ${cat()} writes the request, the AI does the work, and ${cat()} picks up the answer when you copy it. ${cat()} sends nothing anywhere by itself.` }))));

  // 1. what you're making
  box.append(h('section', { class: 'ai-step' },
    h('div', { class: 'step-title' }, h('span', { class: 'n', text: '1' }), 'What are you making?'),
    h('div', { class: 'ai-kinds', role: 'group', 'aria-label': 'What are you making?' }, ...AI_KINDS.map(([v, ic, title, sub]) =>
      h('button', { class: 'ai-kind', type: 'button', 'aria-pressed': String(AI.kind === v), onclick: () => { if (AI.kind !== v) { setAiKind(v); clickSound(); renderAI(); } } },
        h('span', { class: 'ic', html: icon(ic) }), h('span', { class: 'txt' }, h('b', { text: title }), h('span', { text: sub })))))));

  // 2. the details: only what this kind needs
  const want = h('textarea', { id: 'ai-want', class: 'field area', rows: '3', oninput: (e) => { AI.want = e.target.value; refreshPrompt(); },
    placeholder: isCat ? 'Describe it in your own words: colours, mood, outfit… e.g. “a very sad grey cat with big teary eyes”'
      : AI.kind === 'remap' ? 'e.g. “Make DaVinci Resolve work with my Premiere keys”' : 'Anything special? e.g. “the ones top editors use” (optional)' });
  want.value = AI.want;
  const ideas = h('div', { class: 'ai-ideas' }, ...AI_IDEAS[AI.kind].map(([t, appName]) => h('button', { class: 'cat', type: 'button', text: t,
    onclick: () => { AI.want = t; if (appName) AI.app = appName; renderAI(); } })));
  const step2 = h('section', { class: 'ai-step' });
  if (isCat) {
    const name = h('input', { id: 'ai-name', class: 'field', type: 'text', maxlength: '24', placeholder: 'Its name (or let the AI pick one)', 'aria-label': 'Name of your new cat', value: AI.catName,
      oninput: (e) => { AI.catName = e.target.value; refreshPrompt(); } });
    step2.append(h('div', { class: 'step-title' }, h('span', { class: 'n', text: '2' }), 'Describe your new cat'),
      h('div', { class: 'ai-row' }, name), want, ideas,
      h('p', { class: 'hint', text: `Cat Key’s own cats keep their names. This makes a new cat that’s all yours, and you can switch back any time.` }));
  } else if (AI.kind === 'cheatsheet' && AI.multi?.length) {
    // These apps were found on this computer, so the request is for this computer's system.
    AI.plat = PLAT();
    step2.append(h('div', { class: 'step-title' }, h('span', { class: 'n', text: '2' }), 'Your apps, and what you want to learn'),
      h('div', { class: 'ai-multi' }, ...AI.multi.map((a, i) => h('span', { class: 'ai-app-chip' }, appIcon(a.path || a.exe), h('span', { text: a.name }),
        h('button', { class: 'x', type: 'button', 'aria-label': `Leave out ${a.name}`, title: 'Leave out', html: icon('x'), onclick: () => { AI.multi.splice(i, 1); if (!AI.multi.length) AI.multi = null; renderAI(); } })))),
      h('div', { class: 'ai-row' }, h('button', { class: 'link', type: 'button', text: 'Just one app instead', onclick: () => { AI.multi = null; renderAI(); } })),
      want,
      h('p', { class: 'hint', text: `One request for all of them. The answer comes back as one pack per app, and ${cat()} puts them in your Library under Yours.` }));
  } else {
    const app = h('input', { id: 'ai-app', class: 'field', type: 'text', list: 'ai-apps', placeholder: 'Which app? Premiere Pro, Blender, Unreal Engine…', 'aria-label': 'Which app', value: AI.app,
      oninput: (e) => { AI.app = e.target.value; refreshPrompt(); } });
    const apps = h('datalist', { id: 'ai-apps' }, ...Object.values(L.data?.APPS || {}).map((x) => h('option', { value: x.name.replace(/ \(.*\)$/, '') })));
    const plat = h('div', { class: 'seg soft', role: 'group', 'aria-label': 'Computer' }, ...[['windows', 'Windows'], ['mac', 'Mac'], ['both', 'Both']].map(([v, label]) =>
      h('button', { type: 'button', 'aria-pressed': String(AI.plat === v), text: label, onclick: () => { AI.plat = v; renderAI(); } })));
    step2.append(h('div', { class: 'step-title' }, h('span', { class: 'n', text: '2' }), AI.kind === 'remap' ? 'Which app, and what should your keys do?' : 'Which app, and what do you want to learn?'),
      h('div', { class: 'ai-row' }, app, apps, plat), want, ideas);
    if (AI.kind === 'remap') step2.append(h('label', { class: 'ai-check' }, h('input', { type: 'checkbox', class: 'cb', checked: AI.context, onchange: (e) => { AI.context = e.target.checked; refreshPrompt(); } }),
      h('span', { text: 'Tell the AI which keys I already use, so it picks free ones' })));
  }
  box.append(step2);

  // 3. send it: everything above goes in the request
  const t = aiTarget();
  const pre = h('pre', { id: 'ai-prompt', class: 'ai-prompt', hidden: !AI.showPrompt });
  pre.textContent = aiPrompt();
  box.append(h('section', { class: 'ai-step' },
    h('div', { class: 'step-title' }, h('span', { class: 'n', text: '3' }), 'Send it to an AI'),
    h('div', { class: 'ai-parts', id: 'ai-parts', role: 'list', 'aria-label': 'What the request includes' }, ...requestParts().map(partEl)),
    h('div', { class: 'ai-send' },
      h('div', { class: 'split' },
        h('button', { class: 'btn primary main', type: 'button', id: 'ai-go', html: `${targetIcon(t)}<span>${targetVerb(t)}</span>`, onclick: () => sendRequest(t) }),
        h('button', { class: 'btn primary more', type: 'button', 'aria-label': 'Choose where to send it', 'aria-haspopup': 'menu', title: 'Choose where to send it', html: icon('chev'), onclick: (e) => targetMenu(e.currentTarget.parentElement) })),
      h('div', { class: 'ai-send-txt' },
        h('p', { class: 'hint', id: 'ai-send-hint', text: targetHint(t) }),
        targetBadge(t) ? h('span', { class: 'best', text: targetBadge(t) }) : null)),
    h('div', { class: 'ai-row' },
      h('button', { class: 'link', type: 'button', text: 'Choose another AI or app', onclick: (e) => targetMenu(e.currentTarget) }),
      h('span', { class: 'spacer' }),
      h('button', { class: 'link', type: 'button', text: AI.showPrompt ? 'Hide the request' : 'Show the whole request', onclick: () => { AI.showPrompt = !AI.showPrompt; renderAI(); } })),
    pre));

  // 4. bring it back
  const ans = h('textarea', { id: 'ai-answer', class: 'field area', rows: '4', placeholder: 'Or paste the AI’s whole answer here.', oninput: (e) => { AI.answer = e.target.value; } });
  ans.value = AI.answer;
  box.append(h('section', { class: 'ai-step' },
    h('div', { class: 'step-title' }, h('span', { class: 'n', text: '4' }), 'Bring it back'),
    AI.waiting
      ? h('div', { class: 'ai-bridge' }, h('span', { class: 'dot' }), h('span', { text: `Waiting for the answer. Click “Copy” on the AI’s code block and ${cat()} picks it up by itself.` }),
          h('span', { class: 'spacer' }), h('button', { class: 'btn small ghost', type: 'button', text: 'Stop waiting', onclick: bridgeStop }))
      : h('p', { class: 'hint', text: `After you send the request, ${cat()} watches for the answer on your clipboard, so just click Copy in the AI.` }),
    ans,
    h('div', { class: 'ai-row' },
      h('button', { class: 'btn', type: 'button', html: `${icon('check')}<span>Check what I pasted</span>`, onclick: async () => { if (await importText(AI.answer, 'answer')) AI.answer = ''; } }),
      h('span', { class: 'hint', text: isCat ? `${cat()} checks the colours and gear and shows you the new cat.` : `${cat()} checks every key, skips what it can’t use, and you pick before anything is added. Cheat sheets go straight into Train yourself.` }))));
  if (!isCat) box.append(mcpCard());
  if (hadFocus && $(`#${hadFocus}`)) { const el = $(`#${hadFocus}`); el.focus(); if (el.setSelectionRange && el.value != null) el.setSelectionRange(el.value.length, el.value.length); }
}
// ------------------------------------------------------------------ Claude Desktop: packs straight in, no copying

const MCP = { info: null, loading: false };
function mcpCard() {
  const card = h('section', { class: 'ai-step mcp-card', id: 'mcp-card' });
  const i = MCP.info;
  if (!i && !MCP.loading) {
    MCP.loading = true;
    invoke('mcp_info').then((x) => { MCP.info = x; }).catch(() => { MCP.info = { claudeInstalled: false, claudeConnected: false, entry: '', claudeCode: '' }; })
      .finally(() => { MCP.loading = false; if (S.view === 'ai') renderAI(); });
  }
  const copy = async (what, label) => {
    try { await navigator.clipboard.writeText(what); toast(`Copied ${label}.`); } catch { toast('Couldn’t copy.', { kind: 'warn' }); }
  };
  const status = !i ? 'Looking for Claude Desktop…'
    : i.claudeConnected ? `Connected. Ask Claude for shortcuts (“Make me Cat Key shortcuts for Blender”) and the pack opens right here.`
    : i.claudeInstalled ? 'Claude Desktop is on this computer. Connect it once and Claude can hand packs to Cat Key itself.'
    : 'Claude Desktop isn’t on this computer. Any app that speaks MCP (Claude Code, Cursor…) can use the setup below.';
  card.append(...[
    h('div', { class: 'step-title' }, h('span', { class: 'n', html: icon('sparkle') }), 'Or let Claude hand it over'),
    h('p', { class: 'hint', text: `Connect Claude Desktop and you skip the copying: Claude reads the pack format, looks up the real shortcuts and sends the pack, and ${cat()} opens it here so you pick what to add. Claude can also see your shortcuts, so new ones don’t clash. Nothing changes until you add it.` }),
    h('div', { class: `mcp-status${i?.claudeConnected ? ' on' : ''}` }, h('span', { class: 'dot' }), h('span', { text: status })),
    i?.tempPlace ? h('p', { class: 'hint warn', text: PLAT() === 'mac' ? 'Move Cat Key into Applications first: from where it runs now, the connection would stop working.' : 'Cat Key is running from a temporary folder. Install it (or keep the exe somewhere it stays) first, so the connection keeps working.' }) : null,
    h('div', { class: 'ai-row' },
      i?.claudeInstalled ? h('button', { class: `btn${i.claudeConnected ? '' : ' primary'}`, type: 'button', html: `${icon(i.claudeConnected ? 'refresh' : 'link')}<span>${i.claudeConnected ? 'Connect again' : 'Connect Claude Desktop'}</span>`,
        onclick: async () => {
          try {
            await invoke('mcp_connect');
            MCP.info = { ...i, claudeConnected: true };
            renderAI();
            toast('Connected. Quit Claude Desktop and open it again, then ask it for shortcuts.', { ms: 9000 });
          } catch (e) { toast(String(e), { kind: 'warn', ms: 9000 }); }
        } }) : null,
      i?.entry ? h('button', { class: 'btn', type: 'button', html: `${icon('copy')}<span>Copy the setup</span>`, title: 'For any app that speaks MCP', onclick: () => copy(i.entry, 'the setup') }) : null,
      i?.claudeCode ? h('button', { class: 'btn ghost', type: 'button', html: `${icon('copy')}<span>Copy for Claude Code</span>`, onclick: () => copy(i.claudeCode, 'the Claude Code line') }) : null),
  ].filter(Boolean));
  return card;
}

/** Packs an AI app sent through the connection: open them like a pasted answer. */
async function takeInbox() {
  const texts = await invoke('take_inbox').catch(() => []);
  for (const t of texts || []) await importText(t, 'AI app');
}

function refreshPrompt() {
  const pre = $('#ai-prompt');
  if (pre) pre.textContent = aiPrompt();
  const parts = $('#ai-parts');
  if (parts) {
    parts.textContent = '';
    parts.append(...requestParts().map(partEl));
  }
  const hint = $('#ai-send-hint');
  if (hint) hint.textContent = targetHint(aiTarget());
}

// ------------------------------------------------------------------ select many shortcuts at once

const SEL = { on: false, ids: new Set(), last: null };
function setSelecting(on) {
  SEL.on = on;
  if (!on) { SEL.ids.clear(); SEL.last = null; }
  $('#app').classList.toggle('selecting', on);
  renderList();
  renderBulkBar();
}
function toggleSelect(r, e) {
  const ids = visibleRules().map((x) => x.id);
  if (e?.shiftKey && SEL.last && ids.includes(SEL.last)) {
    const [a, b] = [ids.indexOf(SEL.last), ids.indexOf(r.id)].sort((m, n) => m - n);
    const on = !SEL.ids.has(r.id);
    for (const id of ids.slice(a, b + 1)) (on ? SEL.ids.add(id) : SEL.ids.delete(id));
  } else if (SEL.ids.has(r.id)) SEL.ids.delete(r.id);
  else SEL.ids.add(r.id);
  SEL.last = r.id;
  renderList();
  renderBulkBar();
}
function renderBulkBar() {
  const bar = $('#bulkbar');
  if (!bar) return;
  bar.hidden = !SEL.on;
  bar.textContent = '';
  if (!SEL.on) return;
  for (const id of [...SEL.ids]) if (!rules().some((r) => r.id === id)) SEL.ids.delete(id);
  const n = SEL.ids.size;
  const picked = () => rules().filter((r) => SEL.ids.has(r.id));
  const act = (ic, label, fn, cls = '') => h('button', { class: `btn small ${cls}`, type: 'button', disabled: !n, html: `${icon(ic)}<span>${label}</span>`, onclick: fn });
  bar.append(
    h('b', { class: 'bulk-n', text: n ? `${n} selected` : 'Pick shortcuts' }),
    h('button', { class: 'btn small ghost', type: 'button', text: 'All', onclick: () => { visibleRules().forEach((r) => SEL.ids.add(r.id)); renderList(); renderBulkBar(); } }),
    h('button', { class: 'btn small ghost', type: 'button', text: 'None', onclick: () => { SEL.ids.clear(); renderList(); renderBulkBar(); } }),
    h('span', { class: 'spacer' }),
    act('paw', 'Turn on', () => bulkSet(true)),
    act('moon', 'Turn off', () => bulkSet(false)),
    act('layers', 'Template', async () => {
      const name = await promptBox('Save as a template', `${n} shortcut${n === 1 ? '' : 's'} as one set you can add back any time.`, `My set ${shortDate()}`);
      if (!name) return;
      await commit({ ...S.config, templates: [...(S.config.templates || []), { id: '', name, description: '', rules: picked().map((r) => ({ ...r })), builtin: false }] });
      toast(`Saved “${name}” in Templates.`);
    }),
    act('up', 'Export', () => exportPack({ name: `My shortcuts ${shortDate()}`, kind: 'remap', platform: PLAT(), category: 'work', description: '', sections: [{ name: 'Shortcuts', items: picked().map(ruleToItem) }] })),
    act('link', 'Share code', () => copyShareCode({ name: `Shortcuts from a friend`, kind: 'remap', platform: PLAT(), category: 'work', description: '', sections: [{ name: 'Shortcuts', items: picked().map(ruleToItem) }] })),
    act('trash', 'Delete', async () => {
      const before = rules();
      if (!(await confirmBox(`Delete ${n} shortcut${n === 1 ? '' : 's'}?`, 'You can undo right after.', 'Delete', true))) return;
      await commit({ ...S.config, rules: before.filter((r) => !SEL.ids.has(r.id)) });
      SEL.ids.clear();
      renderBulkBar();
      toast(`Deleted ${n}.`, { action: { label: 'Undo', fn: () => commit({ ...S.config, rules: before }) } });
    }, 'danger'),
    h('button', { class: 'btn small strong', type: 'button', text: 'Done', onclick: () => setSelecting(false) }));
}
function bulkSet(on) {
  const n = SEL.ids.size;
  commit({ ...S.config, rules: rules().map((r) => (SEL.ids.has(r.id) ? { ...r, enabled: on } : r)) });
  (on ? sounds.saved : sounds.off)();
  toast(`${on ? 'Turned on' : 'Turned off'} ${n}.`);
  renderBulkBar();
}
function ruleToItem(r) {
  const it = { name: ruleName(r), press: r.trigger };
  const a = r.action;
  if (a.type === 'keys') it.does = a.keys;
  else if (a.type === 'launch') { it.launch = a.target; if (a.args) it.args = a.args; }
  else if (a.type === 'text') it.text = a.text;
  else it.block = true;
  if (r.scope?.mode === 'only' && r.scope.apps?.length) it.only = r.scope.apps;
  if (r.scope?.mode === 'except' && r.scope.apps?.length) it.except = r.scope.apps;
  return it;
}

// ------------------------------------------------------------------ train yourself: learn an app's shortcuts like a game
//
// Built on how skills stick:
// * retrieval practice: you recall the keys; you're never just shown them (except once, the first time);
// * spaced review (Leitner boxes): a shortcut comes back right before you'd forget it, then less and less often;
// * interleaving: sections are mixed, never drilled one block at a time;
// * immediate feedback in sound and picture (Grossman et al., CHI 2007: audio feedback speeds up hotkey learning);
// * speed matters: a shortcut is "yours" when it comes back fast, not just right;
// * the real goal is use in the app, so Cat Key counts the times you use them for real.

const TR = { on: false, pack: null, queue: [], cur: null, learn: false, streak: 0, best: 0, ok: 0, miss: 0, n: 0, score: 0, len: 20, mode: 'smart', phase: 'pick',
  live: '', last: null, misses: [], times: [], t0: 0, tPress: 0, started: 0, sound: true, mascot: null, timer: null, clock: null };
const TRAIN_KEY = 'catkey.train.v2';
const BOX_WAIT = [0, 0, 10 * 60e3, 24 * 3600e3, 3 * 24 * 3600e3, 7 * 24 * 3600e3]; // box 1..5
const FLUENT_MS = 2500;
const NEW_PER_ROUND = 5;
const today = () => new Date().toLocaleDateString('en-CA');
function trainDb() {
  try { const d = JSON.parse(localStorage.getItem(TRAIN_KEY) || '{}'); return { items: d.items || {}, days: d.days || {}, sessions: d.sessions || [], track: d.track !== false }; } catch { return { items: {}, days: {}, sessions: [], track: true }; }
}
function trainSave(db) { try { localStorage.setItem(TRAIN_KEY, JSON.stringify(db)); } catch { /* storage full or private: progress just isn't kept */ } scheduleProgress(); }

function trainItems(p) {
  return packItems(p).map((x) => {
    const keys = isRemap(p) ? combo(x.it.press) : itemKeys(x.it);
    return keys && trainSafe(keys) ? { id: `${x.it.name}|${keys}`, name: x.it.name, keys, section: x.s.name, fav: !!x.it.fav, does: isRemap(p) && x.it.does ? combo(x.it.does) : '', scope: itemScope(p, x.it), demo: x.it.demo || '' } : null;
  }).filter(Boolean);
}
const trainable = () => [...selfPacks(), ...libPacks()].filter((p) => !p._summary && trainItems(p).length >= (p._origin === 'self' || p._origin === 'template' ? 2 : 4));
function packTrainStats(p, db = trainDb()) {
  const items = trainItems(p);
  const st = db.items[p.id] || {};
  const now = Date.now();
  let learned = 0, due = 0, fresh = 0, real = 0;
  for (const i of items) {
    const s = st[i.id];
    if (!s || !s.box) { fresh++; continue; }
    if (s.box >= 4) learned++;
    if ((s.due || 0) <= now) due++;
    real += s.real || 0;
  }
  return { total: items.length, learned, due, fresh, real, pct: items.length ? Math.round((100 * learned) / items.length) : 0, started: Object.keys(st).length > 0 };
}
function dayStreak(db) {
  let n = 0;
  const d = new Date();
  if (!db.days[today()]?.answers) d.setDate(d.getDate() - 1); // today not done yet: the streak is still alive
  for (;;) {
    const k = d.toLocaleDateString('en-CA');
    if (!db.days[k]?.answers) break;
    n++;
    d.setDate(d.getDate() - 1);
  }
  return n;
}
const fmtTime = (ms) => { const s = Math.round(ms / 1000); return s >= 3600 ? `${Math.floor(s / 3600)} h ${Math.round((s % 3600) / 60)} min` : s >= 60 ? `${Math.floor(s / 60)} min` : `${s} s`; };
const clock = (ms) => { const s = Math.floor(ms / 1000); return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`; };

function renderTrain() {
  const box = $('#train');
  if (!box) return;
  if (!L.data) { box.textContent = ''; box.append(h('p', { class: 'hint', text: 'Opening the library…' })); libData().then(() => S.view === 'train' && renderTrain()); return; }
  if (TR.on) return renderTrainSession();
  if (TY.on) return renderTyping(true);
  const db = trainDb();
  box.textContent = '';
  box.append(h('div', { class: 'tpl-intro' },
    h('div', { class: 'txt' },
      h('h2', { class: 'display', text: 'Shortcut Trainer' }),
      h('p', { class: 'hint', text: `Pick an app. ${cat()} names an action, you press its keys. While a round runs, every key stays inside the trainer: nothing reaches your apps or the system, so nothing closes by accident (keys that close windows aren’t drilled at all). Each shortcut comes back right before you'd forget it, until it's automatic.` })),
    h('div', { class: 'lib-actions' },
      h('button', { class: 'btn strong', type: 'button', html: `${icon('wand')}<span>Make your own with AI</span>`, onclick: () => makeWithAI('cheatsheet') }),
      h('button', { class: `chipbtn${soundOn('training') ? ' on' : ''}`, type: 'button', 'aria-pressed': String(soundOn('training')), title: 'The game’s sounds. Every other sound has its own switch in Settings → Sounds.',
        html: `${icon('paw')}<span>Sounds ${soundOn('training') ? 'on' : 'off'}</span>`,
        onclick: () => {
          const on = !soundOn('training');
          // Turning the game's sound on also unmutes Cat Key, if everything was muted.
          (on && !S.config.settings.sounds ? commitSettings({ sounds: true, soundParts: { ...soundParts(), training: true } }) : setSoundPart('training', on)).then(renderTrain);
        } }))));
  // the progress dashboard
  const t = db.days[today()] || {};
  const week = Object.entries(db.days).filter(([k]) => Date.now() - new Date(k).getTime() < 7 * 864e5).reduce((n, [, v]) => n + (v.real || 0), 0);
  const learned = trainable().reduce((n, p) => n + packTrainStats(p, db).learned, 0);
  const dueAll = trainable().map((p) => [p, packTrainStats(p, db)]).filter(([, st]) => st.started && st.due > 0);
  const stat = (big, small, cls = '') => h('div', { class: `tstat ${cls}` }, h('b', { class: 'display', text: big }), h('span', { text: small }));
  box.append(h('div', { class: 'tdash' },
    stat(`${dayStreak(db)}🔥`, 'day streak', 'fire'),
    stat(fmtTime(t.ms || 0), `today · ${t.answers || 0} answers`),
    stat(String(learned), 'shortcuts learned'),
    stat(String(week), 'used for real this week'),
    h('div', { class: 'tchart', title: 'Answers per day, last 14 days' }, ...Array.from({ length: 14 }, (_, i) => {
      const d = new Date(); d.setDate(d.getDate() - 13 + i);
      const v = db.days[d.toLocaleDateString('en-CA')] || {};
      const max = Math.max(10, ...Object.values(db.days).map((x) => x.answers || 0));
      return h('span', { class: 'col', title: `${d.toLocaleDateString(undefined, { weekday: 'short', month: 'short', day: 'numeric' })}: ${v.answers || 0} answers, ${v.real || 0} real uses` },
        h('span', { class: 'fill', style: { height: `${Math.round((100 * (v.answers || 0)) / max)}%` } }), h('span', { class: 'real', style: { height: `${Math.min(100, (v.real || 0) * 4)}%` } }));
    }))));
  if (dueAll.length) {
    box.append(h('div', { class: 'tdue' }, h('span', { html: icon('target') }),
      h('span', { text: `Time to review: ${dueAll.reduce((n, [, st]) => n + st.due, 0)} shortcut${dueAll.length === 1 ? '' : 's'} are about to slip. Five minutes keeps them.` }),
      h('button', { class: 'btn small strong', type: 'button', text: `Review ${dueAll[0][0].name}`, onclick: () => startTrain(dueAll[0][0]) })));
  }
  const seg = (items, val, set) => h('div', { class: 'seg soft', role: 'group' }, ...items.map(([v, label]) =>
    h('button', { type: 'button', 'aria-pressed': String(val === v), text: label, onclick: () => { set(v); renderTrain(); } })));
  box.append(h('div', { class: 'train-opts' },
    h('span', { class: 'hint', text: 'Practice' }), seg([['smart', 'Smart (due + new)'], ['fav', 'Pro picks'], ['all', 'Everything'], ['weak', 'My misses']], TR.mode, (v) => { TR.mode = v; }),
    h('span', { class: 'hint', text: 'Round' }), seg([[10, '10'], [20, '20'], [0, 'Endless']], TR.len, (v) => { TR.len = v; })));
  const grid = h('div', { class: 'lib-grid' });
  const ty = tyDb();
  grid.append(h('article', { class: 'lib-card train-card typing', tabindex: '0', role: 'button', 'aria-label': 'Touch typing',
    onclick: startTyping, onkeydown: (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); startTyping(); } } },
    h('div', { class: 'lib-top' }, h('span', { class: 'lib-ico glyph', html: icon('keyboard') }), h('div', { class: 'lib-badges' }, h('span', { class: 'lib-badge', text: 'Typing' }))),
    h('div', { class: 'lib-name display', text: 'Touch typing' }),
    h('div', { class: 'mastery' }, h('span', { class: 'bar' }, h('span', { style: { width: `${Math.round((100 * ty.open) / TY_ORDER.length)}%` } })),
      h('span', { text: `${ty.open} of ${TY_ORDER.length} keys${ty.best ? ` · best ${ty.best} wpm` : ''}` })),
    h('div', { class: 'lib-meta', text: 'Fingers home, eyes on the text. It drills the keys you miss.' })));
  for (const p of trainable()) {
    const st = packTrainStats(p, db);
    grid.append(h('article', { class: `lib-card train-card${st.due && st.started ? ' due' : ''}`, tabindex: '0', role: 'button', 'aria-label': `Train ${p.name}`,
      onclick: () => startTrain(p), onkeydown: (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); startTrain(p); } } },
      h('div', { class: 'lib-top' }, libTile(p), h('div', { class: 'lib-badges' },
        st.started && st.due ? h('span', { class: 'lib-badge comm', text: `${st.due} due` }) : null,
        h('span', { class: 'lib-badge', text: isRemap(p) ? 'Your keys' : 'App keys' }))),
      h('div', { class: 'lib-name display', text: p.name }),
      h('div', { class: 'mastery' }, h('span', { class: 'bar' }, h('span', { style: { width: `${st.pct}%` } })),
        h('span', { text: st.started ? `${st.learned}/${st.total} learned` : `${st.total} to learn` })),
      st.real ? h('div', { class: 'lib-meta', text: `Used ${st.real}× for real` }) : null));
  }
  grid.append(h('article', { class: 'lib-card comm-card' },
    h('div', { class: 'lib-top' }, h('span', { class: 'lib-ico glyph', html: icon('wand') })),
    h('div', { class: 'lib-name display', text: 'Any other app' }),
    h('div', { class: 'lib-desc', text: 'Cat Builder asks ChatGPT or Claude for the pro shortcuts of any app. Import the answer and it’s here to practice.' }),
    h('div', { class: 'lib-meta row' }, h('button', { class: 'btn small strong', type: 'button', html: `${icon('wand')}<span>Open Cat Builder</span>`, onclick: () => { setAiKind('cheatsheet'); setView('ai'); } }))));
  box.append(grid);
  box.append(h('label', { class: 'track-opt' },
    h('input', { type: 'checkbox', class: 'cb', checked: db.track, onchange: (e) => { const d = trainDb(); d.track = e.target.checked; trainSave(d); syncTracked(); } }),
    h('span', {}, h('b', { text: 'Count the shortcuts I use for real. ' }),
      h('span', { class: 'hint', text: `${cat()} notices when you press a shortcut you’re learning in its app, and counts it here. Only those shortcuts are counted; nothing you type is kept.` }))));
  if (db.sessions.length) {
    box.append(h('div', { class: 'tsessions' }, h('b', { text: 'Recent rounds' }),
      ...db.sessions.slice(-5).reverse().map((x) => h('div', { class: 'tsess' }, h('span', { text: x.pack }), h('span', { class: 'hint', text: `${x.score} pts · ${x.n ? Math.round((100 * x.ok) / x.n) : 0}% · ${(x.avg / 1000).toFixed(1)} s avg · ${new Date(x.ts).toLocaleDateString(undefined, { month: 'short', day: 'numeric' })}` })))));
  }
}

/** Build the round: due reviews first, a few new ones (shown once, then asked), all mixed. */
function startTrain(p, only = null) {
  const items = trainItems(p);
  const db = trainDb();
  const st = db.items[p.id] || {};
  const now = Date.now();
  let pool = only || items;
  if (!only && TR.mode === 'fav') { const f = items.filter((i) => i.fav); if (f.length >= 4) pool = f; }
  if (!only && TR.mode === 'weak') {
    const w = items.filter((i) => st[i.id]?.miss > 0 && (st[i.id].box || 0) < 4);
    if (w.length) pool = w; else toast('No misses to practice yet: here’s a smart round instead.', { kind: 'warn' });
  }
  const shuffle = (xs) => { for (let i = xs.length - 1; i > 0; i--) { const j = Math.floor(Math.random() * (i + 1)); [xs[i], xs[j]] = [xs[j], xs[i]]; } return xs; };
  const due = shuffle(pool.filter((i) => st[i.id]?.box && (st[i.id].due || 0) <= now)).sort((a, b) => (st[a.id].box || 0) - (st[b.id].box || 0));
  const fresh = pool.filter((i) => !st[i.id]?.box).sort((a, b) => Number(b.fav) - Number(a.fav));
  const known = shuffle(pool.filter((i) => st[i.id]?.box && (st[i.id].due || 0) > now));
  const queue = [];
  for (const i of due) queue.push({ item: i });
  for (const i of fresh.slice(0, only ? fresh.length : NEW_PER_ROUND)) {
    const at = Math.min(queue.length, Math.floor(Math.random() * (queue.length + 1)));
    queue.splice(at, 0, { item: i, learn: true }, ...(queue.length > at ? [] : []));
    queue.splice(Math.min(queue.length, at + 3), 0, { item: i });
  }
  if (TR.mode !== 'smart' || only) for (const i of shuffle(pool.filter((x) => !queue.some((q) => q.item.id === x.id)))) queue.push({ item: i, learn: !st[i.id]?.box });
  while (queue.length < (TR.len || 30) && known.length) queue.push({ item: known.shift() });
  if (!queue.length) queue.push(...shuffle(pool.slice()).map((i) => ({ item: i })));
  Object.assign(TR, { on: true, pack: p, queue, cur: null, learn: false, streak: 0, best: 0, ok: 0, miss: 0, n: 0, score: 0, phase: 'ask', live: '', last: null, misses: [], times: [], started: performance.now() });
  $('#app').classList.add('training');
  clearInterval(TR.clock);
  TR.clock = setInterval(() => { const c = $('#tr-clock'); if (c && TR.on && TR.phase !== 'end') c.textContent = clock(performance.now() - TR.started); }, 500);
  renderTrainSession(true);
  trainNext();
}

function trainNext() {
  if (!TR.on) return;
  if ((TR.len && TR.n >= TR.len) || (!TR.queue.length && TR.len)) return trainEnd();
  if (!TR.queue.length) { // endless: keep going with whatever is weakest
    const st = trainDb().items[TR.pack.id] || {};
    const items = trainItems(TR.pack).sort((a, b) => (st[a.id]?.box || 0) - (st[b.id]?.box || 0) || Math.random() - 0.5);
    TR.queue.push(...items.slice(0, 8).map((i) => ({ item: i, learn: !st[i.id]?.box })));
  }
  const next = TR.queue.shift();
  TR.cur = next.item;
  TR.learn = !!next.learn;
  TR.phase = 'ask';
  TR.live = '';
  TR.last = null;
  TR.t0 = performance.now();
  TR.tPress = 0;
  renderTrainSession();
  trainListen();
}

function trainAlternatives(target, scope) {
  return rules().filter((r) => r.enabled && r.action.type === 'keys' && K.overlaps(r.action.keys, target) &&
    (r.scope.mode === 'all' || (scope.mode === 'only' && r.scope.mode === 'only' && r.scope.apps.some((x) => scope.apps.includes(x))))).map((r) => r.trigger);
}

/** While a round runs (and Cat Key is in front), every key goes to the trainer only. */
function trainCapture(on) {
  invoke('set_capture', { on: !!on }).catch(() => {});
}
/** Shortcuts never drilled: they close, lock or leave the screen. */
const NOT_TRAINED = ['Alt+F4', 'Ctrl+Alt+Delete', 'Win+L', 'Win+Q', 'Win+Tab', 'Win+Space', 'Ctrl+Win+Q'];
const trainSafe = (keys) => !NOT_TRAINED.some((k) => K.overlaps(keys, k));

function trainListen() {
  if (!TR.on || TR.phase !== 'ask') return;
  trainCapture(true);
  startRecording({
    onUpdate: (sc) => { if (!TR.tPress && sc) TR.tPress = performance.now(); TR.live = sc || ''; paintTrainKeys(); },
    onDone: (sc) => trainJudge(sc),
    onCancel: () => { if (TR.on && TR.phase === 'ask' && S.view === 'train' && !document.hidden) setTimeout(trainListen, 60); },
  });
}

function trainJudge(sc) {
  if (!TR.on || TR.phase !== 'ask') return;
  const cur = TR.cur;
  if (!sc) { trainListen(); return; }
  if (sc === 'Esc' && !K.overlaps(cur.keys, 'Esc')) { trainPause(); return; }
  const hint = sc === '__hint__';
  const good = !hint && (K.overlaps(sc, cur.keys) || trainAlternatives(cur.does || cur.keys, cur.scope).some((x) => K.overlaps(sc, x)));
  const rt = Math.max(0, (TR.tPress || performance.now()) - TR.t0);
  const db = trainDb();
  const st = ((db.items[TR.pack.id] ||= {})[cur.id] ||= { box: 0, ok: 0, miss: 0, seen: 0, due: 0 });
  const day = (db.days[today()] ||= { ms: 0, answers: 0, ok: 0, real: 0 });
  st.seen++;
  st.last = Date.now();
  day.answers++;
  TR.n++;
  TR.last = { sc: hint ? '' : sc, good };
  if (good) {
    st.ok++;
    day.ok++;
    if (!TR.learn) {
      const fast = rt <= FLUENT_MS;
      st.box = Math.min(5, Math.max(1, (st.box || 0) + (fast || st.box < 2 ? 1 : 0)));
      st.best = st.best ? Math.min(st.best, rt) : rt;
      TR.times.push(rt);
    } else st.box = Math.max(st.box || 0, 1);
    st.due = Date.now() + BOX_WAIT[st.box];
    TR.ok++;
    TR.streak++;
    TR.best = Math.max(TR.best, TR.streak);
    const speed = TR.learn ? 0 : Math.max(0, Math.min(50, Math.round(50 - (rt - 700) / 60)));
    TR.score += Math.round((TR.learn ? 25 : 100 + speed) * (1 + Math.min(TR.streak - 1, 10) * 0.1));
    trainSounds.boing();
    if (TR.streak % 5 === 0) setTimeout(() => trainSounds.streak(TR.streak / 5), 220);
  } else {
    st.miss++;
    st.box = 1;
    st.due = Date.now();
    TR.miss++;
    TR.streak = 0;
    if (!TR.misses.some((m) => m.id === cur.id)) TR.misses.push(cur);
    TR.queue.splice(Math.min(TR.queue.length, 2), 0, { item: cur }); // ask again soon
    trainSounds.meow();
  }
  trainSave(db);
  if (good) checkRankUp();
  TR.phase = good ? 'right' : 'wrong';
  renderTrainSession();
  clearTimeout(TR.timer);
  TR.timer = setTimeout(trainNext, good ? 850 : 2200);
}

function trainPause() {
  TR.phase = 'paused';
  trainCapture(false);
  stopRecording();
  renderTrainSession();
}

function trainLog() {
  if (!TR.n) return;
  const db = trainDb();
  const ms = performance.now() - TR.started;
  (db.days[today()] ||= { ms: 0, answers: 0, ok: 0, real: 0 }).ms += ms;
  db.sessions.push({ pack: TR.pack.name, ts: Date.now(), ms: Math.round(ms), n: TR.n, ok: TR.ok, score: TR.score, best: TR.best, avg: TR.times.length ? Math.round(TR.times.reduce((a, b) => a + b, 0) / TR.times.length) : 0 });
  db.sessions = db.sessions.slice(-60);
  trainSave(db);
  syncTracked();
}

function trainStop() {
  if (!TR.on) return;
  clearTimeout(TR.timer);
  clearInterval(TR.clock);
  if (TR.phase !== 'end') trainLog();
  TR.on = false;
  TR.phase = 'pick';
  $('#app').classList.remove('training');
  trainCapture(false);
  stopRecording();
}

function trainEnd() {
  clearTimeout(TR.timer);
  TR.phase = 'end';
  trainCapture(false);
  stopRecording();
  trainLog();
  trainSounds.done();
  renderTrainSession();
}

/** A tiny animation of what the action does (a cut, a ripple, a copy…), never a copy of the app. */
const CUES = [
  ['ripple', /ripple|close (the )?gap/i], ['cut', /\b(cut|split|razor|blade|slice|add edit|knife|loop cut)\b/i],
  ['delete', /delete|remove|clear|trash|reject|lift/i], ['copy', /copy|duplicate|clone|stamp/i],
  ['paste', /paste|insert|place|import|overwrite|append/i], ['undo', /\bundo\b|back\b|previous|backward/i],
  ['redo', /\bredo\b|forward|next/i], ['zoom', /zoom|fit|100%/i], ['play', /play|stop|pause|shuttle|preview/i],
  ['select', /select|marquee|lasso|pick\b|deselect|invert/i], ['save', /save|export|render|deliver/i],
  ['marker', /mark|marker|keyframe|\bin point|\bout point|flag|star/i], ['group', /group|join|merge|link|combine|parent/i],
  ['new', /\bnew\b|add|create|open/i],
];
const cueFor = (name) => (CUES.find(([, re]) => re.test(name)) || ['spark'])[0];
const CUE_ICON = { undo: 'refresh', redo: 'refresh', zoom: 'search', save: 'down', new: 'plus', spark: 'sparkle' };
function cueSvg(kind) {
  const ic = (I[CUE_ICON[kind] || 'sparkle'] || '').replace(/<(path|circle|rect|ellipse)/g, '<$1 fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"');
  return `<svg class="cue-svg" viewBox="0 0 260 74" aria-hidden="true">
    <rect class="trk" x="6" y="21" width="248" height="32" rx="10"/>
    <rect class="b b1" x="14" y="26" width="70" height="22" rx="6"/>
    <rect class="b b2a" x="90" y="26" width="38" height="22" rx="6"/><rect class="b b2b" x="128" y="26" width="38" height="22" rx="6"/>
    <rect class="b b3" x="172" y="26" width="74" height="22" rx="6"/>
    <rect class="b b4" x="90" y="26" width="76" height="22" rx="6"/>
    <line class="blade" x1="128" y1="12" x2="128" y2="62"/>
    <rect class="lasso" x="84" y="20" width="88" height="34" rx="8"/>
    <path class="pin" d="M128 4c-6 0-10 4-10 9 0 7 10 15 10 15s10-8 10-15c0-5-4-9-10-9z"/>
    <circle class="play" cx="128" cy="37" r="15"/><path class="playtri" d="M123 29v16l13-8z"/>
    <g class="glyph"><svg x="112" y="21" width="32" height="32" viewBox="0 0 24 24">${ic}</svg></g>
  </svg>`;
}

function paintTrainKeys() {
  const box = $('#tr-keys');
  if (!box) return;
  box.textContent = '';
  const show = TR.phase === 'ask' ? TR.live : TR.last?.sc || '';
  if (show) box.append(capsEl(show, { big: true, pop: TR.phase !== 'ask' }));
  else box.append(h('span', { class: 'tr-wait', text: TR.phase === 'ask' ? (TR.learn ? 'Now press it…' : 'Press the shortcut…') : '' }));
}

function renderTrainSession(fresh = false) {
  const box = $('#train');
  if (!box || !TR.on) return;
  const p = TR.pack;
  if (fresh || !$('#tr-stage')) {
    box.textContent = '';
    const mini = h('div', { class: 'tr-cat' });
    box.append(h('div', { class: 'tr-session' },
      h('div', { class: 'tr-head' },
        libTile(p, 'pk-ico'),
        h('div', { class: 'txt' }, h('b', { class: 'display', text: p.name }), h('span', { id: 'tr-progress', class: 'hint' })),
        h('div', { class: 'tr-score' }, h('b', { id: 'tr-points', class: 'display' }), h('span', { id: 'tr-clock', class: 'hint', text: '0:00' })),
        h('span', { id: 'tr-streak', class: 'tr-streak' }),
        h('button', { class: 'btn small ghost', type: 'button', html: `${icon('x')}<span>Stop</span>`, onclick: () => { trainStop(); renderTrain(); } })),
      h('div', { class: 'tr-bar' }, h('span', { id: 'tr-bar' })),
      h('div', { id: 'tr-stage', class: 'tr-stage' }, mini,
        h('div', { class: 'tr-card' },
          h('div', { id: 'tr-section', class: 'tr-section' }),
          h('div', { id: 'tr-task', class: 'tr-task display' }),
          h('div', { id: 'tr-cue', class: 'tr-cue' }),
          h('div', { id: 'tr-learn', class: 'tr-learn' }),
          h('div', { id: 'tr-keys', class: 'tr-keys', 'aria-live': 'polite' }),
          h('div', { id: 'tr-answer', class: 'tr-answer' }))),
      h('div', { id: 'tr-foot', class: 'tr-foot' })));
    TR.mascot?.destroy?.();
    TR.mascot = new Mascot(mini, { size: 96, look: myLook() });
  }
  const cur = TR.cur;
  $('#tr-points').textContent = `${TR.score.toLocaleString()} pts`;
  $('#tr-progress').textContent = TR.phase === 'end' ? 'Round done' : `${Math.min(TR.n + (TR.phase === 'ask' ? 1 : 0), TR.len || 1e9)} of ${TR.len || '∞'} · ${TR.ok} right${TR.miss ? ` · ${TR.miss} missed` : ''}`;
  $('#tr-bar').style.width = TR.len ? `${Math.min(100, (100 * TR.n) / TR.len)}%` : '100%';
  const streak = $('#tr-streak');
  streak.textContent = TR.streak >= 2 ? `🔥 ${TR.streak}` : '';
  streak.classList.toggle('hot', TR.streak >= 5);
  const stage = $('#tr-stage');
  stage.classList.remove('right', 'wrong', 'paused', 'end', 'learn');
  if (['right', 'wrong', 'paused', 'end'].includes(TR.phase)) stage.classList.add(TR.phase);
  if (TR.learn && TR.phase === 'ask') stage.classList.add('learn');
  const demo = cur?.demo ? `demo:${cur.id}` : '';
  const kind = demo || (cur ? cueFor(cur.name) : 'spark');
  const cue = $('#tr-cue');
  if (demo) {
    if (cue.dataset.kind !== kind) {
      const svg = cleanDemo(cur.demo);
      cue.textContent = '';
      if (svg) cue.append(svg); else cue.innerHTML = cueSvg(cueFor(cur.name));
      cue.dataset.kind = kind;
    } else if (TR.phase === 'right') {
      const svg = cue.querySelector('svg');
      try { svg?.setCurrentTime?.(0); svg?.unpauseAnimations?.(); } catch { /* not animated */ }
    }
    cue.className = 'tr-cue cue-demo';
  } else {
    if (cue.dataset.kind !== kind || TR.phase === 'ask') { cue.innerHTML = cueSvg(kind); cue.dataset.kind = kind; }
    cue.className = `tr-cue cue-${kind}`;
  }
  const learnBox = $('#tr-learn');
  learnBox.textContent = '';
  const foot = $('#tr-foot');
  foot.textContent = '';
  if (TR.phase === 'end') {
    const acc = TR.n ? Math.round((100 * TR.ok) / TR.n) : 0;
    const avg = TR.times.length ? TR.times.reduce((a, b) => a + b, 0) / TR.times.length : 0;
    $('#tr-section').textContent = 'Round done';
    $('#tr-task').textContent = acc >= 90 ? 'Purr-fect paws!' : acc >= 70 ? 'Nice round!' : 'Good practice: that’s how it sticks.';
    $('#tr-keys').textContent = '';
    $('#tr-answer').textContent = `${TR.score.toLocaleString()} points · ${TR.ok}/${TR.n} right (${acc}%) · ${avg ? `${(avg / 1000).toFixed(1)} s per shortcut` : ''} · best streak ${TR.best} · ${clock(performance.now() - TR.started)}`;
    TR.mascot.react(2000);
    foot.append(...[
      TR.misses.length ? h('button', { class: 'btn strong', type: 'button', html: `${icon('target')}<span>Practice the ${TR.misses.length} I missed</span>`, onclick: () => startTrain(p, TR.misses.slice()) }) : null,
      h('button', { class: 'btn', type: 'button', html: `${icon('refresh')}<span>Another round</span>`, onclick: () => startTrain(p) }),
      h('button', { class: 'btn ghost', type: 'button', text: 'Back to all apps', onclick: () => { trainStop(); renderTrain(); } })].filter(Boolean));
    return;
  }
  $('#tr-section').textContent = [TR.learn && TR.phase === 'ask' ? 'New' : '', cur?.section, cur?.scope?.mode === 'only' ? scopeText(cur.scope).replace(/^Only in /, 'in ') : ''].filter(Boolean).join(' · ');
  $('#tr-task').textContent = cur?.name || '';
  if (TR.learn && TR.phase === 'ask') learnBox.append(h('span', { class: 'hint', text: 'New one. It’s ' }), capsEl(cur.keys), h('span', { class: 'hint', text: '. Press it to learn it.' }));
  const ans = $('#tr-answer');
  ans.textContent = '';
  if (TR.phase === 'wrong') ans.append(h('span', { text: TR.last?.sc ? 'Not quite. It’s ' : 'It’s ' }), capsEl(cur.keys), ...(cur.does ? [h('span', { class: 'hint', text: ` (sends ${K.plain(cur.does)})` })] : []));
  else if (TR.phase === 'right') ans.append(h('span', { class: 'good', text: TR.streak >= 5 ? ['Unstoppable!', 'On fire!', 'Paw-some!', 'Meow-velous!'][TR.streak % 4] : ['Yes!', 'Right!', 'Nice!', 'Got it!'][TR.n % 4] }));
  else if (TR.phase === 'paused') ans.append(h('span', { text: 'Paused. Your keyboard works normally again.' }));
  paintTrainKeys();
  if (TR.phase === 'right') { TR.mascot.react(900); requestAnimationFrame(() => cue.classList.add('go')); }
  if (TR.phase === 'wrong') { TR.mascot.setMood('awake'); stage.animate([{ transform: 'translateX(0)' }, { transform: 'translateX(-6px)' }, { transform: 'translateX(6px)' }, { transform: 'translateX(0)' }], { duration: 260 }); }
  if (TR.phase === 'ask') TR.mascot.setMood('listen');
  foot.append(...[
    TR.phase === 'paused'
      ? h('button', { class: 'btn strong', type: 'button', html: `${icon('paw')}<span>Keep going</span>`, onclick: () => { TR.phase = 'ask'; TR.t0 = performance.now(); TR.tPress = 0; renderTrainSession(); trainListen(); } })
      : h('button', { class: 'btn ghost', type: 'button', html: `${icon('info')}<span>Show me</span>`, disabled: TR.phase !== 'ask', onclick: () => trainJudge('__hint__') }),
    h('button', { class: 'btn ghost', type: 'button', text: 'Skip', disabled: TR.phase !== 'ask', onclick: () => { stopRecording(); trainNext(); } }),
    TR.phase === 'ask' ? h('button', { class: 'btn ghost', type: 'button', text: 'Pause', onclick: trainPause } ) : null,
    h('span', { class: 'spacer' }),
    h('span', { class: 'hint', text: TR.phase === 'ask' ? 'Esc pauses. Keys pressed here don’t reach any app.' : '' })].filter(Boolean));
}

window.addEventListener('blur', () => { if (TR.on && TR.phase === 'ask') trainPause(); });
document.addEventListener('visibilitychange', () => { if (document.hidden && TR.on && TR.phase === 'ask') trainPause(); });

// Real use: the shortcuts you're learning, counted when you press them in their app.
async function syncTracked() {
  if (!L.data) await libData().catch(() => null);
  const db = trainDb();
  const list = [];
  if (db.track) {
    for (const p of trainable()) {
      const st = db.items[p.id];
      if (!st) continue;
      for (const i of trainItems(p)) if (st[i.id]) list.push({ id: `${p.id}\u0001${i.id}`, keys: i.keys, apps: i.scope.mode === 'only' ? i.scope.apps : [] });
    }
  }
  invoke('set_tracked', { items: list.slice(0, 3000) }).catch(() => {});
}
async function pullTracked() {
  const got = await invoke('tracked_counts').catch(() => null);
  if (!got || !Object.keys(got).length) return;
  const db = trainDb();
  const day = (db.days[today()] ||= { ms: 0, answers: 0, ok: 0, real: 0 });
  for (const [key, n] of Object.entries(got)) {
    const [pid, iid] = key.split('\u0001');
    const st = db.items[pid]?.[iid];
    if (st) st.real = (st.real || 0) + n;
    day.real += n;
  }
  trainSave(db);
  if (S.view === 'train' && !TR.on) renderTrain();
}
setTimeout(syncTracked, 1500);
setInterval(pullTracked, 15000);

// ------------------------------------------------------------------ make your own, post to the store

function makeWithAI(kind = 'cheatsheet') {
  setAiKind(kind);
  setView('ai');
  setTimeout(() => $('#ai-want')?.focus(), 350);
}

function youDontNeed() {
  return h('div', { class: 'own-banner' }, h('span', { class: 'ic', html: icon('wand') }),
    h('div', { class: 'txt' }, h('b', { text: 'You don’t have to use these.' }),
      h('span', { class: 'hint', text: ` Make your own for any app in a minute: say what you want, ${cat()} writes the request, ChatGPT or Claude does the research, and the answer installs itself.` })),
    h('button', { class: 'btn small strong', type: 'button', text: 'Make my own', onclick: () => makeWithAI(S.view === 'templates' ? 'remap' : 'cheatsheet') }));
}

async function importCat(data) {
  const c = checkCat(data);
  if (!c) { toast('That cat needs a name and a fur colour.', { kind: 'warn' }); return false; }
  if (houseName(c.name)) { toast(`${c.name} is one of Cat Key’s own cats, so yours needs a name of its own. Change "name" in the answer, or ask the AI for another.`, { kind: 'warn', ms: 8000 }); return false; }
  await saveLook({ custom: [...(LOOK().custom || []).filter((x) => x.name !== c.name), c], cat: c.id });
  setView('warrior');
  sounds.mew();
  toast(`Say hi to ${c.name}!`);
  return true;
}

async function postPack(pack) {
  const ok = await confirmBox('Post this pack to the store?', 'GitHub opens in your browser with the pack filled in. Post it there: it shows with your GitHub name, and people can ♥ it. Cat Key never sees your login.', 'Open GitHub');
  if (!ok) return;
  const code = await shareCodeFor(stripPack(pack));
  try { await navigator.clipboard.writeText(code); } catch { /* the link carries it */ }
  const full = issueUrl('share-a-pack.yml', { title: `Pack: ${pack.name}`, app: packAppName(pack) || '', what: pack.description || '', pack: code });
  const url = full.length < 7900 ? full : issueUrl('share-a-pack.yml', { title: `Pack: ${pack.name}`, app: packAppName(pack) || '', what: pack.description || '' });
  invoke('open_link', { url }).catch((e) => toast(String(e), { kind: 'warn' }));
  if (url !== full) toast('The pack is big, so its code is on your clipboard: paste it into the form.', { ms: 9000 });
}

// ------------------------------------------------------------------ your cat: profiles, outfits, custom cats

const LOOK = () => S.config?.settings?.catLook || {};
const HEX = /^#[0-9a-f]{6}$/i;
const COLOR_KEYS = ['fur', 'belly', 'line', 'ear', 'eye', 'eyed', 'blush', 'nose', 'collar', 'gold', 'stripe', 'tip', 'whisker', 'muzzle', 'accent', 'zz'];

function mix(hex, to, t) {
  const p = (x, i) => parseInt(x.slice(1 + i * 2, 3 + i * 2), 16);
  const c = [0, 1, 2].map((i) => Math.round(p(hex, i) + (p(to, i) - p(hex, i)) * t));
  return `#${c.map((v) => v.toString(16).padStart(2, '0')).join('')}`;
}

/** A full set of fur colours from the few a person picks (or an AI suggests). */
function catColors({ fur = '#FFF7F0', belly = '#FFFFFF', eye = '#9B6BFF', collar = '#FF6FAE', stripes = false, muzzle = false } = {}, extra = {}) {
  const c = {
    fur, belly, line: mix(fur, '#1a0f1f', 0.62), ear: '#FFB8D2', eye, eyed: mix(eye, '#000000', 0.72), blush: '#FF9EC4', nose: '#FF7FAF',
    collar, gold: '#FFD24D', stripe: mix(fur, '#000000', 0.28), stripeOp: stripes ? 1 : 0, tip: stripes ? mix(fur, '#000000', 0.28) : mix(fur, '#000000', 0.08),
    whisker: mix(fur, '#000000', 0.45), muzzle: belly, muzzleOp: muzzle ? 1 : 0, accent: collar, zz: mix(eye, '#ffffff', 0.35),
  };
  for (const k of COLOR_KEYS) if (HEX.test(extra[k] || '')) c[k] = extra[k];
  return c;
}

/** Check a cat made by hand or by an AI: only colours, a name, ears and known outfit pieces survive. */
function checkCat(raw) {
  if (!raw || typeof raw !== 'object') return null;
  const src = raw.cat && typeof raw.cat === 'object' ? raw.cat : raw;
  const name = String(src.name || '').trim().slice(0, 24);
  const col = src.colors || src.colours || {};
  if (!name || !HEX.test(col.fur || '')) return null;
  return {
    id: /^c[a-z0-9]{4,20}$/.test(src.id || '') ? src.id : `c${Math.random().toString(36).slice(2, 10)}`,
    name,
    full: String(src.full || src.fullName || name).trim().slice(0, 60),
    tag: String(src.tag || 'Your cat').slice(0, 20),
    custom: true,
    theme: SKINS.some((k) => k.id === src.theme) ? src.theme : 'mochi',
    ears: src.ears === 'fold' ? 'fold' : 'normal',
    gear: [].concat(src.gear || []).filter((g) => gearById(g)).slice(0, 6),
    colors: catColors({ fur: col.fur, belly: HEX.test(col.belly || '') ? col.belly : '#FFFFFF', eye: HEX.test(col.eye || '') ? col.eye : '#9B6BFF',
      collar: HEX.test(col.collar || '') ? col.collar : '#FF6FAE', stripes: !!(src.stripes ?? col.stripes), muzzle: !!(src.muzzle ?? col.muzzle) }, col),
  };
}

const customCats = () => (LOOK().custom || []).map(checkCat).filter(Boolean);
const allCats = () => [...CATS, ...customCats()];
function myCat() {
  const s = S.config?.settings || {};
  const id = ({ sumbul: 'sonbol' })[LOOK().cat] || LOOK().cat || s.skin || 'mochi';
  return allCats().find((c) => c.id === id) || CATS.find((c) => c.id === s.skin) || CATS[0];
}
function gearOk(id, c = myCat()) {
  const g = gearById(id);
  return !!g && (g.rank <= rankFor(xpBreakdown().total).index || (c.gear || []).includes(id));
}
function myLook(c = myCat()) {
  const worn = LOOK().wear?.[c.id] ?? c.gear ?? [];
  return { skin: c.skin, colors: c.colors, ears: c.ears, gear: worn.filter((g) => gearOk(g, c)), face: c.face, patches: c.patches, pose: c.pose };
}
function saveLook(patch, extra = {}) {
  return commitSettings({ catLook: { ...LOOK(), ...patch }, ...extra }).then(() => { applyLook(); renderHero(); if (S.view === 'warrior') renderWarrior(); });
}
function catTitle(c) { return c.meme ? c.full : c.name; }
// True when a name belongs to one of Cat Key's own cats (theirs can't be taken or changed).
function houseName(n) {
  const k = String(n || '').trim().toLowerCase();
  return !!k && CATS.some((c) => [c.name, c.full].some((x) => x && x.toLowerCase() === k));
}
function chooseCat(c) {
  const extra = {};
  if (c.skin) extra.skin = c.skin;
  sounds.mew();
  hero?.knead(1200);
  // A new cat brings its own colour, everywhere (the app, the island, the taskbar…), even
  // when a colour was picked by hand before: that one is a tap away to keep.
  const pinned = lookNow().accent;
  const was = /^#[0-9a-f]{6}$/i.test(pinned || '') && c.id !== myCat().id ? pinned : null;
  if (was) extra.look = { ...lookNow(), accent: 'cat' };
  return saveLook({ cat: c.id }, extra).then(() => {
    if (was && catAccent(c).toLowerCase() !== was.toLowerCase()) {
      toast(`The colour follows ${catTitle(c)} now.`, { ms: 7000, action: { label: `Keep ${was.toUpperCase()}`, fn: () => setLook({ accent: was }) } });
    }
  });
}
function wear(id) {
  const c = myCat();
  const g = gearById(id);
  const now = myLook(c).gear;
  const on = now.includes(id);
  const next = on ? now.filter((x) => x !== id) : [...now.filter((x) => gearById(x)?.slot !== g.slot), id];
  clickSound();
  return saveLook({ wear: { ...(LOOK().wear || {}), [c.id]: next } });
}

function floatHearts(el) {
  if (!el || reduced()) return;
  const r = el.getBoundingClientRect();
  for (let i = 0; i < 6; i++) {
    const d = h('span', { class: 'heart-pop', text: ['♥', '🐾', '♥', '✦'][i % 4] });
    d.style.left = `${r.left + r.width * (0.2 + Math.random() * 0.6)}px`;
    d.style.top = `${r.top + r.height * 0.45}px`;
    d.style.animationDelay = `${i * 90}ms`;
    layer().append(d);
    setTimeout(() => d.remove(), 1700);
  }
}

// ------------------------------------------------------------------ Cat Warrior: XP, ranks, time saved

const COACH = { stats: null, at: 0, loading: null };
async function coachStats(force = false) {
  if (!force && COACH.stats && Date.now() - COACH.at < 15000) return COACH.stats;
  COACH.loading ||= invoke('coach_stats').then((x) => { COACH.stats = x; COACH.at = Date.now(); return x; }).catch(() => COACH.stats).finally(() => { COACH.loading = null; });
  return COACH.loading;
}

function learnedCount(db = trainDb()) {
  let n = 0;
  for (const p of Object.values(db.items)) for (const s of Object.values(p)) if ((s.box || 0) >= 4) n++;
  return n;
}

/**
 * XP, all from things already counted (so it can't drift): 10 per right answer,
 * 25 per day you practised, 50 per shortcut learned, 3 per real use of one you're
 * learning, 1 per shortcut you use anywhere (up to 400 a day) and 1 per 10 letters
 * typed right in the typing trainer (up to 600 a day).
 */
function xpBreakdown(db = trainDb(), cs = COACH.stats) {
  const x = { train: 0, practice: 0, learned: 50 * learnedCount(db), real: 0, used: 0, typed: 0 };
  for (const d of Object.values(db.days)) {
    x.train += 10 * (d.ok || 0);
    if (d.answers || d.typed) x.practice += 25;
    x.real += 3 * (d.real || 0);
    x.typed += Math.min(600, Math.floor((d.typed || 0) / 10));
  }
  for (const apps of Object.values(cs?.days || {})) {
    let n = 0;
    for (const a of Object.values(apps)) n += a.used || 0;
    x.used += Math.min(400, n);
  }
  x.total = x.train + x.practice + x.learned + x.real + x.used + x.typed;
  return x;
}

function checkRankUp() {
  const r = rankFor(xpBreakdown().total);
  let seen = null;
  try { seen = localStorage.getItem('catkey.rank'); localStorage.setItem('catkey.rank', String(r.index)); } catch { return; }
  if (seen == null || r.index <= Number(seen)) return;
  const gear = GEAR.filter((g) => g.rank === r.index).map((g) => g.name);
  hero?.knead(2200);
  trainSounds.done();
  const c = $('#cushion')?.getBoundingClientRect();
  if (c) confetti(c.left + c.width / 2, c.top + c.height / 3);
  toast(`Rank up! ${cat()} is now a ${r.name}.${gear.length ? ` New gear: ${gear.join(', ')}.` : ''}`, { ms: 9000, action: { label: 'Dress up', fn: () => setView('warrior') } });
}

const dayKeys = (n) => Array.from({ length: n }, (_, i) => { const d = new Date(); d.setDate(d.getDate() - i); return d.toLocaleDateString('en-CA'); });

/** Shortcut use and mouse trips per app, over the last 7 days. */
function timeStats(cs = COACH.stats) {
  const week = new Set(dayKeys(7));
  const per = new Map();
  const t = { used: 0, caught: 0, lostMs: 0, usedToday: 0 };
  for (const [day, apps] of Object.entries(cs?.days || {})) {
    for (const [exe, a] of Object.entries(apps)) {
      if (day === today()) t.usedToday += a.used || 0;
      if (!week.has(day)) continue;
      const p = per.get(exe) || { exe, used: 0, caught: 0, lostMs: 0 };
      p.used += a.used || 0;
      p.caught += a.caught || 0;
      p.lostMs += a.lostMs || 0;
      per.set(exe, p);
      t.used += a.used || 0;
      t.caught += a.caught || 0;
      t.lostMs += a.lostMs || 0;
    }
  }
  t.perShortcut = cs?.savedPerShortcutMs || 1600;
  t.savedMs = t.used * t.perShortcut;
  t.apps = [...per.values()].sort((a, b) => b.used + b.caught - (a.used + a.caught));
  return t;
}

const kcaps = (keys) => h('span', { class: 'keys-inline' }, ...String(keys).split('+').map((k) => h('span', { class: 'kc', text: k.trim() })));

/** "Alt+Left Arrow" (as an app writes it) → "Alt+Left" (as Cat Key writes it). */
function coachCombo(keys) {
  const map = { 'left arrow': 'Left', 'right arrow': 'Right', 'up arrow': 'Up', 'down arrow': 'Down', 'page up': 'PageUp', 'page down': 'PageDown', pgup: 'PageUp', pgdn: 'PageDown',
    plus: 'Equals', minus: 'Minus', del: 'Delete', ins: 'Insert', esc: 'Esc', escape: 'Esc', return: 'Enter', backspace: 'Backspace', spacebar: 'Space',
    '⌘': 'Win', cmd: 'Win', command: 'Win', '⌥': 'Alt', option: 'Alt', opt: 'Alt', '⌃': 'Ctrl', control: 'Ctrl', '⇧': 'Shift',
    '←': 'Left', '→': 'Right', '↑': 'Up', '↓': 'Down', '⌫ delete': 'Backspace', '⌦': 'Delete', space: 'Space', tab: 'Tab',
    ',': 'Comma', '.': 'Period', '/': 'Slash', ';': 'Semicolon', "'": 'Quote', '[': 'LBracket', ']': 'RBracket', '\\': 'Backslash', '-': 'Minus', '=': 'Equals', '`': 'Backtick' };
  const parts = String(keys).split('+').map((p) => p.trim()).filter(Boolean).map((p) => map[p.toLowerCase()] || p);
  const t = tidyCombo(parts.join('+'));
  return t.error ? null : t.value;
}

function coachTips() {
  return Object.entries(COACH.stats?.tips || {}).map(([id, t]) => ({ id, ...t })).sort((a, b) => b.n - a.n || b.last - a.last);
}

/** The things you did the long way, as a pack to practise. */
function coachPack(tips = coachTips()) {
  const items = [];
  for (const t of tips) {
    const keys = coachCombo(t.keys);
    if (!keys || items.some((i) => i.name === t.name && i.keys === keys)) continue;
    items.push({ name: t.name, keys, ...(t.app && !t.id.startsWith('*|') ? { only: [t.app] } : {}), note: `${t.n}× the long way` });
  }
  return { id: 'coach-misses', name: 'Caught by the coach', kind: 'cheatsheet', platform: 'both', description: 'Things you did with the mouse that have a shortcut.', sections: [{ name: 'Done the long way', items: items.slice(0, 40) }], _origin: 'coach' };
}

// ------------------------------------------------------------------ Coach page

/** Where a tip can sit, as on the tip window: the anchor and how to say it. */
const COACH_SPOTS = [
  ['top-left', 'Top left'], ['top-center', 'Top, like an island'], ['top-right', 'Top right'],
  ['left', 'Left'], ['center', 'Middle'], ['right', 'Right'],
  ['bottom-left', 'Bottom left'], ['bottom-center', 'Bottom'], ['bottom-right', 'Bottom right'],
];
const spotName = (pos) => pos.anchor === 'custom' ? 'Your own spot' : (COACH_SPOTS.find(([a]) => a === pos.anchor) || COACH_SPOTS[8])[1];
// A tip is 440 × 156 on a 1920 × 1032 work area, 10 px from the edges.
const TIP_FW = 440 / 1920, TIP_FH = 156 / 1032, TIP_MX = 10 / 1920, TIP_MY = 10 / 1032;
/** The tip's centre for an anchor, as a share of the work area. */
function spotCentre(anchor) {
  const l = TIP_MX + TIP_FW / 2, r = 1 - l, t = TIP_MY + TIP_FH / 2, b = 1 - t;
  return ({ 'top-left': [l, t], 'top-center': [0.5, t], 'top-right': [r, t], left: [l, 0.5], center: [0.5, 0.5], right: [r, 0.5],
    'bottom-left': [l, b], 'bottom-center': [0.5, b], 'bottom-right': [r, b] })[anchor] || [r, b];
}
const coachPos = () => ({ anchor: 'bottom-right', x: 0.5, y: 0.5, ...(S.config.settings.coachPos || {}) });
const mutedList = () => (S.config.settings.coachMuted || []).map((m) => String(m).toLowerCase());
const isMuted = (id) => mutedList().includes(String(id).toLowerCase());
function setMuted(id, on) {
  const list = new Set(mutedList());
  if (on) list.add(String(id).toLowerCase()); else list.delete(String(id).toLowerCase());
  return commitSettings({ coachMuted: [...list] });
}
function agoText(secs) {
  if (!secs || secs < 1e9) return '';
  const m = Math.max(0, Math.round((Date.now() / 1000 - secs) / 60));
  if (m < 1) return 'just now';
  if (m < 60) return `${m} min ago`;
  if (m < 60 * 24) return `${Math.round(m / 60)} h ago`;
  const d = Math.round(m / 1440);
  return d === 1 ? 'yesterday' : `${d} days ago`;
}

// ------------------------------------------------------------------ CatGPT

const CG = { info: null, at: 0, loading: null, sel: new Set(), ask: '', thumbs: new Map(), cat: null };
const CG_PREF = 'catkey.catgpt';
function cgPrefs() {
  const d = { app: 'claude', now: false, video: false, use: { claude: true, chatgpt: true }, open: { claude: 'app', chatgpt: 'app' } };
  try { const p = { ...d, ...JSON.parse(localStorage.getItem(CG_PREF) || '{}') }; p.open = { ...d.open, ...(p.open || {}) }; return p; } catch { return d; }
}
/** This AI opens as its website (in your own browser) rather than its app. Gemini always does. */
const cgWeb = (p, app) => app === 'gemini' || p.open?.[app] === 'web';
function cgSetPrefs(patch) {
  try { localStorage.setItem(CG_PREF, JSON.stringify({ ...cgPrefs(), ...patch })); } catch { /* not kept */ }
  renderCatGPT();
}
function cgLoad(force = false) {
  if (!force && CG.info && Date.now() - CG.at < 4000) return Promise.resolve(CG.info);
  CG.loading ||= invoke('catgpt_info').then((x) => { CG.info = x; CG.at = Date.now(); renderTabs(); return x; }).finally(() => { CG.loading = null; });
  return CG.loading;
}
// ------------------------------------------------------------------ permissions

// What Cat Key is allowed to do, each with a light: green on, red off, grey for one macOS
// asks about the first time it's needed. The essential ones make Cat Key work at all; while
// one is off, every page says so at the top (and the island does too).
const PERMS = { list: null, loading: false };
function permsLoad() {
  if (PERMS.loading) return Promise.resolve();
  PERMS.loading = true;
  return invoke('permissions_list').then((l) => { PERMS.list = l || []; }).catch(() => { PERMS.list = PERMS.list || []; }).finally(() => { PERMS.loading = false; });
}
const permsMissing = () => (PERMS.list || []).filter((p) => p.essential && p.state !== 'on');
function permsItem(el) {
  const miss = permsMissing().length;
  el.classList.toggle('alert', miss > 0);
  el.append(h('span', { class: `perm-dot ${miss ? 'off' : PERMS.list ? 'on' : ''}`, title: miss ? `${miss} essential permission${miss > 1 ? 's' : ''} off` : 'All set' }));
  return el;
}
function permBanner() {
  let bar = $('#perm-banner');
  const miss = permsMissing();
  if (!miss.length || S.view === 'perms') { bar?.remove(); return; }
  if (!bar) {
    bar = h('div', { id: 'perm-banner', class: 'perm-banner', role: 'alert' });
    $('#scroll main')?.prepend(bar);
  }
  bar.textContent = '';
  bar.append(h('span', { class: 'perm-dot off' }),
    h('span', { class: 'txt', text: `Cat Key needs ${miss.map((p) => p.name).join(' and ')} to work.` }),
    h('button', { class: 'btn small strong', type: 'button', text: 'Fix it', onclick: () => setView('perms') }));
}
function permRow(p) {
  const mac = PLAT() === 'mac';
  const light = p.state === 'on' ? 'on' : p.state === 'ask' ? 'ask' : 'off';
  const status = p.state === 'on' ? 'Allowed' : p.id === 'files' && p.state === 'ask' ? 'Optional' : p.state === 'ask' ? 'Asks when needed' : 'Not allowed';
  const act = async (cmd, done) => {
    try { await invoke(cmd, { id: p.id }); if (done) toast(done, { ms: 6000 }); } catch (e) { toast(String(e), { kind: 'warn' }); }
    setTimeout(() => permsLoad().then(() => { if (S.view === 'perms') renderPerms(); renderSide(); permBanner(); }), 1500);
  };
  const buttons = [];
  if (p.state !== 'on') {
    buttons.push(h('button', { class: `btn small${p.essential ? ' strong' : ''}`, type: 'button', text: p.id === 'admin' ? 'Allow once' : 'Allow',
      onclick: () => (p.id === 'admin' ? setAdmin(true) : act('permission_allow', mac ? (p.id === 'files' ? 'Full Disk Access is open in System Settings: press + under the list and pick Cat Key in Applications, or drag it in from the little card at the bottom of the screen.' : 'macOS asks first: answer its box. If System Settings opens, switch Cat Key on there (not in the list? press + under it, or drag Cat Key in from the little card at the bottom of the screen).') : '')) }));
  } else if (mac) {
    buttons.push(h('button', { class: 'btn small', type: 'button', text: 'Open Settings', onclick: () => act('permission_allow') }));
  }
  if (p.canRevoke && p.state !== 'off' && mac) {
    buttons.push(h('button', { class: 'btn small danger', type: 'button', text: 'Revoke', onclick: async () => {
      if (!(await confirmBox(`Take back ${p.name}?`, p.essential ? `Cat Key stops working until you allow it again. ${p.what}` : `macOS forgets Cat Key’s switch and asks again next time. ${p.what}`, 'Revoke', true))) return;
      act('permission_revoke', `${p.name}: taken back.`);
    } }));
  }
  return h('div', { class: `perm-row ${light}` },
    h('span', { class: `perm-dot ${light}` }),
    h('div', { class: 'perm-txt' }, h('b', { text: p.name }), h('span', { class: 'hint', text: p.what })),
    h('span', { class: `perm-state ${light}`, text: status }),
    h('div', { class: 'row' }, ...buttons));
}
// ------------------------------------------------------------------ first run
// A new install has everything on already (P-150). The first time, Cat Key opens on this page with a
// welcome: what's on, Cat Spot to try, and the one or two things the system asks the person to allow
// so everything works everywhere. It sets nothing by itself, and an install that was set up before
// never sees it.
const WELCOME = { on: false };
function welcomeCard() {
  const mac = PLAT() === 'mac';
  const linux = LINUX();
  const want = mac ? ['accessibility', 'screen'] : linux ? ['keyboard', 'reader'] : ['admin'];
  const left = (PERMS.list || []).filter((p) => want.includes(p.id) && p.state !== 'on');
  if (linux) {
    return h('section', { class: 'wr-card welcome-card' },
      h('h2', { class: 'display', text: `Welcome! ${cat()} is on` }),
      h('p', { class: 'hint', text: 'Everything is on already: Cat Spot (the Super key), the island at the top, CatGPT and Copy text. Typing sounds stay off until you want them.' }),
      h('div', { class: 'row welcome-try' },
        h('button', { class: 'btn strong', type: 'button', text: 'Try Cat Spot', onclick: () => invoke('spot_show').catch(() => {}) }),
        h('span', { class: 'hint', text: 'or press the Super key anywhere' })),
      left.length
        ? h('h3', { text: left.length === 1 ? 'One thing to allow' : 'Two things to allow' })
        : h('p', { class: 'hint', text: 'Nothing else to set up.' }),
      left.length ? h('p', { class: 'hint', text: 'Keyboard access lets the Super key, Cat Spot and your shortcuts work in every app. The text reader lets Copy text read the screen. Allow asks for your password once, the way Linux does for anything that changes the system.' }) : null,
      ...left.map(permRow),
      h('div', { class: 'row', style: { marginTop: '10px' } },
        h('button', { class: 'btn small', type: 'button', text: left.length ? 'Later' : 'Done', onclick: () => { WELCOME.on = false; renderPerms(); } })));
  }
  return h('section', { class: 'wr-card welcome-card' },
    h('h2', { class: 'display', text: `Welcome! ${cat()} is on` }),
    h('p', { class: 'hint', text: mac
      ? 'Everything is on already: Cat Spot (⌘ Space), the island at the top, the Cat Dock, a live wallpaper that follows your cat, and the widgets. Typing sounds stay off until you want them.'
      : 'Everything is on already: Cat Spot (the Windows key), the island at the top, the Cat Taskbar, a live wallpaper that follows your cat, and the widgets. Typing sounds stay off until you want them.' }),
    h('div', { class: 'row welcome-try' },
      h('button', { class: 'btn strong', type: 'button', text: 'Try Cat Spot', onclick: () => invoke('spot_show').catch(() => {}) }),
      h('span', { class: 'hint', text: mac ? 'or press ⌘ Space anywhere' : 'or press the Windows key anywhere' })),
    left.length
      ? h('h3', { text: mac ? (left.length === 1 ? 'One thing your Mac asks you to allow' : 'Two things your Mac asks you to allow') : 'One thing Windows asks you to allow' })
      : h('p', { class: 'hint', text: 'Nothing else to set up.' }),
    left.length ? h('p', { class: 'hint', text: mac
      ? 'Accessibility lets Cat Spot, your shortcuts and remapped keys work in every app. Screen Recording lets Copy text, screenshots and recordings see the screen. Allow brings up macOS’s own question.'
      : 'So Cat Spot, the Windows key and your shortcuts reach apps that run as administrator too (Task Manager, admin terminals, some games). Windows asks you once.' }) : null,
    ...left.map(permRow),
    h('div', { class: 'row', style: { marginTop: '10px' } },
      h('button', { class: 'btn small', type: 'button', text: left.length ? 'Later' : 'Done', onclick: () => { WELCOME.on = false; renderPerms(); } })));
}

function renderPerms() {
  const box = $('#perms-page');
  if (!box) return;
  if (!PERMS.list) { permsLoad().then(() => { if (S.view === 'perms') renderPerms(); }); }
  if (PERMS.kept === undefined) { PERMS.kept = null; invoke('permissions_kept').then((k) => { PERMS.kept = k; if (S.view === 'perms') renderPerms(); }).catch(() => {}); }
  const list = PERMS.list || [];
  const mac = PLAT() === 'mac';
  const ess = list.filter((p) => p.essential), opt = list.filter((p) => !p.essential);
  box.textContent = '';
  box.append(
    ...(WELCOME.on ? [welcomeCard()] : []),
    h('section', { class: 'wr-card' },
      h('h2', { class: 'display', text: 'Permissions' }),
      h('p', { class: 'hint', text: mac
        ? `What macOS lets Cat Key do. Green is allowed. Only Accessibility is needed for Cat Key to work; the others switch on one part each, and you can leave them off. Allow brings up macOS’s own question, or the right page of System Settings; if Cat Key isn’t in its list, drag it in from the little card at the bottom of the screen. ${PERMS.kept === false ? 'This copy of Cat Key isn’t signed with its certificate, so macOS sees each new version as a new app and asks again after an update.' : 'They stay through updates: every version is signed the same way, so macOS knows it’s still Cat Key.'}`
        : LINUX() ? 'What Linux lets Cat Key do. Green is allowed. Keyboard access is the one Cat Key needs; Allow asks for your password once.' : 'What Windows lets Cat Key do. Green is allowed.' }),
      // macOS only sees a permission switched on once the app starts again.
  mac ? h('div', { class: 'perm-restart' },
    h('div', { class: 'pr-txt' },
      h('h3', { text: 'Switched it on, but it still says no?' }),
      h('p', { class: 'hint', text: 'macOS often only lets Cat Key use a permission after Cat Key starts again. Quit and reopen it: everything comes back as it was, and the new permission counts.' })),
    h('button', { class: 'btn big strong pr-btn', type: 'button', html: `${icon('refresh')}<span>Quit and reopen Cat Key</span>`,
      onclick: () => invoke('app_relaunch').catch((e) => toast(String(e), { kind: 'err' })) })) : null,
      ess.length ? h('h3', { text: 'Needed to work' }) : null, ...ess.map(permRow),
      opt.length ? h('h3', { text: 'For some parts' }) : null, ...opt.map(permRow),
      list.length ? null : h('p', { class: 'hint', text: 'Looking…' }),
      h('div', { class: 'row', style: { marginTop: '10px' } }, h('button', { class: 'btn small', type: 'button', html: `${icon('refresh')}<span>Check again</span>`, onclick: () => permsLoad().then(() => { renderPerms(); renderSide(); }) }))));
}

/** The keys that open Cat Start on a Mac (⌘⌥Space unless you change them), as a shortcut of
 *  your own: Change opens it in the editor. */
function catStartKeysRow() {
  const kb = (k) => K.plain(k);
  const r = rules().find((x) => x.action?.type === 'launch' && /^catkey:\/\/(cat)?start\/?$/i.test((x.action.target || '').trim()));
  const keys = 'Win+Alt+Space';
  return settingRow('Cat Start keys', r ? 'Press them anywhere and Cat Start opens (again, and it closes). The cat’s nose on the Cat Dock opens it too.' : 'No keys open Cat Start yet: the cat’s nose on the Cat Dock does.',
    r ? h('div', { class: 'row' }, kcaps(kb(r.trigger)), h('button', { class: 'btn small', type: 'button', text: 'Change', onclick: () => openEditor(r) }))
      : h('button', { class: 'btn small strong', type: 'button', text: `Use ${kb(keys)}`, onclick: () => {
        if (rules().some((x) => x.trigger === keys)) { toast(`${kb(keys)} already does something. Choose other keys.`, { kind: 'warn' }); return; }
        commit({ ...S.config, rules: [...rules(), { id: newId(), enabled: true, name: 'Cat Start', trigger: keys, action: { type: 'launch', target: 'catkey://start', args: '' }, scope: { mode: 'all', apps: [] } }] })
          .then(() => toast(`${kb(keys)} opens Cat Start, anywhere.`));
      } }));
}
const cgRules = () => rules().filter((r) => r.action?.type === 'launch' && /^catkey:\/\/catgpt\/?$/i.test((r.action.target || '').trim()));
const cgDefaultKeys = () => (PLAT() === 'mac' ? 'Win+Shift+Space' : 'Ctrl+Shift+Space');
const editable = (it) => ['shot', 'canvas', 'rec'].includes(it.kind) || (it.kind === 'file' && /\.(png|jpe?g|webp|bmp|mp4|webm|mov)$/i.test(it.name));
const CG_KIND = { shot: ['📸', 'Screenshot'], canvas: ['✏️', 'Canvas'], rec: ['🎥', 'Recording'], note: ['📝', 'Note'], file: ['📄', 'File'] };
function cgThumb(it, img) {
  if (CG.thumbs.has(it.id)) { img.src = CG.thumbs.get(it.id); return; }
  invoke('catgpt_image', { id: it.id, frame: null }).then((url) => {
    if (!url) return;
    const im = new Image();
    im.onload = () => {
      const k = Math.min(1, 360 / im.naturalWidth);
      const c = document.createElement('canvas');
      c.width = Math.max(1, Math.round(im.naturalWidth * k));
      c.height = Math.max(1, Math.round(im.naturalHeight * k));
      c.getContext('2d').drawImage(im, 0, 0, c.width, c.height);
      const small = c.toDataURL('image/jpeg', 0.8);
      CG.thumbs.set(it.id, small);
      img.src = small;
    };
    im.src = url;
  }).catch(() => {});
}
async function cgDo(cmd, args = {}, ok = '') {
  try {
    const r = await invoke(cmd, args);
    if (ok) toast(ok);
    cgLoad(true).then(() => { if (S.view === 'catgpt') renderCatGPT(); });
    return r;
  } catch (e) {
    toast(String(e), { kind: 'warn', ms: 8000 });
    return null;
  }
}
const AI_EM = { claude: '🧡', chatgpt: '💚', gemini: '💙' };
const AI_NAME = { claude: 'Claude', chatgpt: 'ChatGPT', gemini: 'Gemini' };
async function cgSend(app, dest) {
  const p = cgPrefs();
  const name = AI_NAME[app] || 'Claude';
  toast(`Opening ${name}…`);
  const msg = await cgDo('catgpt_send', { req: { app, dest, ids: [...CG.sel], text: CG.ask.trim(), now: !!p.now, video: !!p.video, web: cgWeb(p, app) } });
  if (msg) { toast(msg, { ms: 6000 }); CG.sel.clear(); CG.ask = ''; renderCatGPT(); }
}
function cgSendMenu(anchor, app, others = []) {
  const name = AI_NAME[app] || 'Claude';
  const pop = h('div', { class: 'pop', role: 'menu' },
    others.length ? h('div', { class: 'pop-label', text: 'A new chat in another AI, this time' }) : null,
    ...others.map((a) => menuItem('plus', `${AI_NAME[a.id] || a.name}${cgWeb(cgPrefs(), a.id) ? ' (web)' : ''}`, () => cgSend(a.id, 'new'))),
    others.length ? h('div', { class: 'sep' }) : null,
    h('div', { class: 'pop-label', text: `In ${name}` }),
    menuItem('app', 'The chat that’s open', () => cgSend(app, 'open')),
    app === 'gemini' ? null : h('div', { class: 'pop-label', text: 'Recent chats' }),
    app === 'gemini' ? null : h('div', { class: 'cg-recent', text: 'Looking…' }));
  showPop(anchor, pop);
  if (app === 'gemini') return;
  invoke('catgpt_recent', { app }).then((list) => {
    const box = pop.querySelector('.cg-recent');
    if (!box) return;
    box.textContent = '';
    if (!list?.length) { box.append(h('span', { class: 'hint', text: app === 'claude' ? 'Not readable here: “The chat that’s open” works.' : 'None found.' })); return; }
    for (const r of list) box.append(menuItem('chev', r.title, () => cgSend(app, r.dest)));
  }).catch(() => {});
}

function renderCatGPT() {
  const box = $('#catgpt-page');
  if (!box) return;
  if (!CG.info && !CG.loading) cgLoad().then(() => { if (S.view === 'catgpt') renderCatGPT(); }).catch((e) => toast(String(e), { kind: 'err' }));
  CG.cat?.destroy();
  const keepScroll = $('#scroll').scrollTop;
  box.textContent = '';
  const info = CG.info || { apps: [], items: [], dir: '', bytes: 0, recording: false, canCapture: true };
  const p = cgPrefs();
  const mac = PLAT() === 'mac';
  const kb = (k) => K.plain(k);

  // ---- what it is, and the tools
  const holder = h('span', { class: 'cp-cat' });
  const tool = (em, label, fn, title) => h('button', { class: 'btn small', type: 'button', title: title || label, onclick: fn }, h('span', { class: 'em', text: em }), h('span', { text: label }));
  const cgArea = () => { try { return localStorage.getItem('catkey.catgpt.area') === '1'; } catch { return false; } };
  box.append(h('div', { class: 'cp-hero cg-hero' }, holder,
    h('div', { class: 'txt' },
      h('h2', { class: 'display', text: 'CatGPT' }),
      h('p', { class: 'hint', text: `Show Claude or ChatGPT what’s on your screen, fast. It lives on the Cat Island: press your CatGPT keys (or rest the pointer on the island) and its CatGPT card opens. Screenshots, drawings on the screen, very light recordings, notes and files wait in the basket; send them to a new chat, the one that’s open or a recent one, left as a draft so you can still pick the model. The CatGPT app keeps all of it in its own window, with your terminals (Claude Code and Codex too) and your AI chats.` }),
      h('div', { class: 'row cg-tools' },
        tool('📸', cgArea() ? 'Screenshot an area' : 'Screenshot', () => cgDo('catgpt_shot', { area: cgArea() }, 'Screenshot in the basket.')),
        tool('✏️', 'Draw on the screen', () => cgDo('catgpt_draw', { blank: false })),
        tool(info.recording ? '⏹️' : '🎥', info.recording ? 'Stop recording' : cgArea() ? 'Record an area' : 'Record', () => cgDo('catgpt_record', { on: !info.recording, area: cgArea() }, info.recording ? '' : 'Recording. Press your CatGPT keys or Stop to finish.')),
        h('label', { class: 'cg-area', title: 'Screenshots and recordings take just the part of the screen you drag around (the island and the CatGPT app share this)' },
          h('input', { type: 'checkbox', checked: cgArea(), onchange: (e) => { try { localStorage.setItem('catkey.catgpt.area', e.target.checked ? '1' : '0'); } catch { /* fine */ } renderCatGPT(); } }), h('span', { text: 'Area' })),
        tool('📎', 'Add files', () => cgDo('catgpt_pick_files'))),
      h('div', { class: 'row cg-tools' },
        h('button', { class: 'btn small strong', type: 'button', title: 'Its own window: everything you made, your terminals (Claude Code and Codex too) and your AI chats', onclick: () => invoke('hub_open', { view: 'captures' }).catch((e) => toast(String(e), { kind: 'err' })) }, h('span', { class: 'em', text: '🐱' }), h('span', { text: 'Open the CatGPT app' })),
        tool('⌨️', 'A terminal', () => invoke('hub_open', { view: 'terminal' }).catch((e) => toast(String(e), { kind: 'err' })), mac ? 'Your shell (zsh), styled and easy to read' : 'PowerShell, styled and easy to read'),
        tool('💬', 'Chats & AI apps', () => invoke('hub_open', { view: 'chats' }).catch((e) => toast(String(e), { kind: 'err' }))))),
  ));
  CG.cat = new Mascot(holder, { size: 84, look: myLook() });

  if (mac && !info.canCapture) {
    box.append(h('section', { class: 'wr-card cg-warn' },
      h('h3', { text: 'macOS needs your OK to see the screen' }),
      h('p', { class: 'hint', text: 'Screenshots, the canvas and recordings need Screen & System Audio Recording. Press the button, switch on Cat Key in the list, then choose Quit & Reopen. Already on from an earlier version? The button clears that old switch and asks again.' }),
      h('div', { class: 'row' }, h('button', { class: 'btn small strong', type: 'button', text: 'Allow screen recording', onclick: () => invoke('mac_allow', { what: 'screen' }).then((ok) => toast(ok ? 'Allowed.' : 'Switch on Cat Key in that list, then choose Quit & Reopen.', { ms: 10000 })).catch((e) => toast(String(e), { kind: 'err' })) }))));
  }

  // ---- the keys, the apps, how it sends
  const sc = cgRules()[0];
  const keysRow = sc
    ? h('div', { class: 'row' }, kcaps(kb(sc.trigger)), h('button', { class: 'btn small', type: 'button', text: 'Change', onclick: () => openEditor(sc) }))
    : h('div', { class: 'row' },
      h('button', { class: 'btn small strong', type: 'button', text: `Use ${kb(cgDefaultKeys())}`, onclick: () => {
        const keys = cgDefaultKeys();
        if (rules().some((r) => r.trigger === keys)) { toast(`${kb(keys)} already does something. Choose other keys.`, { kind: 'warn' }); return; }
        commit({ ...S.config, rules: [...rules(), { id: newId(), enabled: true, name: 'CatGPT', trigger: keys, action: { type: 'launch', target: 'catkey://catgpt', args: '' }, scope: { mode: 'all', apps: [] } }] })
          .then(() => toast(`${kb(keys)} opens CatGPT on the island, anywhere.`));
      } }),
      h('button', { class: 'btn small', type: 'button', text: 'Choose keys', onclick: () => openEditor({ id: newId(), enabled: true, name: 'CatGPT', trigger: '', action: { type: 'launch', target: 'catkey://catgpt', args: '' }, scope: { mode: 'all', apps: [] } }, { isNew: true }) }));
  const appRows = info.apps.map((a) => settingRow(
    a.id === 'gemini' ? `${AI_EM.gemini} Gemini` : `${AI_EM[a.id] || '✦'} ${a.name} app`,
    a.id === 'gemini' ? 'Opens in your browser (gemini.google.com), signed in the way you already are. The pictures and your words are pasted into a new chat.'
      : cgWeb(p, a.id) ? `Opens ${a.id === 'claude' ? 'claude.ai' : 'chatgpt.com'} in your own browser, signed in the way you already are; the pictures and your words are pasted into a new chat.`
      : a.installed ? `On this computer${a.deep ? '. New chats open with your words already typed in.' : '.'}` : `Not on this computer: choose Web to use ${a.id === 'claude' ? 'claude.ai' : 'chatgpt.com'} in your browser, or get the app from ${a.id === 'claude' ? 'claude.com/download' : 'chatgpt.com/download'}.`,
    h('div', { class: 'row' },
      a.id === 'gemini' ? null : h('div', { class: 'seg soft mini', role: 'group', 'aria-label': `Open ${a.name} as` },
        ...[['app', 'App'], ['web', 'Web']].map(([v, t]) => h('button', { type: 'button', 'aria-pressed': String((p.open?.[a.id] || 'app') === v), title: v === 'web' ? `${a.name}’s website, in your own browser` : `The ${a.name} app`, text: t,
          onclick: () => cgSetPrefs({ open: { ...(p.open || {}), [a.id]: v } }) }))),
      h('label', { class: 'cg-radio' }, h('input', { type: 'radio', name: 'cg-app', checked: p.app === a.id, disabled: !a.installed && !cgWeb(p, a.id), onchange: () => cgSetPrefs({ app: a.id }) }), h('span', { text: 'Default' })),
      switchEl((a.installed || cgWeb(p, a.id)) && p.use?.[a.id] !== false, `Offer ${a.name}`, () => cgSetPrefs({ use: { ...(p.use || {}), [a.id]: p.use?.[a.id] === false } })))));
  box.append(h('section', { class: 'wr-card cg-setup' },
    h('h3', { text: 'Your CatGPT keys' }),
    h('p', { class: 'hint', text: `They open CatGPT on the island wherever you are. While a recording runs, they stop it.${mac ? ' ⌘ is shown as Win here.' : ''}` }),
    keysRow,
    h('h3', { text: 'Connected apps', style: { marginTop: '10px' } }),
    ...appRows,
    settingRow('When it’s in the message box', p.now ? 'Cat Key presses Enter for you once the files are in.' : 'It waits there, so you can change the model or effort, then press Enter yourself.',
      h('div', { class: 'seg soft', role: 'group', 'aria-label': 'After pasting' },
        h('button', { type: 'button', 'aria-pressed': String(!p.now), text: 'Leave it as a draft', onclick: () => cgSetPrefs({ now: false }) }),
        h('button', { type: 'button', 'aria-pressed': String(!!p.now), text: 'Send it right away', onclick: () => cgSetPrefs({ now: true }) }))),
    settingRow('Recordings as video files too', 'AI chats read pictures, so a recording goes as a few stills from it. Switch this on to attach the video file as well.',
      switchEl(!!p.video, 'Attach video files', () => cgSetPrefs({ video: !p.video }))),
    h('h3', { text: 'Recording', style: { marginTop: '10px' } }),
    settingRow('Record the microphone too', `Your voice goes into the video with the screen.${mac ? ' macOS asks for the microphone the first time.' : ' Windows needs “Let desktop apps access your microphone” switched on (Settings → Privacy & security → Microphone).'} While it records, the microphone button beside the island silences it for a moment.`,
      switchEl(!!S.config.settings.rec?.mic, 'Record the microphone', () => invoke('catgpt_rec_set', { mic: !S.config.settings.rec?.mic }).catch((e) => toast(String(e), { kind: 'warn' })))),
    settingRow('Where the controls sit', 'While it records, the time and the buttons (microphone, pen to draw on the video, Stop) hang beside the island at the top, never over it. Split: the time on its left, the buttons on its right.',
      h('div', { class: 'seg soft', role: 'group', 'aria-label': 'Where the recording controls sit' },
        ...[['left', 'Left of it'], ['split', 'Split'], ['right', 'Right of it']].map(([v, l]) => h('button', { type: 'button', 'aria-pressed': String((S.config.settings.rec?.spot || 'split') === v), text: l,
          onclick: () => invoke('catgpt_rec_set', { spot: v }).catch((e) => toast(String(e), { kind: 'warn' })) }))))));

  // ---- the basket
  const items = info.items || [];
  const fresh = items.filter((i) => !i.sent);
  const grid = h('div', { class: 'cg-grid' });
  for (const it of items) {
    const [em, kind] = CG_KIND[it.kind] || ['📄', 'File'];
    const on = CG.sel.has(it.id);
    let thumb;
    if (['shot', 'canvas', 'rec'].includes(it.kind) || (it.kind === 'file' && /\.(png|jpe?g|gif|webp|bmp)$/i.test(it.name))) {
      const img = h('img', { alt: '', loading: 'lazy' });
      thumb = h('div', { class: 'cg-thumb' }, img, it.kind === 'rec' ? h('span', { class: 'dur', text: `🎥 ${Math.round(it.secs || 0)} s` }) : null);
      cgThumb(it, img);
    } else if (it.kind === 'note') thumb = h('div', { class: 'cg-thumb note', text: it.text.slice(0, 220) });
    else thumb = h('div', { class: 'cg-thumb file' }, h('span', { class: 'em', text: '📄' }), h('span', { text: (it.name.split('.').pop() || '').toUpperCase().slice(0, 5) }));
    grid.append(h('div', { class: `cg-item${on ? ' on' : ''}${it.sent ? '' : ' fresh'}`, role: 'listitem' },
      h('label', { class: 'cg-pick', title: 'Send this one' }, h('input', { type: 'checkbox', checked: on, onchange: (e) => { if (e.target.checked) CG.sel.add(it.id); else CG.sel.delete(it.id); renderCatGPT(); } })),
      thumb,
      h('div', { class: 'cg-meta' }, h('b', { text: it.kind === 'note' || it.kind === 'file' ? it.name : `${em} ${kind}` }),
        h('span', { text: [it.kind === 'note' ? null : fmtBytes(it.bytes), agoText(it.added), it.sent ? 'sent' : 'new'].filter(Boolean).join(' · ') })),
      h('div', { class: 'cg-acts' },
        editable(it) ? h('button', { class: 'tbtn', type: 'button', title: 'Edit: draw on it, trim a video', 'aria-label': 'Edit', html: icon('edit'), onclick: () => invoke('editor_open', { id: it.id }).catch((e) => toast(String(e), { kind: 'warn' })) }) : null,
        it.kind === 'note' ? null : h('button', { class: 'tbtn', type: 'button', title: 'Open', 'aria-label': 'Open', html: icon('launch'), onclick: () => cgDo('catgpt_open_item', { id: it.id, reveal: false }) }),
        it.kind === 'note' ? null : h('button', { class: 'tbtn', type: 'button', title: 'Show in Cat Finder', 'aria-label': 'Show in Cat Finder', html: icon('folder'), onclick: () => cgDo('catgpt_open_item', { id: it.id, reveal: true }) }),
        h('button', { class: 'tbtn', type: 'button', title: 'Remove', 'aria-label': 'Remove', html: icon('trash'), onclick: () => { CG.sel.delete(it.id); cgDo('catgpt_remove', { ids: [it.id] }); } }))));
  }
  const noteBox = h('textarea', { class: 'field', rows: '2', placeholder: 'Ask something with it (optional): “What’s wrong on this page?”', value: CG.ask, oninput: (e) => { CG.ask = e.target.value; } });
  const pickInfo = CG.sel.size ? `${CG.sel.size} picked` : fresh.length ? `The ${fresh.length} new one${fresh.length > 1 ? 's' : ''} go${fresh.length > 1 ? '' : 'es'}` : 'Nothing new: a screenshot is taken';
  // One button: a new chat in your default AI. Its arrow: another AI this time, or a chat
  // that's already going.
  const can = info.apps.filter((a) => (a.installed || cgWeb(p, a.id)) && p.use?.[a.id] !== false);
  const def = can.find((a) => a.id === p.app) || can[0];
  const sendBtns = def ? [h('div', { class: 'split-btn' },
    h('button', { class: 'btn primary', type: 'button', title: `A new ${def.name} chat${cgWeb(p, def.id) ? ', on the web' : ''}`, html: `<span class="em">${AI_EM[def.id] || '✦'}</span><span>Send to ${def.name}</span>`, onclick: () => cgSend(def.id, 'new') }),
    h('button', { class: 'btn primary dd', type: 'button', title: 'Another AI this time, or a chat that’s already going', 'aria-label': 'More ways to send', html: icon('chev'),
      onclick: (e) => cgSendMenu(e.currentTarget, def.id, can.filter((a) => a.id !== def.id)) }))] : [];
  box.append(h('section', { class: 'wr-card cg-basket' },
    h('div', { class: 'row-between' }, h('h3', { text: `The basket${items.length ? ` · ${items.length}` : ''}` }),
      h('div', { class: 'row' },
        items.length && CG.sel.size < items.length ? h('button', { class: 'link', type: 'button', text: 'Pick all', onclick: () => { CG.sel = new Set(items.map((i) => i.id)); renderCatGPT(); } }) : null,
        items.length ? h('button', { class: 'link', type: 'button', text: 'Pick the new ones', onclick: () => { CG.sel = new Set(fresh.map((i) => i.id)); renderCatGPT(); } }) : null,
        CG.sel.size ? h('button', { class: 'link', type: 'button', text: 'Pick none', onclick: () => { CG.sel.clear(); renderCatGPT(); } }) : null,
        CG.sel.size ? h('button', { class: 'link danger', type: 'button', text: `Remove ${CG.sel.size}`, onclick: () => { const ids = [...CG.sel]; CG.sel.clear(); cgDo('catgpt_remove', { ids }); } }) : null)),
    items.length ? h('div', { class: 'cg-grid-wrap', role: 'list' }, grid)
      : h('div', { class: 'cg-empty' }, h('span', { class: 'em', text: '🧺' }), h('span', { text: 'Empty. Take a screenshot, draw on the screen, record or drop files here.' })),
    noteBox,
    h('div', { class: 'row cg-send' }, h('span', { class: 'hint', text: pickInfo }), h('span', { style: { flex: '1' } }), ...(sendBtns.length ? sendBtns : [h('span', { class: 'hint', text: 'Connect Claude or ChatGPT above to send.' })])),
    h('div', { class: 'row-between cg-folder' },
      h('span', { class: 'hint', text: `Kept in ${info.dir || 'Cat Key’s folder'} · ${fmtBytes(info.bytes)}` }),
      h('div', { class: 'row' },
        h('button', { class: 'btn small', type: 'button', html: `${icon('folder')}<span>Open the folder</span>`, onclick: () => cgDo('catgpt_open_folder') }),
        h('button', { class: 'btn small danger', type: 'button', html: `${icon('trash')}<span>Clear everything</span>`, onclick: async () => {
          if (!(await confirmBox('Clear the CatGPT basket?', `Every screenshot, canvas, recording, note and file in it is deleted from this computer (${fmtBytes(info.bytes)}).`, 'Clear everything', true))) return;
          CG.sel.clear(); CG.thumbs.clear();
          cgDo('catgpt_clear', {}, 'The basket is empty.');
        } })))));

  // Drop files on the page to put them in the basket.
  box.ondragover = (e) => { e.preventDefault(); box.classList.add('drop'); };
  box.ondragleave = () => box.classList.remove('drop');
  box.ondrop = (e) => { e.preventDefault(); box.classList.remove('drop'); };
  $('#scroll').scrollTop = keepScroll;
}

/** Adjust: a new shortcut of your own that does what the tip said, in the app it was seen in. */
function adjustFromTip(t) {
  if (!t || !t.name) return;
  const anyApp = String(t.id || '').startsWith('*|') || !t.app;
  const where = anyApp ? '' : ` in ${t.appName || appName(t.app)}`;
  openEditor({ id: newId(), enabled: true, name: t.name, trigger: '', action: { type: 'keys', keys: coachCombo(t.keys) || '' },
    scope: anyApp ? { mode: 'all', apps: [] } : { mode: 'only', apps: [t.app] } }, { isNew: true });
  toast(`Press the keys you’d like for “${t.name}”${where}. ${cat()} sends ${t.keys} for you.`, { ms: 7000 });
}

const CP = { drag: null, cat: null, key: '' };
function renderCoach() {
  const box = $('#coach-page');
  if (!box) return;
  if (!COACH.stats && !COACH.loading) coachStats().then(() => { if (S.view === 'coach') renderCoach(); });
  CP.cat?.destroy();
  const keepScroll = $('#scroll').scrollTop;
  box.textContent = '';
  const s = S.config.settings;
  const on = s.coach !== false;
  const tips = coachTips();
  const t = timeStats();

  // ---- on or off
  const holder = h('span', { class: 'cp-cat' });
  box.append(h('div', { class: 'cp-hero' }, holder,
    h('div', { class: 'txt' },
      h('h2', { class: 'display', text: 'Shortcut Coach' }),
      h('p', { class: 'hint', text: `When you click something that has a shortcut, ${cat()} shows its keys in a small note. Ignore a tip and it never comes back, Dismiss it for now, or Adjust it into a shortcut of your own. Nothing is recorded: only the name of what you clicked is read, the way screen readers do.` }),
      h('div', { class: 'row cp-acts' },
        h('button', { class: 'btn small strong', type: 'button', html: `${icon('sparkle')}<span>Show me a tip</span>`, onclick: () => invoke('coach_demo').catch((e) => toast(String(e), { kind: 'warn' })) }),
        h('span', { class: 'hint', text: on ? `${fmtCount(t.caught)} caught this week` : 'Off: no tips show up.' }))),
    switchEl(on, 'Shortcut Coach', () => commitSettings({ coach: !on }).then(renderCoach))));
  CP.cat = new Mascot(holder, { size: 84, look: myLook() });

  // ---- where tips show up
  const pos = coachPos();
  const work = h('div', { class: 'cp-work' });
  const screen = h('div', { class: 'cp-screen', role: 'group', 'aria-label': 'Where tips show up' }, work,
    h('div', { class: 'cp-taskbar', 'aria-hidden': 'true' }, h('i'), h('i'), h('i'), h('i')));
  const label = h('b', { text: spotName(pos) });
  let cur = [0.5, 0.5]; // where the note's centre is now (it may still be gliding there)
  const place = (el, c) => { el.style.left = `${c[0] * 100}%`; el.style.top = `${c[1] * 100}%`; if (el.classList.contains('cp-chip')) cur = c; };
  const save = (next) => {
    label.textContent = spotName(next);
    for (const b of work.querySelectorAll('.cp-slot')) b.classList.toggle('on', b.dataset.anchor === next.anchor);
    chip.classList.toggle('island', next.anchor === 'top-center');
    return commitSettings({ coachPos: next });
  };
  for (const [anchor, name] of COACH_SPOTS) {
    const slot = h('button', { class: `cp-slot${pos.anchor === anchor ? ' on' : ''}`, type: 'button', 'data-anchor': anchor, 'aria-label': `Show tips: ${name}`, title: name,
      onclick: (e) => { e.stopPropagation(); place(chip, spotCentre(anchor)); save({ anchor, x: pos.x, y: pos.y }); } });
    place(slot, spotCentre(anchor));
    work.append(slot);
  }
  const chip = h('button', { class: `cp-chip${pos.anchor === 'top-center' ? ' island' : ''}`, type: 'button', 'aria-label': `Tip position: ${spotName(pos)}. Drag it, or use the arrow keys.` },
    h('span', { class: 'face', html: icon('paw') }), h('span', { class: 'txt' }, h('b', { text: 'Back' }), h('span', { text: 'Alt + ←' })));
  place(chip, pos.anchor === 'custom' ? [pos.x, pos.y] : spotCentre(pos.anchor));
  work.append(chip);

  // Drag the note anywhere; near a spot it snaps there.
  const clampC = ([x, y]) => [Math.min(1 - TIP_FW / 2, Math.max(TIP_FW / 2, x)), Math.min(1 - TIP_FH / 2, Math.max(TIP_FH / 2, y))];
  const nearest = ([x, y], within = 0.06) => {
    const r = work.getBoundingClientRect();
    let best = null, bestD = Infinity;
    for (const [a] of COACH_SPOTS) {
      const [sx, sy] = spotCentre(a);
      const d = Math.hypot((sx - x) * r.width, (sy - y) * r.height);
      if (d < bestD) { best = a; bestD = d; }
    }
    return bestD <= r.width * within ? best : null;
  };
  const markNear = (a) => { for (const b of work.querySelectorAll('.cp-slot')) b.classList.toggle('near', b.dataset.anchor === a); };
  const finish = (c, within) => {
    markNear(null);
    const a = nearest(c, within);
    if (a) { place(chip, spotCentre(a)); return save({ anchor: a, x: pos.x, y: pos.y }); }
    const [x, y] = c.map((v) => Math.round(v * 1000) / 1000);
    pos.x = x; pos.y = y;
    return save({ anchor: 'custom', x, y });
  };
  const fromPointer = (e, off = [0, 0]) => {
    const r = work.getBoundingClientRect();
    return clampC([(e.clientX - r.left - off[0]) / r.width, (e.clientY - r.top - off[1]) / r.height]);
  };
  chip.addEventListener('pointerdown', (e) => {
    if (e.button !== 0) return;
    const cr = chip.getBoundingClientRect();
    CP.drag = { off: [e.clientX - (cr.left + cr.width / 2), e.clientY - (cr.top + cr.height / 2)], moved: false, c: null };
    chip.setPointerCapture(e.pointerId);
    chip.classList.add('dragging');
    e.preventDefault();
  });
  chip.addEventListener('pointermove', (e) => {
    if (!CP.drag) return;
    const c = fromPointer(e, CP.drag.off);
    CP.drag.moved = true;
    CP.drag.c = c;
    place(chip, c);
    chip.classList.toggle('island', false);
    markNear(nearest(c));
  });
  const endDrag = () => {
    if (!CP.drag) return;
    const d = CP.drag;
    CP.drag = null;
    chip.classList.remove('dragging');
    if (d.moved && d.c) finish(d.c);
    else chip.classList.toggle('island', coachPos().anchor === 'top-center');
  };
  chip.addEventListener('pointerup', endDrag);
  chip.addEventListener('pointercancel', endDrag);
  let keyTimer = 0;
  chip.addEventListener('keydown', (e) => {
    const step = e.shiftKey ? 0.08 : 0.02;
    const dir = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[e.key];
    if (!dir) return;
    e.preventDefault();
    const c = clampC([cur[0] + dir[0], cur[1] + dir[1]]);
    place(chip, c);
    chip.classList.toggle('island', false);
    markNear(nearest(c, 0.012));
    clearTimeout(keyTimer);
    // Arrow keys move in small steps, so they only land on a spot when they reach it.
    keyTimer = setTimeout(() => finish(c, 0.012), 450);
  });
  // Or click anywhere on the little screen.
  work.addEventListener('click', (e) => {
    if (e.target !== work) return;
    const c = fromPointer(e);
    place(chip, c);
    finish(c);
  });
  box.append(h('section', { class: 'wr-card' },
    h('div', { class: 'row-between' }, h('h3', { text: 'Where tips show up' }),
      h('span', { class: 'cp-now' }, 'Now: ', label)),
    h('p', { class: 'hint', text: 'Drag the note anywhere, or click a spot. Top centre shows it like an island. Tips show up on the screen your mouse is on.' }),
    screen,
    h('div', { class: 'row' },
      h('button', { class: 'btn small', type: 'button', html: `${icon('sparkle')}<span>Show me a tip there</span>`, onclick: () => invoke('coach_demo').catch((e) => toast(String(e), { kind: 'warn' })) }))));

  // ---- caught lately
  const recent = [...tips].sort((a, b) => (b.last || 0) - (a.last || 0) || b.n - a.n);
  const caught = h('section', { class: 'wr-card' },
    h('div', { class: 'row-between' }, h('h3', { text: 'Caught lately' }),
      tips.length ? h('button', { class: 'btn small strong', type: 'button', html: `${icon('target')}<span>Train these</span>`, onclick: () => { const p = coachPack(); if (p.sections[0].items.length) { setView('train'); startTrain(p, trainItems(p)); } else toast('Nothing to practise yet.', { kind: 'warn' }); } }) : null));
  if (!recent.length) {
    caught.append(h('p', { class: 'hint', text: on
      ? `Nothing yet. When you do something the long way, ${cat()} shows the shortcut and it lands here.`
      : 'The coach is off. Turn it on above to see what you still do with the mouse.' }));
  }
  for (const tip of recent.slice(0, 12)) {
    const muted = isMuted(tip.id);
    const when = agoText(tip.last);
    caught.append(h('div', { class: `wr-tip${muted ? ' muted' : ''}` },
      h('span', { class: 'what' }, h('b', { text: tip.name }),
        h('span', { class: 'hint', text: [tip.id.startsWith('*|') ? 'Any app' : appName(tip.app), `${tip.n}×`, when].filter(Boolean).join(' · ') })),
      kcaps(tip.keys),
      h('div', { class: 'cp-row-acts' },
        h('button', { class: 'btn small', type: 'button', title: 'Make a shortcut of your own for this', html: `${icon('edit')}<span>Adjust</span>`, onclick: () => adjustFromTip({ ...tip, appName: appName(tip.app) }) }),
        h('button', { class: 'link', type: 'button', text: muted ? 'Give back' : 'Ignore', title: muted ? 'Show this tip again' : 'Never show this tip again', onclick: () => setMuted(tip.id, !muted).then(renderCoach) }),
        h('button', { class: 'tbtn', type: 'button', 'aria-label': `Forget ${tip.name}`, title: 'Forget', html: icon('x'), onclick: async () => {
          await invoke('coach_forget', { id: tip.id }).catch(() => {});
          await coachStats(true);
          renderCoach();
        } }))));
  }
  box.append(caught);

  // ---- ignored, and how to give them back
  const tipById = new Map(tips.map((x) => [x.id.toLowerCase(), x]));
  const muted = mutedList();
  const ignored = h('section', { class: 'wr-card' },
    h('div', { class: 'row-between' }, h('h3', { text: `Ignored${muted.length ? ` (${muted.length})` : ''}` }),
      muted.length ? h('button', { class: 'link', type: 'button', text: 'Give them all back', onclick: () => commitSettings({ coachMuted: [] }).then(() => { toast('Every ignored tip can show up again.'); renderCoach(); }) }) : null));
  if (!muted.length) ignored.append(h('p', { class: 'hint', text: 'Nothing ignored. Press Ignore on a tip and it lands here, so you can give it back any time.' }));
  for (const id of muted) {
    const tip = tipById.get(id);
    const [exe, rest] = id.split('|');
    const appWide = rest === '*';
    const title = appWide ? `Every tip in ${appName(exe)}` : tip?.name || (rest || id).replace(/^habit-/, '').replace(/-/g, ' ');
    const sub = appWide ? 'The whole app' : exe === '*' ? 'Any app' : appName(tip?.app || exe);
    ignored.append(h('div', { class: 'wr-tip' },
      h('span', { class: 'what' }, h('b', { text: title }), h('span', { class: 'hint', text: sub })),
      tip && !appWide ? kcaps(tip.keys) : null,
      h('button', { class: 'link', type: 'button', text: 'Give back', onclick: () => setMuted(id, false).then(renderCoach) })));
  }
  box.append(ignored);

  // ---- app by app
  const apps = new Map();
  for (const a of t.apps) apps.set(a.exe, a.caught);
  for (const x of tips) if (x.app && !apps.has(x.app)) apps.set(x.app, 0);
  for (const m of muted) if (m.endsWith('|*') && !apps.has(m.slice(0, -2))) apps.set(m.slice(0, -2), 0);
  const appRows = [...apps.entries()].sort((a, b) => b[1] - a[1]).slice(0, 14).map(([exe, n]) => {
    const quiet = isMuted(`${exe}|*`);
    return h('div', { class: 'wr-tip' },
      h('span', { class: 'nm cp-app' }, appIcon(exe), h('span', { class: 'what' }, h('b', { text: appName(exe) }), h('span', { class: 'hint', text: quiet ? 'No tips here' : n ? `${fmtCount(n)} caught this week` : 'Nothing caught this week' }))),
      switchEl(!quiet, `Tips in ${appName(exe)}`, () => setMuted(`${exe}|*`, !quiet).then(renderCoach)));
  });
  box.append(h('section', { class: 'wr-card' }, h('h3', { text: 'App by app' }),
    settingRow('Also in Chrome-based apps', 'Chrome, Edge, VS Code, Slack and Discord do a little extra work each time they’re asked what’s under the pointer, so they’re left out unless you want them.',
      switchEl(s.coachChromium, 'Coach in Chrome-based apps', () => commitSettings({ coachChromium: !s.coachChromium }).then(renderCoach))),
    ...(appRows.length ? appRows : [h('p', { class: 'hint', text: 'Apps show up here once the coach has seen them.' })])));

  CP.key = coachKey();
  $('#scroll').scrollTop = keepScroll;
}
function refreshCoachPage() {
  if (S.view === 'coach' && !CP.drag && coachKey() !== CP.key) renderCoach();
}
function takeAdjust() {
  invoke('coach_take_adjust').then((t) => { if (t) adjustFromTip(t); }).catch(() => {});
}
const coachKey = () => JSON.stringify([coachTips().map((x) => [x.id, x.n]), S.config.settings.coachMuted, S.config.settings.coachPos, S.config.settings.coach]);

// ------------------------------------------------------------------ Cat Key's parts
// Right beside the Awake switch on the profile: one button for all of Cat Key (All on,
// Custom, All off), and a drawer under it with every part's own switch. Each one is the very
// same setting as the switch on that part's own page (turning the island off here turns it
// off there), so nothing is kept twice. Some on and some off: Custom, and that mix is kept, so
// All on or All off and then Custom brings it back.
const PARTS = () => {
  const mac = PLAT() === 'mac';
  // Each part reads its setting, and writes it into a copy of the settings (two parts can
  // share one group: the corner switcher and Alt+Tab).
  const grp = (g, def = true) => ({ get: () => (S.config.settings[g]?.on ?? def) !== false, put: (st, v) => { st[g] = { ...(st[g] || {}), on: v }; } });
  return [
    { id: 'shortcuts', label: 'Shortcut manager', note: 'Your shortcuts and key changes', icon: 'keyboard', get: () => !!S.config.enabled, master: true },
    { id: 'island', label: 'The Cat Island', icon: 'island', ...grp('island') },
    { id: 'taskbar', label: mac ? 'The Cat Dock' : 'The Cat Taskbar and Cat Start', icon: 'dockbar', ...grp('appDock') },
    { id: 'switcher', label: 'The paw switcher in the corners', icon: 'paw', ...grp('switcher') },
    !mac && { id: 'alttab', label: 'Cat Key’s own Alt+Tab', icon: 'layers', get: () => S.config.settings.switcher?.altTab !== false, put: (st, v) => { st.switcher = { ...(st.switcher || {}), altTab: v }; } },
    { id: 'drift', label: 'Drift (windows as bubbles)', icon: 'drift', ...grp('drift') },
    !mac && { id: 'widgets', label: 'Widgets on the desktop', icon: 'widgets', ...grp('widgets') },
    !mac && { id: 'wallpaper', label: 'The live wallpaper', icon: 'image', ...grp('wallpaper') },
    { id: 'paws', label: 'Paw prints and the cat pointer', icon: 'paw', ...grp('paws') },
    { id: 'coach', label: 'Shortcut Coach tips', icon: 'sparkle', get: () => S.config.settings.coach !== false, put: (st, v) => { st.coach = v; } },
    { id: 'sounds', label: 'Cat Key’s sounds', icon: 'sound', get: () => S.config.settings.sounds !== false, put: (st, v) => { st.sounds = v; } },
    { id: 'keys', label: 'The cat keyboard (typing sounds)', note: 'All on and All off leave this as it is', icon: 'keyboard', get: () => !!S.config.settings.keySounds?.on, put: (st, v) => { st.keySounds = { ...(st.keySounds || {}), on: v }; }, own: true },
  ].filter(Boolean);
};
const PARTS_KEPT = 'catkey.parts.custom';
const PARTS_UI = { open: (() => { try { return localStorage.getItem('catkey.parts.open') === '1'; } catch { return false; } })() };
function partsNow() {
  const parts = PARTS();
  const counted = parts.filter((p) => !p.own);
  const ons = counted.filter((p) => p.get()).length;
  return { parts, counted, ons, state: ons === counted.length ? 'on' : ons === 0 ? 'off' : 'custom' };
}
const keptMix = () => { try { return JSON.parse(localStorage.getItem(PARTS_KEPT) || 'null'); } catch { return null; } };
/** A mix of some on and some off is the one Custom brings back. */
function keepMix() {
  const { counted, state } = partsNow();
  if (state !== 'custom') return;
  try { localStorage.setItem(PARTS_KEPT, JSON.stringify(Object.fromEntries(counted.map((p) => [p.id, p.get()])))); } catch { /* fine */ }
}
/** Turn parts on or off: `want` is { id: on }. */
async function setParts(want) {
  const parts = PARTS();
  const st = { ...S.config.settings };
  const touched = new Set();
  let master = null;
  for (const p of parts) {
    if (!(p.id in want)) continue;
    const on = !!want[p.id];
    if (p.master) { if (!!S.config.enabled !== on) master = on; continue; }
    if (p.get() === on) continue;
    const before = new Set(Object.keys(st).filter((k) => st[k] !== S.config.settings[k]));
    p.put(st, on);
    for (const k of Object.keys(st)) if (st[k] !== S.config.settings[k] && !before.has(k)) touched.add(k);
    for (const k of before) touched.add(k);
  }
  // The shortcut manager off on its own: only the shortcuts stop. The cat's nap would also put
  // everything ticked in Sleep's choices to sleep, so here each part keeps to its own switch.
  if (master === false && Object.keys(want).length === 1) {
    st.sleep = Object.fromEntries(Object.keys(sleepNow()).map((k) => [k, false]));
    touched.add('sleep');
  }
  const patch = Object.fromEntries([...touched].map((k) => [k, st[k]]));
  if (Object.keys(patch).length) await commitSettings(patch);
  if (master !== null) await setMaster(master);
  keepMix();
  paintParts();
}
function partsTo(state) {
  const { counted } = partsNow();
  if (state === 'custom') {
    const kept = keptMix();
    PARTS_UI.open = true;
    try { localStorage.setItem('catkey.parts.open', '1'); } catch { /* fine */ }
    if (kept && counted.some((p) => p.id in kept && kept[p.id] !== p.get())) {
      setParts(kept).then(() => toast('Your own mix is back.'));
    } else paintParts();
    return;
  }
  setParts(Object.fromEntries(counted.map((p) => [p.id, state === 'on'])));
}
function toggleDrawer() {
  PARTS_UI.open = !PARTS_UI.open;
  try { localStorage.setItem('catkey.parts.open', PARTS_UI.open ? '1' : '0'); } catch { /* fine */ }
  paintParts();
}
/** The button beside Awake and its drawer, kept in step with the settings, changed in place. */
function paintParts() {
  const chip = $('#parts-chip');
  const drawer = $('#parts-drawer');
  if (!chip || !drawer) return;
  const { parts, counted, ons, state } = partsNow();
  chip.dataset.state = state;
  chip.setAttribute('aria-expanded', String(PARTS_UI.open));
  chip.querySelector('.pc-t').textContent = state === 'on' ? 'All parts on' : state === 'off' ? 'All parts off' : 'Custom';
  chip.querySelector('.pc-n').textContent = `${ons}/${counted.length}`;
  drawer.hidden = !PARTS_UI.open;
  $('#hero')?.classList.toggle('parts-open', PARTS_UI.open);
  if (!drawer.firstChild) {
    drawer.append(
      h('div', { class: 'pd-head' },
        h('div', { class: 'pd-txt' }, h('b', { text: `Everything ${cat()} does` }), h('span', { class: 'pd-hint' })),
        h('div', { class: 'seg soft pd-seg', role: 'group', 'aria-label': 'All of Cat Key' },
          ...[['on', 'All on'], ['custom', 'Custom'], ['off', 'All off']].map(([v, t]) => h('button', { type: 'button', 'data-v': v, text: t, onclick: () => partsTo(v) })))),
      h('div', { class: 'pd-grid' }, ...parts.map((p) => h('div', { class: 'pd-row', 'data-id': p.id },
        h('span', { class: 'pd-ic', html: icon(p.icon) }),
        h('span', { class: 'pd-tx' }, h('b', { text: p.label }), p.note ? h('small', { text: p.note }) : null),
        switchEl(p.get(), p.label, () => { const cur = PARTS().find((x) => x.id === p.id); setParts({ [p.id]: !cur.get() }); })))));
  }
  drawer.querySelector('.pd-hint').textContent = state === 'custom'
    ? `${ons} of ${counted.length} parts on. Your mix is kept: All on or All off, then Custom brings it back.`
    : state === 'on' ? 'Everything is on. Turn off what you don’t need, say to keep only the shortcut manager.' : `Everything is off. ${cat()} is having a proper nap.`;
  drawer.querySelectorAll('.pd-seg button').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.v === state)));
  for (const p of parts) {
    const row = drawer.querySelector(`.pd-row[data-id="${p.id}"]`);
    if (!row) continue;
    const on = p.get();
    row.classList.toggle('off', !on);
    row.querySelector('.switch')?.setAttribute('aria-checked', String(on));
  }
}

async function renderWarrior() {
  const box = $('#warrior');
  if (!box) return;
  if (!COACH.stats && !COACH.loading) coachStats().then(() => { if (S.view === 'warrior') renderWarrior(); });
  for (const m of W.minis) m.destroy();
  W.minis = [];
  const keepScroll = $('#scroll').scrollTop;
  box.textContent = '';
  const xp = xpBreakdown();
  const r = rankFor(xp.total);
  const me = myCat();
  const t = timeStats();
  const db = trainDb();

  // ---- the cat and its rank
  const holder = h('div', { class: 'wr-cat', title: 'Pet me', onclick: () => { W.minis[0]?.knead(1500); sounds.knead(); floatHearts(holder); } });
  const unlocks = r.next ? GEAR.filter((g) => g.rank === r.index + 1).map((g) => g.name) : [];
  box.append(h('div', { class: 'wr-hero' }, holder,
    h('div', { class: 'wr-rank' },
      h('span', { class: 'hint', text: `You · your cat today: ${cat()}${me.tag ? ` (${me.tag})` : ''}` }),
      h('h2', { class: 'display', text: r.name }),
      h('div', { class: 'xpbar', role: 'progressbar', 'aria-label': 'XP to the next rank', 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-valuenow': String(r.pct) }, h('span', { style: { width: `${r.pct}%` } })),
      h('div', { class: 'hint', text: r.next
        ? `${xp.total.toLocaleString()} XP · ${(r.next.xp - xp.total).toLocaleString()} more to ${r.next.name}${unlocks.length ? `, which unlocks ${unlocks.join(', ')}` : ''}.`
        : `${xp.total.toLocaleString()} XP. The highest rank there is.` }),
      h('div', { class: 'wr-ranks' }, ...RANKS.map((x, i) => h('span', { class: `wr-step${i <= r.index ? ' on' : ''}${i === r.index ? ' now' : ''}`, title: `${x.name}: ${x.xp.toLocaleString()} XP` }))),
      h('div', { class: 'row wr-actions' },
        h('button', { class: 'btn small strong', type: 'button', html: `${icon('copy')}<span>Copy my Cat Card</span>`, onclick: copyCardPicture }),
        h('button', { class: 'btn small', type: 'button', html: `${icon('link')}<span>Copy card code</span>`, onclick: copyCardCode }),
        h('button', { class: 'btn small', type: 'button', html: `${icon('up')}<span>Post to the leaderboard</span>`, onclick: postCard })))));
  W.minis.push(new Mascot(holder, { size: 168, look: myLook(), name: cat(), keyboard: true }));

  // ---- everywhere in Cat Key, one click away
  const allSec = Object.fromEntries([...SECTIONS, ...SECTIONS_FOOT].map((sec) => [sec.id, sec]));
  box.append(h('section', { class: 'wr-card go-grid-card' }, h('h3', { text: 'Go to' }),
    h('div', { class: 'go-grid' }, ...SIDE_GROUPS.flatMap(([, ids]) => ids).map((id) => allSec[id]).filter(Boolean).map((sec) =>
      h('button', { class: 'go-tile', type: 'button', onclick: () => setView(sec.pages[0][0]) }, h('span', { class: 'ic', html: icon(sec.ic) }), h('span', { text: sec.label }))))));

  // ---- the numbers
  const stat = (big, small, cls = '') => h('div', { class: `tstat ${cls}` }, h('b', { class: 'display', text: big }), h('span', { text: small }));
  box.append(h('div', { class: 'tdash wr-stats' },
    stat(fmtTime(t.savedMs), 'saved by shortcuts this week', 'good'),
    stat(fmtTime(t.lostMs), 'lost to the mouse this week', t.lostMs ? 'bad' : ''),
    stat(fmtCount(t.usedToday), 'shortcuts used today'),
    stat(String(learnedCount(db)), 'shortcuts learned'),
    stat(`${dayStreak(db)}🔥`, 'day streak', 'fire')));

  // ---- where the time goes, app by app
  if (t.apps.length) {
    const rows = t.apps.slice(0, 8).map((a) => h('div', { class: 'wr-app' },
      h('span', { class: 'nm' }, appIcon(a.exe), h('span', { text: appName(a.exe) })),
      h('span', { class: 'n', text: fmtCount(a.used) }),
      h('span', { class: 'n good', text: fmtTime(a.used * t.perShortcut) }),
      h('span', { class: 'n', text: fmtCount(a.caught) }),
      h('span', { class: `n${a.lostMs ? ' bad' : ''}`, text: fmtTime(a.lostMs) })));
    box.append(h('section', { class: 'wr-card' }, h('h3', { text: 'App by app, this week' }),
      h('div', { class: 'wr-app head' }, h('span', { text: 'App' }), h('span', { class: 'n', text: 'Shortcuts' }), h('span', { class: 'n', text: 'Saved' }), h('span', { class: 'n', text: 'Mouse trips' }), h('span', { class: 'n', text: 'Lost' })),
      ...rows));
  }

  // ---- caught by the coach
  const tips = coachTips();
  const coachOn = S.config.settings.coach !== false;
  const caught = h('section', { class: 'wr-card' },
    h('div', { class: 'row-between' }, h('h3', { text: 'Caught doing it the long way' }),
      tips.length ? h('button', { class: 'btn small strong', type: 'button', html: `${icon('target')}<span>Train these</span>`, onclick: () => { const p = coachPack(); if (p.sections[0].items.length) { setView('train'); startTrain(p, trainItems(p)); } else toast('Nothing to practise yet.', { kind: 'warn' }); } }) : null));
  if (!tips.length) {
    caught.append(h('p', { class: 'hint', text: coachOn
      ? `When you click something that has a shortcut, ${cat()} shows the keys in a little note and lists it here. Nothing yet: either you're already a warrior, or it's early days.`
      : 'Shortcut Coach is off. Turn it on to see what you still do with the mouse.' }),
    h('div', { class: 'row' },
      h('button', { class: 'btn small', type: 'button', html: `${icon('sparkle')}<span>Show me a tip</span>`, onclick: () => invoke('coach_demo').catch(() => {}) }),
      h('button', { class: 'link', type: 'button', text: 'Open Shortcut Coach', onclick: () => setView('coach') })));
  }
  for (const tip of tips.slice(0, 10)) {
    const muted = isMuted(tip.id);
    caught.append(h('div', { class: `wr-tip${muted ? ' muted' : ''}` },
      h('span', { class: 'what' }, h('b', { text: tip.name }), h('span', { class: 'hint', text: `${tip.id.startsWith('*|') ? 'Any app' : appName(tip.app)} · ${tip.n}×` })),
      kcaps(tip.keys),
      h('button', { class: 'link', type: 'button', text: 'Adjust', title: 'Make a shortcut of your own for this', onclick: () => adjustFromTip({ ...tip, appName: appName(tip.app) }) }),
      h('button', { class: 'link', type: 'button', text: muted ? 'Give back' : 'Ignore', title: muted ? 'Show this tip again' : 'Never show this tip again', onclick: () => setMuted(tip.id, !muted).then(renderWarrior) }),
      h('button', { class: 'tbtn', type: 'button', 'aria-label': `Forget ${tip.name}`, title: 'Forget', html: icon('x'), onclick: async () => {
        await invoke('coach_forget', { id: tip.id }).catch(() => {});
        await coachStats(true);
        renderWarrior();
      } })));
  }
  box.append(caught);

  // ---- choose your cat
  const picker = h('div', { class: 'cat-grid' });
  for (const [g, label] of CAT_GROUPS) {
    const cats = allCats().filter((c) => catGroup(c) === g);
    if (!cats.length) continue;
    for (const c of cats) {
      const mini = h('span', { class: 'mini' });
      picker.append(h('button', { class: `cat-pick${c.id === me.id ? ' on' : ''}`, type: 'button', 'aria-pressed': String(c.id === me.id), title: c.full, onclick: () => chooseCat(c) },
        mini, h('b', { text: catTitle(c) }), h('span', { class: 'tag', text: c.tag || '' }),
        c.pal ? h('span', { class: 'cat-swatch', style: { background: c.pal.ac }, title: 'Colours the app' }) : null));
      W.minis.push(new Mascot(mini, { size: 70, look: myLook(c) }));
    }
  }
  picker.append(h('button', { class: 'cat-pick make', type: 'button', onclick: () => { W.editor = !W.editor; renderWarrior(); } },
    h('span', { class: 'plus', html: icon('plus') }), h('b', { text: 'Make one' }), h('span', { class: 'tag', text: 'Colours or AI' })));
  box.append(h('section', { class: 'wr-card', id: 'wr-cats' }, h('h3', { text: 'Choose your cat' }),
    h('p', { class: 'hint', text: 'Just for fun: switch any time. Your rank, XP and stats are yours, not the cat’s, so they stay the same whichever cat you pick.' }), picker, W.editor ? catEditor() : null));

  // ---- the wardrobe
  const worn = new Set(myLook().gear);
  const slots = [['head', 'Head'], ['face', 'Face'], ['body', 'Outfit'], ['back', 'Back'], ['belt', 'Belt'], ['hand', 'Paw'], ['front', 'In front'], ['fx', 'Around'], ['aura', 'Glow']];
  const wardrobe = h('div', { class: 'wardrobe' });
  for (const [slot, label] of slots) {
    const items = GEAR.filter((g) => g.slot === slot);
    wardrobe.append(h('div', { class: 'ward-row' }, h('span', { class: 'slot', text: label }),
      h('div', { class: 'ward-items' }, ...items.map((g) => {
        const ok = gearOk(g.id, me);
        return h('button', { class: `gear${worn.has(g.id) ? ' on' : ''}${ok ? '' : ' locked'}`, type: 'button', disabled: !ok, 'aria-pressed': String(worn.has(g.id)),
          title: ok ? g.name : `${g.name}: unlocks at ${RANKS[g.rank].name}`, onclick: () => wear(g.id) },
          g.color ? h('span', { class: 'swatch', style: { background: g.color } }) : null,
          h('span', { text: g.name }), ok ? null : h('span', { class: 'lock', html: icon('lock') }));
      }))));
  }
  box.append(h('section', { class: 'wr-card' }, h('h3', { text: 'Wardrobe' }),
    h('p', { class: 'hint', text: 'Every rank unlocks new gear. Each warrior cat also keeps its own.' }), wardrobe));

  // ---- boards
  box.append(boardsEl());

  // ---- how it's counted
  box.append(h('p', { class: 'hint wr-data' }, `Your cat, rank, training and stats are saved in your data folder. `,
    h('button', { class: 'link', type: 'button', text: 'Open it', onclick: openDataFolder }), ' · ',
    h('button', { class: 'link', type: 'button', text: 'Back it up…', onclick: backupNow })));
  box.append(h('details', { class: 'wr-how' }, h('summary', { text: 'How the time and XP are counted' }),
    h('p', { text: `Time comes from the Keystroke-Level Model (Card, Moran and Newell), the classic way to time computer tasks: reaching for the mouse takes about 0.4 s each way, pointing about 1.1 s and a click 0.2 s, while a shortcut is two or three key presses at about 0.2 s each. So every shortcut you use counts as ${(t.perShortcut / 1000).toFixed(1)} s saved (as if it replaced one button: the cautious end), and every trip the coach catches counts what it cost: about 1.6 s for a button, 2.9 s for a menu.` }),
    h('p', { text: 'Only shortcuts with Ctrl, Alt or Win are counted (not typing), and only the count per app is kept: never which keys, never any text.' }),
    h('p', { text: `XP: 10 per right answer in training, 25 for each day you practise, 50 per shortcut learned, 3 each time you use one you're learning, 1 per shortcut you use anywhere (up to 400 a day) and 1 per 10 letters typed right in the typing trainer.` })));
  $('#scroll').scrollTop = keepScroll;
}

function catEditor() {
  const d = W.draft ||= { name: '', fur: '#F6B26B', belly: '#FFFFFF', eye: '#4CAF50', collar: '#E91E63', stripes: true, muzzle: true, fold: false };
  const preview = h('span', { class: 'mini' });
  const draw = () => {
    const c = { id: 'preview', name: d.name || 'New cat', colors: catColors(d), ears: d.fold ? 'fold' : 'normal', gear: [] };
    W.preview?.destroy();
    W.preview = new Mascot(preview, { size: 96, look: myLook(c) });
  };
  const color = (k, label) => h('label', { class: 'ce-color' }, h('input', { type: 'color', value: d[k], oninput: (e) => { d[k] = e.target.value; draw(); } }), h('span', { text: label }));
  const check = (k, label) => h('label', { class: 'ai-check' }, h('input', { type: 'checkbox', class: 'cb', checked: d[k], onchange: (e) => { d[k] = e.target.checked; draw(); } }), h('span', { text: label }));
  const el = h('div', { class: 'cat-editor' }, preview,
    h('div', { class: 'ce-fields' },
      h('input', { class: 'field', id: 'ce-name', type: 'text', maxlength: '24', placeholder: 'Name your new cat', 'aria-label': 'Name your new cat', value: d.name, oninput: (e) => { d.name = e.target.value; } }),
      h('div', { class: 'ce-row' }, color('fur', 'Fur'), color('belly', 'Chest'), color('eye', 'Eyes'), color('collar', 'Collar')),
      h('div', { class: 'ce-row' }, check('stripes', 'Stripes'), check('muzzle', 'White muzzle'), check('fold', 'Folded ears')),
      h('div', { class: 'ce-row' },
        h('button', { class: 'btn small strong', type: 'button', html: `${icon('check')}<span>Save my cat</span>`, onclick: () => {
          if (!d.name.trim()) { toast('Give your new cat a name first.', { kind: 'warn' }); $('#ce-name')?.focus(); return; }
          if (houseName(d.name)) { toast(`${d.name.trim()} is one of Cat Key’s own cats. Pick a name of your own.`, { kind: 'warn' }); $('#ce-name')?.focus(); return; }
          const c = checkCat({ name: d.name.trim(), colors: { fur: d.fur, belly: d.belly, eye: d.eye, collar: d.collar }, stripes: d.stripes, muzzle: d.muzzle, ears: d.fold ? 'fold' : 'normal' });
          if (!c) return;
          W.editor = false;
          W.draft = null;
          saveLook({ custom: [...(LOOK().custom || []), c], cat: c.id }).then(() => toast(`Say hi to ${c.name}!`));
        } }),
        h('button', { class: 'btn small', type: 'button', html: `${icon('wand')}<span>Design one with AI</span>`, onclick: () => { setAiKind('cat'); if (d.name.trim()) AI.catName = d.name.trim(); setView('ai'); } }),
        LOOK().custom?.length ? h('button', { class: 'btn small ghost danger', type: 'button', text: 'Remove my own cats', onclick: async () => {
          if (await confirmBox('Remove your own cats?', 'The cats you made are deleted. The house cats and warriors stay.', 'Remove', true)) saveLook({ custom: [], cat: CATS.some((c) => c.id === LOOK().cat) ? LOOK().cat : 'mochi' });
        } }) : null)));
  requestAnimationFrame(draw);
  return el;
}

// ------------------------------------------------------------------ Cat Card, friends and the leaderboard

const W = { minis: [], editor: false, draft: null, preview: null, board: null, boardState: 'idle' };
const LEADERBOARD = `https://raw.githubusercontent.com/${REPO}/main/leaderboard/index.json`;
const FRIENDS_KEY = 'catkey.friends';

function cardData() {
  const xp = xpBreakdown();
  const t = timeStats();
  const c = myCat();
  return { format: 'catkey-card', v: 1, name: cat(), cat: c.id, catName: c.name, ...(c.custom ? { colors: c.colors, ears: c.ears } : {}), gear: myLook().gear,
    rank: rankFor(xp.total).name, xp: xp.total, learned: learnedCount(), savedMin: Math.round(t.savedMs / 60000), streak: dayStreak(trainDb()), at: today() };
}
async function cardCode() {
  return `CKC1:${(await shareCodeFor(cardData())).replace(/^CK1:/, '')}`;
}
async function readCard(code) {
  const m = String(code || '').match(/CKC1:([A-Za-z0-9_-]{8,})/);
  if (!m) return null;
  const raw = await parseAnything(`CK1:${m[1]}`);
  if (!raw || raw.format !== 'catkey-card' || typeof raw.name !== 'string') return null;
  const num = (x) => (Number.isFinite(+x) ? Math.max(0, Math.round(+x)) : 0);
  return { name: raw.name.slice(0, 24), cat: String(raw.cat || 'mochi').slice(0, 24), rank: String(raw.rank || '').slice(0, 30), xp: num(raw.xp), learned: num(raw.learned), savedMin: num(raw.savedMin), streak: num(raw.streak), at: String(raw.at || '').slice(0, 10) };
}
async function copyCardCode() {
  try { await navigator.clipboard.writeText(await cardCode()); toast('Card code copied. Friends paste it on their Cat Warrior page.'); } catch (e) { toast(String(e), { kind: 'warn' }); }
}
function issueUrl(template, fields) {
  const q = new URLSearchParams({ template, ...fields });
  return `https://github.com/${REPO}/issues/new?${q}`;
}
async function postCard() {
  const code = await cardCode();
  const ok = await confirmBox('Post to the leaderboard?', 'GitHub opens in your browser with your card filled in. Post it there: your GitHub name shows on the board. Cat Key never sees your login.', 'Open GitHub');
  if (!ok) return;
  try { await navigator.clipboard.writeText(code); } catch { /* it's in the link too */ }
  invoke('open_link', { url: issueUrl('cat-card.yml', { title: `Cat Card: ${cat()} (${rankFor(xpBreakdown().total).name})`, card: code }) }).catch((e) => toast(String(e), { kind: 'warn' }));
}

function friends() {
  try { return JSON.parse(localStorage.getItem(FRIENDS_KEY) || '[]').filter((f) => f && f.name); } catch { return []; }
}
async function addFriend() {
  const code = await promptBox('Add a friend', 'Paste the Cat Card code your friend copied (it starts with CKC1:).', '', 'Add');
  if (!code) return;
  const card = await readCard(code).catch(() => null);
  if (!card) { toast('That isn’t a Cat Card code.', { kind: 'warn' }); return; }
  const list = friends().filter((f) => f.name !== card.name);
  list.push(card);
  try { localStorage.setItem(FRIENDS_KEY, JSON.stringify(list.slice(-50))); } catch { /* fine */ }
  scheduleProgress();
  toast(`${card.name} joined your board.`);
  renderWarrior();
}
async function loadBoard() {
  W.boardState = 'loading';
  renderWarrior();
  try {
    const res = await fetch(LEADERBOARD, { cache: 'no-store' });
    if (!res.ok) throw new Error(res.status);
    const idx = await res.json();
    W.board = (idx.players || []).filter((p) => p && p.login).slice(0, 100);
    W.boardState = 'done';
  } catch {
    W.boardState = 'error';
  }
  if (S.view === 'warrior') renderWarrior();
}
function boardsEl() {
  const me = { name: cat(), rank: rankFor(xpBreakdown().total).name, xp: xpBreakdown().total, savedMin: Math.round(timeStats().savedMs / 60000), streak: dayStreak(trainDb()), you: true };
  const list = [me, ...friends()].sort((a, b) => b.xp - a.xp);
  const row = (p, i) => h('div', { class: `wr-row${p.you ? ' you' : ''}` },
    h('span', { class: 'pos', text: String(i + 1) }),
    h('span', { class: 'who' }, h('b', { text: p.login ? `@${p.login}` : p.name }), h('span', { class: 'hint', text: [p.login && p.name ? p.name : '', p.rank].filter(Boolean).join(' · ') })),
    h('span', { class: 'n', text: `${(p.xp || 0).toLocaleString()} XP` }),
    h('span', { class: 'n hint', text: `${fmtTime((p.savedMin || 0) * 60000)} saved` }));
  const friendsBox = h('div', { class: 'wr-board' }, ...list.map(row));
  const globalBox = h('div', { class: 'wr-board' });
  if (W.boardState === 'done') {
    if (W.board.length) globalBox.append(...W.board.slice(0, 20).map(row));
    else globalBox.append(h('p', { class: 'hint', text: 'Nobody has posted yet. Be the first name on the board!' }));
  } else {
    globalBox.append(h('p', { class: 'hint', text: W.boardState === 'loading' ? 'Fetching the board…' : W.boardState === 'error' ? 'Couldn’t reach the leaderboard. Check your connection.' : 'Everyone who posted their Cat Card, ranked by XP.' }),
      W.boardState !== 'loading' ? h('button', { class: 'btn small', type: 'button', text: W.boardState === 'error' ? 'Try again' : 'Show the leaderboard', onclick: loadBoard }) : null);
  }
  return h('section', { class: 'wr-card wr-boards' },
    h('div', {}, h('div', { class: 'row-between' }, h('h3', { text: 'You and your friends' }),
      h('button', { class: 'btn small', type: 'button', html: `${icon('plus')}<span>Add a friend</span>`, onclick: addFriend })), friendsBox),
    h('div', {}, h('div', { class: 'row-between' }, h('h3', { text: 'Leaderboard' }),
      h('button', { class: 'link', type: 'button', text: 'Post my card', onclick: postCard })), globalBox));
}

/** The cat as a picture: copy the drawn SVG with its colours written in, so it looks the same anywhere. */
function catSvgText(svgEl) {
  const clone = svgEl.cloneNode(true);
  const src = [svgEl, ...svgEl.querySelectorAll('*')];
  const dst = [clone, ...clone.querySelectorAll('*')];
  src.forEach((el, i) => {
    const cs = getComputedStyle(el);
    const d = dst[i];
    if (cs.display === 'none') { d.setAttribute('display', 'none'); return; }
    for (const p of ['fill', 'stroke', 'opacity', 'stroke-width', 'fill-opacity']) {
      const v = cs.getPropertyValue(p);
      if (v && v !== 'normal') d.setAttribute(p, v);
    }
    d.removeAttribute('class');
    d.style.cssText = '';
  });
  clone.setAttribute('xmlns', 'http://www.w3.org/2000/svg');
  clone.removeAttribute('style');
  return new XMLSerializer().serializeToString(clone);
}

async function copyCardPicture() {
  const svgEl = W.minis[0]?.svg || hero?.svg;
  if (!svgEl) return;
  const data = cardData();
  const cv = document.createElement('canvas');
  cv.width = 1200;
  cv.height = 630;
  const g = cv.getContext('2d');
  const bg = g.createLinearGradient(0, 0, 1200, 630);
  bg.addColorStop(0, '#2A2235');
  bg.addColorStop(1, '#16121D');
  g.fillStyle = bg;
  g.fillRect(0, 0, 1200, 630);
  g.fillStyle = 'rgba(255,111,174,.18)';
  for (let i = 0; i < 14; i++) { g.beginPath(); g.arc(80 + (i * 97) % 1100, 60 + ((i * 173) % 520), 10 + (i % 3) * 6, 0, Math.PI * 2); g.fill(); }
  const img = new Image();
  img.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(catSvgText(svgEl))}`;
  await img.decode().catch(() => {});
  g.drawImage(img, 70, 120, 420, 400);
  await document.fonts.ready;
  g.fillStyle = '#F7F0FB';
  g.font = '700 30px Fredoka, Nunito, sans-serif';
  g.fillText('CAT KEY · CAT CARD', 540, 150);
  g.font = '700 76px Fredoka, Nunito, sans-serif';
  g.fillText(data.name, 540, 245);
  g.fillStyle = '#FFB8D2';
  g.font = '800 44px Nunito, sans-serif';
  g.fillText(data.rank, 540, 310);
  g.fillStyle = '#B7AAC8';
  g.font = '800 30px Nunito, sans-serif';
  [`${data.xp.toLocaleString()} XP`, `${fmtTime(data.savedMin * 60000)} saved by shortcuts`, `${data.learned} shortcuts learned · ${data.streak}-day streak`].forEach((line, i) => g.fillText(line, 540, 380 + i * 48));
  g.fillStyle = '#FF6FAE';
  g.font = '800 24px Nunito, sans-serif';
  g.fillText(`github.com/${REPO}`, 540, 560);
  try {
    const blob = await new Promise((res) => cv.toBlob(res, 'image/png'));
    await navigator.clipboard.write([new ClipboardItem({ 'image/png': blob })]);
    toast('Your Cat Card picture is copied. Paste it anywhere (Ctrl+V).');
    sounds.saved();
  } catch {
    toast('Couldn’t copy the picture here. The card code still works.', { kind: 'warn' });
  }
}

// ------------------------------------------------------------------ background purr

const PURR = { on: false };
function paintDock() {
  const b = $('#btn-dock');
  if (!b) return;
  const on = !!S.config.settings.dock?.on;
  b.innerHTML = icon('ball');
  b.classList.toggle('on', on);
  b.setAttribute('aria-pressed', String(on));
  b.dataset.tip = on ? 'Cat Dock: on' : 'Cat Dock: off';
}
const DOCK_DEFAULT = { on: false, edge: 'right', y: 0.62, clipboard: true, keepClips: false, vitals: true };
function setDock(on, patch = {}) {
  const dock = { ...DOCK_DEFAULT, ...(S.config.settings.dock || {}), ...patch, on };
  return commitSettings({ dock }).then(() => {
    paintDock();
  });
}

function paintPurr() {
  const b = $('#btn-purr');
  if (!b) return;
  b.innerHTML = `${icon('purr')}${icon(PURR.on ? 'sound' : 'mute', 'snd')}<span class="waves" aria-hidden="true"></span>`;
  b.classList.toggle('on', PURR.on);
  b.setAttribute('aria-pressed', String(PURR.on));
  b.setAttribute('aria-label', PURR.on ? 'Purring: on. Click to mute' : 'Purring: off. Click to purr');
  b.title = PURR.on ? 'Purring in the background. Click to mute (right-click: volume)' : 'Purr in the background (right-click: volume)';
}
async function setPurr(on) {
  PURR.on = await invoke('purr_set', { on }).catch(() => false);
  paintPurr();
  if (on && PURR.on) { hero?.knead(1400); toast(`${cat()} is purring. It keeps going with the window closed; stop it here or from the tray.`, { ms: 5000 }); }
}
function purrMenu(anchor) {
  const s = S.config.settings;
  const vol = h('input', { type: 'range', min: '0', max: '100', step: '5', value: String(s.purrVolume ?? 45), class: 'range', 'aria-label': 'Purr volume',
    onchange: (e) => commitSettings({ purrVolume: Number(e.target.value) }) });
  showPop(anchor, h('div', { class: 'pop purr-pop' },
    h('b', { text: 'Background purr' }),
    h('p', { class: 'hint', text: 'A warm purr loop while you work. It keeps going when the window is closed.' }),
    h('label', { class: 'row-between' }, h('span', { text: 'Volume' }), vol),
    h('button', { class: 'btn small strong', type: 'button', text: PURR.on ? 'Stop purring' : 'Start purring', onclick: () => { closePop(); setPurr(!PURR.on); } })));
}

// ------------------------------------------------------------------ the coach learns the apps' own words from the packs

let coachDictSent = '';
async function syncCoachDict() {
  if (!L.data) await libData().catch(() => null);
  if (!L.data) return;
  const dict = {};
  for (const p of libPacks()) {
    if (isRemap(p) || p._summary) continue;
    const apps = packApps(p);
    if (!apps.length) continue;
    for (const x of packItems(p)) {
      const keys = itemKeys(x.it);
      if (!keys || !x.it.name) continue;
      const pretty = K.plain(keys).replace(/ /g, '+');
      for (const exe of apps) (dict[exe] ||= []).push([x.it.name, pretty]);
    }
  }
  const sig = JSON.stringify(Object.keys(dict).map((k) => [k, dict[k].length]));
  if (sig === coachDictSent) return;
  coachDictSent = sig;
  invoke('set_coach_dict', { dict }).catch(() => {});
}

// ------------------------------------------------------------------ train any set: your shortcuts and every template

function selfPacks() {
  const out = [];
  const toPack = (id, name, list, origin) => ({ id, name, kind: 'remap', platform: 'both', _origin: origin, sections: [{ name, items: list.filter((r) => r.action.type === 'keys').map(ruleToItem) }] });
  const mine = toPack('self-shortcuts', 'Your shortcuts', rules().filter((r) => r.enabled), 'self');
  if (mine.sections[0].items.length >= 2) out.push(mine);
  for (const t of allTemplates()) {
    const p = toPack(`tpl-${t.id}`, t.name, tplRules(t), 'template');
    if (p.sections[0].items.length >= 2) out.push(p);
  }
  return out;
}

// ------------------------------------------------------------------ demos the AI draws (safe SVG animations)

const SVG_TAGS = new Set(['svg', 'g', 'defs', 'title', 'desc', 'rect', 'circle', 'ellipse', 'line', 'polyline', 'polygon', 'path', 'text', 'tspan', 'linearGradient', 'radialGradient', 'stop',
  'clipPath', 'mask', 'use', 'symbol', 'marker', 'pattern', 'animate', 'animateTransform', 'animateMotion', 'set', 'mpath']);
const SVG_ATTRS = new Set(['id', 'x', 'y', 'x1', 'y1', 'x2', 'y2', 'cx', 'cy', 'r', 'rx', 'ry', 'width', 'height', 'd', 'points', 'fill', 'stroke', 'stroke-width', 'stroke-linecap',
  'stroke-linejoin', 'stroke-dasharray', 'stroke-dashoffset', 'stroke-opacity', 'fill-opacity', 'fill-rule', 'clip-rule', 'opacity', 'transform', 'viewBox', 'preserveAspectRatio',
  'font-size', 'font-family', 'font-weight', 'text-anchor', 'dominant-baseline', 'letter-spacing', 'offset', 'stop-color', 'stop-opacity', 'gradientUnits', 'gradientTransform',
  'spreadMethod', 'fx', 'fy', 'clip-path', 'mask', 'marker-start', 'marker-mid', 'marker-end', 'markerWidth', 'markerHeight', 'refX', 'refY', 'orient', 'patternUnits',
  'attributeName', 'attributeType', 'from', 'to', 'by', 'values', 'keyTimes', 'keySplines', 'calcMode', 'dur', 'begin', 'end', 'repeatCount', 'repeatDur', 'additive',
  'accumulate', 'type', 'rotate', 'path', 'keyPoints', 'visibility', 'display', 'xmlns', 'version']);

/** An AI-made demo, kept only if it's plain drawing and animation: no scripts, links, pictures or styles. */
function cleanDemo(str) {
  if (typeof str !== 'string' || str.length > 20000 || !/<svg[\s>]/i.test(str)) return null;
  const doc = new DOMParser().parseFromString(str, 'image/svg+xml');
  const root = doc.documentElement;
  if (!root || root.nodeName !== 'svg' || doc.getElementsByTagName('parsererror').length) return null;
  const clean = (el) => {
    for (const a of [...el.attributes]) {
      const n = a.name;
      const local = (n === 'href' || n === 'xlink:href') && /^#[\w-]+$/.test(a.value);
      if ((!SVG_ATTRS.has(n) && !local) || /^on/i.test(n) || /url\((?!\s*['"]?#)/i.test(a.value) || /javascript:|data:/i.test(a.value)) el.removeAttribute(n);
    }
    if (/^(animate|set)$/.test(el.nodeName) && /href|^on/i.test(el.getAttribute('attributeName') || '')) { el.remove(); return; }
    for (const kid of [...el.children]) {
      if (!SVG_TAGS.has(kid.nodeName)) kid.remove();
      else clean(kid);
    }
  };
  clean(root);
  const out = document.importNode(root, true);
  out.removeAttribute('width');
  out.removeAttribute('height');
  if (!out.getAttribute('viewBox')) out.setAttribute('viewBox', '0 0 240 120');
  out.setAttribute('class', 'demo-svg');
  out.setAttribute('aria-hidden', 'true');
  return out;
}

// ------------------------------------------------------------------ touch typing: fingers home, eyes up, speed comes by itself
//
// How it trains:
// * a few keys at a time, home row first (f j d k s l a), a new key only when every
//   key you have is accurate (95%) and quick (about 28 words a minute);
// * a mistake isn't skipped: you type the right key before moving on, so the
//   finger learns the right move, not the wrong one;
// * the lines lean on your weakest key (the slowest or most missed), so practice
//   goes where it's needed;
// * "no peeking": the cat lies on the keyboard picture, so your eyes stay on the text;
// * short rounds, sound on every key, a streak: the brain likes small wins.

const TY_KEY = 'catkey.typing.v1';
const TY_ORDER = 'fjdksla eirntouhgcmpwybvxqz,.'.replace(' ', '').split('');
const TY_START = 7;
const TY_TARGET_MS = 430; // per key: about 28 words a minute
const TY_FINGER = { q: 0, a: 0, z: 0, w: 1, s: 1, x: 1, e: 2, d: 2, c: 2, r: 3, f: 3, v: 3, t: 3, g: 3, b: 3, y: 4, h: 4, n: 4, u: 4, j: 4, m: 4, i: 5, k: 5, ',': 5, o: 6, l: 6, '.': 6, p: 7, ';': 7, '/': 7 };
const TY_FINGERS = ['left pinky', 'left ring finger', 'left middle finger', 'left index finger', 'right index finger', 'right middle finger', 'right ring finger', 'right pinky'];
const TY_WORDS = ('a as ask add dad fad fall falls flask salad lad lads all alas sad ads jak deal desk side slid kid kids idea ideas said sail life like likes file files fine find kind '
  + 'line lines dine skin sink link links land lands lake lakes sake jade fade fill skill still till field fields first fresh tide ride rides tried dries fries drift fit '
  + 'kit list fist dish fish wish this these that there their then than the they them think thin thing things into in it its is if of off on one ones out our ours '
  + 'are art arts and end ends ran run runs sun fun gun nut nuts tune turn turns hunt hunter under understand true truth tree trees three street strong string '
  + 'go good goods god dog dogs hog hug huge high hight light lights night nights right rights sight fight eight weight might mighty tonight hello hold holds '
  + 'cold old gold told come comes came camp map maps make makes made mode model more most much must music magic mouse cat cats chat chats catch match '
  + 'keys key keyboard short shortcut shortcuts paw paws purr purrs warrior warriors power powers word words work works world write writes wrote type types '
  + 'speed fast faster quick quickly brown fox jumps over lazy zebra quiz box boxes six mix fix next text vex very ever every never seven even view views '
  + 'we were wear west wet way ways with without why who what when where which while white whale page pages paper people place plan plans play please price').split(' ');

const TY = { on: false, line: '', pos: 0, wrongAt: -1, lineStart: 0, last: 0, right: 0, wrong: 0, streak: 0, best: 0, peek: true, started: 0, sad: 0, lines: 0 };

function tyDb() {
  try { const d = JSON.parse(localStorage.getItem(TY_KEY) || '{}'); return { open: Math.max(TY_START, d.open || TY_START), keys: d.keys || {}, best: d.best || 0, peek: d.peek !== false }; } catch { return { open: TY_START, keys: {}, best: 0, peek: true }; }
}
function tySave(db) { try { localStorage.setItem(TY_KEY, JSON.stringify(db)); } catch { /* fine */ } scheduleProgress(); }
const tyLetters = (db = tyDb()) => TY_ORDER.slice(0, db.open);

function tyWeakest(db = tyDb()) {
  let worst = null;
  let score = -1;
  for (const k of tyLetters(db)) {
    const s = db.keys[k] || { n: 0, miss: 0, ms: 900 };
    const v = (s.n < 8 ? 2 : 0) + (s.miss / Math.max(1, s.n)) * 6 + (s.ms || 900) / TY_TARGET_MS;
    if (v > score) { score = v; worst = k; }
  }
  return worst;
}

function tyNewLine() {
  const db = tyDb();
  const ok = new Set(tyLetters(db));
  let words = TY_WORDS.filter((w) => [...w].every((c) => ok.has(c)));
  if (words.length < 12) {
    // Too few real words yet: make pronounceable ones from the keys you have.
    const vowels = [...ok].filter((c) => 'aeiou'.includes(c));
    const cons = [...ok].filter((c) => !'aeiou,.'.includes(c));
    const pickc = (xs) => xs[Math.floor(Math.random() * xs.length)];
    for (let i = 0; i < 30; i++) {
      let w = '';
      const len = 2 + Math.floor(Math.random() * 4);
      for (let j = 0; j < len; j++) w += j % 2 ? pickc(vowels.length ? vowels : cons) : pickc(cons.length ? cons : vowels);
      words.push(w);
    }
  }
  const weak = tyWeakest(db);
  const withWeak = words.filter((w) => w.includes(weak));
  const out = [];
  while (out.join(' ').length < 44) {
    const src = withWeak.length && Math.random() < 0.5 ? withWeak : words;
    out.push(src[Math.floor(Math.random() * src.length)]);
  }
  TY.line = out.join(' ');
  TY.pos = 0;
  TY.wrongAt = -1;
  TY.lineStart = 0;
  TY.last = 0;
}

function startTyping() {
  stopRecording();
  const db = tyDb();
  Object.assign(TY, { on: true, right: 0, wrong: 0, streak: 0, best: 0, peek: db.peek, started: performance.now(), lines: 0 });
  tyNewLine();
  $('#app').classList.add('training');
  renderTyping(true);
}
/** Typed letters count towards today's practice (saved per line, not per key). */
function tyFlush(extraMs = 0) {
  if (!TY.pending && !extraMs) return;
  const db = trainDb();
  const day = (db.days[today()] ||= { ms: 0, answers: 0, ok: 0, real: 0 });
  day.typed = (day.typed || 0) + (TY.pending || 0);
  day.ms += extraMs;
  TY.pending = 0;
  trainSave(db);
  checkRankUp();
}
function typingStop() {
  if (!TY.on) return;
  TY.on = false;
  $('#app').classList.remove('training');
  tyFlush(TY.right ? performance.now() - TY.started : 0);
}

function tyKey(e) {
  if (!TY.on || S.view !== 'train') return;
  if (e.key === 'Escape') { e.preventDefault(); typingStop(); renderTrain(); return; }
  if (e.key.length !== 1 || e.ctrlKey || e.altKey || e.metaKey) return;
  e.preventDefault();
  e.stopPropagation();
  const want = TY.line[TY.pos];
  const got = e.key.toLowerCase();
  const now = performance.now();
  if (!TY.lineStart) TY.lineStart = now;
  const db = tyDb();
  if (got === want) {
    if (want !== ' ') {
      const s = (db.keys[want] ||= { n: 0, miss: 0, ms: 900 });
      s.n++;
      if (TY.last && TY.wrongAt !== TY.pos) s.ms = Math.round(s.ms * 0.8 + Math.min(3000, now - TY.last) * 0.2);
    }
    TY.right++;
    TY.streak++;
    TY.best = Math.max(TY.best, TY.streak);
    TY.pos++;
    TY.wrongAt = -1;
    TY.last = now;
    trainSounds.key();
    TY.pending = (TY.pending || 0) + 1;
    if (TY.pos >= TY.line.length) {
      tyFlush();
      const secs = (now - TY.lineStart) / 1000;
      const wpm = secs > 0 ? Math.round((TY.line.length / 5) / (secs / 60)) : 0;
      db.best = Math.max(db.best, wpm);
      TY.lines++;
      TY.lastWpm = wpm;
      sounds.mew();
      // a new key when every key so far is accurate and quick
      const ready = tyLetters(db).every((k) => { const s = db.keys[k]; return s && s.n >= 15 && s.miss / s.n <= 0.06 && s.ms <= TY_TARGET_MS; });
      if (ready && db.open < TY_ORDER.length) {
        db.open++;
        const k = TY_ORDER[db.open - 1];
        trainSounds.streak(3);
        toast(`New key: ${k.toUpperCase()}. Use your ${TY_FINGERS[TY_FINGER[k]]}.`, { ms: 6000 });
      }
      tySave(db);
      tyNewLine();
    } else tySave(db);
  } else {
    TY.wrong++;
    TY.streak = 0;
    if (TY.wrongAt !== TY.pos && want !== ' ') { const s = (db.keys[want] ||= { n: 0, miss: 0, ms: 900 }); s.miss++; s.n++; tySave(db); }
    TY.wrongAt = TY.pos;
    if (now - TY.sad > 700) { TY.sad = now; trainSounds.meow(); }
  }
  renderTyping();
}
document.addEventListener('keydown', tyKey, true);

function renderTyping(fresh = false) {
  const box = $('#train');
  if (!box || !TY.on) return;
  const db = tyDb();
  const open = new Set(tyLetters(db));
  if (fresh || !$('#ty-line')) {
    box.textContent = '';
    box.append(h('div', { class: 'tr-session ty' },
      h('div', { class: 'tr-head' },
        h('span', { class: 'pk-ico glyph', html: icon('keyboard') }),
        h('div', { class: 'txt' }, h('b', { class: 'display', text: 'Touch typing' }), h('span', { id: 'ty-sub', class: 'hint' })),
        h('div', { class: 'tr-score' }, h('b', { id: 'ty-wpm', class: 'display' }), h('span', { id: 'ty-acc', class: 'hint' })),
        h('span', { id: 'ty-streak', class: 'tr-streak' }),
        h('button', { class: `chipbtn${TY.peek ? '' : ' on'}`, id: 'ty-peek', type: 'button', html: `${icon('paw')}<span>No peeking</span>`, onclick: () => { TY.peek = !TY.peek; const d = tyDb(); d.peek = TY.peek; tySave(d); renderTyping(true); } }),
        h('button', { class: 'btn small ghost', type: 'button', html: `${icon('x')}<span>Stop</span>`, onclick: () => { typingStop(); renderTrain(); } })),
      h('div', { class: 'ty-card' }, h('div', { id: 'ty-line', class: 'ty-line', 'aria-live': 'off' }), h('div', { id: 'ty-hint', class: 'hint ty-hint' })),
      h('div', { id: 'ty-kb', class: `ty-kb${TY.peek ? '' : ' covered'}` }),
      h('input', { id: 'ty-input', class: 'sr', type: 'text', 'aria-label': 'Typing area', autocomplete: 'off', spellcheck: 'false' }),
      h('p', { class: 'hint', text: 'Eyes on the text, fingers on the bumps of F and J. Type the right key to move on. Esc stops.' })));
  }
  const line = $('#ty-line');
  line.textContent = '';
  [...TY.line].forEach((c, i) => line.append(h('span', { class: `ch${i < TY.pos ? ' done' : ''}${i === TY.pos ? ' cur' : ''}${i === TY.wrongAt ? ' bad' : ''}${c === ' ' ? ' sp' : ''}`, text: c === ' ' ? '·' : c })));
  const next = TY.line[TY.pos];
  $('#ty-hint').textContent = next && next !== ' ' ? `${next.toUpperCase()}: ${TY_FINGERS[TY_FINGER[next]]}` : next === ' ' ? 'Space: either thumb' : '';
  const secs = (performance.now() - TY.started) / 1000;
  $('#ty-wpm').textContent = `${TY.lastWpm || 0} wpm`;
  $('#ty-acc').textContent = `${TY.right + TY.wrong ? Math.round((100 * TY.right) / (TY.right + TY.wrong)) : 100}% right · best ${db.best} wpm`;
  $('#ty-sub').textContent = `${open.size} of ${TY_ORDER.length} keys · weakest: ${(tyWeakest(db) || '').toUpperCase()} · ${clock(secs * 1000)}`;
  const st = $('#ty-streak');
  st.textContent = TY.streak >= 10 ? `🔥 ${TY.streak}` : '';
  const kb = $('#ty-kb');
  kb.textContent = '';
  for (const row of ['qwertyuiop', 'asdfghjkl;', 'zxcvbnm,./']) {
    kb.append(h('div', { class: 'ty-row' }, ...[...row].map((k) => h('span', {
      class: `ty-k f${TY_FINGER[k] ?? 7}${open.has(k) ? '' : ' shut'}${k === next ? ' next' : ''}${k === 'f' || k === 'j' ? ' bump' : ''}`, text: k.toUpperCase() }))));
  }
  kb.append(h('div', { class: 'ty-row' }, h('span', { class: `ty-k space${next === ' ' ? ' next' : ''}`, text: '' })));
  if (!TY.peek) kb.append(h('div', { class: 'ty-cover' }, h('span', { text: `🐾 No peeking: ${cat()} is lying on it.` })));
  const inp = $('#ty-input');
  if (inp && document.activeElement !== inp) inp.focus({ preventScroll: true });
}

// ------------------------------------------------------------------ your data folder: everything in one place, easy to back up
//
// config.json, stats and the coach's counts are written by Rust. What the window keeps
// itself (training, typing, friends, rank) is mirrored to progress.json beside them, so
// the one folder really holds everything, and a backup of it brings everything back.

const PROGRESS_AT = 'catkey.progress.at';
let progressTimer = 0;
const readLS = (k) => { try { const v = localStorage.getItem(k); return v == null ? null : JSON.parse(v); } catch { return null; } };

function progressData() {
  return { format: 'catkey-progress', version: 1, savedAt: Date.now(), train: readLS(TRAIN_KEY), typing: readLS(TY_KEY), friends: readLS(FRIENDS_KEY),
    rank: readLS('catkey.rank') };
}
function scheduleProgress() {
  clearTimeout(progressTimer);
  progressTimer = setTimeout(() => {
    const d = progressData();
    invoke('save_progress', { text: JSON.stringify(d) }).then(() => { try { localStorage.setItem(PROGRESS_AT, String(d.savedAt)); } catch { /* fine */ } }).catch(() => {});
  }, 2500);
}
/** On start: take progress.json when it came back from a backup, or is newer than what this window has. */
async function restoreProgress() {
  const p = await invoke('load_progress').catch(() => null);
  let d = null;
  try { d = p?.text ? JSON.parse(p.text) : null; } catch { d = null; }
  if (!d || d.format !== 'catkey-progress') { scheduleProgress(); return; }
  const localAt = Number(readLS(PROGRESS_AT) || 0);
  if (!p.restored && (d.savedAt || 0) <= localAt) return;
  const put = (k, v) => { try { if (v == null) localStorage.removeItem(k); else localStorage.setItem(k, JSON.stringify(v)); } catch { /* fine */ } };
  put(TRAIN_KEY, d.train);
  put(TY_KEY, d.typing);
  put(FRIENDS_KEY, d.friends);
  put('catkey.rank', d.rank);
  if (d.trainSound != null) put('catkey.train.sound', d.trainSound);
  put(PROGRESS_AT, d.savedAt || Date.now());
  if (p.restored) setTimeout(() => toast('Your backup is back: shortcuts, your cat, training, typing and stats.', { ms: 8000 }), 800);
}

const DATA_ABOUT = {
  'config.json': 'Your shortcuts, templates, packs, settings and your cat',
  'progress.json': 'Training, typing, friends and your rank',
  'coach.json': 'Shortcuts used and time saved or lost, per app',
  'stats.json': 'How often each of your shortcuts fired',
  'coach-dict.json': 'What apps call their commands (rebuilt by itself)',
  'catkey.log': 'A short log, for troubleshooting',
  'config.broken.json': 'A damaged settings file Cat Key set aside',
};
const fmtBytes = (n) => (n >= 1048576 ? `${(n / 1048576).toFixed(1)} MB` : n >= 1024 ? `${Math.round(n / 1024)} KB` : `${n} B`);

function dataSection() {
  const list = h('div', { class: 'datafiles' }, h('p', { class: 'hint', text: 'Reading the folder…' }));
  const path = h('code', { class: 'datapath-text', text: S.status.configDir || '%APPDATA%\\CatKey' });
  invoke('data_info').then((info) => {
    if (!info) return;
    path.textContent = info.folder;
    list.textContent = '';
    for (const f of info.files) {
      list.append(h('div', { class: 'datafile' },
        h('span', { class: 'nm' }, h('b', { text: f.name }), h('span', { class: 'hint', text: DATA_ABOUT[f.name] || '' })),
        h('span', { class: 'hint n', text: fmtBytes(f.bytes) }),
        h('span', { class: 'hint n', text: f.modified ? new Date(f.modified * 1000).toLocaleString(undefined, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' }) : '' })));
    }
    if (!info.files.length) list.append(h('p', { class: 'hint', text: 'Nothing saved yet.' }));
  }).catch(() => { list.textContent = ''; });
  return h('section', {}, h('h2', { text: 'Your data and backups' }),
    h('p', { class: 'hint', style: { margin: '0', fontSize: '13px' }, text: `Everything ${cat()} keeps about you lives in this one folder on your PC: shortcuts, templates, packs, settings, your cat, training and typing progress, friends and stats. All plain files: copy the folder anywhere to back it up.` }),
    h('div', { class: 'datapath' }, h('span', { html: icon('folder'), style: { display: 'inline-flex' } }), path,
      h('button', { class: 'tbtn', type: 'button', title: 'Copy the path', 'aria-label': 'Copy the folder path', html: icon('copy'),
        onclick: async () => { try { await navigator.clipboard.writeText(path.textContent); toast('Folder path copied.'); } catch { toast('Couldn’t copy the path.', { kind: 'warn' }); } } })),
    list,
    h('div', { class: 'grid2' },
      h('button', { class: 'btn strong', type: 'button', html: `${icon('folder')}<span>Open the folder</span>`, onclick: openDataFolder }),
      h('button', { class: 'btn', type: 'button', html: `${icon('up')}<span>Back up now…</span>`, onclick: backupNow }),
      h('button', { class: 'btn', type: 'button', html: `${icon('down')}<span>Restore from a backup…</span>`, onclick: restoreBackup })));
}

function openDataFolder() {
  invoke('open_data_folder').catch((e) => toast(String(e), { kind: 'warn' }));
}
async function backupNow() {
  clearTimeout(progressTimer);
  const d = progressData();
  await invoke('save_progress', { text: JSON.stringify(d) }).catch(() => {});
  try {
    const where = await invoke('backup_now');
    if (where) { sounds.saved(); toast(`Backed up to “${where}”.`, { ms: 8000 }); }
  } catch (e) { toast(String(e), { kind: 'err', ms: 8000 }); }
}
async function restoreBackup() {
  if (!(await confirmBox('Restore a backup?', `Pick a “Cat Key backup” folder. What you have now is kept in the data folder under “Before restore”, just in case. Then ${cat()} restarts with the backup.`, 'Pick the backup'))) return;
  clearTimeout(progressTimer);
  try {
    if (await invoke('restore_backup')) {
      toast('Restoring… Cat Key restarts in a moment.', { ms: 4000 });
      setTimeout(() => invoke('restart_app').catch(() => {}), 600);
    }
  } catch (e) { toast(String(e), { kind: 'err', ms: 9000 }); }
}

// While you work in another window, the settings window rests: every animation in it (the
// cats, the shiny chips, the pulsing dots) holds where it is, and it all moves again the
// moment the window is yours. Even three small animations made the whole page draw itself
// 60 times a second, and a page of cats kept more than a whole core busy behind your other
// windows.
(() => {
  const rest = () => document.documentElement.classList.toggle('resting', document.hidden || !document.hasFocus());
  addEventListener('blur', rest);
  addEventListener('focus', rest);
  document.addEventListener('visibilitychange', rest);
  rest();
})();
