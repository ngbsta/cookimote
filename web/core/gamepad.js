/* ---- the phone as a gamepad ----
   Where everything stands, which finger holds what, and what the PC hears of it. What it looks like is the business of the screens (gamepad.js on the phone).
   All of it in points of the pad itself, which is always wider than high. How it lies on the glass, turned by a quarter perhaps, whoever draws it knows.

   A finger that comes down a little beside a button presses the nearest one. From A to B, X and Y it slides without being lifted,
   and so it does from LT to LB. A stick begins where the finger touches it, and goes on when the finger leaves its place.
   One tap on it presses it down (L3, R3); a tap and then a pull at once holds it down. */
const gamepad = (() => {
  /* In the order in which their bits stand in the letter. The PC has the same list, see src/gamepad.rs. */
  const BUTTONS = ['A', 'B', 'X', 'Y', 'LB', 'RB', 'LT', 'RT', 'L3', 'R3', 'View', 'Menu', 'up', 'right', 'down', 'left'];
  const ROUND = ['up', 'right', 'down', 'left'];
  const SLIDES = [['A', 'B', 'X', 'Y'], ['LT', 'LB'], ['RB', 'RT']];
  const PARTS = ['A', 'B', 'X', 'Y', 'View', 'Menu', 'L', 'R', 'D', 'LT', 'LB', 'RB', 'RT'];
  const TAP = 230, AGAIN = 320, CLICK = 140;

  let at = null;                    // where everything is
  const fingers = new Map();
  const tapped = {};                // when a stick was tapped last
  let clicked = '', clickOver = 0;  // a stick that was tapped is down for a moment

  /* ---- where everything stands. u: how large the parts are. The left half holds on to the left edge, the right half to the right one, and what is between them grows with the screen ----
     Circles are [x, y, radius]. The four at the top follow the back of the hills, see shoulder(). */
  function layout(w, h) {
    const large = h > 560;
    const u = large ? Math.min(1.5, w / 894) : Math.min(1.15, w / 700, h / 352);
    const y = h - (large ? 226 : 176) * u, mid = w / 2, top = y - 94 * u, valley = y + (large ? 68 : 44) * u, d = 68 * u;
    const inner = mid - (large ? w * .17 : 104 * u);
    // Two curves make the left hill. The right one is its mirror.
    const hill = [
      [[0, top + 44 * u], [36 * u, top + 14 * u], [84 * u, top], [130 * u, top]],
      [[130 * u, top], [232 * u, top], [inner, valley], [mid, valley]],
    ];
    const LT = shoulder(hill, u, d, 12, 122), LB = shoulder(hill, u, d, 131, 210);
    const mirror = s => ({ ...s, middle: [w - s.middle[0], s.middle[1]], line: s.line.map(([x, y]) => [w - x, y]), turned: true });
    at = {
      w, h, u, d, mid, large, hill, LT, LB, RT: mirror(LT), RB: mirror(LB),
      L: [132 * u, y, 62 * u], R: [w - 252 * u, y + 94 * u, 62 * u], D: [252 * u, y + 94 * u, 60 * u],
      A: [w - 132 * u, y + 50 * u, 29 * u], B: [w - 82 * u, y, 29 * u], X: [w - 182 * u, y, 29 * u], Y: [w - 132 * u, y - 50 * u, 29 * u],
      View: [mid - 36 * u, y - 28 * u, 25 * u], Menu: [mid + 36 * u, y - 28 * u, 25 * u],
    };
    return at;
  }
  /* A button on the back of the hill, between x1 and x2: the points of the hill, moved outwards. Its corners are round because its edge is drawn as a thick line (r). */
  function shoulder(hill, u, d, x1, x2) {
    const r = 15 * u, last = x2 > 130, from = x1 * u + r, to = x2 * u - r, points = [];
    for (const c of hill) {
      for (let i = 0; i <= 40; i++) points.push(beside(c, i / 40));
    }
    const part = z => points.filter(p => p(z)[0] >= from && (last ? p(0)[0] : p(z)[0]) <= to);
    const outer = part(d - r), under = part(-20 * u), line = outer.map(p => p(d / 2));
    return { r, line, middle: line[line.length >> 1], shape: [...outer.map(p => p(d - r)), ...under.map(p => p(-20 * u)).reverse()] };
  }
  /* The point at t of a curve, and from there z to the outside. */
  function beside(c, t) {
    const s = 1 - t;
    const place = j => s * s * s * c[0][j] + 3 * s * s * t * c[1][j] + 3 * s * t * t * c[2][j] + t * t * t * c[3][j];
    const way = j => s * s * (c[1][j] - c[0][j]) + 2 * s * t * (c[2][j] - c[1][j]) + t * t * (c[3][j] - c[2][j]);
    const n = Math.hypot(way(0), way(1)) || 1;
    return z => [place(0) + way(1) / n * z, place(1) - way(0) / n * z];
  }

  /* ---- what is under a finger ---- */
  function away(part, x, y) {
    const p = at[part];
    if (p.line) return Math.min(...p.line.map(([a, b]) => Math.hypot(x - a, y - b))) - at.d / 2;
    return Math.hypot(x - p[0], y - p[1]) - p[2];
  }
  function under(x, y, parts = PARTS) {
    let best = '', least = 18 * at.u;
    for (const p of parts) {
      const d = away(p, x, y);
      if (d < least) [best, least] = [p, d];
    }
    return best;
  }
  /* Eight ways, the four between them press two of these buttons. None right in the middle. */
  function ways(x, y) {
    const a = x - at.D[0], b = y - at.D[1];
    if (Math.hypot(a, b) < 11 * at.u) return [];
    const n = Math.round(Math.atan2(a, -b) / (Math.PI / 4) + 8) % 8;
    return n % 2 ? [ROUND[n >> 1], ROUND[((n >> 1) + 1) % 4]] : [ROUND[n / 2]];
  }
  /* The one button that is meant by a finger here, to give it another key. */
  function single(x, y) {
    const p = under(x, y);
    return p === 'D' ? ways(x, y)[0] || '' : p === 'L' || p === 'R' ? p + '3' : p;
  }

  /* ---- the fingers. Each of these says whether something new is pressed ---- */
  function down(id, x, y) {
    const part = under(x, y);
    if (!part) return false;
    const f = { part, x, y, since: now(), to: [0, 0], shift: [0, 0] };
    if (part === 'L' || part === 'R') {
      const most = 26 * at.u, near = n => Math.max(-most, Math.min(most, n));
      // The cookie comes to the finger, so far as there is room.
      f.shift = [near(x - at[part][0]), near(y - at[part][1])];
      f.short = true;
      f.click = f.since - (tapped[part] || -1e9) < AGAIN;
    }
    if (part === 'D') f.ways = ways(x, y);
    fingers.set(id, f);
    return true;
  }
  function move(id, x, y) {
    const f = fingers.get(id);
    if (!f) return false;
    if (f.part === 'L' || f.part === 'R') {
      const a = x - f.x, b = y - f.y, most = 40 * at.u, n = Math.hypot(a, b);
      if (n > 6 * at.u) f.short = false;
      f.to = f.short ? [0, 0] : n > most ? [a / n, b / n] : [a / most, b / most];
      return false;
    }
    if (f.part === 'D') {
      const l = ways(x, y), is = l.length > 0 && l.join() !== f.ways.join();
      if (is) f.ways = l;
      return is;
    }
    const l = SLIDES.find(s => s.includes(f.part)), next = l && under(x, y, l);
    if (!next || next === f.part) return false;
    f.part = next;
    return true;
  }
  function up(id) {
    const f = fingers.get(id);
    fingers.delete(id);
    if (!f || !f.short || now() - f.since > TAP) return false;
    tapped[f.part] = now();
    click(f.part + '3');
    return true;
  }
  /* Down for a moment and up again, by itself. */
  function click(button) {
    clicked = button;
    clickOver = now() + CLICK;
  }
  /* The phone as a wheel: how far it is turned, in degrees, with the right side down as more, and how far it has to be for all of it. A finger on the left stick goes before it. */
  let lean = 0;
  function tilt(degrees, most = 45, start = 0) {
    // Games do not heed the first part of a stick. So it begins just before the place where they do, and from there it goes evenly. That place is another one in every game.
    const n = Math.abs(degrees), far = n < 2 ? 0 : start + (1 - start) * Math.min(1, (n - 2) / (most - 2));
    lean = Math.sign(degrees) * far;
  }
  function clear() {
    fingers.clear();
    lean = 0;
    clicked = '';
  }

  /* ---- what comes of it ---- */
  function look() {
    const held = new Set(), sticks = { L: { to: [0, 0], shift: [0, 0], held: false }, R: { to: [0, 0], shift: [0, 0], held: false } };
    if (clicked && now() < clickOver) held.add(clicked); else clicked = '';
    for (const f of fingers.values()) {
      if (f.part === 'L' || f.part === 'R') {
        sticks[f.part] = { to: f.to, shift: f.shift, held: true };
        if (f.click) held.add(f.part + '3');
      } else if (f.part === 'D') f.ways.forEach(k => held.add(k));
      else held.add(f.part);
    }
    if (!sticks.L.held) sticks.L.to = [lean, 0];
    return { held, sticks };
  }
  /* The whole of it, see docs/protocol.md. `pad`: as a pad that games take for a real one. */
  function letter({ held, sticks }, pad) {
    const bits = BUTTONS.reduce((n, b, i) => n + (held.has(b) ? 1 << i : 0), 0);
    return 'G' + [pad ? 'x' : 'k', bits, ...[...sticks.L.to, ...sticks.R.to].map(v => Math.round(v * 1000))].join();
  }
  return { BUTTONS, layout, under, single, down, move, up, click, tilt, clear, look, letter, get at() { return at; } };
})();
