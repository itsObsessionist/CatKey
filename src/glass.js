// Liquid glass for a pop-up window (Cat Start, the switcher, the Alt+Tab row): when the look
// is "Liquid glass", Windows (or macOS) blurs what's behind the window, the window is cut to
// the panel's rounded outline so the blur has the panel's shape, and the page paints only a
// light tint, a sheen and the lit edges (html.glass-live). Otherwise, nothing changes.

const T = window.__TAURI__;
const invoke = (c, a) => (T ? T.core.invoke(c, a) : Promise.resolve(false));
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
    document.documentElement.classList.toggle('glassy', want);
    document.documentElement.classList.remove('glass-live', 'glass-solid');
    setTimeout(changed, 0);
  };
  set(read());
  window.addEventListener('storage', (e) => { if (!e.key || e.key === 'catkey.ui.now') set(read()); });
  T?.event.listen('ck://look', () => set(read()));
  return { get on() { return !!on; } };
}
