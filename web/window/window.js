/* ---- the main window ----
   Above: who is connected, or how to add a device (add.js), and whatever has to be asked first. Below: three tabs, each in a file of its own. Everything shown follows from `st`,
   which the program sends anew with every change. */
const pc = $('pc');
let st = null, at = 0;      // the state, and when it came
let tab = 'devs', had = 0;
const tell = o => program.tell(o);
const nameOf = n => n === 'Phone' ? t('phone') : n;      // a phone that did not say what it is
const listed = (...l) => l.filter(Boolean).join({ ja: '、', zh: '，' }[LANG.slice(0, 2)] || ', ');

function render() {
  if (!st) return;
  LANG = st.lang;
  document.documentElement.lang = LANG;
  paint();
  change(st.skin, () => { skinSay('state', st); fitted = ''; fit(); });      // another theme has other letters
  const now = st.phones.length;
  if (now > had) adding.done();       // somebody has just connected: that is what they came for
  had = now;
  const q = question();
  renderAlert(q);
  renderTop(q);
  renderTabs(q);
  adding.render(q);
  tick();
  fit();
  skinSay('state', st);
}
/* Everything in the sky shrinks a little until it fits: some languages need more words than others, and a notice takes room as well. */
let fitted = '';
function fit() {
  const top = $('top'), is = [innerWidth, innerHeight, LANG, SKIN, pc.className, $('say').textContent, $('alert').textContent, $('alert').hidden].join('|');
  if (is === fitted) return;
  fitted = is;
  const told = $('alert').offsetHeight, px = (e, ...l) => l.reduce((n, k) => n + parseFloat(getComputedStyle(e)[k]), 0);
  const room = top.clientHeight - px(top, 'paddingTop', 'paddingBottom') - (told && told + px($('alert'), 'marginTop'));
  /* First everything stays and shrinks a little. Where that is not enough, what is not needed goes. */
  const fits = (tight, least) => {
    top.classList.toggle('tight', tight);
    for (let k = 100; k >= least; k -= 3) {
      top.style.setProperty('--k', k / 100);
      if ($('say').offsetHeight <= room) return true;
    }
    return false;
  };
  // With animations switched off every change takes a hundredth of a second (base.css), and what is measured before that is the old size.
  top.classList.add('fits');
  fits(false, 88) || fits(true, 70);
  top.classList.remove('fits');
}
addEventListener('resize', fit);
function renderTop(q) {
  const on = st.phones.length > 0, add = !q && adding.shown(), added = !q && adding.added();
  $('answer').hidden = !q && !added;
  $('acts').hidden = !!q || add || !!added;
  if (q) [$('yes').textContent, $('no').textContent] = [q.yes || '', q.no || ''];
  if (added) $('yes').textContent = t('ok');
  $('yes').hidden = !(added || q && q.yes);
  $('no').hidden = !(q && q.no);
  const looks = [on ? 'on' : 'off', q ? 'asks' : added ? 'added' : add ? 'adds' : '', q && q.n ? 'digits' : '', q && q.qr ? 'qr' : '', q && q.to ? 'whom' : 'tab-' + tab, notice && 'told'].filter(Boolean).join(' ');
  if (pc.className !== looks) { pc.className = looks; skinSay('size'); }
  $('head').textContent = q ? q.head : added ? t('added') : add ? t(on ? 'add' : 'none') : t('on');
  $('head').classList.toggle('long', !!q && q.head.length > 40);
  $('sub').hidden = add;
  fill($('sub'), q ? esc(q.sub) : added ? esc(t('addedB', added)) : here().map(who).join(''));
  if (q && q.n) $('dig').textContent = q.n;
}
/* Who is connected: four at most, the rest as a number. */
const here = () => st.phones.length <= 4 ? st.phones : [...st.phones.slice(0, 3), { name: '+' + (st.phones.length - 3), more: true }];
function who(p) {
  if (p.pc) return `<span class="who by">${esc(t('by', p.name))}</span>`;
  const more = listed(' ', p.ms && t('delay', p.ms), p.live && t('looks')).slice(1);      // it begins with a comma, right behind the name
  return `<span class="who"><i>${esc(nameOf(p.name))}</i><span>${esc(more)}</span></span>`;
}

/* ---- questions ----
   What the upper half asks instead: whether to let somebody in who is not in this house, whether this network is one's own, for which device a file is. */
const inShort = (s, n) => { const l = [...s]; return l.length > n ? l.slice(0, n - 14).join('') + '…' + l.slice(-13).join('') : s; };      // the end of a name says what kind of file it is
function question() {
  const a = st.remote && st.remote.ask;
  if (a) return knocks(a);
  const mine = adding.question();
  if (mine) return mine;
  if (st.net === 'ask') return { head: t('netT'), sub: t('netB'), yes: t('yes'), no: t('no'), go: v => tell({ t: 'net', v }) };
  return st.ask ? forWhom(st.ask) : null;
}
/* Somebody comes for the first time, or was taken off the list and asks to come back, or it is another PC. */
function knocks(a) {
  const say = v => tell({ t: 'allow', v, n: a.n });
  if (a.waits) return waits(a.name, a.n, () => say(false));
  const [head, sub, no] = a.pc ? ['pairT', 'pairC', 'refuse'] : a.back ? ['begT', 'begB', 'refuse'] : ['farAsk', 'farAskB', 'deny'];
  return { head: t(head, nameOf(a.name)), sub: t(sub, nameOf(a.name)), n: a.n, yes: t(a.pc || a.back ? 'agree' : 'allow'), no: t(no), go: say };
}
/* Two PCs, and nobody at the other one has said yes yet: the digits stay for whoever still has to compare them. */
const waits = (name, n, stop) => ({ head: t('pairT', name), sub: t('pAsk'), n, no: t('stop'), go: stop });
function forWhom(a) {
  const go = () => tell({ t: 'to', id: null }), no = t('cancel');
  if (!a.to.length) return { head: t('none'), sub: t('toNone'), qr: true, no, go };
  return { head: t('to'), sub: a.n > 1 ? t('more', inShort(a.name, 34), a.n - 1) : inShort(a.name, 60), to: a.to, no, go };
}
$('yes').onclick = () => { const q = question(); if (q) q.go(true); else adding.done(); };
$('no').onclick = () => { const q = question(); if (q) q.go(false); };
/* Which device gets it: the one that was used last is on top and only waits for Enter. */
let chosen = '';
function choices(q) {
  const is = q && q.to ? JSON.stringify([st.ask.name, st.ask.n, q.to.map(d => [d.id, d.name, d.on])]) : '';
  if (is === chosen) return;
  chosen = is;
  if (!is) return;
  $('tol').innerHTML = q.to.map(d => `<button class="dev${d.on ? ' on' : ''}" data-d="${esc(d.id)}"><i class="dk">${icon(d.tablet ? 'tablet' : 'phone', 22)}</i><span class="dn"><b>${esc(d.name)}</b><span>${esc(d.on ? t('on') : t('s-later', d.name))}</span></span></button>`).join('');
  const l = $$('#tol button');
  l.forEach(b => { b.onclick = () => tell({ t: 'to', id: b.dataset.d }); });
  arrows($('tol'), 1);
  setTimeout(() => l[0].focus({ focusVisible: true }), 0);
}

/* ---- notices: one thing at a time, but what ends the session can always be stopped ---- */
let notice = '';
function renderAlert(q) {
  const on = st.phones.length > 0, wall = (st.wall === 'blocked' || (st.wall === 'closed' && performance.now() > 12000)) && !on;
  notice = st.power ? 'power' : q || adding.busy() ? '' : wall ? 'wall' : st.net === 'no' ? 'net' : st.remote && st.remote.old ? 'old' : '';
  $('alert').hidden = !notice;
  $('alert').className = notice === 'power' ? 'calm' : '';
  $('alertb').textContent = notice && t({ power: 'cancel', wall: 'fix', net: 'netYes', old: 'farGet' }[notice]);
  if (notice !== 'power') $('alertt').textContent = notice && t({ wall: 'wall', net: 'netNo', old: 'farOld' }[notice]);
}
$('alertb').onclick = () => tell({ power: { t: 'cancel' }, wall: { t: 'wall' }, net: { t: 'net', v: true }, old: { t: 'get' } }[notice]);
function tick() {
  if (!st || !st.power) return;
  $('alertt').textContent = t({ sleep: 'sleeps', restart: 'restarts' }[st.power.do] || 'ends', span(Math.max(0, st.power.left - (performance.now() - at))));
}

/* ---- the tabs ---- */
function renderTabs(q) {
  for (const b of $$('#tabs [role=tab]')) {
    const on = b.dataset.n === tab;
    b.textContent = t({ devs: 'tDevs', files: 'tFiles', set: 'tSet' }[b.dataset.n]);
    b.setAttribute('aria-selected', on);
    b.tabIndex = on ? 0 : -1;
  }
  devices.render();
  files.render();
  settings.render();
  choices(q);
}
function show(n, focus) {
  tab = n;
  settings.langs(false);
  render();
  if (focus) $('t-' + n).focus();
}
$$('#tabs [role=tab]').forEach(b => { b.onclick = () => show(b.dataset.n); });
$('tabs').addEventListener('keydown', e => {
  const all = ['devs', 'files', 'set'], n = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
  if (n && e.target.role === 'tab') { e.preventDefault(); show(all[(all.indexOf(tab) + n + 3) % 3], true); }
});
/* The arrows go through the buttons of a list. `wide`: how many stand side by side. */
function arrows(list, wide) {
  list.onkeydown = e => {
    const n = { ArrowDown: wide, ArrowUp: -wide, ArrowRight: 1, ArrowLeft: -1 }[e.key], all = $$('button', list), i = all.indexOf(document.activeElement);
    if (!n || i < 0) return;
    e.preventDefault();
    (all[i + n] || all[i]).focus();
  };
}
/* A button that asks once more. Without the second click it soon looks as before. `key` says which one it is, as the buttons are made anew all the time. */
const sure = { of: '', timer: 0,
  is: key => sure.of === key,
  ask(key, go) {
    clearTimeout(sure.timer);
    if (sure.of === key) { sure.of = ''; go(); return; }
    sure.of = key;
    sure.timer = setTimeout(sure.calm, 4000);
    render();
  },
  calm() { if (sure.of) { sure.of = ''; render(); } },
};
addEventListener('keydown', e => {
  if (e.key !== 'Escape' || !st) return;
  const q = question();
  if (q && q.to) return tell({ t: 'to', id: null });
  if (sure.of) return sure.calm();
  if (!devices.closeMenu() && !settings.close() && !q) adding.cancel();
});

/* Files that are dropped here, whichever tab is open. A page never learns where they are, so it hands them on unseen to the program around it. */
(() => {
  const out = window.chrome && chrome.webview;
  if (!out || !out.postMessageWithAdditionalObjects) return;
  let k = 0;
  const some = e => [...e.dataTransfer.types].includes('Files');
  function over(on) {
    $('dropz').hidden = !on;
    clearTimeout(k);
    if (on) k = setTimeout(over, 500, false);
  }
  addEventListener('dragover', e => { if (!some(e)) return; e.preventDefault(); e.dataTransfer.dropEffect = 'copy'; over(true); });
  addEventListener('drop', e => {
    if (!some(e)) return;
    e.preventDefault();
    over(false);
    if (e.dataTransfer.files.length) out.postMessageWithAdditionalObjects('files', e.dataTransfer.files);
  });
})();
$('send').onclick = () => tell({ t: 'pick' });

/* ---- what the program says ---- */
function heard(v) {
  if (v.t === 'state') { st = v; at = performance.now(); render(); }
  if (!st) return;
  if (v.t === 'sends') { st.sends = v.l; files.render(); }
  if (v.t === 'ms') { st.phones.forEach((p, i) => { if (v.l[i]) p.ms = v.l[i]; }); render(); }
  if (v.t === 'failed') devices.failed(v);
  if (v.t === 'mated') adding.mated(v.id);
  if (v.t === 'here') devices.said(v.id, 'here');
}
function connect() {
  program.open(heard, ever => {
    if (ever) return setTimeout(connect, 400);
    document.body.innerHTML = `<div id="gone" class="sky">${cookie('ckl', 120)}${esc(t('gone'))}</div>`;
  });
}
setInterval(tick, 500);
/* How fast the phones answer; and the PC looks whether the code has had its time. */
setInterval(() => { if (st && !document.hidden) tell({ t: 'ms', soon: !!(st.remote && st.remote.soon) }); }, 2000);
$('stars').innerHTML = '<svg>' + [[2.6, 24, 1.2], [18, 6, 1], [31, 12, 1.4], [47, 7, 1], [58, 24, 1.2], [63, 9, .9], [93, 8, 1.3], [97, 38, 1], [60, 58, 1.1], [3, 62, 1], [52, 78, .9], [95, 70, .9]].map(([x, y, r]) => `<circle cx="${x}%" cy="${y}%" r="${r}" fill="#efd7a8" opacity="${.25 + r * .2}"/>`).join('') + '</svg>';
const themeFile = p => Promise.resolve(p + '?v=%BUILD%');
draw();
change(THEMES.map(k => k.id).find(k => page.classList.contains(k)));
fontsReady(() => { skinSay('size'); if (st) render(); });
/* What was measured in borrowed letters is measured again in its own. */
document.fonts.addEventListener('loadingdone', () => { fitted = ''; if (st) fit(); });
page.dataset.live = 1;
connect();
