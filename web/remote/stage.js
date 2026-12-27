/* ---- the screen of the other PC, and its pointer ----
   It stands in the middle of the window with its own proportions, and is asked for in exactly as many points as it has here: a larger window makes it sharper. */
const stage = (() => {
  const box = $('stage'), plane = $('plane');
  let chosen = 0, quality = 2;                         // which monitor, and how fine
  let place = { x: 0, y: 0, w: 1, h: 1 };              // where the picture is, in points of the page
  let still = false, asked = '', soon = 0;             // nobody looks right now; what was asked for last
  const monitor = () => info.mons[chosen] || info.mons[0] || { w: 16, h: 9 };
  const number = () => Math.max(0, info.mons.indexOf(monitor()));

  /* As large as it can be, on whole points of this screen. */
  function fit() {
    const dots = devicePixelRatio || 1, m = monitor(), room = [box.clientWidth, box.clientHeight].map(v => Math.round(v * dots));
    if (!room[0] || !room[1]) return;
    const k = Math.min(room[0] / m.w, room[1] / m.h), w = Math.round(m.w * k), h = Math.round(m.h * k);
    place = { x: Math.floor((room[0] - w) / 2) / dots, y: Math.floor((room[1] - h) / 2) / dots, w: w / dots, h: h / dots };
    Object.assign(plane.style, { left: place.x + 'px', top: place.y + 'px', width: place.w + 'px', height: place.h + 'px' });
    pointer.draw();
    clearTimeout(soon);
    soon = setTimeout(want, 90);
  }
  /* Asks for it. This PC does not pay for what comes, so the other one may send whatever the network carries. */
  function want(anew) {
    clearTimeout(soon);
    if (!live || still) return;
    const dots = devicePixelRatio || 1, w = Math.round(place.w * dots), h = Math.round(place.h * dots), is = [chosen, quality, w, h].join();
    if (anew !== true && is === asked) return;
    asked = is;
    mirror.want({ r: [0, 0, 1, 1], w, h, q: quality, name: 'all', free: true });
  }
  const made = () => {
    const canvas = document.createElement('canvas');
    plane.replaceChildren(canvas);
    return { all: canvas };
  };
  mirror.open(made, { drawn: () => on.pictured(), again: () => want(true) });
  on.frame = mirror.frame;
  new ResizeObserver(fit).observe(box);
  /* Another scale without another size: the window went to a screen with finer points. */
  (function watch() {
    matchMedia(`(resolution:${devicePixelRatio}dppx)`).addEventListener('change', () => { fit(); watch(); }, { once: true });
  })();
  setInterval(() => { if (!still) mirror.check(); }, 1000);

  return {
    wipe() { mirror.wipe(); $('cur').hidden = true; },
    monitor, number, fit, get place() { return place; }, get quality() { return quality; }, get still() { return still; },
    /* There is a connection: everything from the beginning. */
    begin() {
      if (chosen) ask({ t: 'mon', i: chosen });
      mirror.fresh();
      asked = '';
      fit();
      want(true);
    },
    look(q, m) { [quality, chosen] = [q, m]; },
    finer(q) { quality = q; want(); },
    show(m) {
      chosen = m;
      ask({ t: 'mon', i: m });
      pointer.gone();
      mirror.fresh();
      fit();
      want(true);
    },
    /* The other PC has other monitors now. The choice stays: as long as that one is gone, both sides take the main one instead. */
    changed(mons) {
      const old = monitor();
      info.mons = mons;
      const m = monitor();
      if (m.w === old.w && m.h === old.h && m.name === old.name) return;
      mirror.fresh();
      fit();
      want(true);
    },
    /* Nobody can see it: no pictures, until somebody can. */
    rest(v) {
      if (still === v) return;
      still = v;
      if (!live) return;
      if (v) mirror.enough(); else want(true);
    },
    /* A place in the window as a place on that monitor, 0…1 both ways. The middle of a point counts, or rounding would end up beside it. */
    at(x, y) {
      const half = .5 / (devicePixelRatio || 1);
      return [(x + half - box.offsetLeft - place.x) / place.w, (y + half - box.offsetTop - place.y) / place.h].map(v => clamp(v, 0, .99999));
    },
    over(x, y) { const [px, py] = [x - box.offsetLeft - place.x, y - box.offsetTop - place.y]; return px >= 0 && py >= 0 && px < place.w && py < place.h; },
  };
})();
