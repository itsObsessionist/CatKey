// Cat Spot on the website: this is Cat Key's own Cat Spot page (switch.html, switch.js and its
// styles, copied from the app), with a stand-in for the app behind it. Where the app would
// switch windows, read the screen or open an app, this tells the page around it (the pretend
// desktop on the website), which shows what Cat Key would do.
(() => {
  // Dressed the way the app paints it: the black surface with Kuro, the black cat (the app
  // writes this for its windows; these are lookVars('#B79CFF', 'black') from theme.js).
  try { localStorage.setItem('catkey.ui.now', '{"id":"kuro","look":{"skin":"kuro","gear":[]},"skin":"kuro","dark":true,"vars":{"--bg":"#000000","--s1":"#0B0B0C","--s2":"#151517","--s3":"#1E1E21","--line":"#232326","--tx":"#F5F5F6","--mu":"#9B9BA3","--cap":"#18181B","--capb":"#000000","--ac":"#B79CFF","--acs":"rgba(183,156,255,0.16)","--act":"#cdbaff","--aci":"#211c2e","--glow":"rgba(183,156,255,0.35)"},"surface":"black","name":"Kuro","calm":false,"motion":"smooth","sounds":false}'); } catch { /* the page's own colours */ }
  const platform = /Mac/.test(navigator.platform) ? 'mac' : /Linux/.test(navigator.platform) && !/Android/.test(navigator.userAgent) ? 'linux' : 'windows';
  const tell = (msg) => parent.postMessage({ catspot: true, ...msg }, '*');
  const tile = (letter, bg) => 'data:image/svg+xml,' + encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect x="3" y="3" width="58" height="58" rx="15" fill="${bg}"/><text x="32" y="43" font-family="Segoe UI,Helvetica,Arial,sans-serif" font-size="29" font-weight="700" text-anchor="middle" fill="#fff">${letter}</text></svg>`);
  // The pretend desktop's windows, as Cat Key lists them (newest first). Letters are the keys
  // someone gave their apps in Cat Spot; the rest get numbers.
  const WIN = [
    { id: 'browser', title: 'Cat Key · Less mouse. More meow.', app: 'Browser', exe: 'browser.exe', path: 'c:\\apps\\browser.exe', own: 'B', color: '#3B6FE0' },
    { id: 'notes', title: 'Notes · ideas.txt', app: 'Notes', exe: 'notes.exe', path: 'c:\\apps\\notes.exe', own: 'N', color: '#C98A12' },
    { id: 'music', title: 'Midnight Drive · Lo-fi Cat', app: 'Music', exe: 'music.exe', path: 'c:\\apps\\music.exe', own: 'M', color: '#1E9E5A' },
    { id: 'code', title: 'switch.js · Cat Key', app: 'Code', exe: 'code.exe', path: 'c:\\apps\\code.exe', own: '', color: '#2D7FD3' },
    { id: 'chat', title: '#general · Cat Key club', app: 'Chat', exe: 'chat.exe', path: 'c:\\apps\\chat.exe', own: 'C', color: '#6E59E6' },
    { id: 'design', title: 'Website · Design', app: 'Design', exe: 'design.exe', path: 'c:\\apps\\design.exe', own: '', color: '#D9468C' },
  ];
  const APPS = [
    ['Calculator', '#5B6B7F'], ['Paint', '#E0574F'], ['Photos', '#2F8FD8'], ['Settings', '#666E7A'], ['Terminal', '#2B2B2B'],
    ['Camera', '#3D3D46'], ['Calendar', '#2F7BE0'], ['Mail', '#2C6AD1'], ['Maps', '#2BA36B'], ['Weather', '#2C9AD8'],
  ].map(([name, color]) => ({ name, path: `c:\\apps\\${name.toLowerCase()}.exe`, color }));
  const FILES = [
    ['Invoice December.pdf', 'Downloads'], ['Cat Key launch film.mp4', 'Videos'], ['Shortcuts cheat sheet.png', 'Pictures'],
    ['Budget 2027.xlsx', 'Documents'], ['Meow notes.txt', 'Documents'], ['Wallpaper night.jpg', 'Pictures'],
  ];
  let front = 'browser';
  let playing = true;
  let timer = null;
  const keys = {};
  for (const w of WIN) if (w.own) keys[w.path] = { key: w.own, path: w.path, name: w.app };
  const icons = {};
  for (const w of WIN) icons[w.path] = tile(w.app[0], w.color);
  for (const a of APPS) icons[a.path.toLowerCase()] = tile(a.name[0], a.color);
  const items = () => WIN.map((w) => ({ id: w.id, title: w.title, app: w.app, exe: w.exe, path: w.path, front: w.id === front, min: false, canClose: true, pinned: false, closed: false, own: w.own, ownId: w.own ? w.path : '' }))
    .sort((a, b) => (b.front ? 1 : 0) - (a.front ? 1 : 0));
  const payload = () => ({ gen: Date.now(), how: 'center', at: 'center', items: items(), icons, platform });
  const listeners = {};
  window.__swListen = (ev, fn) => { (listeners[ev] = listeners[ev] || []).push(fn); return Promise.resolve(() => {}); };
  const emit = (ev, payloadValue) => (listeners[ev] || []).forEach((fn) => fn({ payload: payloadValue }));
  const music = () => ({ title: 'Midnight Drive', artist: 'Lo-fi Cat', album: 'Night Shift', app: 'music', playing, position: 72, duration: 214, at: Date.now(), art: '', canSeek: true });
  const files = (q) => FILES.filter(([n]) => n.toLowerCase().includes(String(q || '').toLowerCase()))
    .map(([name, dir], i) => ({ name, path: `C:\\Users\\you\\${dir}\\${name}`, ago: 3600 * (i + 2), dir: false }));
  window.__swMock = (cmd, a = {}) => {
    switch (cmd) {
      case 'switch_state': return Promise.resolve(null);
      case 'spot_settings': return Promise.resolve({ keys, hidden: [], pins: [] });
      case 'switch_ready': return Promise.resolve(null);
      case 'switch_hide': tell({ type: 'hide' }); return Promise.resolve(null);
      case 'switch_to': front = a.id; tell({ type: 'switch', id: a.id }); return Promise.resolve(true);
      case 'switch_minimize': tell({ type: 'minimize', id: a.id }); return Promise.resolve(true);
      case 'switch_close_window': tell({ type: 'close', id: a.id }); return Promise.resolve(true);
      case 'switch_do': tell({ type: 'do', what: a.what }); return Promise.resolve(null);
      case 'island_catgpt': tell({ type: 'tool', what: a.what }); return Promise.resolve(null);
      case 'switch_pin': case 'switch_open_pin': case 'catstart_open': tell({ type: 'open', path: a.path || a.url }); return Promise.resolve(null);
      case 'catstart_apps': return Promise.resolve(APPS.map(({ name, path }) => ({ name, path })));
      case 'catstart_system': return Promise.resolve([]);
      case 'catstart_files': return Promise.resolve(files(a.q));
      case 'finder_places': return Promise.resolve([
        { id: 'downloads', label: 'Downloads', path: 'C:\\Users\\you\\Downloads', free: 0, total: 0 },
        { id: 'documents', label: 'Documents', path: 'C:\\Users\\you\\Documents', free: 0, total: 0 },
        { id: 'pictures', label: 'Pictures', path: 'C:\\Users\\you\\Pictures', free: 0, total: 0 }]);
      case 'media_now': return Promise.resolve(music());
      case 'media_do': if (a.action === 'toggle') playing = !playing; tell({ type: 'media', action: a.action }); return Promise.resolve(null);
      case 'dock_info': return Promise.resolve({ timer });
      case 'timer_start': timer = { state: 'running', totalMs: a.minutes * 60000, leftMs: a.minutes * 60000, label: '' }; tell({ type: 'timer', minutes: a.minutes }); return Promise.resolve(null);
      case 'timer_stop': timer = null; tell({ type: 'timer', minutes: 0 }); return Promise.resolve(null);
      case 'catgpt_rec_state': return Promise.resolve({ on: false });
      case 'appdock_icon': return Promise.resolve(icons[String(a.path || '').toLowerCase()] || null);
      case 'spot_set_key': {
        const k = String(a.key || '').toUpperCase();
        const w = WIN.find((x) => x.path === a.path);
        if (w) w.own = k;
        if (k) keys[a.path] = { key: k, path: a.path, name: w?.app || '' }; else delete keys[a.path];
        tell({ type: 'key', app: w?.app, key: k });
        return Promise.resolve({ keys, hidden: [], pins: [] });
      }
      default: return Promise.resolve(null);
    }
  };
  // The page around says when: open with its key, close from outside.
  addEventListener('message', (e) => {
    const m = e.data || {};
    if (!m.catspotDo) return;
    if (m.catspotDo === 'open') { emit('ck://switch-open', payload()); setTimeout(() => window.focus(), 40); }
    if (m.catspotDo === 'close') emit('ck://switch-close', null);
    if (m.catspotDo === 'front') front = m.id;
  });
  tell({ type: 'ready', platform });
})();
