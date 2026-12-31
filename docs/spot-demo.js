// Cat Spot to try, on the website. The panel is Cat Key's own Cat Spot page (spot/), with a
// stand-in for the app behind it (spot/backend.js). It tells this page what Cat Key would do,
// and this pretend desktop does it: windows come forward, words get read off the "screen",
// the desktop clears, the island says what happened.
(() => {
  const sd = document.getElementById('sd');
  if (!sd) return;
  const $ = (id) => document.getElementById(id);
  const stage = $('sd-stage'), wrap = $('sd-wrap'), frame = $('sd-spot');
  const ua = navigator.userAgent || '';
  const os = /Mac|iPhone|iPad/.test(navigator.platform || ua) ? 'mac' : /Linux/.test(ua) && !/Android/.test(ua) ? 'linux' : 'win';
  sd.dataset.os = os;
  const KEYNAME = { win: 'the Windows key', mac: '⌘ Space', linux: 'the Super key' }[os];

  // The desktop is drawn at 1100×688 and scaled to fit.
  const fit = () => {
    const k = wrap.clientWidth / 1100;
    stage.style.transform = `scale(${k})`;
    wrap.style.height = `${Math.round(688 * k)}px`;
  };
  fit();
  addEventListener('resize', fit);

  // The words in Notes, one by one, so a drag knows which it covered.
  const words = $('sd-words');
  words.innerHTML = words.textContent.split(/(\s+)/).map((t) => (/\s/.test(t) ? t : `<w>${t}</w>`)).join('');

  // Windows: the one in front, and bringing one forward.
  let z = 10;
  const wins = [...stage.querySelectorAll('.sd-win')];
  const win = (id) => stage.querySelector(`.sd-win[data-id="${id}"]`);
  const NAMES = { browser: 'Browser', notes: 'Notes', music: 'Music', code: 'Code', chat: 'Chat', design: 'Design' };
  function toFront(id, pop = true) {
    const w = win(id);
    if (!w) return;
    for (const x of wins) { x.classList.remove('front', 'min'); }
    w.style.zIndex = String(++z);
    w.classList.add('front');
    if (pop) { w.classList.remove('pop'); void w.offsetWidth; w.classList.add('pop'); }
    frame.contentWindow?.postMessage({ catspotDo: 'front', id }, '*');
  }
  for (const w of wins) w.style.zIndex = String(++z);
  toFront('browser', false);
  for (const w of wins) w.addEventListener('pointerdown', () => { if (!spotOn) toFront(w.dataset.id, false); });

  // The island says what happened.
  let islT = 0;
  function say(text, ms = 2600, cls = '') {
    const isl = $('sd-island');
    $('sd-isl').textContent = text;
    isl.className = `sd-island ping ${cls}`;
    clearTimeout(islT);
    if (ms) islT = setTimeout(() => { isl.className = 'sd-island'; $('sd-isl').textContent = `${KEYNAME[0].toUpperCase()}${KEYNAME.slice(1)} opens Cat Spot`; }, ms);
  }
  say(`Press ${KEYNAME === '⌘ Space' ? '⌘ Space' : 'the key'} or / to open Cat Spot`, 0);
  let toastT = 0;
  function toast(html, ms = 4200) {
    const t = $('sd-toast');
    t.innerHTML = html;
    t.hidden = false;
    clearTimeout(toastT);
    toastT = setTimeout(() => { t.hidden = true; }, ms);
  }
  const done = (step) => sd.querySelector(`.sd-steps li[data-step="${step}"]`)?.classList.add('done');

  // Cat Spot itself.
  let spotOn = false, ready = false, wantOpen = false;
  function openSpot() {
    if (!ready) { wantOpen = true; frame.loading = 'eager'; return; }
    if (spotOn) { frame.contentWindow.postMessage({ catspotDo: 'close' }, '*'); hideSpot(); return; }
    spotOn = true;
    frame.classList.add('on');
    frame.contentWindow.postMessage({ catspotDo: 'open' }, '*');
    setTimeout(() => frame.focus(), 30);
    say('Cat Spot: press an app’s letter, or Space to search', 0);
    done('open');
  }
  function hideSpot() {
    spotOn = false;
    if ($('sd-isl').textContent.startsWith('Cat Spot:')) say(`${KEYNAME[0].toUpperCase()}${KEYNAME.slice(1)} opens Cat Spot`, 0);
    setTimeout(() => { if (!spotOn) frame.classList.remove('on'); }, 110);
  }
  $('sd-open').addEventListener('click', openSpot);
  // The panel says when it's ready; if it was ready before this page listened, the load says so.
  frame.addEventListener('load', () => { ready = true; if (wantOpen) { wantOpen = false; openSpot(); } });
  document.addEventListener('keydown', (e) => {
    const typing = /INPUT|TEXTAREA|SELECT/.test(document.activeElement?.tagName || '') || document.activeElement?.isContentEditable;
    if (e.key === '/' && !typing && !e.ctrlKey && !e.metaKey && !e.altKey) {
      const r = sd.getBoundingClientRect();
      if (r.bottom < 0 || r.top > innerHeight) return;
      e.preventDefault();
      openSpot();
    }
    if (e.key === 'Escape') { stopOverlays(); if (spotOn) { frame.contentWindow.postMessage({ catspotDo: 'close' }, '*'); hideSpot(); } }
  });
  // A click on the desktop outside the panel closes it, as in the app.
  stage.addEventListener('pointerdown', (e) => {
    if (spotOn && e.target !== frame) { frame.contentWindow.postMessage({ catspotDo: 'close' }, '*'); hideSpot(); }
  });

  // What Cat Spot asks Cat Key to do.
  addEventListener('message', (e) => {
    const m = e.data || {};
    if (!m.catspot || e.source !== frame.contentWindow) return;
    switch (m.type) {
      case 'ready':
        ready = true;
        if (wantOpen) { wantOpen = false; openSpot(); }
        break;
      case 'hide': hideSpot(); break;
      case 'switch':
        hideSpot();
        toFront(m.id);
        say(`${NAMES[m.id] || 'That window'}, in front`);
        done('key');
        break;
      case 'minimize': win(m.id)?.classList.add('min'); break;
      case 'close': win(m.id)?.classList.add('min'); say(`${NAMES[m.id] || 'The window'} closed`); break;
      case 'tool': hideSpot(); tool(m.what); break;
      case 'do': hideSpot(); act(m.what); break;
      case 'open': {
        hideSpot();
        const p = String(m.path || '');
        if (/^https?:/.test(p)) {
          toFront('browser');
          let q = '';
          try { q = new URL(p).searchParams.get('q') || p; } catch { q = p; }
          $('sd-url').textContent = p.replace(/^https?:\/\//, '').slice(0, 60);
          $('sd-page').innerHTML = `<b>Search</b><p>${q.replace(/[<>&]/g, '')}</p><span class="sd-bar1"></span><span class="sd-bar2"></span><span class="sd-bar3"></span>`;
          say('Searching the web');
        } else {
          const name = p.split(/[\\/]/).pop().replace(/\.(exe|lnk)$/i, '');
          say(`Opening ${name.charAt(0).toUpperCase() + name.slice(1)}`);
        }
        done('find');
        break;
      }
      case 'media': say(m.action === 'toggle' ? 'Music: play / pause' : m.action === 'next' ? 'Music: next song' : 'Music: back a song'); done('tools'); break;
      case 'timer': say(m.minutes ? `Focus timer: ${m.minutes} minutes` : 'Focus timer stopped'); done('tools'); break;
      case 'key': if (m.key) say(`${m.key} now opens ${m.app}`); break;
    }
  });

  function act(what) {
    if (what === 'desktop') {
      for (const w of wins) w.classList.add('min');
      say('The desktop. Press it again for your windows');
      setTimeout(() => { for (const w of wins) w.classList.remove('min'); }, 2600);
    } else if (what === 'files') say('Your files open (File Explorer, Finder or Files)');
    else if (what === 'finder') say('Cat Finder opens: Cat Key’s own file browser');
    done('tools');
  }

  // ---- the tools
  const dim = $('sd-dim'), sel = $('sd-sel'), tip = $('sd-tip'), draw = $('sd-draw'), doneBtn = $('sd-done');
  let picking = null;
  function tool(what) {
    if (what === 'ocr' || what === 'shot-area') {
      picking = what;
      tip.textContent = what === 'ocr' ? 'Drag around the words in Notes' : 'Drag around a part of the screen';
      sel.style.display = 'none';
      dim.hidden = false;
      if (what === 'ocr') toFront('notes', false);
      return;
    }
    if (what === 'shot') { flash(); say('Screenshot taken'); done('tools'); return; }
    if (what === 'record' || what === 'record-area') { say('Recording the screen…  (in the app: Record again to stop)', 4200, 'rec'); done('tools'); return; }
    if (what === 'draw') { startDraw(); done('tools'); return; }
    say('Done');
  }
  function flash() { const f = $('sd-flash'); f.classList.remove('go'); void f.offsetWidth; f.classList.add('go'); }
  const pt = (e) => { const r = stage.getBoundingClientRect(), k = r.width / 1100; return [(e.clientX - r.left) / k, (e.clientY - r.top) / k]; };
  let start = null;
  dim.addEventListener('pointerdown', (e) => { e.stopPropagation(); start = pt(e); dim.setPointerCapture(e.pointerId); sel.style.display = 'block'; place(start, start); });
  dim.addEventListener('pointermove', (e) => { if (start) { place(start, pt(e)); mark(); } });
  dim.addEventListener('pointerup', (e) => {
    if (!start) return;
    const end = pt(e);
    const box = rect(start, end);
    start = null;
    dim.hidden = true;
    sel.style.display = 'none';
    if (box.w < 6 || box.h < 6) { say('Drag a box around the words'); return; }
    if (picking === 'shot-area') { flash(); say('Area shot taken'); done('tools'); return; }
    const got = [...words.querySelectorAll('w.hit')].map((w) => w.textContent).join(' ');
    for (const w of words.querySelectorAll('w.hit')) w.classList.remove('hit');
    if (!got) { say('No words there: try the text in Notes'); return; }
    navigator.clipboard?.writeText(got).catch(() => {});
    say(`Copied ${got.split(' ').length} words`);
    toast(`<b>On your clipboard:</b> “${got.replace(/[<>&]/g, '')}”<br><small>Paste it anywhere. In the app, this works on any picture, video or app on your screen.</small>`, 6500);
    done('copy');
  });
  function rect(a, b) { return { x: Math.min(a[0], b[0]), y: Math.min(a[1], b[1]), w: Math.abs(a[0] - b[0]), h: Math.abs(a[1] - b[1]) }; }
  function place(a, b) { const r = rect(a, b); Object.assign(sel.style, { left: `${r.x}px`, top: `${r.y}px`, width: `${r.w}px`, height: `${r.h}px` }); }
  function mark() {
    if (picking !== 'ocr') return;
    const s = sel.getBoundingClientRect();
    for (const w of words.querySelectorAll('w')) {
      const r = w.getBoundingClientRect();
      w.classList.toggle('hit', r.left < s.right && r.right > s.left && r.top < s.bottom && r.bottom > s.top);
    }
  }
  // Draw on the screen.
  let ink = null;
  function startDraw() {
    draw.width = 1100; draw.height = 688;
    draw.hidden = false; doneBtn.hidden = false;
    ink = draw.getContext('2d');
    ink.lineCap = 'round'; ink.lineJoin = 'round'; ink.lineWidth = 6;
    ink.strokeStyle = getComputedStyle(document.getElementById('sd')).getPropertyValue('--ac').trim() || '#B79CFF';
    say('Draw on the screen. Done (or Esc) to stop', 0);
  }
  let pen = null;
  draw.addEventListener('pointerdown', (e) => { e.stopPropagation(); pen = pt(e); draw.setPointerCapture(e.pointerId); });
  draw.addEventListener('pointermove', (e) => { if (!pen || !ink) return; const p = pt(e); ink.beginPath(); ink.moveTo(...pen); ink.lineTo(...p); ink.stroke(); pen = p; });
  draw.addEventListener('pointerup', () => { pen = null; });
  doneBtn.addEventListener('click', (e) => { e.stopPropagation(); stopOverlays(); say('Drawing cleared'); });
  function stopOverlays() {
    dim.hidden = true; start = null; sel.style.display = 'none';
    if (!draw.hidden) { ink?.clearRect(0, 0, 1100, 688); draw.hidden = true; doneBtn.hidden = true; }
  }

  // Load the panel when the section comes near, so the page itself stays light.
  new IntersectionObserver((es, o) => { if (es.some((x) => x.isIntersecting)) { frame.loading = 'eager'; if (!frame.src.includes('spot/')) frame.src = 'spot/index.html'; o.disconnect(); } }, { rootMargin: '600px' }).observe(sd);
})();
