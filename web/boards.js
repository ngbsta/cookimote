/* ---- an open remote ----
   It stands in the place of a tab until somebody closes it, also while another tab is looked at. What is on it and what its buttons do is the business of core/board.js and of the PC; here it is put into
   the page and pressed. S.board: which one it is. S.back: where one comes to when it is closed, the tab that was looked at last. */
Object.assign(view, {
  boards() { store.set('boards', boards.list); drawMenu(); drawKey(); if (S.board && boards.list.length && !boards.find(S.board)) closeBoard(); },
  board: () => drawBoard(),
  items(l) { const e = $$('#board .b-list')[0]; if (!e) return; e.insertAdjacentHTML('beforeend', l.map(itemHtml).join('')); liven(e); bindItems(e, l, boards.said); boardWas = boardHtml(boards.said); endOf(e); },
  part: k => ({ box: textHtml, clip: panesHtml }[k] || String)(''),
});
boards.list = store.get('boards', []); boards.id = S.board || '';      // so that everything is in its place before the PC has said anything
const boardSeen = () => live && !document.hidden && shows('board');
function openBoard(id) {
  if (S.view !== 'board') S.back = S.view; S.board = id; editing = false; boards.see(true); boards.open(id); if (!LAY) closeSheet(); go('board'); drawKey(); drawMenu();      // a layout may show it where the menu was
}
function closeBoard() { if (boards.said && boards.said.back) act(boards.letter('top')); S.board = ''; boards.open(''); if (S.view === 'board') go(S.back || 'pad'); drawKey(); drawMenu(); save(); }
/* What a button opens here. */
const OPENS = { outs: () => askOuts() };
const opens = k => { if (OPENS[k]) OPENS[k](); else openBoard(k); };

let boardWas = '';
function drawBoard() {
  const v = boards.said, b = boards.find(S.board), e = $('board'); if (!v || !b) { boardWas = e.textContent = ''; $('bed').hidden = $('bup').hidden = true; $('bto').textContent = b ? b.text : ''; $('bsay').textContent = ''; return; }
  // On top stands where the buttons go: what the remote is called is said by the button of the menu. A layout without that button says both.
  const to = v.to || v.head, many = v.all.length > 1; $('bto').innerHTML = `<b>${esc(LAY && !v.back ? b.text : to)}</b>${many ? icon('drop', 15) : ''}`; $('bto').disabled = !many; $('bsay').textContent = LAY ? v.to : ''; $('bsay').setAttribute('aria-label', v.clock ? t('clockB') : '');
  $('bed').hidden = !v.own; $('bup').hidden = !v.back; clockIs(v); const is = boardHtml(v); if (is === boardWas) return liven(e); const typed = $$('[data-find]', e)[0], find = same_(e, v) && typed ? typed.value : ''; const same = boardWas && e.dataset.of === v.id, y = e.scrollTop; boardWas = is; e.dataset.of = v.id; e.innerHTML = is; liven(e); bindBoard(e, v); if (find) { const f = $$('[data-find]', e)[0]; f.value = find; f.oninput(); } e.scrollTop = same ? y : 0;
}
const same_ = (e, v) => e.dataset.of === v.id;
/* What has changed since the page was made. */
function liven(e) {
  $$('[data-l]', e).forEach(x => { const s = lively[x.dataset.l]; if (x.textContent !== s) x.textContent = s; });
  $$('[data-m]', e).forEach(x => x.style.setProperty('--v', (lively[x.dataset.m].match(/\d+/) || [0])[0]));
}
/* The pictures of programs, each when it comes into sight. */
const picSeen = new IntersectionObserver(l => l.forEach(({ isIntersecting: yes, target: x }) => {
  if (!yes) return; picSeen.unobserve(x);
  way.src(`/program?id=${x.dataset.pic}`).then(u => { const i = new Image(); i.alt = ''; i.onload = () => x.replaceChildren(i); i.src = u; }, () => {});
}), { rootMargin: '200px' });
const plain = s => s.toLocaleLowerCase(LANG).normalize('NFD').replace(/\p{M}/gu, '');
function bindList(e, v) {
  const row = v.rows.find(r => r.row === 'list'); if (!row) return; bindItems(e, row.items, v); endOf(e);
  const f = $$('[data-find]', e)[0];
  if (f) f.oninput = () => { const s = plain(f.value.trim()); let n = 0; $$('.b-item', e).forEach(x => { const is = plain(x.textContent).includes(s); x.hidden = !is; n += is; }); const l = $$('.b-list', e)[0]; l.classList.toggle('nobody', !n); };
}
/* The rest of a long list is asked for before somebody comes to the end of this piece. */
const endSeen = new IntersectionObserver(l => { if (l.some(x => x.isIntersecting)) boards.more(); }, { rootMargin: '900px' });
function endOf(e) { endSeen.disconnect(); const l = $$('.b-item', e).at(-1); if (l) endSeen.observe(l); }
function bindItems(e, l, v) {
  const row = v.rows.find(r => r.row === 'list'), of = new Map(l.map(i => [i.v, i]));
  $$('.b-item', e).forEach(x => {
    const it = of.get(x.dataset.v); let k = 0; if (!it) return;
    if (it.more) { x.onclick = () => { buzz(); boards.item = boards.item === it.v ? '' : it.v; drawBoard(); }; return; }
    x.onclick = () => { buzz(); act(boards.letter(it.id, it.v)); };
    // Held for a while it says what else can be done with it.
    if (row.keep) { const off = () => { if (k > 0) { clearTimeout(k); k = 0; } }; x.addEventListener('touchstart', () => { k = setTimeout(() => { k = -1; buzz(); }, 550); }, { passive: true }); x.addEventListener('touchend', v => { if (k !== -1) return; k = 0; v.preventDefault(); keepIt(it, row.keep); }); for (const w of ['touchmove', 'touchend', 'touchcancel']) x.addEventListener(w, off, { passive: true }); x.oncontextmenu = c => { c.preventDefault(); if (!('ontouchstart' in window)) keepIt(it, row.keep); }; }
  });
  $$('.b-more [data-b]', e).forEach(x => {
    const b = l.flatMap(i => i.more || []).find(w => w.v === x.dataset.v).buttons.find(y => y.id === x.dataset.b), go = () => act(boards.letter(b.id, x.dataset.v));
    if (b.hold) holdFor(x, b.hold, go); else x.onclick = () => { buzz(); go(); };
  });
  $$('[data-pic]', e).forEach(x => picSeen.observe(x));
}
function keepIt(it, says) { sheet(() => `<h2 class="fname">${esc(it.text)}</h2><button class="btn main wide" id="ok">${esc(says)}</button>`, () => { $('ok').onclick = () => { buzz(); act(boards.letter('fav', it.v)); chosen(); }; }, null, 'keep'); }
/* Something that cannot be taken back: the finger has to stay on it. A short tap says why. */
function holdFor(e, says, go) {
  let k = 0; const off = () => { clearTimeout(k); if (k > 0) toast(says, true, 4000); k = 0; e.classList.remove('hold'); };
  press(e, () => { buzz(); e.classList.add('hold'); k = setTimeout(() => { k = 0; e.classList.remove('hold'); buzz(); go(); }, 1100); }, off);
}
function bindSlides(e, v) {
  $$('[data-s]', e).forEach(x => {
    const r = v.rows.find(y => y.id === x.dataset.s), says = x.nextElementSibling; let now_ = r.v / 100, t = 0;
    const tell = () => { t = 0; act(boards.letter(r.id, Math.round(now_ * 100))); };
    // The monitor takes its time, so it hears of it now and then only, and of the last place in any case.
    slider(x, () => now_, p => { now_ = p; says.textContent = pct(Math.round(p * 100)); if (!t) t = setTimeout(tell, 140); }, () => {});
  });
}
/* The time since the slides began. It goes on while something else is looked at, and begins anew with a tap. */
let talkFrom = store.get('talkFrom', 0);
function clockIs(v) {
  const was = talkFrom; if (!v.clock) talkFrom = 0; else if (!talkFrom) talkFrom = Date.now(); if (talkFrom !== was) store.set('talkFrom', talkFrom);
  $('bsay').disabled = !talkFrom; showClock();
}
const ran = () => { const s = Math.max(0, Math.floor((Date.now() - talkFrom) / 1000)), two = n => String(n).padStart(2, '0'); return (s >= 3600 ? Math.floor(s / 3600) + ':' : '') + two(Math.floor(s / 60) % 60) + ':' + two(s % 60); };
function showClock() { if (talkFrom) $('bsay').textContent = ran(); }
setInterval(() => { if (talkFrom && boardSeen()) showClock(); }, 500);
$('bsay').onclick = () => { if (!talkFrom) return; buzz(); talkFrom = Date.now(); store.set('talkFrom', talkFrom); showClock(); };
/* The laser: the program draws a dot where the pointer is, and a finger moves it here. */
let lasers = false, flip = () => {};
function bindLaser(e, v) {
  const b = $$('[data-points]', e)[0], n = $$('.b-note', e)[0]; if (!b || !n) { lasers = false; return; }
  let x = 0, y = 0;
  const show = () => { b.setAttribute('aria-pressed', lasers); b.classList.toggle('main', lasers); n.classList.toggle('dot', lasers); n.dataset.says = lasers ? t('laserB') : ''; };
  slide(n, c => { if (!lasers) return false; [x, y] = [c.clientX, c.clientY]; }, c => { movePointer(c.clientX - x, c.clientY - y, 16); [x, y] = [c.clientX, c.clientY]; }, () => {});
  flip = () => { lasers = !lasers; show(); }; show();
}
function bindBoard(e, v) {
  bindList(e, v); bindSlides(e, v);
  const still = e.scrollHeight <= e.clientHeight + 1, all = v.rows.flatMap(r => r.buttons || []);
  $$('.b-keys:not(.b-more *) [data-b], .b-ring [data-b]', e).forEach(x => {
    const b = all.find(a => a.id === x.dataset.b), go = () => { act(boards.letter(b.id, b.v)); if (b.points) flip(); }; if (!b) return;
    if (b.opens) x.onclick = () => { buzz(); opens(b.opens); };
    else if (b.sure) twice(x, x.querySelector('span'), b.sure, go);
    else if (b.hold) repeat(x, go, 110);
    // As soon as the finger is there, like every key. In something that scrolls it may only be on its way.
    else if (still) press(x, () => { buzz(); go(); });
    else x.onclick = () => { buzz(); go(); };
  });
  bindLaser(e, v);
  $$('[data-f]', e).forEach(f => { f.onkeydown = k => { if (k.key !== 'Enter' || k.isComposing) return; k.preventDefault(); const s = f.value.trim(); if (!s) return; buzz(); act(boards.letter(f.dataset.f, s)); f.value = ''; f.blur(); }; });
  if (e.querySelector('.words')) bindBox(e); else if (e.querySelector('[data-clip]')) bindClip(e);
}
/* What cannot be undone asks once more, on the button itself. */
function twice(e, says, sure, go) {
  let k = 0; const was = says.textContent, off = () => { e.classList.remove('sure'); says.textContent = was; };
  e.onclick = () => { buzz(); clearTimeout(k); if (e.classList.contains('sure')) { off(); return go(); } e.classList.add('sure'); says.textContent = sure; k = setTimeout(off, 3500); };
}
/* Several programs of its kind are open: which one? */
$('bto').onclick = () => {
  const v = boards.said; if (!v) return; buzz();
  sheet(() => `<h2>${esc(t('sources'))}</h2>${v.all.map((n, i) => `<button class="pick" data-n="${i}">${esc(n)}${n === v.to ? icon('check', 22) : ''}</button>`).join('')}`, e => $$('.pick', e).forEach(x => { x.onclick = () => { buzz(); boards.choose(v.all[x.dataset.n]); chosen(); }; }), null, 'programs');
};
$('bed').onclick = () => { buzz(); makeRemote(S.board); };
/* One folder up. Android's gesture for back and Esc do the same. */
const boardUp = () => { const is = boards.said && boards.said.back; if (is) act(boards.letter('up')); return is; };
$('bup').onclick = () => { buzz(); boardUp(); };
$('bx').onclick = () => { buzz(); closeBoard(); };
on.started = v => { if (!v.ok) toast(t('startNo'), true); }; on.faved = v => toast(t(v.ok ? 'favIn' : 'favNo'), !v.ok);
on.missed = v => toast(t('winNoFront'), true);
/* The PC forgets what is open with every connection, and it does not look at its windows for somebody who looks elsewhere. */
const boardNow = () => boards.see(boardSeen()), beginBoards = () => { boards.seen = boardSeen(); boards.menu = menuSeen(); boards.begin(LANG); };
after('view', () => { boardNow(); drawKey(); }); after('state', boardNow); document.addEventListener('visibilitychange', boardNow);
on.win = v => { if (!v.ok) toast(t(v.do === 'front' ? 'winNoFront' : 'winNo'), true); };
/* The lock screen and the question for an administrator's permission belong to Windows alone. */
on.shut = v => { if (v.v) toast(t(v.v === 'lock' ? 'lockT' : 'uacT') + '. ' + t(v.v === 'lock' ? 'lockB' : 'uacB'), true, 9000); };
/* A window of an administrator: Windows drops whatever the phone sends there. */
on.barred = () => toast(t('barred'), true, 9000, [t('winOther'), () => openBoard('tasks')]);
