// Little idle moves (a blink, a sniff, a tail's swish) as one short animation every few
// seconds instead of an animation that never ends. An endless animation keeps the page
// working on every frame of the screen (120 a second on a ProMotion Mac), even through its
// still parts, and on an SVG part it can't be handed to the graphics card. Played once now
// and then, the move looks the same and in between nothing runs at all.
export function periodic(sel, every, dur, { cls = 'go', when = () => true, root = document } = {}) {
  const tick = () => {
    if (!document.hidden && when()) {
      const els = root.querySelectorAll(sel);
      for (const el of els) el.classList.add(cls);
      setTimeout(() => { for (const el of els) el.classList.remove(cls); }, dur + 60);
    }
    setTimeout(tick, every);
  };
  setTimeout(tick, every * (0.35 + Math.random() * 0.65));
}
