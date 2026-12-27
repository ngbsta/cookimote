/* ---- the pointer ----
   It has the shape that the other PC says, and moves with the mouse here, without waiting for anything. So there is only ever one. Where a program over there has hidden it, as in a
   film, there is none.
   Browsers draw a pointer of this kind themselves, but only up to 32 points, or it turns into the ordinary arrow near the edge of the window. A larger one is drawn in the page. */
const pointer = (() => {
  const MOST = 32, box = $('stage'), image = $('cur');
  const shapes = {};
  let shape = '', hidden = false, inside = false, at = [0, 0];
  /* How much larger or smaller than there. It goes along with the picture, but never gets smaller than pointers usually are. */
  function sized(s) {
    const k = Math.max(stage.place.w / stage.monitor().w, Math.min(1, MOST / Math.max(s.w, s.h)));
    return { k, w: s.w * k, h: s.h * k, x: s.x * k, y: s.y * k };
  }
  function draw() {
    const s = shapes[shape], z = s && sized(s), large = z && Math.max(z.w, z.h) > MOST + .5;
    image.hidden = !(large && inside && !hidden);
    box.style.cursor = !live ? 'default' : hidden || large ? 'none' : z ? `image-set(url(${s.url}) ${1 / z.k}x) ${Math.round(z.x)} ${Math.round(z.y)},default` : 'default';
    if (image.hidden) return;
    if (image.src !== s.url) image.src = s.url;
    Object.assign(image.style, { width: z.w + 'px', height: z.h + 'px' });
    move(...at);
  }
  function move(x, y) {
    at = [x, y];
    const s = shapes[shape];
    if (image.hidden || !s) return;
    const z = sized(s);
    image.style.transform = `translate(${x - box.offsetLeft - z.x}px,${y - box.offsetTop - z.y}px)`;
  }
  on.shape = v => {
    const canvas = document.createElement('canvas');
    drawShape(v, canvas);
    shapes[v.id] = { url: canvas.toDataURL(), w: v.w, h: v.h, x: v.x, y: v.y };
    draw();
  };
  /* Where it is over there does not matter here. "h": it is hidden. Nothing at all: it is on another monitor, and comes back with the next movement of the mouse here. */
  on.cursor = s => {
    const id = s.split(',')[2];
    hidden = s === 'h';
    if (id) shape = id;
    draw();
  };
  box.addEventListener('pointerenter', () => { inside = true; draw(); });
  box.addEventListener('pointerleave', () => { inside = false; draw(); });
  return { draw, move, gone() { hidden = false; draw(); } };
})();
