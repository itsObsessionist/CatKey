// Liquid glass for a pop-up window (Cat Start, the switcher, the Alt+Tab row): when the look
// is "Liquid glass", Windows (or macOS) blurs what's behind the window, the window is cut to
// the panel's rounded outline so the blur has the panel's shape, and the page paints only a
// light tint, a sheen and the lit edges (html.glass-live). Otherwise, nothing changes.

const T = window.__TAURI__;
const invoke = (c, a) => (T ? T.core.invoke(c, a) : Promise.resolve(window.__glassMock?.(c, a) ?? false));
let SEQ = Date.now() * 1000 + 500;

export function glassWindow(selector, radius) {
  let on = false;
  const panel = () => document.querySelector(selector);
  const fit = () => {
    if (!on || !T) return;
    const r = panel()?.getBoundingClientRect();
    if (!r || r.width < 2) return;
    invoke('shape_window', { shapes: [{ x: r.left, y: r.top, w: r.width, h: r.height, r: radius }], seq: (SEQ += 1) }).catch(() => {});
  };
  const set = (want) => {
    if (want === on) { fit(); return; }
    on = want;
    invoke('glass_here', { on: want, radius }).then((ok) => {
      document.documentElement.classList.toggle('glass-live', want && !!ok);
      document.documentElement.classList.toggle('glass-solid', want && !ok);
    }).catch(() => {});
    if (want) requestAnimationFrame(fit);
    else if (T) invoke('shape_window', { shapes: [{ x: 0, y: 0, w: innerWidth, h: innerHeight, r: 0 }], seq: (SEQ += 1) }).catch(() => {});
  };
  // The look as the app last shared it.
  const read = () => {
    try { return (JSON.parse(localStorage.getItem('catkey.ui.now') || 'null') || {}).surface === 'glass'; } catch { return false; }
  };
  set(read());
  window.addEventListener('storage', (e) => { if (!e.key || e.key === 'catkey.ui.now') set(read()); });
  T?.event.listen('ck://look', () => set(read()));
  window.addEventListener('resize', fit);
  return { fit, get on() { return on; } };
}

// Liquid glass for the windows that cut themselves to their outline (the island, the Cat
// Taskbar and Dock): no blur from Windows here (it would fill their whole window box, not
// their outline). html.glassy turns on the glass the page paints: clear, lit rims and a
// sheen over a smoky tint; the taskbar adds real refraction drawn by the wallpaper.
export function glassLook(changed = () => {}) {
  let on = null;
  const read = () => {
    try { return (JSON.parse(localStorage.getItem('catkey.ui.now') || 'null') || {}).surface === 'glass'; } catch { return false; }
  };
  const set = (want) => {
    if (want === on) return;
    on = want;
    const root = document.documentElement;
    root.classList.toggle('glassy', want);
    // Live glass (Windows): the window stays out of capture so it can read the screen
    // behind it. Elsewhere, or if Windows says no, smoky glass.
    invoke('glass_hide_from_capture', { on: want }).then((ok) => {
      if (on !== want) return;
      root.classList.toggle('glass-live', want && !!ok);
      changed(want && !!ok);
    }).catch(() => { root.classList.remove('glass-live'); changed(false); });
  };
  set(read());
  window.addEventListener('storage', (e) => { if (!e.key || e.key === 'catkey.ui.now') set(read()); });
  T?.event.listen('ck://look', () => set(read()));
  return { get on() { return !!on; } };
}

// ------------------------------------------------------------------ live glass
// The island's and the taskbar's glass: the bit of screen just behind them (their window is
// kept out of capture, so it never sees itself), blurred, its colour lifted, a little darker
// so what's on it reads, and bent at the rim the way thick glass bends what's behind it.
// canvas: the element to paint; box(): where it sits, in the page's pixels, or null to rest.
let LENS = 0;
export function liveGlass(canvas, box, { blur = 3, fps = 30 } = {}) {
  const id = `lens${(LENS += 1)}`;
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('width', '0'); svg.setAttribute('height', '0');
  svg.style.position = 'absolute';
  svg.innerHTML = `<filter id="${id}" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB">
    <feFlood flood-color="rgb(128,128,128)" result="flat"/>
    <feImage preserveAspectRatio="none" result="rim"/>
    <feComposite in="rim" in2="flat" operator="over" result="map"/>
    <feDisplacementMap in="SourceGraphic" in2="map" scale="54" xChannelSelector="R" yChannelSelector="G"/>
  </filter>`;
  document.body.append(svg);
  const img = svg.querySelector('feImage');
  const ctx = canvas.getContext('2d', { alpha: false });
  const st = { on: false, busy: false, last: 0, mapKey: '', mapAt: 0, seen: false };
  // Clear glass: the picture behind stays readable (a light blur only), its colours lifted a
  // little, and the rim bends it hard, which is what makes it read as thick glass.
  canvas.style.filter = `url(#${id}) blur(${blur}px) saturate(1.35) brightness(.9)`;
  const step = async () => {
    if (!st.on) return;
    requestAnimationFrame(step);
    const now = performance.now();
    if (st.busy || now - st.last < 1000 / fps || document.hidden) return;
    const b = box();
    if (!b || b.w < 4 || b.h < 4) return;
    st.busy = true; st.last = now;
    try {
      const buf = await invoke('glass_grab', { x: b.x, y: b.y, w: b.w, h: b.h });
      const v = new DataView(buf);
      const w = v.getUint32(0, true), h = v.getUint32(4, true);
      if (w > 1 && h > 1 && buf.byteLength >= 8 + w * h * 4) {
        if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
        ctx.putImageData(new ImageData(new Uint8ClampedArray(buf, 8, w * h * 4), w, h), 0, 0);
        if (!st.seen) { st.seen = true; canvas.classList.add('lg-on'); }
        rim(b.w, b.h, b.r ?? 16, b.flat || null, b.pad || 0);
      }
    } catch { /* next frame */ } finally { st.busy = false; }
  };
  // The rim's bend, as a picture the filter reads (made again only once the size settles).
  const rim = (w, h, r, flat, pad) => {
    const key = `${Math.round(w)}x${Math.round(h)}r${Math.round(r)}${flat}${pad}`;
    if (key === st.mapKey) return;
    const now = performance.now();
    if (now - st.mapAt < 140) return;
    st.mapAt = now; st.mapKey = key;
    img.setAttribute('href', lensMap(w, h, r, flat, pad));
  };
  return {
    set(on) {
      if (on === st.on) return;
      st.on = on;
      if (!on) { canvas.classList.remove('lg-on'); st.seen = false; return; }
      requestAnimationFrame(step);
    },
    get on() { return st.on && st.seen; },
  };
}

// The bend at the rim: red and green say how far each pixel looks inward (flat in the
// middle, steepest at the edge). Small on purpose: the filter stretches it to fit.
function lensMap(w, h, r, flat, pad) {
  const k = Math.min(1, 220 / Math.max(w, h));
  const W = Math.max(8, Math.round(w * k)), H = Math.max(8, Math.round(h * k));
  const P = pad * k, R = Math.max(1, r * k), B = Math.max(3, 22 * k);
  const cv = document.createElement('canvas');
  cv.width = W; cv.height = H;
  const g = cv.getContext('2d');
  const im = g.createImageData(W, H);
  const x0 = P, y0 = P, x1 = W - P, y1 = H - P;
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      const px = x + 0.5, py = y + 0.5;
      const dl = flat === 'left' ? 1e9 : px - x0, dr = flat === 'right' ? 1e9 : x1 - px;
      const dt = flat === 'top' ? 1e9 : py - y0, db = flat === 'bottom' ? 1e9 : y1 - py;
      let d = Math.min(dl, dr, dt, db), nx = 0, ny = 0;
      const cx = px < x0 + R && dl < 1e8 ? x0 + R : px > x1 - R && dr < 1e8 ? x1 - R : null;
      const cy = py < y0 + R && dt < 1e8 ? y0 + R : py > y1 - R && db < 1e8 ? y1 - R : null;
      if (cx != null && cy != null) {
        const vx = px - cx, vy = py - cy, len = Math.hypot(vx, vy) || 1;
        d = R - len; nx = -vx / len; ny = -vy / len;
      } else if (d === dl) nx = 1; else if (d === dr) nx = -1; else if (d === dt) ny = 1; else ny = -1;
      const s = d < 0 || d >= B ? 0 : Math.pow(1 - d / B, 1.6);
      const i = (y * W + x) * 4;
      im.data[i] = 128 + nx * s * 127; im.data[i + 1] = 128 + ny * s * 127; im.data[i + 2] = 128; im.data[i + 3] = 255;
    }
  }
  g.putImageData(im, 0, 0);
  return cv.toDataURL();
}
