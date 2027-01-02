/* ---- the menu: everything that has no tab of its own ----
   It comes up from below and lies over whatever is open, or stands at the left all the time where there is room for that (`#menu`). From the top: files that wait, the remote that fits what is in front
   on the PC, favourites, the remotes, this PC, and sending something there. It is aligned to its lower edge, so nothing moves when something joins at the top. */
const ASIDE = matchMedia('(min-width:1000px) and (min-height:600px) and (orientation:landscape)'), aside = () => ASIDE.matches && !LAY;
const menuOpen = () => app.classList.contains('sheet') && sheetId === 'menu', menuSeen = () => live && !document.hidden && (menuOpen() || (aside() && S.view !== 'scr'));

const headHtml = (k, ...l) => `<div class="mh"><h2>${esc(t(k))}</h2>${l.filter(Boolean).map(([w, id]) => `<button data-m="${id}">${esc(t(w))}</button>`).join('')}</div>`;
const tile = (what, id, pic, text, c = '') => `<button class="tile${c}" data-${what}="${esc(id)}"><i>${pic}</i><span>${esc(text)}</span></button>`;
const boardTile = b => tile('board', b.id, icon(esc(b.icon), 26), b.text, b.id === S.board ? ' on' : '');
const groupHtml = g => boards.list.filter(b => b.group === g).map(boardTile).join('');
const favTiles = () => (info.favs || []).map((f, i) => tile('fav', i, badge(f, 26) + (editing ? `<em class="pn">${icon('pen', 14)}</em>` : ''), f.name)).join('');
/* The remote for the program in front. If it is open already nobody has to be told. */
function fitsHtml() {
  const f = boards.fits, b = f && f.id !== S.board && boards.find(f.id);
  return b ? `<button class="card main" id="fits" data-board="${esc(b.id)}">${icon(esc(b.icon), 40)}<span>${esc(b.text)}<small>${esc(t('fitsB', f.name))}</small></span>${icon('right', 20)}</button>` : '';
}
/* A layout of its own may have something to put above and below it. Without a connection there is nothing else. */
const menuHtml = () => (LAY ? LAY.over() : '') + (live ? menuHtml_() : '') + (LAY ? LAY.under() : '');
function menuHtml_() {
  const n = (info.favs || []).length, pc = groupHtml('pc');
  return `<div id="inbox"></div><div id="ups"></div>${fitsHtml()}
    <div class="mcol">${headHtml('favs', n < 12 && ['add', 'add'], n && [editing ? 'editDone' : 'edit', 'edit'])}${n ? `<div class="tiles favs">${favTiles()}</div>` : ''}
    ${headHtml('gRemotes', ['add', 'make'])}<div class="tiles">${groupHtml('remotes')}</div></div>
    <div class="mcol">${pc && headHtml('gPc') + `<div class="tiles">${pc}</div>`}
    ${headHtml('gSend')}<div class="tiles">${tile('pick', 'photo', icon('photo', 26), t('photo'))}${tile('pick', 'file', icon('file', 26), t('file'))}${groupHtml('send')}</div></div>
    <button class="card gp" data-gp>${icon('game', 40)}<span>Gamepad<small>${esc(t('gpB'))}</small></span>${icon('right', 20)}</button>`;
}
/* In a list that scrolls, a button answers when the finger lifts: otherwise every scroll would press something. */
function bindMenu(e) {
  const each = (what, f) => $$(`[data-${what}]`, e).forEach(b => { b.onclick = () => { buzz(); f(b.dataset[what]); }; });
  $$('[data-gp]', e).forEach(b => { b.onclick = () => { buzz(); pads.open(); }; });
  each('board', openBoard); each('pick', k => pick(k === 'photo')); each('m', k => { if (k === 'add') return editFav(-1); if (k === 'make') return makeRemote(''); editing = !editing; drawMenu(); });
  each('fav', i => { if (editing) return editFav(+i); store.set('last', +i); ask({ t: 'open', i: +i }); });
  if (LAY) LAY.binds(e); drawInbox(); drawUps(); goesOn();
}
/* Wherever it can be seen, once more, if something about it has changed. */
let menuWas = '';
function drawMenu() {
  const e = aside() ? $('menu') : menuOpen() ? menuBox() : null, is = e && menuHtml(); if (!e) return;
  if (is === menuWas && e.childElementCount) return; menuWas = is;
  const y = e.scrollTop, row = e.querySelector('.favs'), x = row ? row.scrollLeft : 0; e.innerHTML = is; paint(e); bindMenu(e); e.scrollTop = y; if (e.querySelector('.favs')) e.querySelector('.favs').scrollLeft = x;
}
const menuBox = () => $('sheetb');
/* There is more below than can be seen: the lower edge fades. */
const goesOn = () => { const e = $('sheetb'); $('sheet').classList.toggle('goeson', menuOpen() && e.scrollHeight - e.scrollTop - e.clientHeight > 8); };
$('sheetb').addEventListener('scroll', goesOn, { passive: true }); new ResizeObserver(() => requestAnimationFrame(goesOn)).observe($('sheetb'));      // not at once: a size that changes in there is an error to browsers
function openMenu() {
  if (aside() && S.view !== 'scr') return;      // it is there already
  editing = false; menuWas = ''; sheet(menuHtml, e => { menuWas = menuHtml(); bindMenu(e); }, () => setTimeout(menuNow, 0), 'menu'); requestAnimationFrame(goesOn); menuNow();
}
/* The PC looks at what is in front as long as somebody sees the menu. */
const menuNow = () => boards.seeMenu(menuSeen());
for (const k of ['view', 'state', 'fit']) after(k, () => { menuNow(); if (aside()) drawMenu(); });
document.addEventListener('visibilitychange', menuNow); ASIDE.addEventListener('change', () => { if (aside() && menuOpen()) closeSheet(); $('menu').textContent = ''; menuWas = ''; drawMenu(); menuNow(); });

/* ---- its button at the end of the tabs. With a remote open it bears the name of that: from another tab it leads back there, and from the remote itself into the menu. Where the menu is always there it is a
   tab like the others, for the open remote ---- */
function drawKey() {
  const b = boards.find(S.board), here = S.view === 'board', e = $('tmenu'), c = waitCount(); e.innerHTML = icon(b && !here ? esc(b.icon) : 'keys', 18) + `<span>${esc(b ? b.text : t('menu'))}</span>`;
  e.hidden = aside() && !b; e.classList.toggle('on', here); e.dataset.count = c > 99 ? '99+' : c || ''; e.setAttribute('aria-label', [b ? b.text : t('menu'), c ? filesWait(c) : ''].filter(Boolean).join(', ')); fitTabs();
}
$('tmenu').onclick = () => { buzz(); if (S.board && (S.view !== 'board' || aside())) go('board'); else openMenu(); };
/* All of them stand side by side in every language: where that is too narrow the letters give way, and in the end the word on the button does. */
function fitTabs() {
  const e = $('tabs'); if (!e.offsetWidth) return; const word = $('tmenu').lastElementChild, over = () => e.scrollWidth > e.clientWidth + 1 || word.scrollWidth > word.clientWidth;
  e.classList.remove('tiny'); for (const [size, gap] of [['', ''], ['15px', '11px'], ['14px', '9px'], ['13px', '8px']]) { e.style.setProperty('--size', size); e.style.setProperty('--gap', gap); if (!over()) break; }
  if (over() && word.clientWidth < 48) e.classList.add('tiny');
  if (e.classList.contains('tiny') && over()) { e.style.setProperty('--size', '12px'); e.style.setProperty('--gap', '2px'); } markNow();
}
/* The mark under the open tab, wherever that is. Where player and touchpad are one page it lies under both. */
function markNow() {
  const l = $$(aside() ? '#tabs>:is([aria-selected=true],.on)' : '#tabs [aria-selected=true]'), m = $('mark'); m.hidden = !l.length; if (!l.length) return; const from = l[0].offsetLeft, to = l.at(-1).offsetLeft + l.at(-1).offsetWidth;
  // As wide as a skin wants it: a short line, or all of the word.
  const full = markFull(), w = full ? to - from : l.length > 1 ? Math.max(24, to - from - 66) : 24; m.style.width = w + 'px'; m.style.setProperty('--x', (from + to - w) / 2 + 'px'); m.classList.toggle('both', l.length > 1);
  const mid = e => (e.offsetLeft + e.offsetWidth / 2 - (from + to - w) / 2) + 'px'; m.style.setProperty('--one', mid(l[0])); m.style.setProperty('--two', mid(l.at(-1)));
}
const markFull = () => getComputedStyle($('mark')).getPropertyValue('--full').trim() === '1';
new ResizeObserver(() => requestAnimationFrame(fitTabs)).observe($('tabs')); document.fonts.addEventListener('loadingdone', fitTabs);      // other letters are of another width
on.language = () => { pads.draw(); menuWas = boardWas = ''; if (live) beginBoards(); drawMenu(); drawBoard(); drawKey(); drawPower(); showMode(); };
