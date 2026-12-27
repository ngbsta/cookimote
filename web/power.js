/* ---- sleep, restart and shut down ---- */
let W = null, wAt = 0, wAll = 1, wMin = clamp(+store.get('min', 60) || 60, 1, 1439), wShown = false, eaten = 0;
const wLeft = () => W ? Math.max(0, W.left - (now() - wAt)) : 0;
on.power = v => { const was = W; W = v.p; wAt = now(); if (W && (!was || W.left > was.left + 2000)) wAll = W.left; if (!W) wShown = false; drawPower(); const crumbs = eaten + 480 - now(); if (crumbs > 0) setTimeout(() => { if (pwOpen()) powerSheet(); }, crumbs); else if (pwOpen()) powerSheet(); };      // the crumbs get a moment before the sheet changes
const pwOpen = () => app.classList.contains('sheet') && !!$('pwbox');     // the old content stays in the sheet after it closes
function drawPower() {
  const e = $('pwc'), l = wLeft(), show = !!(W && W.timer); e.hidden = !show;
  if (show) { e.querySelector('span').innerHTML = cookie('ch' + clamp(Math.floor((1 - l / wAll) * 4), 0, 3), 26); e.querySelector('b').textContent = span(l); }
  const b = $('pwleft'); if (b && W) b.textContent = t({ sleep: 'willSleep', restart: 'willAgain', hibernate: 'willDeep', signout: 'willSign' }[W.do] || 'willShut', span(l));
  if (LAY) LAY.timer();
}
const drawEnd = () => { const e = $('pwend'); if (e) e.textContent = when('shutAt', new Date(Date.now() + wMin * 60000)); };      // the time the ring leads to
setInterval(() => {
  if (pwOpen()) drawEnd();
  if (!W) return;
  drawPower();
  if (W.timer && wLeft() < 60000 && !wShown && live && !document.hidden) { wShown = true; if (!pwOpen()) powerSheet(); }
}, 500);
/* The timer's ring: the cookie runs round it, one round is an hour. A finger on the ring takes the cookie there, and
   going on past the top adds the next hour, or takes one away. The two buttons beside it add and take whole hours. */
const DAY = 1439;
function ring(e, set) {
  const R = 74, C = 2 * Math.PI * R, arc = e.querySelector('.arc'), knob = e.querySelector('.ck'), less = $('pwless'), plus = $('pwplus'), dur = $('pwdur');
  let raw = 0, last = 0, told = 0;
  const show = () => {
    const m = wMin % 60, h = Math.floor(wMin / 60);
    arc.style.strokeDasharray = `${C * m / 60} ${C}`; arc.style.opacity = m ? 1 : 0; e.classList.toggle('lap', h > 0); knob.style.setProperty('--a', m * 6 + 'deg');
    dur.innerHTML = [h && ['hours', h], (m || !h) && ['mins', m]].filter(Boolean).map(([k, n]) => esc(t(k, n)).replace(/^(\d+) (.*)$/, '<span><b>$1</b> $2</span>')).join('');
    e.setAttribute('aria-valuenow', wMin); e.setAttribute('aria-valuetext', duration(wMin)); less.disabled = wMin <= 60; plus.disabled = wMin > DAY - 60;
  };
  const to = m => { m = clamp(m, 1, DAY); if (m === wMin) return; wMin = m; set(); show(); if (now() - told > 45) { told = now(); buzz(); } };
  const turn = v => { const r = e.getBoundingClientRect(), x = v.clientX - r.left - r.width / 2, y = v.clientY - r.top - r.height / 2; return { m: (Math.atan2(x, -y) / Math.PI * 30 + 60) % 60, far: Math.hypot(x, y) / r.width * 176 }; };
  const near = d => ((d + 90) % 60) - 30;      // the short way round
  const down = v => {
    const p = turn(v); if (p.far < 50) return false;
    const d = near(p.m - wMin % 60); last = p.m; raw = wMin;
    if (Math.abs(d) > 3) { raw = Math.floor(wMin / 60) * 60 + p.m; to(Math.round(raw)); }      // beside the cookie: it comes to the finger, within the same hour
    e.classList.add('on');
  };
  const move = v => { const p = turn(v); raw += near(p.m - last); last = p.m; if (Math.abs(raw - wMin) > .65) to(Math.round(raw)); };      // a little past the half, so that lifting the finger changes nothing
  const up = () => { e.classList.remove('on'); store.set('min', wMin); };
  slide(e, down, move, up);
  e.addEventListener('keydown', v => { const d = { ArrowUp: 1, ArrowRight: 1, ArrowDown: -1, ArrowLeft: -1, PageUp: 10, PageDown: -10 }[v.key]; if (d) { v.preventDefault(); to(wMin + d); store.set('min', wMin); } });
  for (const [b, d] of [[less, -60], [plus, 60]]) b.onclick = () => { to(wMin + d); store.set('min', wMin); };
  show();
}
const soonHtml = () => W ? `<div class="soon">${cookie('ch' + clamp(Math.floor((1 - wLeft() / wAll) * 4), 0, 3), 54)}<div><b id="pwleft"></b>${W.timer ? `<small>${esc(when('at', new Date(Date.now() + wLeft())))}</small>` : ''}</div><button class="btn main" id="pwno">${esc(t('keep'))}</button></div>` : '';
const eatHtml = (what, name, more) => `<button class="eat" data-do="${what}">${cookie('ch0', 54)}<span><b${name ? '' : ' id="pwend"'}>${name && esc(t(name))}</b>${more ? `<small>${esc(t(more))}</small>` : ''}</span></button>`;
const againHtml = more => eatHtml('restart', 'again', info.boot ? (info.boot === 'hand' ? 'bootHand' : 'bootAsk') : more);
/* What is wanted less often. The lock says before somebody holds it that no phone opens it again. */
const lessHtml = more => `<div class="eats less">${eatHtml('lock', 'lock', 'lockN')}${eatHtml('signout', 'signOut', more)}${info.deep ? eatHtml('hibernate', 'deepS', more) : ''}</div>`;
const dialHtml = () => `<div class="dial"><button class="btn" id="pwless">−${esc(t('hours', 1))}</button><div id="pwring" role="slider" tabindex="0" aria-valuemin="1" aria-valuemax="${DAY}" data-a="pick"><svg viewBox="-88 -88 176 176"><circle class="way" r="74"/>${[...Array(12)].map((_, i) => `<circle class="dot" r="1.7" cy="-74" transform="rotate(${i * 30})"/>`).join('')}<circle class="arc" r="74" transform="rotate(-90)"/></svg>${cookie('ckb', 34)}<span id="pwdur"></span></div><button class="btn" id="pwplus">+${esc(t('hours', 1))}</button></div>`;
const pwFar = () => info.road === 'far' ? `<p class="note">${esc(t('pwFar'))}</p>` : '';
function powerSheet() {
  if (LAY) return LAY.power();
  sheet(() => `<div id="pwbox"></div><h2>${esc(t('pwT'))}</h2>${pwFar()}${soonHtml()}
    <div class="eats">${eatHtml('sleep', 'sleep', 'hold')}${eatHtml('off', 'shut', 'hold')}
    ${againHtml('hold')}
    <div class="timer">${eatHtml('timer', '', 'hold')}${dialHtml()}</div></div>${lessHtml('hold')}<p class="foot">${esc(t('unsaved'))}</p>`, bindPower, null, 'power');
}
function bindPower(b) {
  if ($('pwring')) ring($('pwring'), drawEnd);
  drawEnd(); drawPower();
  if ($('pwno')) $('pwno').onclick = () => { buzz(); ask({ t: 'power', do: 'cancel' }); toast(t('kept')); };
  $$('.eat', b).forEach(e => {
    let n = 0, k = 0; const use = e.querySelector('use'), face = i => use.setAttribute('href', '#ch' + i);
    const stop = () => { clearInterval(k); k = 0; n = 0; e.classList.remove('go'); face(0); };
    press(e, () => { if (!live) return; buzz(); e.classList.add('go'); n = 0; k = setInterval(() => { n++; if (n < 5) { face(n); buzz(); } if (n === 4) { stop(); face(4); eaten = now(); setTimeout(() => face(0), 500); ask({ t: 'power', do: e.dataset.do, min: wMin }); } }, 280); }, () => { if (k) stop(); });
  });
}
after('info', v => on.power({ p: v.power }));
on.boot = v => { info.boot = v.v; if (pwOpen()) powerSheet(); };
after('bye', v => { if (v.why === 'failed') toast(t('pwFail'), true); });
