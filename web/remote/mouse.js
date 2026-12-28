/* ---- the mouse ----
   Wherever it is in the picture, there it is on the other PC. Its way there does not wait for pictures, and there is at most one place for each frame that this screen shows. A click never
   overtakes the place it is meant for. A finger on this screen does what the left button does. */
const mouse = (() => {
  const box = $('stage'), BUTTONS = ['l', 'm', 'r', 'x', 'y'];      // as browsers count them; the last two go back and forward
  const down = new Set();
  let next = null, frame = 0, turned = [0, 0], last = '';

  function put() {
    cancelAnimationFrame(frame);
    frame = 0;
    if (!next) return;
    const [x, y] = next.map(v => v.toFixed(5));
    next = null;
    send(last = `a${x},${y}`);
  }
  /* It goes on where the mouse is now. If it has to wait, the mouse may be elsewhere by then. */
  function here(m) {
    put();
    keys.before();
    if (order.waits) order.put(last);
    order.put(m);
  }
  function go(e) {
    next = stage.at(e.clientX, e.clientY);
    pointer.move(e.clientX, e.clientY);
    if (!frame) frame = requestAnimationFrame(put);
  }
  function press(b, on) {
    if (on === down.has(b)) return;
    if (on) down.add(b); else down.delete(b);
    here(`b${b}${on ? 1 : 0}`);
  }
  const free = () => { [...down].forEach(b => press(b, false)); };

  box.addEventListener('pointerdown', e => {
    if (!says.open() || e.target.closest('button')) return;
    keys.focus();
    // Outside of the picture nothing begins. But what has begun in it goes on out there, also beyond the window.
    if (!stage.over(e.clientX, e.clientY)) return;
    if (e.pointerType !== 'mouse' && !e.isPrimary) return;
    box.setPointerCapture(e.pointerId);
    go(e);
    press(BUTTONS[e.button] || 'l', true);
  });
  /* While one button is held, the others come as movements. */
  const HELD = { l: 1, r: 2, m: 4, x: 8, y: 16 };
  box.addEventListener('pointermove', e => {
    if (!says.open() || e.pointerType !== 'mouse' && !down.size) return;
    if (down.size || stage.over(e.clientX, e.clientY)) go(e);
    if (e.pointerType !== 'mouse' || !down.size) return;
    for (const b in HELD) press(b, !!(e.buttons & HELD[b]));
  });
  box.addEventListener('pointerup', e => {
    if (!down.size) return;
    go(e);
    free();
  });
  box.addEventListener('pointercancel', free);
  box.addEventListener('lostpointercapture', free);
  /* The buttons that go back and forward are meant for the other PC, not for this page: a browser asks for that when one of them comes up. */
  for (const k of ['mousedown', 'mouseup', 'auxclick', 'contextmenu', 'dragstart']) addEventListener(k, e => { if (e.target.closest('#stage')) e.preventDefault(); });

  /* What the wheel says is what Windows says: 120 for a notch, less for a finer wheel or a touchpad. With Shift, browsers turn it to the side, but the other PC hears of the key anyway. */
  function wheel() {
    const [y, x] = turned.map(Math.round);
    turned = [turned[0] - y, turned[1] - x];
    if (y || x) here(`w${y},${x}`);
  }
  box.addEventListener('wheel', e => {
    e.preventDefault();
    if (!says.open() || !stage.over(e.clientX, e.clientY)) return;
    let y = e.wheelDeltaY, x = -e.wheelDeltaX;
    if (e.shiftKey && !y) [y, x] = [-x, 0];
    turned = [turned[0] + y, turned[1] + x];
    wheel();
  }, { passive: false });
  return { free, forget() { down.clear(); next = null; } };
})();
