// Liquid glass for a pop-up window (Cat Start, the switcher, the Alt+Tab row): when the look
// is "Liquid glass", Windows (or macOS) blurs what's behind the window, the window is cut to
// the panel's rounded outline so the blur has the panel's shape, and the page paints only a
// light tint, a sheen and the lit edges (html.glass-live). Otherwise, nothing changes.

const T = window.__TAURI__;
const invoke = (c, a) => (T ? T.core.invoke(c, a) : Promise.resolve(false));
let SEQ = Date.now() * 1000 + 500;
const MAC = /Macintosh|Mac OS X/i.test(navigator.userAgent);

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

// Liquid glass for a window that shapes itself (the island, the Cat Taskbar and Dock, the
// widgets): the blur goes behind it and follows its outline; the page only tints and lights.
// html.glass-live: the blur is there; html.glass-solid: transparency effects are off, so the
// page paints a nearly solid tint instead.
export function glassBehind(radius = 12) {
  let on = null;
  const read = () => {
    try { return (JSON.parse(localStorage.getItem('catkey.ui.now') || 'null') || {}).surface === 'glass'; } catch { return false; }
  };
  const set = (want) => {
    if (want === on) return;
    on = want;
    document.documentElement.classList.toggle('glassy', want);
    if (!want) { document.documentElement.classList.remove('glass-live', 'glass-solid'); if (!MAC) invoke('glass_here', { on: false, radius, still: true }).catch(() => {}); return; }
    // A Mac's glass covers the whole window, not its outline: these windows are bigger than
    // what they show, so there the page paints the see-through tint itself.
    if (MAC) { document.documentElement.classList.add('glass-solid'); return; }
    invoke('glass_here', { on: true, radius, still: true }).then((ok) => {
      if (!on) return;
      document.documentElement.classList.toggle('glass-live', !!ok);
      document.documentElement.classList.toggle('glass-solid', !ok);
    }).catch(() => {});
  };
  set(read());
  window.addEventListener('storage', (e) => { if (!e.key || e.key === 'catkey.ui.now') set(read()); });
  T?.event.listen('ck://look', () => set(read()));
  return { get on() { return !!on; } };
}
