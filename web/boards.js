/* ---- an open remote ----
   It stands in the place of a tab until somebody closes it, also while another tab is looked at. What is on it and what its buttons do is the business of core/board.js and of the PC; here it is put into
   the page and pressed. S.board: which one it is. S.back: where one comes to when it is closed, the tab that was looked at last. */
Object.assign(view, {
  boards() { store.set('boards', boards.list); drawMenu(); drawKey(); if (S.board && boards.list.length && !boards.find(S.board)) closeBoard(); },
  board: () => drawBoard(),
  part: k => ({ box: textHtml, clip: panesHtml }[k] || String)(''),
});
boards.list = store.get('boards', []); boards.id = S.board || '';      // so that everything is in its place before the PC has said anything
const boardSeen = () => live && !document.hidden && shows('board');
function openBoard(id) {
  if (S.view !== 'board') S.back = S.view; S.board = id; editing = false; boards.see(true); boards.open(id); if (!LAY) closeSheet(); go('board'); drawKey(); drawMenu();      // a layout may show it where the menu was
}
function closeBoard() { S.board = ''; boards.open(''); if (S.view === 'board') go(S.back || 'pad'); drawKey(); drawMenu(); save(); }
/* What a button opens here. */
const OPENS = { outs: () => askOuts(), wins: () => askWins() };
const opens = k => { if (OPENS[k]) OPENS[k](); else openBoard(k); };

let boardWas = '';
function drawBoard() {
  const v = boards.said, b = boards.find(S.board), e = $('board'); if (!v || !b) { boardWas = e.textContent = ''; $('bto').textContent = b ? b.text : ''; $('bsay').textContent = ''; return; }
  // On top stands where the buttons go: what the remote is called is said by the button of the menu. A layout without that button says both.
  const to = v.to || v.head, many = v.all.length > 1; $('bto').innerHTML = `<b>${esc(LAY ? b.text : to)}</b>${many ? icon('drop', 15) : ''}`; $('bto').disabled = !many; $('bsay').textContent = LAY ? v.to : '';
  const is = boardHtml(v); if (is === boardWas) return; const same = boardWas && e.dataset.of === v.id, y = e.scrollTop; boardWas = is; e.dataset.of = v.id; e.innerHTML = is; bindBoard(e, v); e.scrollTop = same ? y : 0;
}
function bindBoard(e, v) {
  const still = e.scrollHeight <= e.clientHeight + 1, all = v.rows.flatMap(r => r.buttons || []);
  $$('[data-b]', e).forEach(x => {
    const b = all.find(a => a.id === x.dataset.b), go = () => act(boards.letter(b.id)); if (!b) return;
    if (b.opens) x.onclick = () => { buzz(); opens(b.opens); };
    else if (b.sure) twice(x, x.querySelector('span'), b.sure, go);
    else if (b.hold) repeat(x, go, 110);
    // As soon as the finger is there, like every key. In something that scrolls it may only be on its way.
    else if (still) press(x, () => { buzz(); go(); });
    else x.onclick = () => { buzz(); go(); };
  });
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
$('bx').onclick = () => { buzz(); closeBoard(); };
on.missed = v => toast(t('winNoFront'), true);
/* The PC forgets what is open with every connection, and it does not look at its windows for somebody who looks elsewhere. */
const boardNow = () => boards.see(boardSeen()), beginBoards = () => { boards.seen = boardSeen(); boards.menu = menuSeen(); boards.begin(LANG); };
after('view', () => { boardNow(); drawKey(); }); after('state', boardNow); document.addEventListener('visibilitychange', boardNow);
