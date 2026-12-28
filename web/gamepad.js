/* ---- the gamepad: draws core/gamepad.js, and brings the fingers there ----
   The phone lies on its side and is nothing but a pad; the game is on the screen of the PC. It covers the whole page, so it stands beside #app and that one is out of reach meanwhile.
   Where the page does not turn, because the phone keeps it upright, the pad is drawn turned by a quarter, with everything that opens on it.
   There are two ways to play. Keys and mouse is the first: each button says what it presses, and that can be changed right on the pad. As a pad, games take the phone for a real one. */
const pads = (() => {
  const box = document.createElement('section'), O = gamepad, HOLD = 720, BEAT = 150;
  box.id = 'gpad'; box.hidden = true; document.body.append(box);
  let kind = store.get('pad', 'k'), set = { keys: {}, speed: 50, xbox: null }, player = 0, wrong = '', turned = false, edits = false, one = '', asks = false, word = '', wordOver = 0, beat = 0, sent = 0, last = '', waits = false, frame = 0, wentTo = '', leaves = 0, back = 0;
  const keys = () => kind === 'k', el = s => box.querySelector(s), all = s => [...box.querySelectorAll(s)], n1 = v => +v.toFixed(1);

  /* ---- what a button presses, in words. The PC has the names of the places on a keyboard ---- */
  const SAY = { '@left': 'left', '@right': 'right', '@middle': 'gpMiddle', '@up': 'gpWheelUp', '@down': 'gpWheelDown', Space: 'mkSpace', Backspace: 'back', ArrowUp: 'aup', ArrowDown: 'adown', ArrowLeft: 'aleft', ArrowRight: 'aright', '': 'gpNone' };
  const PLAIN = { Escape: 'Esc', ShiftLeft: 'Shift', ControlLeft: 'Ctrl', AltLeft: 'Alt' };
  const says = k => k in SAY ? t(SAY[k]) : PLAIN[k] || k.replace(/^(Key|Digit)/, '');
  const CHOICE = [['@left', '@right', '@middle', '@up', '@down'], ['Space', 'Enter', 'Escape', 'Tab', 'ShiftLeft', 'ControlLeft', 'AltLeft', 'Backspace', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'],
    ...['QWERTYUIOP', 'ASDFGHJKL', 'ZXCVBNM'].map(l => [...l].map(c => 'Key' + c)), [...'1234567890'].map(c => 'Digit' + c), [...Array(12)].map((_, i) => 'F' + (i + 1)), ['']];
  const WAY = { up: 'gpUp', right: 'gpRight', down: 'gpDown', left: 'gpLeft' }, FIRST = { up: 'ArrowUp', right: 'ArrowRight', down: 'ArrowDown', left: 'ArrowLeft' };
  const of = b => set.keys[b] || '', named = b => WAY[b] ? t('gpWay', t(WAY[b])) : t('gpButton', b);

  /* ---- drawing it ---- */
  const px = l => l.map(p => p.map(n1).join(' ')), circle = ([x, y, r]) => `left:${n1(x - r)}px;top:${n1(y - r)}px;width:${n1(2 * r)}px;height:${n1(2 * r)}px`;
  /* The line of both hills, from left to right, a little beyond both edges. In a theme with a grid it goes in steps. */
  function hills(a) {
    const [p, q] = a.hill, mirror = l => l.map(([x, y]) => [a.w - x, y]).reverse(), grid = parseFloat(getComputedStyle(box).getPropertyValue('--grid')) || 0, far = 160;
    if (!grid) return `M-${far} ${n1(p[0][1] + far * .7)}L${px(p.slice(0, 1))}C${px(p.slice(1))}C${px(q.slice(1))}C${px(mirror(q).slice(1))}C${px(mirror(p).slice(1))}L${n1(a.w + far)} ${n1(p[0][1] + far * .7)}`;
    const at = (c, t, j) => { const s = 1 - t; return s * s * s * c[0][j] + 3 * s * s * t * c[1][j] + 3 * s * t * t * c[2][j] + t * t * t * c[3][j]; }, l = [], snap = v => Math.round(v / grid) * grid;
    for (const c of [p, q, mirror(q), mirror(p)]) for (let i = 0; i <= 60; i++) l.push([at(c, i / 60, 0), at(c, i / 60, 1)]);
    let y = snap(l[0][1]), out = `M-${far} ${y}`; for (const [x, z] of l) if (snap(z) !== y) { out += `H${snap(x)}V${y = snap(z)}`; } return out + `H${a.w + far}`;
  }
  const STARS = [[37, 33, 1.2], [40.5, 56, .9], [46.4, 29, 1], [57.6, 31, 1.3], [61.4, 47, 1], [51.5, 74, 1.1], [3.4, 9, 1], [22, 6, 1.1], [78, 8, 1.2], [94, 20, .9], [12, 22, .8]];
  function draw() {
    if (box.hidden) return;
    const s = getComputedStyle(box), inset = ['Top', 'Right', 'Bottom', 'Left'].map(k => parseFloat(s['padding' + k]) || 0), W = innerWidth, H = innerHeight; turned = W < H;
    // Turned by a quarter, the left of the pad is the top of the phone.
    const [top, right, low, left] = turned ? [inset[1], inset[2], inset[3], inset[0]] : inset, long = Math.max(W, H), short = Math.min(W, H), a = O.layout(long - left - right, short - top - low), { u, w, h, mid, large } = a;
    const small = b => keys() ? `<small>${esc(says(of(b)))}</small>` : '', name = b => esc(WAY[b] ? t(WAY[b]) : b) + (keys() ? ', ' + esc(says(of(b))) : ''), sel = b => b === one ? ' se' : '';
    const back_ = b => `<path class="g-edge${sel(b)}" data-g="${b}" d="M${px(a[b].shape).join('L')}Z" stroke-width="${n1(2 * a[b].r)}"${a[b].turned ? ` transform="matrix(-1 0 0 1 ${n1(w)} 0)"` : ''}/>`;
    const top_ = b => `<button class="g-top" data-g="${b}" aria-label="${name(b)}" style="left:${n1(a[b].middle[0] - 44 * u)}px;top:${n1(a[b].middle[1] - 24 * u)}px;width:${n1(88 * u)}px;height:${n1(48 * u)}px">${b}${small(b)}</button>`;
    const round = b => `<button class="g-big${sel(b)}" data-g="${b}" aria-label="${name(b)}" style="${circle(a[b])};--r:var(--${b.toLowerCase()})"><b>${b}</b>${small(b)}</button>`;
    const little = (b, i) => `<button class="g-small${sel(b)}" data-g="${b}" aria-label="${name(b)}" style="${circle(a[b])}">${icon(i, n1(21 * u))}${small(b)}</button>`;
    const stick = (p, says_, l) => `<div class="g-stick${sel(p + '3')}" data-c="${p}" data-g="${p}3" role="img" aria-label="${esc(t(says_))}" style="${circle(a[p])}">${keys() ? l.map(([k, x, y]) => `<i data-y="${k}" style="translate:${n1(x * u)}px ${n1(y * u)}px">${esc(k)}</i>`).join('') : ''}${cookie('ck', 78)}<div class="g-in">${p}3${small(p + '3')}</div></div>`;
    const arm = (b, i) => `<g data-g="${b}" class="${sel(b)}" transform="rotate(${i * 90} 60 60)"><path d="M39 48V16A12 12 0 0 1 51 4H69A12 12 0 0 1 81 16V48Z"/>${keys() && of(b) !== FIRST[b] ? '' : '<path class="o" d="M54 25L60 19L66 25"/>'}</g>`, other = (b, i) => keys() && of(b) !== FIRST[b] ? `<text x="${[60, 98, 60, 22][i]}" y="${[26, 64, 102, 64][i]}">${esc(says(of(b)).slice(0, 6))}</text>` : '', ROUND = Object.keys(WAY);
    const bar = `<div class="g-bar" style="left:${n1(mid - (large ? 190 : Math.min(150, 131 * u)))}px;top:${large ? 30 : 7}px;width:${n1(large ? 380 : 2 * Math.min(150, 131 * u))}px">${edits ? '' : `<button class="g-exit" aria-label="${esc(t('gpExit'))}"><svg width="44" height="44"><circle cx="22" cy="22" r="20" pathLength="1"/></svg>${icon('x', 22)}</button>`}<p role="status"></p>${edits ? `<button class="g-done" data-do="edits">${esc(t('done'))}</button>` : `<button data-do="asks" aria-label="${esc(t('gpSet'))}">${icon('gear', 23)}</button>`}</div>`;
    box.className = [turned ? 'g-turned' : '', edits ? 'g-edits' : '', large ? 'g-large' : '', 'by-' + kind].filter(Boolean).join(' ');
    // All of it is the same box, wherever that lies.
    box.innerHTML = `<div id="gp" style="--u:${u.toFixed(3)};width:${long}px;height:${short}px;${turned ? `transform:translateX(${W}px) rotate(90deg)` : ''}"><div id="gpi" style="left:${left}px;top:${top}px;width:${w}px;height:${h}px"><svg class="g-land" aria-hidden="true">${STARS.map(([x, y, r]) => `<circle cx="${x}%" cy="${y}%" r="${r}" opacity="${n1(.3 + r * .2)}"/>`).join('')}${['LT', 'LB', 'RB', 'RT'].map(back_).join('')}<path class="g-hill" d="${hills(a)}V${h + 60}H-160Z"/><path class="g-line" d="${hills(a)}"/></svg>${['LT', 'LB', 'RB', 'RT'].map(top_).join('')}${stick('L', 'gpStickL', [['W', 0, -49], ['A', -49, 0], ['S', 0, 49], ['D', 49, 0]])}<svg class="g-round" role="img" aria-label="${esc(t('gpRound'))}" style="${circle(a.D)}" viewBox="0 0 120 120"><path d="M36 60L60 36L84 60L60 84Z"/>${ROUND.map(arm).join('')}<circle cx="60" cy="60" r="8"/>${ROUND.map(other).join('')}</svg>${['Y', 'X', 'B', 'A'].map(round).join('')}${stick('R', 'gpStickR', [[t('gpMouse'), 0, 49]])}${little('View', 'view')}${little('Menu', 'lines')}${bar}</div>${asks ? settingsHtml() : one ? choiceHtml() : ''}</div>`;
    paint(box); tell(); moved();
  }
  /* What the fingers have done since. */
  function moved() {
    const v = O.look(), u = O.at.u;
    all('[data-g]').forEach(e => e.classList.toggle('b', v.held.has(e.dataset.g)));
    for (const p of ['L', 'R']) { const e = el(`[data-c=${p}]`), s = v.sticks[p], [x, y] = s.to; e.classList.toggle('held', s.held); for (const [k, n] of [['--p', x * 38 * u], ['--q', y * 38 * u], ['--n', Math.atan2(x, -y) * 180 / Math.PI], ['--g', Math.min(1, Math.hypot(x, y) * 1.1)]]) e.style.setProperty(k, n1(n)); e.style.translate = s.held ? `${n1(s.shift[0])}px ${n1(s.shift[1])}px` : ''; }
    const [x, y] = v.sticks.L.to, on_ = { W: y < -.38, A: x < -.38, S: y > .38, D: x > .38 }; all('[data-c=L] i').forEach(e => e.classList.toggle('y', !!on_[e.dataset.y])); const m = el('[data-c=R] i'); if (m) m.classList.toggle('y', v.sticks.R.to.some(Boolean));
  }

  /* ---- the line at the top: how one plays, how fast that is, and whatever is wrong ---- */
  function tell() {
    const p = el('.g-bar p'); if (!p) return; const ms = Math.max(1, Math.round(rtt)) + ' ms';
    const s = now() < wordOver ? word : edits ? t('gpPick') : !live ? t('gpLost') : wrong ? t(wrong) : '';
    p.className = !s || edits ? '' : 'wrong'; p.innerHTML = s ? esc(s) : `${esc(t(keys() ? 'gpKeys' : 'gpPad'))}<span>${esc((keys() || !player ? '' : t('gpPlayer', player) + ', ') + ms)}</span>`;
  }
  function note(s, ms = 1800) { word = s; wordOver = now() + ms; tell(); setTimeout(tell, ms + 20); }

  /* ---- what the PC hears: the whole state, at most once for each picture of the screen, and a few times a second in any case ---- */
  function push(even) {
    if (box.hidden || !live) return; const m = O.letter(O.look(), !keys());
    if (m === last && !even) return; if (!even && now() - sent < 14) { waits = true; return; }
    waits = false; last = m; sent = now(); send(m);
  }
  function changed(new_) { if (new_) buzz(); push(); if (!frame) frame = requestAnimationFrame(() => { frame = 0; if (box.hidden) return; moved(); if (waits) push(); }); }
  function letGo() { O.clear(); changed(); }

  /* ---- fingers ---- */
  const inside = e => { const p = $('gpi'); return turned ? [e.clientY - p.offsetLeft, innerWidth - e.clientX - p.offsetTop] : [e.clientX - p.offsetLeft, e.clientY - p.offsetTop]; };
  /* ---- the phone as a wheel. Its long side is x of the pad, and beta says how far that is up. An iPhone asks its owner, and only while he taps ---- */
  let tilts = false;
  const upside = () => { const a = window.orientation ?? screen.orientation?.angle ?? 0; return turned ? Math.abs(a) === 180 : a === -90 || a === 270; };
  function leans(e) {
    if (box.hidden || edits || asks || e.beta === null) return; const s = Math.asin(Math.sin(e.beta * Math.PI / 180)) * 180 / Math.PI;
    O.tilt(upside() ? -s : s, 75 - feels * .6, keys() ? 0 : begins / 200); changed();
  }
  function tiltOff() { tilts = false; removeEventListener('deviceorientation', leans); O.tilt(0); }
  async function tiltOn() {
    const D = window.DeviceOrientationEvent; let ok = !!D && isSecureContext;
    try { if (ok && D.requestPermission) ok = await D.requestPermission() === 'granted'; } catch (e) { ok = false; }
    tiltOff(); if (ok && !box.hidden) { tilts = true; addEventListener('deviceorientation', leans); } else if (!ok && !box.hidden) note(t('gpTiltNo'), 5000);
  }
  let slides = -1, picks = '';
  /* Three of these: how fast the mouse is, which the PC keeps, and two for tilting, which this phone keeps: how much it does, and where the stick begins (half of what the slider says: up to 50 %). */
  let slider = 'gps', feels = +store.get('tiltfeel', 50), begins = +store.get('tiltmin', 50);
  const level = () => slider === 'gps' ? set.speed : slider === 'gpt' ? feels : begins, reads = (id, v) => pct(id === 'gpm' ? Math.round(v / 2) : v);
  function slideTo(v) {
    v = Math.round(Math.max(0, Math.min(100, v))); if (slider === 'gps') set.speed = v; else if (slider === 'gpt') feels = v; else begins = v;
    const e = $(slider); e.style.setProperty('--n', v); e.setAttribute('aria-valuenow', v); e.nextElementSibling.textContent = reads(slider, v);
  }
  const slid = () => { if (slider === 'gps') ask({ t: 'pad', do: 'speed', v: set.speed }); else store.set(slider === 'gpt' ? 'tiltfeel' : 'tiltmin', level()); };
  const slide_ = e => { const r = $(slider).getBoundingClientRect(); slideTo(100 * (turned ? (e.clientY - r.top) / r.height : (e.clientX - r.left) / r.width)); };
  const sliderHtml = (id, name, v) => `<div class="g-speed"><span id="${id}l">${esc(t(name))}</span><div id="${id}" role="slider" tabindex="0" aria-labelledby="${id}l" aria-valuemin="0" aria-valuemax="100" aria-valuenow="${v}" style="--n:${v}"><i></i></div><b>${reads(id, v)}</b></div>`;
  box.addEventListener('pointerdown', e => {
    if (e.button || box.hidden) return; const l = e.target.closest('#gps,#gpt,#gpm'); if (l) { slider = l.id; slides = e.pointerId; slide_(e); return; }
    const x = e.target.closest('.g-exit'); if (x) { e.preventDefault(); x.classList.add('down'); clearTimeout(leaves); leaves = setTimeout(close, HOLD); buzz(); return; }
    if (e.target.closest('.g-bar button,.g-box,.g-veil')) return; const p = inside(e);
    if (edits) { picks = O.single(...p); return; }
    try { box.setPointerCapture(e.pointerId); } catch (x) {}
    changed(O.down(e.pointerId, ...p));
  });
  box.addEventListener('pointermove', e => { if (e.pointerId === slides) return slide_(e); if (edits || asks) return; const is = O.move(e.pointerId, ...inside(e)); changed(is); });
  for (const k of ['pointerup', 'pointercancel']) box.addEventListener(k, e => {
    if (e.pointerId === slides) { slides = -1; slid(); return; }
    const x = el('.g-exit.down'); if (x) { x.classList.remove('down'); clearTimeout(leaves); note(t('gpExit')); return; }
    if (picks && k === 'pointerup') { one = picks; draw(); } picks = '';
    if (O.up(e.pointerId)) setTimeout(changed, 150); changed();
  });
  // Nothing of it is for the browser: no magnifier, no scrolling, no way back by a swipe.
  for (const k of ['touchstart', 'touchmove']) box.addEventListener(k, e => { if (e.cancelable && (e.target.closest('#gps,#gpt,#gpm') || !e.target.closest('.g-box,.g-veil,.g-bar button'))) e.preventDefault(); }, { passive: false });
  box.addEventListener('contextmenu', e => e.preventDefault());

  /* ---- what opens on it ---- */
  const head = (a, b, close_) => `<header><b>${esc(a)}</b><span>${esc(b)}</span><button data-do="${close_}" aria-label="${esc(t('close'))}">${icon('x', 21)}</button></header>`, veil = close_ => `<button class="g-veil" data-do="${close_}" tabindex="-1" aria-label="${esc(t('close'))}"></button>`;
  function settingsHtml() {
    const no = set.xbox !== true, why = set.xbox === null ? 'gpPadWait' : 'gpPadNo';
    return `${veil('asks')}<div class="g-box" role="dialog" aria-label="${esc(t('gpSet'))}">${head(t('gpSet'), '', 'asks')}<div class="g-two" role="radiogroup">${[['k', 'kbd', 'gpKeys'], ['x', 'game', 'gpPad']].map(([v, i, n]) => `<button class="g-key" role="radio" data-kind="${v}" aria-checked="${kind === v}"${v === 'x' && no ? ' disabled' : ''}>${icon(i, 23)}<span>${esc(t(n))}${v === 'x' && no ? `<small>${esc(t(why))}</small>` : ''}</span></button>`).join('')}</div><p>${esc(t(keys() ? 'gpKeysB' : 'gpPadB'))}</p>${keys() ? `${sliderHtml('gps', 'gpSpeed', set.speed)}<div class="g-two"><button class="g-key" data-do="edits">${icon('pen', 20)}<span>${esc(t('gpEdit'))}</span></button><button class="g-key" data-do="reset"><span>${esc(t('gpReset'))}</span></button></div>` : ''}<div class="g-two"><button class="g-key" data-do="tilt" role="radio" aria-checked="${tilts}">${icon('game', 20)}<span>${esc(t('gpTilt'))}</span></button></div>${tilts ? sliderHtml('gpt', 'gpTiltFeel', feels) + (keys() ? '' : sliderHtml('gpm', 'gpTiltMin', begins)) : ''}<p>${esc(t('gpTip'))}</p></div>`;
  }
  const choiceHtml = () => `${veil('one')}<div class="g-box" role="dialog" aria-label="${esc(named(one))}">${head(named(one), says(of(one)), 'one')}${CHOICE.map(l => `<div class="g-keys${/^Key/.test(l[0]) ? ' near' : ''}">${l.map(k => `<button data-key="${k}" aria-pressed="${of(one) === k}">${esc(says(k))}</button>`).join('')}</div>`).join('')}</div>`;
  const DO = {
    asks() { asks = !asks; letGo(); if (asks) ask({ t: 'pad', do: 'open' }); draw(); }, edits() { edits = !edits; asks = false; one = ''; letGo(); draw(); }, one() { one = ''; draw(); },
    tilt() { const v = !tilts; store.set('tilt', v ? 'on' : ''); (v ? tiltOn() : Promise.resolve(tiltOff())).then(() => { letGo(); draw(); $('gpt')?.scrollIntoView({ block: 'nearest', inline: 'nearest' }); }); },
    reset() { ask({ t: 'pad', do: 'reset' }); asks = false; draw(); note(t('gpResetOk')); },
  };
  box.addEventListener('click', e => {
    const b = e.target.closest('button'); if (!b) return; const { do: d, kind: v, key, g } = b.dataset;
    if (d) { buzz(); DO[d](); } else if (v && v !== kind) { buzz(); letGo(); kind = v; player = 0; wrong = ''; store.set('pad', kind); last = ''; push(true); draw(); }
    else if (key !== undefined) { buzz(); set.keys[one] = key; ask({ t: 'pad', do: 'keys', keys: { [one]: key } }); one = ''; draw(); }
    // For whoever walks through it with a keyboard: a press that is short.
    else if (!e.detail && g) { if (edits) { one = g; draw(); } else { O.click(g); changed(); setTimeout(changed, 150); } } else if (!e.detail && b.matches('.g-exit')) close();
  });
  box.addEventListener('keydown', e => { if (!['gps', 'gpt', 'gpm'].includes(e.target.id)) return; slider = e.target.id; const n = { ArrowLeft: -5, ArrowDown: -5, ArrowRight: 5, ArrowUp: 5 }[e.key]; if (!n) return; e.preventDefault(); slideTo(level() + n); slid(); });

  /* ---- opening and leaving it ---- */
  function open() {
    wentTo = S.view; if (typing()) closeType(); closeSheet(); if (S.view === 'scr') go('pad'); asks = edits = false; one = word = wrong = ''; wordOver = player = 0; O.clear(); box.hidden = false; app.inert = true; document.documentElement.classList.add('gaming');
    if (store.get('tilt', '')) tiltOn(); host.awake(true); host.sideways(true); ask({ t: 'pad', do: 'open' }); draw(); last = ''; push(true); clearInterval(beat); beat = setInterval(() => { if (document.hidden) return; push(true); tell(); }, BEAT);
  }
  function close() {
    if (box.hidden) return; clearTimeout(leaves); clearInterval(beat); tiltOff(); O.clear(); if (live) send('G'); box.hidden = true; box.innerHTML = ''; app.inert = false; document.documentElement.classList.remove('gaming'); host.sideways(false); awakeAgain(); go(wentTo);
  }
  /* Android's gesture for back, and Esc: first whatever lies on the pad, then a word about how to leave, and only the second time in a row out of it. */
  function backs() {
    if (box.hidden) return false; if (one) DO.one(); else if (asks) DO.asks(); else if (edits) DO.edits(); else if (now() - back < 3000) close(); else { back = now(); note(t('gpExit'), 3000); } return true;
  }
  on.pad = v => {
    if (v.keys) { set = { keys: v.keys, speed: slides < 0 ? v.speed : set.speed, xbox: v.xbox }; if (kind === 'x' && v.xbox === false) { kind = 'k'; store.set('pad', kind); last = ''; } if (slides < 0) draw(); }
    if (v.on) { wrong = ''; player = v.n || 0; tell(); } if (v.no) { wrong = { taken: 'gpTaken', full: 'gpFull', none: 'gpPadNo' }[v.no] || ''; tell(); }
  };
  const alone = on.barred; on.barred = () => { if (box.hidden) return alone(); note(t('gpAdmin'), 6000); };
  // A phone that is put away or loses its line holds nothing.
  document.addEventListener('visibilitychange', () => { if (box.hidden) return; if (document.hidden) { O.clear(); push(true); } else { host.awake(true); last = ''; } }); addEventListener('blur', () => { if (!box.hidden) letGo(); });
  after('state', () => { if (box.hidden) return; if (live) { last = ''; ask({ t: 'pad', do: 'open' }); } else O.clear(); draw(); });
  let size = ''; const sized_ = () => { const s = innerWidth + '×' + innerHeight; if (s !== size) { size = s; O.clear(); draw(); } }; addEventListener('resize', sized_);
  return { open, close, backs, draw, get open_() { return !box.hidden; } };
})();
