// Your own shortcuts for copy, paste, cut, select all, undo and redo, in Cat Key's own text
// boxes (the island's web box, the little browser's address bar, Cat Start, CatGPT…).
//
// Normally the keyboard hook turns "Alt+C" into "Ctrl+C" before any window sees it. When a
// Cat Key text box has the keyboard, Windows now and then hands the key straight to the box
// instead (the hook never hears it), and Alt+C did nothing there. This page-side net catches
// exactly that case: the shortcut arrived here untouched, so the box does the edit itself.
// When the hook did its job, the key never arrives and nothing here runs.

const T = window.__TAURI__;
const invoke = T?.core?.invoke;
const MAC = /Mac/i.test(navigator.platform || navigator.userAgent);

// What a shortcut's keys do in a text box.
const EDITS = MAC
  ? { 'win+c': 'copy', 'win+x': 'cut', 'win+v': 'paste', 'win+a': 'selectAll', 'win+z': 'undo', 'shift+win+z': 'redo' }
  : { 'ctrl+c': 'copy', 'ctrl+x': 'cut', 'ctrl+v': 'paste', 'ctrl+a': 'selectAll', 'ctrl+z': 'undo', 'ctrl+y': 'redo', 'ctrl+shift+z': 'redo' };

// "LAlt+LShift+N" → "alt+shift+n" (sides aside, modifiers in one order).
function norm(sc) {
  const parts = String(sc || '').split('+').map((p) => p.trim()).filter(Boolean);
  if (!parts.length) return '';
  const key = parts.pop().toLowerCase();
  const mods = new Set(parts.map((p) => p.replace(/^[LR](?=Win|Ctrl|Alt|Shift$)/, '').toLowerCase()));
  return [...['ctrl', 'alt', 'shift', 'win'].filter((m) => mods.has(m)), key].join('+');
}

let map = new Map();
async function load() {
  if (!invoke) return;
  const rules = (await invoke('own_keys').catch(() => null)) || [];
  const m = new Map();
  for (const [mine, presses] of rules) {
    const what = Object.entries(EDITS).find(([k]) => norm(k) === norm(presses))?.[1];
    if (what && norm(mine) !== norm(presses)) m.set(norm(mine), what);
  }
  map = m;
}

// The key as the rules name it ("c", "f5", "space"…), from where it sits on the keyboard.
function keyOf(e) {
  const c = e.code || '';
  if (/^Key[A-Z]$/.test(c)) return c.slice(3).toLowerCase();
  if (/^Digit\d$/.test(c)) return c.slice(5);
  if (/^F\d{1,2}$/.test(c)) return c.toLowerCase();
  return { Space: 'space', Insert: 'insert', Delete: 'delete', Backspace: 'backspace' }[c] || '';
}

const box = (el) => el?.closest?.('input, textarea, [contenteditable=""], [contenteditable="true"]');

document.addEventListener('keydown', (e) => {
  if (!map.size || e.isComposing) return;
  const key = keyOf(e);
  if (!key) return;
  const chord = [e.ctrlKey && 'ctrl', e.altKey && 'alt', e.shiftKey && 'shift', e.metaKey && 'win', key].filter(Boolean).join('+');
  const what = map.get(chord);
  if (!what) return;
  const el = box(e.target) || box(document.activeElement);
  const picked = String(window.getSelection?.() || '');
  // Copy works on any text you selected; the rest need a box to type into.
  if (!el && !(what === 'copy' && picked)) return;
  e.preventDefault();
  e.stopPropagation();
  if (what === 'paste') {
    invoke('read_clipboard').then((text) => {
      if (!text) return;
      const one = el.matches?.('input') ? text.replace(/\s*[\r\n]+\s*/g, ' ') : text;
      el.focus();
      if (!document.execCommand('insertText', false, one) && 'value' in el) {
        const [a, b] = [el.selectionStart ?? el.value.length, el.selectionEnd ?? el.value.length];
        el.setRangeText(one, a, b, 'end');
        el.dispatchEvent(new Event('input', { bubbles: true }));
      }
    }).catch(() => {});
  } else if (what === 'selectAll' && el?.select) el.select();
  else document.execCommand(what);
}, true);

load();
window.addEventListener('focus', load);
document.addEventListener('focusin', (e) => { if (box(e.target)) load(); });
