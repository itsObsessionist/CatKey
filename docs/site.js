// Cat Key's website. Black like the app; the cat you pick dresses everything in its accent
// colour. The cats, the island, the taskbar, the clocks and the eyes are drawn live here,
// mostly with the app's own code (the mascot and the cat clock), not pictures of them.

import { Mascot, CATS, catGroup, POSES } from './js/mascot.js?v=b66eb400fb';
import { paletteVars } from './js/theme.js?v=b66eb400fb';
import { catClock, startCatClock } from './js/catclock.js?v=b66eb400fb';
import { depthPicture } from './js/depthpic.js?v=b66eb400fb';

const $ = (s, el = document) => el.querySelector(s);
const root = document.documentElement;
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;

// ------------------------------------------------------------------ sounds

let muted = false;
try { muted = localStorage.getItem('ck.site.mute') === '1'; } catch { /* private mode */ }
const muteBtn = $('#mute');
const SPK = '<svg viewBox="0 0 24 24"><path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M15.5 9a4.5 4.5 0 0 1 0 6"/><path d="M18 6.5a8 8 0 0 1 0 11"/></svg>';
const SPK_OFF = '<svg viewBox="0 0 24 24"><path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M16 9.5l5 5M21 9.5l-5 5"/></svg>';
const showMute = () => { muteBtn.innerHTML = muted ? SPK_OFF : SPK; muteBtn.setAttribute('aria-label', muted ? 'Sounds off' : 'Sounds on'); };
showMute();
muteBtn.onclick = () => { muted = !muted; try { localStorage.setItem('ck.site.mute', muted ? '1' : '0'); } catch { /* fine */ } showMute(); if (!muted) mew(); };
const MEWS = ['01', '04', '07', '12'];
function mew(rate = 0.9 + Math.random() * 0.25, vol = 0.32) {
  if (muted) return;
  const a = new Audio(`sounds/mew${MEWS[Math.floor(Math.random() * MEWS.length)]}.mp3`);
  a.volume = vol; a.preservesPitch = false; a.playbackRate = rate;
  a.play().catch(() => {});
}
function meow() {
  if (muted) return;
  const a = new Audio(`sounds/meow${1 + Math.floor(Math.random() * 5)}.mp3`);
  a.volume = 0.45;
  a.play().catch(() => {});
}
document.addEventListener('click', (e) => { if (e.target.closest('a, button:not(.pick)')) mew(); });

// ------------------------------------------------------------------ a paw for a pointer, and paw prints wherever it goes

/** The pointer is a cat's paw in your cat's colour (pads pressing when it's over something to click). */
function paintCursor(ac) {
  const paw = (press) => `<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 32 32"><g transform="rotate(-18 16 16)${press ? ' translate(0 1.5) scale(.94)' : ''}" stroke="#000" stroke-width="1.6"><path fill="#FFF6F0" d="M16 31c-6 0-10-3.6-10-8.4 0-3.4 2.3-5.2 4-6.6 1.4-1.2 3.4-1.8 6-1.8s4.6.6 6 1.8c1.7 1.4 4 3.2 4 6.6C26 27.4 22 31 16 31z"/><ellipse fill="#FFF6F0" cx="7" cy="11.6" rx="3.6" ry="4.2"/><ellipse fill="#FFF6F0" cx="12.4" cy="5.8" rx="3.7" ry="4.4"/><ellipse fill="#FFF6F0" cx="19.6" cy="5.8" rx="3.7" ry="4.4"/><ellipse fill="#FFF6F0" cx="25" cy="11.6" rx="3.6" ry="4.2"/></g><g transform="rotate(-18 16 16)${press ? ' translate(0 1.5) scale(.94)' : ''}" fill="${ac}"><path d="M16 27.6c-3.8 0-6.4-2-6.4-4.6 0-2 1.8-3.4 3.2-4 1-.4 2-.6 3.2-.6s2.2.2 3.2.6c1.4.6 3.2 2 3.2 4 0 2.6-2.6 4.6-6.4 4.6z"/><ellipse cx="7" cy="11.8" rx="1.9" ry="2.4"/><ellipse cx="12.4" cy="6.2" rx="2" ry="2.5"/><ellipse cx="19.6" cy="6.2" rx="2" ry="2.5"/><ellipse cx="25" cy="11.8" rx="1.9" ry="2.4"/></g></svg>`;
  const url = (svg) => `url("data:image/svg+xml,${encodeURIComponent(svg)}") 12 3`;
  let st = document.getElementById('paw-cursor');
  if (!st) { st = document.createElement('style'); st.id = 'paw-cursor'; document.head.append(st); }
  st.textContent = `html, body { cursor: ${url(paw(false))}, auto; }
    a, button, [role="button"], .pick, .peek, .ctail, .cbar .app, #bigcat, label, .chips button, .itabs button { cursor: ${url(paw(true))}, pointer !important; }`;
}

const prints = document.createElement('div');
prints.className = 'prints';
document.body.append(prints);
const trail = { x: null, y: null, step: 0, last: 0 };
function printAt(x, y, angle) {
  if (calm || prints.childElementCount > 40) return;
  const side = trail.step++ % 2 ? 1 : -1;
  const r = (angle * Math.PI) / 180;
  // Left, right, left…: each print a little to the side of the way you're going.
  const ox = Math.cos(r + Math.PI / 2) * 7 * side, oy = Math.sin(r + Math.PI / 2) * 7 * side;
  const p = document.createElement('i');
  p.style.left = `${(x + ox - 9).toFixed(1)}px`;
  p.style.top = `${(y + oy - 8).toFixed(1)}px`;
  p.style.transform = `rotate(${(angle + 90).toFixed(0)}deg)`;
  prints.append(p);
  setTimeout(() => p.remove(), 1500);
}
addEventListener('pointermove', (e) => {
  if (e.pointerType === 'touch') return;
  if (trail.x == null) { trail.x = e.clientX; trail.y = e.clientY; return; }
  const dx = e.clientX - trail.x, dy = e.clientY - trail.y;
  if (Math.hypot(dx, dy) < 46) return;
  printAt(e.clientX, e.clientY, (Math.atan2(dy, dx) * 180) / Math.PI);
  trail.x = e.clientX; trail.y = e.clientY;
}, { passive: true });
// Scrolling: the cat walks up or down the page with you.
addEventListener('wheel', (e) => {
  if (trail.x == null || Date.now() - trail.last < 110) return;
  trail.last = Date.now();
  printAt(trail.x + (Math.random() * 10 - 5), trail.y + (e.deltaY > 0 ? 22 : -22), e.deltaY > 0 ? 90 : -90);
}, { passive: true });

// ------------------------------------------------------------------ the cats: accent only, on black

const HOUSE = {
  mochi: '#FF8CC6', kuro: '#B79CFF', tora: '#FFA963', sora: '#6EC3FF',
};
const ORDER = ['first', 'warrior', 'meme', 'house'];
const cats = CATS.filter((c) => ORDER.includes(catGroup(c))).sort((a, b) => ORDER.indexOf(catGroup(a)) - ORDER.indexOf(catGroup(b)));
const look = (c, extra = {}) => ({ skin: c.skin, colors: c.colors, ears: c.ears, gear: c.gear || [], face: c.face, patches: c.patches, pose: c.pose, ...extra });
const SAY = ['Mrrp!', 'Meow!', 'Nya~', 'Prrrt?', 'Mew!', 'Mrow.'];
const rgbOf = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));

function accentOf(c) {
  const v = c.pal && paletteVars(c.pal, true);
  const ac = v?.['--ac'] || HOUSE[c.theme] || HOUSE[c.skin] || HOUSE.mochi;
  const [r, g, b] = rgbOf(ac);
  return {
    '--ac': ac,
    '--act': v?.['--act'] || `color-mix(in srgb, ${ac} 60%, white)`,
    '--acs': `rgba(${r},${g},${b},.16)`,
    '--glow': `rgba(${r},${g},${b},.38)`,
    '--aci': v?.['--aci'] || (r * 0.299 + g * 0.587 + b * 0.114 > 150 ? '#1a0b14' : '#ffffff'),
  };
}

// The painted backgrounds: each cat's own when it has one, the crew for the rest.
// Every cat has its own painting now.
const CAT_ART = new Set(CATS.map((c) => c.id));
const GENERAL_ART = 'art/crew.webp';
const artImgs = [$('#art-a'), $('#art-b')];
let artNow = '', artFront = 0, artAsk = 0;
// One swap per pick, whichever comes first (a cached picture is ready at once and can still
// fire "load" afterwards: swapping twice put the old one back). A pick that's been
// overtaken by a newer one doesn't swap at all.
function setArt(src) {
  if (src === artNow) return;
  artNow = src;
  const ask = ++artAsk;
  const next = artImgs[1 - artFront];
  let done = false;
  const show = () => {
    if (done || ask !== artAsk) return;
    done = true;
    next.classList.add('on');
    artImgs[artFront].classList.remove('on');
    artFront = 1 - artFront;
  };
  next.onload = show;
  next.onerror = () => { if (ask === artAsk) artNow = ''; };
  next.src = src;
  if (next.complete && next.naturalWidth) show();
}
const artFor = (c) => (CAT_ART.has(c.id) ? `art/cats/${c.id}.webp` : GENERAL_ART);
// A little depth: the painting leans away from the pointer.
addEventListener('pointermove', (e) => {
  if (calm || scrollY > innerHeight) return;
  const art = $('#hero-art');
  art.style.setProperty('--px', `${((e.clientX / innerWidth - 0.5) * -18).toFixed(1)}px`);
  art.style.setProperty('--py', `${((e.clientY / innerHeight - 0.5) * -12).toFixed(1)}px`);
}, { passive: true });

const big = $('#bigcat');
let bigCat = null;
let current = 0;
function choose(i, sound = true) {
  current = (i + cats.length) % cats.length;
  const c = cats[current];
  bigCat?.destroy?.();
  big.textContent = '';
  bigCat = new Mascot(big, { size: 240, look: look(c), track: true });
  big.classList.remove('hop'); void big.offsetWidth; big.classList.add('hop');
  for (const [k, v] of Object.entries(accentOf(c))) root.style.setProperty(k, v);
  root.style.setProperty('--fur', c.colors?.fur || '#FFF6F0');
  $('#bubble').textContent = `${SAY[Math.floor(Math.random() * SAY.length)]} I'm ${c.full || c.name}.`;
  for (const b of document.querySelectorAll('.pick')) b.setAttribute('aria-pressed', String(b.dataset.i === String(current)));
  const p = document.querySelector(`.pick[data-i="${current}"]`);
  p?.scrollIntoView({ block: 'nearest', inline: 'center', behavior: sound ? 'smooth' : 'auto' });
  sitDown(c);
  paintCursor(accentOf(c)['--ac']);
  setArt(artFor(c));
  if (sound) meow();
}
const rail = $('#rail');
cats.forEach((c, i) => {
  const b = document.createElement('button');
  b.className = 'pick';
  b.type = 'button';
  b.dataset.i = String(i);
  b.title = c.full || c.name;
  const mini = document.createElement('span');
  mini.className = 'mini';
  const nm = document.createElement('span');
  nm.className = 'nm';
  nm.textContent = c.full || c.name;
  b.append(mini, nm);
  b.onclick = () => choose(i);
  rail.append(b);
  new Mascot(mini, { size: 54, look: look(c) });
});
$('#prev').onclick = () => choose(current - 1);
$('#next').onclick = () => choose(current + 1);
big.onclick = () => { bigCat?.knead?.(1200); meow(); };
document.addEventListener('keydown', (e) => {
  if (e.target.closest?.('input, textarea')) return;
  const r = rail.getBoundingClientRect();
  if (r.bottom < 0 || r.top > innerHeight) return;
  if (e.key === 'ArrowRight') choose(current + 1);
  if (e.key === 'ArrowLeft') choose(current - 1);
});

// Cats sitting on the download buttons: yours on the one for this computer, a friend on the other.
const mac = /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);
if (mac) {
  const [w, m] = [document.querySelector('[data-dl="win"]'), document.querySelector('[data-dl="mac"]')];
  w.classList.remove('primary'); m.classList.add('primary');
  m.parentElement.insertBefore(m, w);
} else if (/Linux/.test(navigator.userAgent) && !/Android/.test(navigator.userAgent)) {
  // On Linux, the Linux download first.
  const [w, l] = [document.querySelector('[data-dl="win"]'), document.querySelector('[data-dl="linux"]')];
  if (w && l) { w.classList.remove('primary'); l.classList.add('primary'); l.classList.remove('small-os'); l.parentElement.insertBefore(l, w); }
}
function sitDown(c) {
  const friend = cats[(current + 7) % cats.length];
  const mine = mac ? '#sit-mac' : '#sit-win';
  const other = mac ? '#sit-win' : '#sit-mac';
  for (const [sel, list] of [[mine, [c]], [other, [friend, cats[(current + 13) % cats.length]]]]) {
    const host = $(sel);
    host.textContent = '';
    list.forEach((cat, k) => {
      const s = document.createElement('span');
      s.className = 'in';
      s.style.animationDelay = `${k * 0.12}s`;
      host.append(s);
      new Mascot(s, { size: 70, look: look(cat), track: true });
    });
  }
}
choose(0, false);

// ------------------------------------------------------------------ the Cat Island, live

const I = {
  ai: '<path d="M12 3.5l1.9 5.1 5.1 1.9-5.1 1.9L12 17.5l-1.9-5.1L5 10.5l5.1-1.9z"/><path d="M18.5 15.5l.8 2 2 .8-2 .8-.8 2-.8-2-2-.8 2-.8z"/>',
  music: '<path d="M9 18V5l11-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="17" cy="16" r="3"/>',
  ctl: '<path d="M4 7h10M18 7h2M4 17h4M12 17h8"/><circle cx="16" cy="7" r="2"/><circle cx="10" cy="17" r="2"/>',
  web: '<circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17M12 3.5c3 3 3 14 0 17M12 3.5c-3 3-3 14 0 17"/>',
  amb: '<path d="M7 15a4 4 0 0 1 0-8 5 5 0 0 1 9.6-1.3A4 4 0 1 1 17 15z"/><path d="M8 18l-1 2M12 18l-1 2M16 18l-1 2"/>',
  shelf: '<rect x="4" y="5" width="16" height="4" rx="1"/><path d="M5 9v9a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V9M10 13h4"/>',
  timer: '<circle cx="12" cy="13" r="7.5"/><path d="M12 9.5V13l2.3 1.8M9.5 3h5"/>',
  shot: '<path d="M4 8h3l1.5-2h7L17 8h3v11H4z"/><circle cx="12" cy="13" r="3.5"/>',
  draw: '<path d="M4 20l4.2-1 10.4-10.4a2.1 2.1 0 0 0-3-3L5.2 16 4 20z"/>',
  rec: '<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3.5" fill="currentColor"/>',
  file: '<path d="M6 3h8l4 4v14H6z"/><path d="M12 11v6M9 14h6"/>',
  send: '<path d="M3.5 11.5 20 4l-7.5 16.5-2-7z"/>',
  vol: '<path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M15.5 9a4.5 4.5 0 0 1 0 6"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2.5v2M12 19.5v2M4.6 4.6l1.4 1.4M18 18l1.4 1.4M2.5 12h2M19.5 12h2M4.6 19.4 6 18M18 6l1.4-1.4"/>',
  wifi: '<path d="M2.5 9a14 14 0 0 1 19 0"/><path d="M5.5 12.5a9.5 9.5 0 0 1 13 0"/><path d="M8.7 16a5 5 0 0 1 6.6 0"/>',
  bt: '<path d="M7 7l10 10-5 4V3l5 4L7 17"/>',
  moon: '<path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z"/>',
  focus: '<circle cx="12" cy="12" r="8"/><path d="M12 7v5l3 2"/>',
  purr: '<path d="M5 20V9l3-4 3 3h2l3-3 3 4v11z"/>',
  rain: '<path d="M7 13a4 4 0 0 1 0-8 5 5 0 0 1 9.6-1.3A4 4 0 1 1 17 13z"/><path d="M8 16l-1 3M12 16l-1 3M16 16l-1 3"/>',
  fire: '<path d="M12 21c4 0 6-2.6 6-6 0-4-4-6-4-11-3 2-6 5-6 9-1-1-2-2-2-3-1 2-1 3-1 5 0 3.4 3 6 7 6z"/>',
  wave: '<path d="M2 12c2.5-3 5-3 7.5 0s5 3 7.5 0 3.7-2 5 0M2 17c2.5-3 5-3 7.5 0s5 3 7.5 0 3.7-2 5 0"/>',
  bell: '<path d="M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15z"/><path d="M10 20.5a2.2 2.2 0 0 0 4 0"/>',
  clips: '<rect x="6" y="4.5" width="12" height="16" rx="2"/><path d="M9.5 4.5V3.5h5v1M9 10h6M9 14h4"/>',
  pc: '<rect x="6" y="6" width="12" height="12" rx="2"/><path d="M9.5 9.5h5v5h-5zM9 2.5V6M15 2.5V6M9 18v3.5M15 18v3.5M2.5 9H6M2.5 15H6M18 9h3.5M18 15h3.5"/>',
  go: '<path d="M5 12h13M13 7l5 5-5 5"/>',
  lock: '<rect x="6" y="11" width="12" height="9" rx="2"/><path d="M8.5 11V8a3.5 3.5 0 0 1 7 0v3"/>',
  prev: '<path d="M7 6v12M19 6l-9 6 9 6z"/>', next: '<path d="M17 6v12M5 6l9 6-9 6z"/>', pause: '<path d="M7 5h3.5v14H7zM13.5 5H17v14h-3.5z"/>',
};
const ico = (k) => `<svg viewBox="0 0 24 24">${I[k]}</svg>`;
const CARDS = [
  ['ai', 'CatGPT', 'Screenshot, draw on the screen or record it, the whole screen or just an area, then ask Claude, ChatGPT or Gemini about it in one go.'],
  ['music', 'Music', 'Whatever is playing, from any app: the cover, play, pause and skip, and a little equaliser in your colour.'],
  ['ctl', 'Control centre', 'Volume, brightness, Wi-Fi, Bluetooth, night light and focus, without Windows’ own panel.'],
  ['bell', 'Notifications', 'What your apps told you, grouped by app. New ones pop up on the island; click one to open its app.'],
  ['web', 'The web', 'Search, or type an address, and a mini browser drops out of the island, phone-sized. Or send it to your own browser.', 7600],
  ['amb', 'Ambience', 'The purr, rain, a crackling fire and waves, each ring its own volume: mix them to work to.'],
  ['shelf', 'Shelf', 'Drop files, links or text on the island and they wait there. Drag them back out into any folder or app.'],
  ['clips', 'Your copies', 'Everything you copied lately, text and files. Click one to copy it again, or pin the ones you keep.'],
  ['timer', 'Focus timer', 'A focus timer that sits in the island while it runs, and on the taskbar too.'],
  ['pc', 'Your computer', 'How hard it works: the processor, memory and graphics, and a cat that frowns when it runs hot.'],
];
const ASKS = ['what does this error mean?', 'make this slide look better', 'summarise this page', 'which shortcut does this?'];
let askN = 0;
function pane(k) {
  if (k === 'ai') {
    const q = ASKS[askN++ % ASKS.length];
    return `<div class="acts">${[['shot', 'Screenshot', 'Screen or area'], ['draw', 'Draw', 'Screen or area'], ['rec', 'Record', 'Screen or area'], ['file', 'Files', 'Add some']].map(([i, b, s]) => `<div class="act"><span class="sq">${ico(i)}</span><span><b>${b}</b><small>${s}</small></span></div>`).join('')}</div>
      <div class="ask"><div class="in"><span class="typed" data-type="${q}"></span><span class="car"></span></div>${['Claude', 'ChatGPT', 'Gemini'].map((n) => `<span class="go">${ico('send')}${n}</span>`).join('')}</div>`;
  }
  if (k === 'music') {
    return `<div class="music"><div class="art"></div><div class="song"><b>Neon Whiskers</b><span>The Night Cats</span><div class="prog"><i></i></div>
      <div class="ctrls">${ico('prev')}<span class="pp">${ico('pause')}</span>${ico('next')}<span class="eq"><i></i><i></i><i></i><i></i><i></i></span></div></div></div>`;
  }
  if (k === 'ctl') {
    return `<div class="ctl"><div><div class="slider">${ico('vol')}<span class="tr"><i style="width:8%" data-w="64%"></i></span></div><div class="slider">${ico('sun')}<span class="tr"><i style="width:8%" data-w="78%"></i></span></div></div>
      <div class="tog"><span class="on">${ico('wifi')}Wi-Fi</span><span class="on">${ico('bt')}Bluetooth</span><span>${ico('moon')}Night light</span><span class="on">${ico('focus')}Focus</span></div></div>`;
  }
  if (k === 'timer') {
    const C = 2 * Math.PI * 70;
    return `<div class="timer"><div class="ring"><svg viewBox="0 0 170 170"><circle class="bg" cx="85" cy="85" r="70"/><circle class="fg" cx="85" cy="85" r="70" stroke-dasharray="${C.toFixed(1)}" stroke-dashoffset="${(C * 0.36).toFixed(1)}"/></svg><b id="tleft">16:00</b></div>
      <div class="tmeta"><b>Deep work</b><span>The island and the taskbar keep count.</span><div class="pills"><i>15</i><i class="on">25</i><i>50</i></div></div></div>`;
  }
  if (k === 'bell') {
    const N = [['#5865F2', 'D', 'Discord', 'Kuro: still on for tonight? 🐾', 'now'], ['#EA4335', 'M', 'Mail', 'Your order has shipped', '4m'], ['#34A853', 'C', 'Calendar', 'Stand-up in 10 minutes', '9m']];
    return `<div class="notes"><div class="nhead"><b>Notifications</b><span>Clear all</span></div>${N.map(([c, l, a, t, w], i) => `<div class="note${i === 0 ? ' pop' : ''}"><span class="nic" style="--c:${c}">${l}</span><span class="ntx"><b>${a}</b><small>${t}</small></span><em>${w}</em></div>`).join('')}</div>`;
  }
  if (k === 'web') {
    return `<div class="webd"><div class="wrow">${ico('web')}<span class="in"><span class="typed" data-type="cats in space"></span><span class="car"></span></span><span class="wgo">${ico('go')}</span></div>
      <div class="sites">${['Google', 'YouTube', 'Wikipedia', 'Maps', 'Translate', 'Weather'].map((n) => `<span>${n}</span>`).join('')}</div>
      <div class="wfoot"><span class="seg"><i class="on">Mini browser</i><i>System browser</i></span><small>Like a phone, under the island</small></div></div>`;
  }
  if (k === 'shelf') {
    return `<div class="strip">${[['📄', 'brief.pdf', '2.4 MB'], ['🖼️', 'logo.png', '180 KB'], ['🔗', 'figma.com/file…', 'A link'], ['📝', '“Meeting moved to…”', 'Text']].map(([e, n, sub], i) => `<div class="it" style="--d:${i * 90}ms"><span class="e">${e}</span><b>${n}</b><small>${sub}</small></div>`).join('')}</div>`;
  }
  if (k === 'clips') {
    return `<div class="strip">${[['npm run tauri dev', true], ['https://itsobsessionist.github.io/CatKey', false], ['#FF8CC6', false], ['Thanks, see you at 3!', false]].map(([t, pin], i) => `<div class="it clip${pin ? ' pin' : ''}" style="--d:${i * 90}ms"><small>${pin ? 'Pinned' : 'Copied'}</small><b>${t}</b></div>`).join('')}</div>`;
  }
  if (k === 'pc') {
    return `<div class="pcd"><div class="mood"><span class="eyes"><i></i><i></i></span><b>Purring along</b></div>${[['Processor', '23%'], ['Memory', '61%'], ['Graphics', '38%']].map(([n, w]) => `<div class="row"><span>${n}</span><span class="tr"><i style="width:2%" data-w="${w}"></i></span><em>${w}</em></div>`).join('')}</div>`;
  }
  return `<div class="amb">${[['purr', 'The purr', '72%'], ['rain', 'Rain', '55%'], ['fire', 'Fire', '30%'], ['wave', 'Waves', '18%']].map(([i, n, w]) => `<div class="slider" title="${n}">${ico(i)}<span class="tr"><i style="width:4%" data-w="${w}"></i></span></div>`).join('')}</div>`;
}
const isl = $('#isl');
const tabsEl = $('#isl-tabs');
const paneEl = $('#isl-pane');
const chipsEl = $('#isl-chips');
const capEl = $('#isl-cap');
const RESTCAP = 'A notch that hangs from the top of your screen, with its paws over the edge (on a Mac, it sits right in your notch). Point at it and it opens.';
tabsEl.innerHTML = CARDS.map(([k, n]) => `<button type="button" data-k="${k}" aria-label="${n}">${ico(k)}<span>${n}</span></button>`).join('');
chipsEl.innerHTML = CARDS.map(([k, n]) => `<button type="button" data-k="${k}">${n}</button>`).join('');
const S = { tab: 'ai', open: false, hold: 0, step: 0 };
function show(k) {
  S.tab = k;
  paneEl.innerHTML = `<div class="pane">${pane(k)}</div>`;
  paneEl.style.display = 'contents';
  for (const b of tabsEl.querySelectorAll('button')) b.classList.toggle('on', b.dataset.k === k);
  for (const b of chipsEl.querySelectorAll('button')) b.classList.toggle('on', S.open && b.dataset.k === k);
  capEl.textContent = S.open ? CARDS.find(([x]) => x === k)[2] : RESTCAP;
  requestAnimationFrame(() => { for (const i of paneEl.querySelectorAll('[data-w]')) i.style.width = i.dataset.w; });
  mini(S.open && k === 'web');
  const t = paneEl.querySelector('[data-type]');
  if (t) { const full = t.dataset.type; let n = 0; const tick = () => { if (!t.isConnected) return; t.textContent = full.slice(0, n++); if (n <= full.length) setTimeout(tick, 55); }; setTimeout(tick, 500); }
}
// The web card's mini browser: it drops out of the island like a phone and loads a page.
const islSec = $('#island');
const miniEl = document.createElement('div');
miniEl.className = 'minib';
miniEl.setAttribute('aria-hidden', 'true');
isl.parentElement.append(miniEl);
let miniT = 0;
function mini(on) {
  clearTimeout(miniT);
  islSec.classList.toggle('web', on);
  if (!on) { miniEl.classList.remove('on', 'loaded'); return; }
  miniEl.innerHTML = `<div class="bar">${ico('lock')}<span>en.m.wikipedia.org/wiki/Cat</span></div><div class="load"><i></i></div>
    <div class="page"><div class="hero"><span class="cat"></span></div><b>Cat</b><small>From Wikipedia, the free encyclopedia</small>
    <p><i style="width:94%"></i><i style="width:88%"></i><i style="width:97%"></i><i style="width:62%"></i></p><p><i style="width:91%"></i><i style="width:84%"></i><i style="width:45%"></i></p></div>`;
  miniEl.classList.remove('on', 'loaded');
  miniT = setTimeout(() => { miniEl.classList.add('on'); miniT = setTimeout(() => miniEl.classList.add('loaded'), 900); }, 1700);
}
function setOpen(on) {
  S.open = on;
  isl.classList.toggle('open', on);
  isl.classList.toggle('rest', !on);
  show(S.tab);
}
tabsEl.addEventListener('click', (e) => { const b = e.target.closest('[data-k]'); if (b) { S.hold = Date.now() + 12000; show(b.dataset.k); } });
chipsEl.addEventListener('click', (e) => { const b = e.target.closest('[data-k]'); if (b) { S.hold = Date.now() + 12000; if (!S.open) setOpen(true); show(b.dataset.k); } });
isl.addEventListener('pointerenter', () => { S.hold = Date.now() + 15000; if (!S.open) { setOpen(true); mew(1.15, 0.22); } });
isl.addEventListener('pointerleave', () => { S.hold = Date.now() + 2500; });
// On its own: rest, then open on each card in turn.
(function cycle() {
  let wait = 4200;
  const b = isl.getBoundingClientRect();
  if (!(Date.now() < S.hold || document.hidden || b.bottom < -200 || b.top > innerHeight)) {
    S.step = (S.step + 1) % (CARDS.length + 1);
    if (S.step === 0) setOpen(false);
    else { if (!S.open) setOpen(true); show(CARDS[S.step - 1][0]); wait = CARDS[S.step - 1][3] || 4200; }
  }
  setTimeout(cycle, wait);
})();
setOpen(false);
const islTime = $('#isl-time');
const clockTxt = () => new Date().toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', hour12: false });
islTime.textContent = clockTxt();
setInterval(() => { islTime.textContent = clockTxt(); const t = $('#tleft'); if (t) { const [m, s] = t.textContent.split(':').map(Number); const left = Math.max(0, m * 60 + s - 1); t.textContent = `${Math.floor(left / 60)}:${String(left % 60).padStart(2, '0')}`; } }, 1000);

// ------------------------------------------------------------------ a shortcut, remapped

const REMAPS = [
  [['Alt', 'C'], ['Ctrl', 'C'], 'Your Mac habits on Windows: Alt + C copies, like ⌘ + C.'],
  [['Caps Lock'], ['Esc'], 'Make a key you never use do something you always do.'],
  [['Ctrl', 'Shift', 'E'], ['F12'], 'One key in your editor, the same keys in every app.'],
  [['Win', '1'], ['Your first app'], 'Win + a number opens the Cat Taskbar’s apps in order.'],
];
let rN = 0;
const kbdRow = (keys) => keys.map((k, i) => `${i ? '<span class="plus">+</span>' : ''}<kbd>${k}</kbd>`).join('');
function remapStep() {
  const [from, to, why] = REMAPS[rN++ % REMAPS.length];
  const a = $('#r-from'), b = $('#r-to');
  a.innerHTML = kbdRow(from); b.innerHTML = kbdRow(to); $('#r-why').textContent = why;
  const ka = [...a.querySelectorAll('kbd')], kb2 = [...b.querySelectorAll('kbd')];
  ka.forEach((k, i) => setTimeout(() => k.classList.add('down'), 500 + i * 160));
  const run = $('.pawrun');
  setTimeout(() => { run.classList.remove('go'); void run.offsetWidth; run.classList.add('go'); }, 600 + ka.length * 160);
  setTimeout(() => { kb2.forEach((k) => k.classList.add('down')); const r = $('#remap').getBoundingClientRect(); if (r.top < innerHeight && r.bottom > 0 && !document.hidden) mew(1.05, 0.18); }, 1150 + ka.length * 160);
  setTimeout(() => { [...ka, ...kb2].forEach((k) => k.classList.remove('down')); }, 2100 + ka.length * 160);
}
remapStep();
setInterval(remapStep, 3600);

// ------------------------------------------------------------------ the keyboard that mews

const kb = $('#kb');
const ROWS = ['QWERTYUIOP', 'ASDFGHJKL', 'ZXCVBNM'];
const keyEls = new Map();
ROWS.forEach((row, ri) => {
  const r = document.createElement('div');
  r.className = 'row';
  for (const ch of row) {
    const b = document.createElement('button');
    b.type = 'button';
    b.textContent = ch;
    b.addEventListener('pointerdown', () => press(ch));
    r.append(b);
    keyEls.set(ch, { el: b, ri, ci: row.indexOf(ch) });
  }
  kb.append(r);
});
{
  const r = document.createElement('div');
  r.className = 'row';
  const sp = document.createElement('button');
  sp.type = 'button'; sp.className = 'wide'; sp.textContent = 'space';
  sp.addEventListener('pointerdown', () => press(' '));
  r.append(sp);
  keyEls.set(' ', { el: sp, ri: 3, ci: 4 });
  kb.append(r);
  const note = document.createElement('div');
  note.className = 'note';
  note.textContent = 'Type here: every key mews in its own little voice, like the cat keyboard in the app.';
  kb.append(note);
}
function press(ch) {
  const k = keyEls.get(ch);
  if (!k) return;
  k.el.classList.add('on');
  setTimeout(() => k.el.classList.remove('on'), 120);
  mew(0.8 + (k.ci / 10) * 0.45 + (2 - Math.min(k.ri, 2)) * 0.06);
  const kr = k.el.getBoundingClientRect(), br = kb.getBoundingClientRect();
  const paw = document.createElement('span');
  paw.className = 'paw-print';
  paw.style.left = `${kr.left - br.left + kr.width / 2 - 9}px`;
  paw.style.top = `${kr.top - br.top - 6}px`;
  kb.append(paw);
  setTimeout(() => paw.remove(), 950);
}
document.addEventListener('keydown', (e) => {
  if (e.ctrlKey || e.metaKey || e.altKey || e.repeat || e.target.closest?.('input, textarea')) return;
  const ch = e.key === ' ' ? ' ' : e.key.toUpperCase();
  if (!keyEls.has(ch)) return;
  const b = kb.getBoundingClientRect();
  if (b.bottom < 0 || b.top > innerHeight) return;
  if (ch === ' ') e.preventDefault();
  press(ch);
});

// ------------------------------------------------------------------ the cat, alive: poses, paw prints, a walk

const poses = $('#poses');
const PICK = ['wave', 'type', 'bounce', 'tilt-l', 'sideeye', 'nerd', 'cheeks'].filter((p) => POSES.includes(p));
const POSE_NAMES = { wave: 'Says hi', type: 'Types along', bounce: 'Bounces', 'tilt-l': 'Wonders', sideeye: 'Side-eyes', nerd: 'Studies', cheeks: 'Puffs up' };
const poseCats = [];
PICK.forEach((p, i) => {
  const c = cats[(i * 5 + 1) % cats.length];
  const box = document.createElement('div');
  box.className = 'p';
  const s = document.createElement('span');
  box.append(s, document.createTextNode(POSE_NAMES[p] || p));
  poses.append(box);
  poseCats.push(new Mascot(s, { size: 118, look: look(c, { pose: p }), track: true }));
});
const alive = $('#alive');
{
  const w = document.createElement('span');
  w.className = 'walker';
  alive.append(w);
  new Mascot(w, { size: 76, look: look(cats[3] || cats[0], { pose: 'bounce' }) });
}

// ------------------------------------------------------------------ the Cat Taskbar, live

const APPS = [
  ['Files', '#E8B030', '<path d="M4 7a2 2 0 0 1 2-2h4l2 2h6a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"/>', true, true],
  ['Browser', '#4285F4', '<circle cx="12" cy="12" r="8"/><path d="M4 12h16M12 4c3 3 3 13 0 16M12 4c-3 3-3 13 0 16"/>', true, true],
  ['Music', '#1DB954', '<path d="M9 18V5l11-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="17" cy="16" r="3"/>', true, false],
  ['Code', '#2B8FE0', '<path d="M8 7l-5 5 5 5M16 7l5 5-5 5"/>', true, false],
  ['Notes', '#8E6CFF', '<path d="M6 3h9l4 4v14H6zM9 10h7M9 14h7M9 18h4"/>', true, true],
  [null],
  ['Chat', '#5865F2', '<path d="M4 5h16v11H9l-5 4z"/>', false, true],
  ['Sketch', '#F2546B', '<path d="M4 20l4.2-1 10.4-10.4a2.1 2.1 0 0 0-3-3L5.2 16 4 20z"/>', false, true],
  ['Photos', '#E1306C', '<rect x="3" y="5" width="18" height="14" rx="2"/><circle cx="9" cy="10" r="2"/><path d="M21 16l-5-5-9 8"/>', false, true],
];
const cbar = $('#cbar');
// Start is the cat's nose, in your cat's colour: it sniffs when you come near.
const EYE = '<svg viewBox="0 0 32 32"><defs><linearGradient id="nosefill" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="var(--act)"/><stop offset=".6" stop-color="var(--ac)"/><stop offset="1" stop-color="color-mix(in srgb, var(--ac) 70%, black)"/></linearGradient></defs><g class="nose"><path class="pad" d="M16 22.6C14.6 22.6 13.3 21.4 11.6 19.4 9 16.4 7.2 14.2 7.4 12 7.6 10.2 9.4 9.4 12 9.3h8c2.6.1 4.4.9 4.6 2.7.2 2.2-1.6 4.4-4.2 7.4-1.7 2-3 3.2-4.4 3.2z" fill="url(#nosefill)"/><path class="nos" d="M11 16.9q1 1.6 2.7 1.9"/><path class="nos" d="M21 16.9q-1 1.6-2.7 1.9"/><ellipse class="shine" cx="12.8" cy="11.6" rx="2.8" ry="1.15" transform="rotate(-6 12.8 11.6)"/><path class="rim" d="M16 22.6C14.6 22.6 13.3 21.4 11.6 19.4 9 16.4 7.2 14.2 7.4 12 7.6 10.2 9.4 9.4 12 9.3h8c2.6.1 4.4.9 4.6 2.7.2 2.2-1.6 4.4-4.2 7.4-1.7 2-3 3.2-4.4 3.2z"/></g></svg>';
const FOLDER = '<svg viewBox="0 0 24 24"><path class="fo" d="M3 8.2a2 2 0 0 1 2-2h1.3l1.4-3.3 1.8 3.3h1.4l1.4-3.3 1.8 3.3H19a2 2 0 0 1 2 2v9.3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><circle class="fe" cx="9.2" cy="12.4" r="1.15"/><circle class="fe" cx="14.8" cy="12.4" r="1.15"/><path class="fm" d="M10.4 15.4q1.6 1.2 3.2 0"/></svg>';
cbar.innerHTML = `
  <svg class="ear l" viewBox="0 0 30 23"><path class="o" d="M2.5 23 L11.5 3.5 Q15 -1.4 18.5 3.5 L27.5 23 Z"/><path class="in" d="M8.6 21.6 L13.6 10 Q15 7.8 16.4 10 L21.4 21.6 Z"/></svg>
  <svg class="ear r" viewBox="0 0 30 23"><path class="o" d="M2.5 23 L11.5 3.5 Q15 -1.4 18.5 3.5 L27.5 23 Z"/><path class="in" d="M8.6 21.6 L13.6 10 Q15 7.8 16.4 10 L21.4 21.6 Z"/></svg>
  <button class="cb-start" type="button" data-tip="Cat Start">${EYE}</button>
  <button class="cb-finder" type="button" data-tip="Cat Finder">${FOLDER}</button>
  <span class="cb-gpt" data-tip="CatGPT">${ico('ai')}</span>
  <span class="apps" id="cb-apps"></span>
  <span class="cb-sys"><svg viewBox="0 0 24 24"><path d="M6 15l6-6 6 6"/></svg><span class="tray" style="background:#1b2838" data-tip="Game launcher">G</span><span class="tray" style="background:#0078D4" data-tip="Cloud drive">C</span>${ico('wifi')}${ico('vol')}<svg viewBox="0 0 28 16" style="width:22px"><rect x="1" y="2" width="22" height="12" rx="3"/><path d="M25.5 6v4"/><rect x="3.2" y="4.2" width="13" height="7.6" rx="1.6" fill="currentColor" stroke="none"/></svg></span>
  <span class="cb-clock"><b id="cb-time"></b><span id="cb-date"></span></span>
  <svg class="ctail" viewBox="0 0 34 62" data-tip="Show the desktop"><path class="tl" d="M4 58 C4 46 22 46 22 32 C22 20 10 18 12 9 C13.5 3 22 3 24 8"/><path class="tip" d="M13.2 11 C13.5 4 22 3 24 8"/></svg>
  <span class="tipl" id="cb-tip"></span>`;
const appsEl = $('#cb-apps');
for (const a of APPS) {
  if (!a[0]) { appsEl.insertAdjacentHTML('beforeend', '<span class="sep"><i></i><i></i><i></i></span>'); continue; }
  const [name, col, path, , open] = a;
  const b = document.createElement('button');
  b.type = 'button';
  b.className = `app${name === 'Browser' ? ' front' : ''}`;
  b.dataset.tip = name;
  b.innerHTML = `<i style="background:linear-gradient(180deg,${col},color-mix(in srgb, ${col} 70%, black))"><svg viewBox="0 0 24 24">${path}</svg></i>${open ? '<span class="run"></span>' : ''}`;
  b.onclick = () => { b.classList.remove('pounce'); void b.offsetWidth; b.classList.add('pounce'); };
  appsEl.append(b);
}
const tbTime = () => { const d = new Date(); $('#cb-time').textContent = d.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' }); $('#cb-date').textContent = d.toLocaleDateString(); };
tbTime(); setInterval(tbTime, 10000);
// The wave.
const wave = { x: null, raf: 0, cur: new Map() };
cbar.addEventListener('pointermove', (e) => { wave.x = e.clientX; if (!wave.raf) wave.raf = requestAnimationFrame(stepWave); });
cbar.addEventListener('pointerleave', () => { wave.x = null; if (!wave.raf) wave.raf = requestAnimationFrame(stepWave); tip(null); });
function stepWave() {
  wave.raf = 0;
  let moving = false;
  appsEl.querySelectorAll('.app').forEach((el, i) => {
    const r = el.getBoundingClientRect();
    const c = r.left + r.width / 2;
    const goal = wave.x == null || calm ? 1 : 1 + 0.62 * Math.exp(-((wave.x - c) ** 2) / (2 * 70 * 70 / 2.2));
    const now = wave.cur.get(i) ?? 1;
    const v = Math.abs(goal - now) < 0.004 ? goal : now + (goal - now) * 0.28;
    if (v !== goal) moving = true;
    wave.cur.set(i, v);
    el.style.setProperty('--s', v.toFixed(3));
  });
  if (moving) wave.raf = requestAnimationFrame(stepWave);
  if (tipEl._for) placeTip(tipEl._for);
}
const tipEl = $('#cb-tip');
function placeTip(el) { const r = el.getBoundingClientRect(), b = cbar.getBoundingClientRect(); tipEl.style.left = `${r.left - b.left + r.width / 2 - tipEl.offsetWidth / 2}px`; }
function tip(el) {
  tipEl._for = el;
  tipEl.classList.toggle('on', !!el);
  if (el) { tipEl.textContent = el.dataset.tip; placeTip(el); }
}
cbar.addEventListener('pointerover', (e) => { const el = e.target.closest('[data-tip]'); if (el) tip(el); });
// The tail shows the desktop.
const wins = $('#tbwins');
$('.ctail', cbar).addEventListener('click', () => {
  wins.classList.toggle('away');
  $('#tb-hint').textContent = wins.classList.contains('away') ? 'The desktop · click the tail again for your windows' : 'Slide along the bar · click the tail';
  mew(1.2, 0.25);
});

// ------------------------------------------------------------------ Cat Start's eyes

// Two cute cat eyes with eyelashes, like Cat Start's: they watch the pointer and blink.
$('#bigeye').innerHTML = '<svg viewBox="0 0 200 64"><defs><clipPath id="bel"><path d="M24 34 C32 5 80 5 88 34 C80 63 32 63 24 34 Z"/></clipPath><clipPath id="ber"><path d="M112 34 C120 5 168 5 176 34 C168 63 120 63 112 34 Z"/></clipPath><radialGradient id="beg" cx="50%" cy="42%" r="60%"><stop offset="0" style="stop-color:color-mix(in srgb, var(--ac) 35%, white)"/><stop offset=".5" style="stop-color:var(--ac)"/><stop offset=".9" style="stop-color:color-mix(in srgb, var(--ac) 40%, black)"/></radialGradient></defs>'
  + '<path class="lash" d="M29 24 q-7 -3 -10 -9"/><path class="lash" d="M36 18 q-5 -5 -6 -12"/><path class="lash" d="M45 14 q-2 -6 -1 -12"/><path class="wh" d="M24 34 C32 5 80 5 88 34 C80 63 32 63 24 34 Z"/><g clip-path="url(#bel)"><g class="be-look"><circle cx="56" cy="34" r="23" fill="url(#beg)"/><ellipse class="be-p" cx="56" cy="34" rx="5" ry="18" fill="#020203"/><circle cx="64" cy="24" r="5.6" fill="#fff" opacity=".95"/><circle cx="49" cy="43" r="2.4" fill="#fff" opacity=".6"/></g></g><path class="rm" d="M24 34 C32 5 80 5 88 34 C80 63 32 63 24 34 Z"/><path class="cl" d="M26 32 Q56 48 86 32"/><path class="lash" d="M171 24 q7 -3 10 -9"/><path class="lash" d="M164 18 q5 -5 6 -12"/><path class="lash" d="M155 14 q2 -6 1 -12"/><path class="wh" d="M112 34 C120 5 168 5 176 34 C168 63 120 63 112 34 Z"/><g clip-path="url(#ber)"><g class="be-look"><circle cx="144" cy="34" r="23" fill="url(#beg)"/><ellipse class="be-p" cx="144" cy="34" rx="5" ry="18" fill="#020203"/><circle cx="152" cy="24" r="5.6" fill="#fff" opacity=".95"/><circle cx="137" cy="43" r="2.4" fill="#fff" opacity=".6"/></g></g><path class="rm" d="M112 34 C120 5 168 5 176 34 C168 63 120 63 112 34 Z"/><path class="cl" d="M114 32 Q144 48 174 32"/></svg>';
const beLooks = [...document.querySelectorAll('#bigeye .be-look')], bePs = [...document.querySelectorAll('#bigeye .be-p')];
addEventListener('pointermove', (e) => {
  const r = $('#bigeye').getBoundingClientRect();
  if (r.bottom < -300 || r.top > innerHeight + 300) return;
  const dx = e.clientX - (r.left + r.width / 2), dy = e.clientY - (r.top + r.height / 2);
  const d = Math.hypot(dx, dy) || 1, k = Math.min(1, d / 300);
  const t = `translate(${((dx / d) * 11 * k).toFixed(1)}px, ${((dy / d) * 6 * k).toFixed(1)}px)`;
  for (const l of beLooks) l.style.transform = t;
  for (const p of bePs) p.setAttribute('rx', d < 120 ? '10' : '5');
}, { passive: true });
(function blinkEye() {
  setTimeout(() => { if (!calm) { const e = $('#bigeye'); e.classList.add('shut'); setTimeout(() => e.classList.remove('shut'), 150); } blinkEye(); }, 2800 + Math.random() * 3800);
})();

// ------------------------------------------------------------------ clocks

const pointer = { x: null, y: null };
addEventListener('pointermove', (e) => { pointer.x = e.clientX; pointer.y = e.clientY; }, { passive: true });
$('#catclock').append(catClock());
startCatClock(() => Promise.resolve(pointer.x == null ? null : [pointer.x, pointer.y]));
const DAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
const MONS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const MINI_EYE = '<svg viewBox="0 0 60 34"><defs><clipPath id="me-c"><path d="M3 17C13 3 47 3 57 17C47 31 13 31 3 17Z"/></clipPath></defs><path class="me-w" d="M3 17C13 3 47 3 57 17C47 31 13 31 3 17Z"/><g clip-path="url(#me-c)"><g class="look"><circle class="me-i" cx="30" cy="17" r="11.5"/><ellipse class="me-p" cx="30" cy="17" rx="2.3" ry="10"/><circle class="me-s" cx="34.5" cy="11.5" r="2.3"/></g><path class="me-lid" d="M-4 -40H64V17C47 3 13 3 -4 17Z"/></g><path class="me-r" d="M3 17C13 3 47 3 57 17C47 31 13 31 3 17Z"/></svg>';
const MINI_TAIL = '<svg viewBox="0 0 44 58"><path class="mt-t" d="M3 54C20 54 26 42 22 30C18 18 25 6 36 9"/><path class="mt-tip" d="M24 12C27 7 32 7 36 9"/></svg>';
function paintMinis() {
  const d = new Date();
  const t = d.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
  const dt = `${DAYS[d.getDay()]} ${d.getDate()} ${MONS[d.getMonth()]}`;
  $('#minis').innerHTML = `<div class="mini-c eye"><span class="meye">${MINI_EYE}</span><div><div class="tm">${t}</div><div class="dt">${dt}</div></div></div>
    <div class="mini-c tail"><div class="row"><span class="tm">${t}</span><span class="mtail">${MINI_TAIL}</span></div><div class="dt">${dt}</div></div>
    <div class="mini-c line"><span class="tm">${t}</span><span class="paw"></span><span class="dt">${dt}</span></div>`;
}
paintMinis();
setInterval(() => { if (new Date().getSeconds() === 0) paintMinis(); }, 1000);
addEventListener('pointermove', (e) => {
  const eye = $('.meye');
  if (!eye) return;
  const r = eye.getBoundingClientRect();
  if (r.bottom < -300 || r.top > innerHeight + 300) return;
  const dx = e.clientX - (r.left + r.width / 2), dy = e.clientY - (r.top + r.height / 2);
  const d = Math.hypot(dx, dy) || 1, k = Math.min(1, d / 320);
  eye.querySelector('.look').style.transform = `translate(${((dx / d) * 6 * k).toFixed(1)}px, ${((dy / d) * 2.6 * k).toFixed(1)}px)`;
}, { passive: true });

// ------------------------------------------------------------------ the wallpapers: yours, or one of ours

// Each cat's own painting first, in the order the cats line up above, then the four big
// ones with the whole crew at the end.
const WALLS = [
  ...cats.filter((c) => CAT_ART.has(c.id)).map((c) => ({ id: c.id, name: c.full || c.name, src: `art/cats/${c.id}.webp`, rain: c.id === 'teary' })),
  { id: 'moon', name: 'Rooftop moon', src: 'art/moon.webp', depth: 'art/depth/moon.jpg', rain: true },
  { id: 'crew', name: 'The crew', src: 'art/crew.webp' },
  { id: 'squad', name: 'Super squad', src: 'art/squad.webp' },
  { id: 'memes', name: 'Meme parade', src: 'art/memes.webp' },
];
const wallScreen = $('#wall-screen');
const wallImg = $('#wall-img'), wallVid = $('#wall-vid'), wallTrack = $('#wall-track');
let wall3dRef = $('#wall-3d');
let wallLive = null, wallOn = '', wallMine = '';
const PLUS = '<svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>';
wallTrack.innerHTML = `<button class="wt add" type="button" data-add="1"><span class="th">${PLUS}</span>Add your own</button>`
  + WALLS.map((w) => `<button class="wt" type="button" data-w="${w.id}" aria-pressed="false"><span class="th" style="background-image:url(art/thumbs/${w.id}.webp)">${w.depth ? '<span class="tag">3D</span>' : ''}</span>${w.name}</button>`).join('');

function wallStop() { wallLive?.stop(); wallLive = null; wallScreen.classList.remove('d3'); }
async function showWall(id) {
  const w = WALLS.find((x) => x.id === id);
  if (!w || wallOn === id) return;
  wallOn = id;
  for (const b of wallTrack.querySelectorAll('[data-w]')) b.setAttribute('aria-pressed', String(b.dataset.w === id));
  wallVid.pause(); wallVid.hidden = true; wallImg.hidden = false;
  wallImg.src = w.src;
  wallScreen.classList.toggle('wet', !!w.rain);
  $('#wall-name').textContent = w.name;
  $('#wall-note').textContent = w.depth ? 'moves in 3D, follows your mouse' : '';
  wallStop();
  if (w.depth) {
    // a fresh canvas each time: a WebGL canvas can't be reused once its context is lost
    const c = wall3dRef.cloneNode(); wall3dRef.replaceWith(c); wall3dRef = c;
    const live = await depthPicture(c, w.src, w.depth, { still: calm }).catch(() => null);
    if (wallOn !== id) { live?.stop(); return; }
    wallLive = live;
    if (live) wallScreen.classList.add('d3');
  }
}
function showMine(file) {
  if (!file) return;
  if (wallMine) URL.revokeObjectURL(wallMine);
  wallMine = URL.createObjectURL(file);
  wallOn = 'mine'; wallStop();
  for (const b of wallTrack.querySelectorAll('[data-w]')) b.setAttribute('aria-pressed', 'false');
  wallScreen.classList.remove('wet');
  const video = file.type.startsWith('video/');
  wallImg.hidden = video; wallVid.hidden = !video;
  if (video) { wallVid.src = wallMine; wallVid.play().catch(() => {}); } else wallImg.src = wallMine;
  $('#wall-name').textContent = file.name.replace(/\.[^.]+$/, '').slice(0, 40) || 'Yours';
  $('#wall-note').textContent = video ? 'loops, without sound' : 'comes to life in the app';
}
const wallFile = $('#wall-file');
wallFile.onchange = () => showMine(wallFile.files[0]);
// the strip: click to pick, drag or scroll sideways to look through them
let dragX = null, dragMoved = false;
wallTrack.addEventListener('pointerdown', (e) => { dragX = e.clientX; dragMoved = false; });
addEventListener('pointermove', (e) => {
  if (dragX === null) return;
  const dx = e.clientX - dragX;
  if (Math.abs(dx) > 4) { dragMoved = true; wallTrack.classList.add('drag'); }
  if (dragMoved) { wallTrack.scrollLeft -= dx; dragX = e.clientX; }
});
addEventListener('pointerup', () => { dragX = null; setTimeout(() => wallTrack.classList.remove('drag'), 0); });
wallTrack.addEventListener('click', (e) => {
  if (dragMoved) { e.preventDefault(); return; }
  const b = e.target.closest('.wt');
  if (!b) return;
  if (b.dataset.add) wallFile.click(); else showWall(b.dataset.w);
});
wallTrack.addEventListener('wheel', (e) => {
  if (Math.abs(e.deltaY) <= Math.abs(e.deltaX)) return;
  const max = wallTrack.scrollWidth - wallTrack.clientWidth;
  if ((e.deltaY < 0 && wallTrack.scrollLeft <= 0) || (e.deltaY > 0 && wallTrack.scrollLeft >= max - 1)) return;
  e.preventDefault(); wallTrack.scrollLeft += e.deltaY;
}, { passive: false });
$('#wall-prev').onclick = () => wallTrack.scrollBy({ left: -wallTrack.clientWidth * 0.8, behavior: 'smooth' });
$('#wall-next').onclick = () => wallTrack.scrollBy({ left: wallTrack.clientWidth * 0.8, behavior: 'smooth' });
// start once the section is close, so the page opens light
new IntersectionObserver((es, o) => { if (es[0].isIntersecting) { o.disconnect(); const c = cats[current]; showWall(CAT_ART.has(c?.id) ? c.id : WALLS[0].id); } }, { rootMargin: '600px' }).observe(wallScreen);

(function rain() {
  const c = $('#rain');
  if (!c || calm) return;
  const g = c.getContext('2d');
  let drops = [];
  const size = () => {
    const r = c.getBoundingClientRect();
    c.width = Math.max(1, Math.round(r.width)); c.height = Math.max(1, Math.round(r.height));
    drops = Array.from({ length: Math.round(c.width * c.height / 2600) }, () => ({ x: Math.random() * c.width, y: Math.random() * c.height, z: Math.random() }));
  };
  size(); addEventListener('resize', size);
  let last = performance.now();
  const tick = (now) => {
    const dt = Math.min(0.05, (now - last) / 1000); last = now;
    const b = c.getBoundingClientRect();
    if (b.bottom > 0 && b.top < innerHeight && wallScreen.classList.contains('wet')) {
      if (!drops.length) size();
      g.clearRect(0, 0, c.width, c.height);
      g.strokeStyle = 'rgba(200,215,250,.28)'; g.lineWidth = 1; g.beginPath();
      for (const d of drops) {
        const sp = 420 + d.z * 600;
        d.y += sp * dt; d.x += sp * dt * 0.1;
        if (d.y > c.height) { d.y -= c.height + 30; d.x = Math.random() * c.width * 1.2 - c.width * 0.1; }
        const len = 7 + d.z * 16;
        g.moveTo(d.x, d.y); g.lineTo(d.x - len * 0.1, d.y - len);
      }
      g.stroke();
    }
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
})();

// ------------------------------------------------------------------ the switcher's paws

const sw = $('#swpanel');
const swSec = $('#switch');
const WINS = [['Browser', 'News: the cats are back', '#4285F4'], ['Notes', 'Ideas for Friday', '#8E6CFF'], ['Chat', 'Team · 3 new', '#5865F2'], ['Music', 'Neon Whiskers', '#1DB954'], ['Sketch', 'poster-v3', '#F2546B']];
sw.innerHTML = `<div class="hd"><b>Your windows</b><i title="Show the desktop"><svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="12.5" rx="2"/><path d="M8.5 20.5h7M12 16.5v4"/></svg></i><i title="Cat Finder"><svg viewBox="0 0 24 24"><path d="M3 8.2a2 2 0 0 1 2-2h1.3l1.4-3.3 1.8 3.3h1.4l1.4-3.3 1.8 3.3H19a2 2 0 0 1 2 2v9.3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg></i></div>`
  + WINS.map(([a, t, c]) => `<div class="row"><i style="background:${c}"></i><span>${a}<small>${t}</small></span></div>`).join('');
let swTimer = 0;
for (const p of swSec.querySelectorAll('.peek')) {
  p.addEventListener('pointerenter', () => {
    clearTimeout(swTimer);
    const at = p.dataset.at;
    sw.style.left = at.endsWith('l') ? '20px' : 'auto';
    sw.style.right = at.endsWith('r') ? '20px' : 'auto';
    sw.style.top = at.startsWith('t') ? '44px' : 'auto';
    sw.style.bottom = at.startsWith('b') ? '44px' : 'auto';
    sw.style.transformOrigin = `${at.startsWith('t') ? 'top' : 'bottom'} ${at.endsWith('l') ? 'left' : 'right'}`;
    sw.classList.add('on');
    mew(1.1, 0.2);
  });
  p.addEventListener('pointerleave', () => { swTimer = setTimeout(() => sw.classList.remove('on'), 500); });
}
sw.addEventListener('pointerenter', () => clearTimeout(swTimer));
sw.addEventListener('pointerleave', () => { swTimer = setTimeout(() => sw.classList.remove('on'), 300); });

// ---- Windows or Mac: the visitor's own computer first
(() => {
  const tabs = [...document.querySelectorAll('.os-tab')];
  const panels = [...document.querySelectorAll('.os-panel')];
  if (!tabs.length) return;
  const pick = (os) => {
    for (const t of tabs) t.setAttribute('aria-selected', String(t.dataset.os === os));
    for (const p of panels) p.hidden = p.dataset.os !== os;
  };
  for (const t of tabs) t.addEventListener('click', () => pick(t.dataset.os));
  const ua = navigator.userAgent || '';
  pick(/Mac|iPhone|iPad/.test(navigator.platform || ua) ? 'mac' : /Linux/.test(ua) && !/Android/.test(ua) ? 'linux' : 'win');
})();

// ---- Showcase: the same afternoon, the long way and the short way
(() => {
  const stage = document.getElementById('jr-stage');
  if (!stage) return;
  const mac = /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);
  const go = mac ? '⇧⌘G' : 'Ctrl+Shift+G';
  const J = [
    { app: 'After Effects', who: 'Mia, motion designer', mark: 'Ae', hue: '#9999FF',
      before: ['The render is done. Alt+Tab, Alt+Tab, Alt+Tab… where did Media Encoder go?', 'Clicks through five folders to find the export.', 'The client chat is in a browser tab, behind three windows.', 'Types the same "here’s the new cut" note she typed yesterday.'],
      after: ['Rests on the paw: Media Encoder has its own key, M. One press.', `In Cat Finder, ${go}, pastes the folder, and the columns lead to the file.`, 'Drags the file out of Cat Finder straight into the chat.', 'One shortcut types the whole note for her.'] },
    { app: 'Blender', who: 'Leo, 3D artist on a laptop', mark: 'Bl', hue: '#F5792A',
      before: ['No number pad on the laptop: every front, side and top view goes through the View menu.', 'Forgets the shortcut for the tool he wants, hunts the menus.', 'Switches to the reference images with the mouse, every few minutes.'],
      after: ['Cat Key puts the number pad’s views on keys he picks, only inside Blender.', 'The Shortcut Coach catches the menu trip and shows him the keys, right then.', 'The Blender pack, practised in the trainer, until his fingers know it.', 'R in the switcher: the references. B: back to Blender.'] },
    { app: 'Unreal Engine', who: 'Sam, game developer', mark: 'UE', hue: '#E6E6EA',
      before: ['Clicks the small Play button in the toolbar, dozens of times an hour.', 'Alt+Tabs through everything to reach the code editor, and back.', 'A bug: takes a screenshot, saves it, finds it, uploads it to an AI chat.'],
      after: ['One comfortable key sends Alt+P (Play in Editor), only in Unreal.', 'U for Unreal, C for the code: his own keys in the switcher.', 'CatGPT: the screenshot goes straight to Claude or ChatGPT, with his question.'] },
    { app: 'Premiere Pro', who: 'Ava, video editor', mark: 'Pr', hue: '#9999FF',
      before: ['Hunts the same five effects in the Effects panel, again.', 'Goes the long way round to After Effects for a title.', 'Types each lower-third name by hand.'],
      after: ['The Premiere pack: every shortcut she needs, in one list, on or off with a click.', 'A and P: her keys between After Effects and Premiere.', 'Each name is one shortcut away: Cat Key types it.', 'Drops the export on the island’s shelf; it’s there when she needs it.'] },
  ];
  let at = 0, timer = 0, paused = false;
  const tabs = document.getElementById('jr-tabs'), dots = document.getElementById('jr-dots');
  const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; };
  J.forEach((j, i) => {
    const t = el('button', 'jr-tab', j.app); t.type = 'button'; t.addEventListener('click', () => show(i, true)); tabs.append(t);
    const d = el('button', 'jr-dot'); d.type = 'button'; d.setAttribute('aria-label', j.app); d.addEventListener('click', () => show(i, true)); dots.append(d);
  });
  // Only examples: the packs cover many more apps.
  const more = el('a', 'jr-tab jr-more', '+ many more'); more.href = '#keys'; more.title = 'Photoshop, Figma, Resolve, Excel, VS Code and every app you add'; tabs.append(more);
  function side(kind, j) {
    const box = el('div', `jr-side ${kind}`);
    const head = el('div', 'jr-h');
    head.append(el('span', 'jr-label', kind === 'before' ? 'The long way' : 'With Cat Key'));
    box.append(head);
    const ol = el('ol');
    (kind === 'before' ? j.before : j.after).forEach((s, n) => { const li = el('li', null, s); li.style.setProperty('--n', n); ol.append(li); });
    box.append(ol);
    return box;
  }
  function show(i, user) {
    at = (i + J.length) % J.length;
    const j = J[at];
    [...tabs.children].forEach((t, n) => t.classList.toggle('on', n === at));
    [...dots.children].forEach((d, n) => d.classList.toggle('on', n === at));
    const slide = el('div', 'jr-slide');
    slide.style.setProperty('--hue', j.hue);
    const top = el('div', 'jr-top');
    const m = el('span', 'jr-mark', j.mark);
    const who = el('div', 'jr-who'); who.append(el('b', null, j.app), el('span', null, j.who));
    top.append(m, who);
    const cols = el('div', 'jr-cols');
    cols.append(side('before', j), el('div', 'jr-arrow-mid'), side('after', j));
    slide.append(top, cols);
    stage.replaceChildren(slide);
    if (user) paused = true;
    clearTimeout(timer);
    if (!paused) timer = setTimeout(() => show(at + 1), 9000);
  }
  document.getElementById('jr-prev').addEventListener('click', () => show(at - 1, true));
  document.getElementById('jr-next').addEventListener('click', () => show(at + 1, true));
  stage.addEventListener('pointerenter', () => { paused = true; clearTimeout(timer); });
  show(0);
})();

// ---- Your own day: a model the visitor controls
(() => {
  const ids = ['c-sw', 'c-sws', 'c-mn', 'c-mns'];
  const els = ids.map((id) => document.getElementById(id));
  if (els.some((e) => !e)) return;
  const out = document.getElementById('c-out'), days = document.getElementById('c-days');
  const calc = () => {
    const [sw, sws, mn, mns] = els.map((e) => Number(e.value));
    document.getElementById('c-sw-o').textContent = sw.toLocaleString();
    document.getElementById('c-sws-o').textContent = `${sws} s`;
    document.getElementById('c-mn-o').textContent = mn.toLocaleString();
    document.getElementById('c-mns-o').textContent = `${mns} s`;
    const hours = ((sw * sws + mn * mns) * 230) / 3600;
    out.textContent = `${hours >= 10 ? Math.round(hours) : hours.toFixed(1)} h`;
    days.textContent = `about ${(hours / 8).toFixed(1)} working days of 8 hours`;
  };
  els.forEach((e) => e.addEventListener('input', calc));
  calc();
})();

// ---- The menu's links land on their section (pictures loading on the way can push it down,
// so it checks once it gets there and finishes the trip).
document.querySelectorAll('.top nav a[href^="#"], a.nav-sup').forEach((a) => a.addEventListener('click', (e) => {
  const el = document.querySelector(a.getAttribute('href'));
  if (!el) return;
  e.preventDefault();
  history.replaceState(null, '', a.getAttribute('href'));
  const off = () => (document.querySelector('.top')?.offsetHeight || 64) + 8;
  const go = (smooth) => window.scrollTo({ top: el.getBoundingClientRect().top + scrollY - off(), behavior: smooth ? 'smooth' : 'auto' });
  go(true);
  for (const t of [700, 1300, 2000]) setTimeout(() => { if (Math.abs(el.getBoundingClientRect().top - off()) > 24) go(true); }, t);
}));

// ---- the time you get back: shortcuts a day → hours a year (1.6 s each, 5 days a week)
(function timeBack() {
  const range = document.getElementById('tc-range');
  if (!range) return;
  const SECS = 1.6, DAYS = 52 * 5;
  const $id = (id) => document.getElementById(id);
  const span = (secs) => secs < 3600 ? `${Math.round(secs / 60)} min` : `${(secs / 3600).toFixed(secs < 36000 ? 1 : 0).replace(/\.0$/, '')} hour${secs >= 5400 ? 's' : ''}`;
  let shown = 0, raf = 0;
  function paint(animate) {
    const n = Number(range.value), day = n * SECS, year = day * DAYS / 3600, days = year / 8;
    $id('tc-n').textContent = n.toLocaleString('en');
    $id('tc-day').textContent = span(day);
    $id('tc-week').textContent = span(day * 5);
    $id('tc-month').textContent = span(day * DAYS / 12);
    $id('tc-days').textContent = days >= 1.05 ? `more than ${Math.floor(days)} working day${Math.floor(days) === 1 ? '' : 's'}` : 'a whole working day';
    const to = Math.round(year);
    cancelAnimationFrame(raf);
    if (!animate) { shown = to; $id('tc-hours').textContent = String(to); return; }
    const from = shown, t0 = performance.now();
    const step = (t) => {
      const k = Math.min(1, (t - t0) / 700), e = 1 - Math.pow(1 - k, 3);
      shown = Math.round(from + (to - from) * e);
      $id('tc-hours').textContent = String(shown);
      if (k < 1) raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
  }
  // On a Mac, the Mac one first.
  if (/Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent)) {
    const go = document.querySelector('.tc-go'), w = go.querySelector('[data-dl="win"]'), m = go.querySelector('[data-dl="mac"]');
    w.classList.remove('primary'); m.classList.add('primary');
    w.textContent = 'Download for Windows'; m.textContent = 'Start saving: download for Mac';
    go.insertBefore(m, w);
  }
  range.addEventListener('input', () => paint(false));
  paint(false);
  // Counts up from zero the first time it comes into view.
  const box = document.querySelector('.tcalc');
  const io = new IntersectionObserver((es) => { if (es.some((e) => e.isIntersecting)) { io.disconnect(); shown = 0; paint(true); } }, { threshold: 0.4 });
  io.observe(box);
})();

// ---- Cat Spot: the key for this visitor's computer stands out, and the film plays while it's in view
(() => {
  const ua = navigator.userAgent || '';
  const os = /Mac|iPhone|iPad/.test(navigator.platform || ua) ? 'mac' : /Linux/.test(ua) && !/Android/.test(ua) ? 'linux' : 'win';
  for (const k of document.querySelectorAll('.spot-key')) k.classList.toggle('mine', k.dataset.os === os);
  const v = document.getElementById('spot-video');
  if (!v) return;
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) { v.controls = true; return; }
  new IntersectionObserver((es) => { for (const e of es) { if (e.isIntersecting) v.play().catch(() => {}); else v.pause(); } }, { threshold: 0.35 }).observe(v);
})();
