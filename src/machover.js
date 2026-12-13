// On a Mac, a window only hears the pointer moving over it while it's the window you type
// in. The island, the Cat Dock and the widgets never take the keyboard, so Cat Key watches
// the pointer itself and says where it is over them ("ck://hover": [x, y], or null when it
// leaves). This turns that into the usual pointer events (move, enter, leave, over, out), and
// gives :hover looks a .hov class to follow. While the page hears the pointer by itself
// (Cat Key is in front), these stay quiet.

const T = window.__TAURI__;
const ON = !!T && /Macintosh|Mac OS X/i.test(navigator.userAgent);

/** Every `:hover` rule also applies to `.hov`. */
function copyHoverRules(list, host) {
  for (let i = list.length - 1; i >= 0; i--) {
    const r = list[i];
    if (r.cssRules && r.type !== 1) { copyHoverRules(r.cssRules, r); continue; }
    if (r.type !== 1 || !r.selectorText || !r.selectorText.includes(':hover')) continue;
    try { host.insertRule(`${r.selectorText.replace(/:hover/g, '.hov')} { ${r.style.cssText} }`, i + 1); } catch { /* a rule it can't copy: fine */ }
  }
}

export function macHover() {
  if (!ON || window.__macHover) return;
  window.__macHover = true;
  const sheets = () => { for (const sh of document.styleSheets) { try { if (!sh.__hov) { sh.__hov = true; copyHoverRules(sh.cssRules, sh); } } catch { /* not ours */ } } };
  if (document.readyState === 'complete') sheets(); else addEventListener('load', sheets);

  // The page hears the pointer by itself only while real moves keep coming, several a
  // moment apart. A stray real event (the pointer coming in over a window that isn't in front
  // gets one or two) used to hush Cat Key's feed for a while: the Dock's wave stood still and
  // caught up in jumps.
  const realAt = [];
  addEventListener('pointermove', (e) => { if (!e.__ck) { realAt.push(performance.now()); if (realAt.length > 4) realAt.shift(); } }, true);
  addEventListener('pointerdown', (e) => { if (!e.__ck) { realAt.push(performance.now(), performance.now()); while (realAt.length > 4) realAt.shift(); } }, true);
  const hearsItself = () => {
    const now = performance.now();
    return realAt.length >= 3 && now - realAt[realAt.length - 1] < 120 && now - realAt[realAt.length - 3] < 250;
  };

  let chain = [];
  let at = null;
  const fire = (el, type, bubbles, x, y) => {
    const init = { bubbles, cancelable: bubbles, composed: true, clientX: x, clientY: y, pointerId: 1, pointerType: 'mouse', isPrimary: true, view: window };
    const ev = /^pointer/.test(type) ? new PointerEvent(type, init) : new MouseEvent(type, init);
    Object.defineProperty(ev, '__ck', { value: true });
    el.dispatchEvent(ev);
  };
  const leaveAll = (x, y) => {
    if (chain[0]) { fire(chain[0], 'pointerout', true, x, y); fire(chain[0], 'mouseout', true, x, y); }
    for (const el of chain) { el.classList?.remove('hov'); fire(el, 'pointerleave', false, x, y); fire(el, 'mouseleave', false, x, y); }
    chain = [];
  };
  T.event.listen('ck://hover', (e) => {
    const p = e.payload;
    // The page hears the pointer itself right now: leave it to that.
    if (hearsItself()) { if (!p) chain = []; return; }
    if (!p) { if (at) leaveAll(at[0], at[1]); at = null; return; }
    const [x, y] = p;
    at = p;
    const top = document.elementFromPoint(x, y);
    const next = [];
    for (let el = top; el; el = el.parentElement) next.push(el);
    if (next[0] !== chain[0]) {
      if (chain[0]) { fire(chain[0], 'pointerout', true, x, y); fire(chain[0], 'mouseout', true, x, y); }
      for (const el of chain) if (!next.includes(el)) { el.classList?.remove('hov'); fire(el, 'pointerleave', false, x, y); fire(el, 'mouseleave', false, x, y); }
      if (next[0]) { fire(next[0], 'pointerover', true, x, y); fire(next[0], 'mouseover', true, x, y); }
      for (const el of [...next].reverse()) if (!chain.includes(el)) { el.classList?.add('hov'); fire(el, 'pointerenter', false, x, y); fire(el, 'mouseenter', false, x, y); }
      chain = next;
    }
    if (next[0]) { fire(next[0], 'pointermove', true, x, y); fire(next[0], 'mousemove', true, x, y); }
  });
}
