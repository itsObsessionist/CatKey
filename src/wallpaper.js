// The live wallpaper: one of our paintings (or the one of your cat, when it follows your
// cat), or a video or picture of yours. A picture comes to life (scenes/life.js): a slow drift, its lights breathing, rain
// over it and a little grain. Rust puts this window behind the desktop icons and says when
// to pause.

const T = window.__TAURI__;
const invoke = (cmd, args) => (T ? T.core.invoke(cmd, args) : Promise.resolve(window.__wallMock?.(cmd, args) ?? null));
const listen = (ev, fn) => (T ? T.event.listen(ev, fn) : null);
// Our paintings (assets/art). Every cat has its own; a cat someone built gets the crew.
export const ART = ['moon', 'crew', 'squad', 'memes', 'sonbol', 'khalid', 'khidir', 'yaqub', 'ismail', 'usman', 'jasmine', 'mochi', 'teary', 'wawa',
  'stare', 'yell', 'judge', 'math', 'kufi', 'frost', 'pout', 'gasp', 'salad', 'neon', 'happy', 'tora', 'beanie', 'burrito', 'cashmere', 'boss', 'nerd', 'patch', 'wrench', 'kuro', 'bricky', 'grin', 'paladin', 'ace', 'tutu', 'sora', 'puddle', 'duke', 'hood', 'getin', 'typer', 'polite'];
const CAT_ART = ART.slice(4);
const catArt = (id) => (CAT_ART.includes(id) ? id : 'crew');

const S = { settings: null, live: null, video: null, paused: false, key: '' };

function look() {
  try { return JSON.parse(localStorage.getItem('catkey.ui.now') || 'null') || {}; } catch { return {}; }
}

function clear() {
  S.live?.stop();
  S.live = null;
  S.video = null;
  document.body.textContent = '';
}

async function show() {
  const s = S.settings;
  if (!s) return;
  const u = look();
  // The old 3D scenes are gone: one that was picked becomes the painting that follows your cat.
  let [kind, name] = String(s.source || 'art:cat').split(/:(.*)/s);
  if (!name || (kind !== 'file' && kind !== 'art')) { kind = 'art'; name = 'cat'; }
  const follows = kind === 'art' && name === 'cat';
  const key = `${kind}:${name}|${s.quality}|${s.rain}|${s.life}|${s.grain}|${follows ? catArt(u.id) : ''}`;
  if (key === S.key) return;
  S.key = key;
  clear();
  {
    const url = kind === 'art'
      ? `assets/art/${name === 'cat' ? catArt(u.id) : ART.includes(name) ? name : 'crew'}.webp`
      : `${/Windows/i.test(navigator.userAgent) ? 'http://ckwall.localhost/' : 'ckwall://localhost/'}${encodeURIComponent(name)}`;
    if (kind === 'file' && /\.(mp4|webm|mov)$/i.test(name)) {
      const v = document.createElement('video');
      Object.assign(v, { src: url, muted: true, loop: true, autoplay: true, playsInline: true });
      v.className = 'fade';
      document.body.append(v);
      S.video = v;
      if (S.paused) v.pause();
    } else if (s.life !== false) {
      // The painting itself first, still; the living one goes over it once it has drawn a
      // frame (if the graphics can't, or the window isn't drawn yet, the still one stays).
      still(url);
      const canvas = document.createElement('canvas');
      canvas.className = 'wait';
      document.body.append(canvas);
      try {
        const { start } = await import('./scenes/life.js');
        const live = await start(canvas, { src: url, quality: s.quality, rain: s.rain !== false, grain: s.grain !== false });
        if (S.key !== key) { live.stop(); return; }
        S.live = live;
        requestAnimationFrame(() => requestAnimationFrame(() => { canvas.className = 'fade'; }));
        if (S.paused) S.live.pause();
        invoke('page_log', { msg: `picture on: ${kind}:${name}` }).catch(() => {});
      } catch (e) {
        console.error('living picture', e);
        invoke('page_log', { msg: `picture failed: ${kind}:${name}: ${e}` }).catch(() => {});
        canvas.remove();
      }
    } else {
      still(url);
    }
  }
}

function still(url) {
  const img = document.createElement('img');
  img.src = url;
  img.className = 'fade';
  document.body.append(img);
}

function pause(p) {
  S.paused = !!p;
  if (S.live) (p ? S.live.pause() : S.live.resume());
  if (S.video) (p ? S.video.pause() : S.video.play().catch(() => {}));
}

async function boot() {
  S.settings = await invoke('wallpaper_info').catch(() => null);
  S.paused = !!(await invoke('wallpaper_paused').catch(() => false));
  await show();
  listen('ck://wallpaper', (e) => { S.settings = e.payload; show(); });
  listen('ck://wallpaper-pause', (e) => pause(e.payload));
  window.addEventListener('storage', (e) => { if (!e.key || e.key === 'catkey.ui.now') show(); });
  listen('ck://look', () => show());
}
boot();
// ------------------------------------------------------------------ the glass under the taskbar
// With Liquid glass on, the Cat Taskbar sends its outline here, and this page bends its own
// picture inside that outline like a lens: the middle stays clear, the edges pull the picture
// inward as thick curved glass does, a touch of blur and colour, a little darker so the
// icons read. The taskbar paints only its rims and sheen on top.
const UG = { el: null, img: null, mapKey: '', on: false };
const SVGNS = 'http://www.w3.org/2000/svg';
function ugBuild() {
  if (UG.el) return;
  const svg = document.createElementNS(SVGNS, 'svg');
  svg.setAttribute('width', '0'); svg.setAttribute('height', '0');
  svg.style.position = 'fixed';
  svg.innerHTML = `<filter id="ug" x="0" y="0" width="4000" height="400" filterUnits="userSpaceOnUse" color-interpolation-filters="sRGB">
    <feFlood flood-color="rgb(128,128,128)" result="flat"/>
    <feImage id="ugmap" x="0" y="0" width="1" height="1" preserveAspectRatio="none" result="lensmap"/>
    <feComposite in="lensmap" in2="flat" operator="over" result="map"/>
    <feDisplacementMap in="SourceGraphic" in2="map" scale="48" xChannelSelector="R" yChannelSelector="G" result="bent"/>
    <feGaussianBlur in="bent" stdDeviation="1.6" result="soft"/>
    <feColorMatrix in="soft" type="saturate" values="1.45"/>
  </filter>`;
  const el = document.createElement('div');
  el.className = 'ug';
  Object.assign(el.style, { position: 'fixed', zIndex: '50', pointerEvents: 'none', left: '0', top: '0', width: '0', height: '0',
    backdropFilter: 'url(#ug) brightness(.8)', webkitBackdropFilter: 'url(#ug) brightness(.8)', background: 'rgba(8,8,14,.1)' });
  document.documentElement.append(svg, el);
  UG.el = el; UG.svg = svg; UG.img = svg.querySelector('#ugmap');
}
// The lens's height map as a picture: red and green say how far, and which way, each pixel
// looks inward; flat in the middle, steepest at the rim. The side against the screen's edge
// has no rim (the glass runs on into the edge).
function ugMap(w, h, r, flat) {
  const W = Math.max(2, Math.round(w)), H = Math.max(2, Math.round(h));
  const cv = document.createElement('canvas');
  cv.width = W; cv.height = H;
  const g = cv.getContext('2d');
  const im = g.createImageData(W, H);
  const B = Math.min(18, H / 2.2);
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      // distance in from each side (none from the flat side)
      const dl = flat === 'left' ? 1e9 : x + 0.5, dr = flat === 'right' ? 1e9 : W - x - 0.5;
      const dt = y + 0.5, db = flat === 'bottom' ? 1e9 : H - y - 0.5;
      let nx = 0, ny = 0, d = Math.min(dl, dr, dt, db);
      // round corners: distance from the corner's circle
      const cx = x < r ? r : x > W - r ? W - r : null, cy = y < r ? r : y > H - r ? H - r : null;
      const cornerOk = cx != null && cy != null && !(flat === 'bottom' && cy > H / 2) && !(flat === 'left' && cx < W / 2) && !(flat === 'right' && cx > W / 2);
      if (cornerOk) {
        const vx = x + 0.5 - cx, vy = y + 0.5 - cy, len = Math.hypot(vx, vy) || 1;
        d = r - len; nx = -vx / len; ny = -vy / len;
      } else if (d === dl) nx = 1; else if (d === dr) nx = -1; else if (d === dt) ny = 1; else ny = -1;
      const k = d >= B || d < 0 ? 0 : Math.pow(1 - d / B, 2.2);
      const i = (y * W + x) * 4;
      im.data[i] = 128 + nx * k * 127;
      im.data[i + 1] = 128 + ny * k * 127;
      im.data[i + 2] = 128;
      im.data[i + 3] = 255;
    }
  }
  g.putImageData(im, 0, 0);
  return cv.toDataURL();
}
function under(p) {
  UG.on = !!p?.on;
  if (!UG.on) { if (UG.el) UG.el.style.display = 'none'; return; }
  ugBuild();
  const el = UG.el;
  el.style.display = 'block';
  el.style.left = `${p.x - window.screenX}px`;
  el.style.top = `${p.y - window.screenY}px`;
  el.style.width = `${p.w}px`;
  el.style.height = `${p.h}px`;
  el.style.clipPath = `path('${p.path}')`;
  const L = p.lens || { x: 0, y: 0, w: p.w, h: p.h, r: 12, flat: null };
  const key = `${Math.round(L.w)}x${Math.round(L.h)}r${Math.round(L.r)}${L.flat}`;
  if (key !== UG.mapKey) { UG.mapKey = key; UG.img.setAttribute('href', ugMap(L.w, L.h, L.r, L.flat)); }
  for (const [k, v] of [['x', L.x], ['y', L.y], ['width', L.w], ['height', L.h]]) UG.img.setAttribute(k, String(v));
  const fl = UG.svg.querySelector('#ug');
  fl.setAttribute('width', String(Math.ceil(p.w)));
  fl.setAttribute('height', String(Math.ceil(p.h)));
}
const tellReady = () => { if (T) T.event.emit('ck://under-ready', S.settings?.on !== false).catch(() => {}); };
listen('ck://under', (e) => under(e.payload));
listen('ck://under-ask', tellReady);
listen('ck://wallpaper', () => setTimeout(tellReady, 50));
setTimeout(tellReady, 1500);

window.__wall = { S, show, pause, under };
