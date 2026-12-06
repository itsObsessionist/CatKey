// Drift: one bubble (or, with ?dots=1, the little dots on the window in front).
import { autoShape } from './shape.js';

const T = window.__TAURI__;
const invoke = (c, a) => (T ? T.core.invoke(c, a) : Promise.resolve(null));
const q = new URLSearchParams(location.search);
const root = document.getElementById('root');

// The cat's accent, as every Cat Key window wears it.
function dress() {
  try {
    const u = JSON.parse(localStorage.getItem('catkey.ui.now') || 'null') || {};
    const ac = u.vars?.['--ac'];
    if (ac) document.documentElement.style.setProperty('--ac', ac);
  } catch { /* the default pink */ }
}
dress();
T?.event.listen('ck://look', dress);
document.addEventListener('contextmenu', (e) => e.preventDefault());

if (q.get('dots')) {
  document.body.classList.add('dots');
  const b = document.createElement('button');
  b.className = 'dots-b';
  b.title = 'Drift: turn this window into a bubble';
  b.setAttribute('aria-label', 'Drift this window into a bubble');
  b.innerHTML = '<span class="bb" aria-hidden="true"></span><span class="bt">Drift</span>';
  b.onclick = () => invoke('drift_dots_click');
  root.append(b);
  autoShape([['.dots-b', 3]], { never_empty: true });
  // Faded until you point at the window's top bar (or at it).
  T?.event.listen('ck://drift-lit', (e) => b.classList.toggle('lit', !!e.payload));
} else {
  const id = Number(q.get('id'));
  const bub = document.createElement('div');
  bub.className = 'bub';
  bub.setAttribute('role', 'button');
  root.append(bub);
  // Clipped to the circle: clicks around it go to what's under it.
  const shape = autoShape([['.bub', 5, true]], { never_empty: true });
  const look = (s) => {
    if (!s) return;
    const d = s.size === 's' ? 58 : s.size === 'l' ? 92 : 74;
    document.documentElement.style.setProperty('--d', `${d}px`);
    document.documentElement.style.setProperty('--op', String(Math.max(0.3, Math.min(1, (s.opacity ?? 94) / 100))));
    shape.now(900);
  };
  invoke('drift_info', { id }).then((info) => {
    if (!info) return;
    look(info);
    bub.title = `${info.app}: click to bring it back, drag to move it, right-click for more`;
    bub.setAttribute('aria-label', info.app);
    if (info.icon) { const img = new Image(); img.src = info.icon; img.alt = ''; bub.append(img); }
    else { const l = document.createElement('span'); l.className = 'ltr'; l.textContent = (info.app || '?').slice(0, 1).toUpperCase(); bub.append(l); }
  });
  T?.event.listen('ck://drift-look', (e) => look(e.payload));
  T?.event.listen('ck://drift-burst', () => bub.classList.add('burst'));
  // Cat Key moves the bubble itself, following the pointer from the press on.
  bub.addEventListener('pointerdown', (e) => { if (e.button === 0) invoke('drift_grab', { id }); });
  bub.addEventListener('contextmenu', () => invoke('drift_menu', { id }));
}
