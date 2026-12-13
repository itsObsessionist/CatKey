// Pick an area of the screen for a screenshot or a recording: drag around it, let go to take
// it, Esc (or a right-click) to call it off. Cat Key asks for this window and waits for the answer.

const T = window.__TAURI__;
const invoke = (cmd, args) => (T ? T.core.invoke(cmd, args) : Promise.resolve(console.log(cmd, args)));
const $ = (s) => document.querySelector(s);
const box = $('#box'), size = $('#size');
let from = null, done = false, pending = null;

try {
  const ui = JSON.parse(localStorage.getItem('catkey.ui.now') || 'null');
  if (ui?.vars?.['--ac']) document.documentElement.style.setProperty('--ac', ui.vars['--ac']);
} catch { /* the usual pink */ }

function reset() {
  from = null; done = false; pending = null;
  box.hidden = true;
  document.body.classList.remove('drag');
}
function answer(rect) {
  if (done) return;
  done = true;
  // Clear the picture first and let it be drawn, then answer: Windows shows a window's last
  // drawn picture when it comes back, so the next pick must never open on this one's box.
  pending = null;
  from = null;
  box.hidden = true;
  document.body.classList.remove('drag');
  // (A Mac can hold back a window's frames: the answer never waits more than a moment.)
  let sent = false;
  const send = () => { if (!sent) { sent = true; invoke('area_done', { rect }).catch(() => {}); } };
  requestAnimationFrame(() => requestAnimationFrame(send));
  setTimeout(send, 90);
}
function rectTo(e) {
  const x = Math.min(from.x, e.clientX), y = Math.min(from.y, e.clientY);
  return { x, y, w: Math.abs(e.clientX - from.x), h: Math.abs(e.clientY - from.y) };
}
const shades = ['#s-t', '#s-b', '#s-l', '#s-r'].map((s) => $(s));
const place = (el, x, y, w, h) => { el.style.left = `${x}px`; el.style.top = `${y}px`; el.style.width = `${Math.max(0, w)}px`; el.style.height = `${Math.max(0, h)}px`; };
function paint(r) {
  // One paint per frame, however fast the pointer reports.
  if (!pending) requestAnimationFrame(() => { const q = pending; pending = null; if (q) draw(q); });
  pending = r;
}
function draw(r) {
  const W = innerWidth, H = innerHeight;
  place(shades[0], 0, 0, W, r.y);
  place(shades[1], 0, r.y + r.h, W, H - r.y - r.h);
  place(shades[2], 0, r.y, r.x, r.h);
  place(shades[3], r.x + r.w, r.y, W - r.x - r.w, r.h);
  Object.assign(box.style, { left: `${r.x}px`, top: `${r.y}px`, width: `${r.w}px`, height: `${r.h}px` });
  box.classList.toggle('low', r.y < 40);
  const k = window.devicePixelRatio || 1;
  size.textContent = `${Math.round(r.w * k)} × ${Math.round(r.h * k)}`;
}

addEventListener('pointerdown', (e) => {
  if (e.button === 2) { answer(null); return; }
  if (e.button !== 0) return;
  from = { x: e.clientX, y: e.clientY };
  document.body.setPointerCapture?.(e.pointerId);
  document.body.classList.add('drag');
  box.hidden = false;
  paint({ x: from.x, y: from.y, w: 0, h: 0 });
});
addEventListener('pointermove', (e) => {
  if (!from) return;
  // The button came up somewhere the page didn't hear it (a Mac can send the release to the
  // app that was in front): that's where the drag ended. Without this the box kept following
  // the pointer, and the next click took a strange area.
  if (e.buttons === 0 && e.pointerType === 'mouse') { const r = rectTo(e); if (r.w < 6 || r.h < 6) reset(); else answer(r); return; }
  paint(rectTo(e));
});
// The window lost the keyboard part way through a drag: take what was dragged, or start over.
addEventListener('blur', () => { if (from && box.style.width && parseFloat(box.style.width) >= 6 && parseFloat(box.style.height) >= 6) answer({ x: parseFloat(box.style.left), y: parseFloat(box.style.top), w: parseFloat(box.style.width), h: parseFloat(box.style.height) }); else if (from) reset(); });
addEventListener('pointerup', (e) => {
  if (!from) return;
  const r = rectTo(e);
  // A click without a drag: try again.
  if (r.w < 6 || r.h < 6) { reset(); return; }
  answer(r);
});
addEventListener('contextmenu', (e) => e.preventDefault());
addEventListener('keydown', (e) => { if (e.key === 'Escape') { e.preventDefault(); answer(null); } });
// Each time Cat Key shows it again: a fresh start.
T?.event.listen('ck://area', () => {
  reset();
  // Nothing of the last pick may show: the shades go back to nothing too.
  for (const sh of shades) place(sh, 0, 0, 0, 0);
  Object.assign(box.style, { left: '0px', top: '0px', width: '0px', height: '0px' });
  window.focus();
});
