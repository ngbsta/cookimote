/* ---- the shortcuts: favourites, sending things to the PC, keys ----
   What starts with @ opens a list on the phone instead of pressing keys on the PC. */
const CUTS = [
  ['gWin', [['desk', 'w,d'], ['swap', '@wins'], ['tasks', 'w,tab'], ['closeW', 'a,f4'], ['maxi', 'w,up'], ['explorer', 'w,e'], ['find', 'w,s'], ['taskmgr', 'cs,esc'], ['project', 'w,p']]],
  ['gEdit', [['copy', 'c,c'], ['paste', 'c,v'], ['cutE', 'c,x'], ['undo', 'c,z'], ['all', 'c,a'], ['findP', 'c,f']]],
  ['gWeb', [['wBack', 'a,left'], ['wFwd', 'a,right'], ['reload', ',f5'], ['tabNew', 'c,t'], ['tabEnd', 'c,w'], ['bar', 'c,l'], ['zIn', 'c,plus'], ['zOut', 'c,minus'], ['fullW', ',f11']]],
  ['gMedia', [['prev', ',prev'], ['playpause', ',play'], ['next', ',next'], ['volDn', ',voldn'], ['muteK', ',mute'], ['volUp', ',volup'], ['outNo', '@outs']]],
];
const KEYS = [['Home', 'home'], ['End', 'end'], ['PgUp', 'pgup'], ['PgDn', 'pgdn'], ['Del', 'del'], ['Ins', 'ins'], ['PrtSc', 'prtsc'], ['', 'space']];
const sendHtml = () => `<div class="two"><button class="btn" data-f="p">${icon('photo', 23)}${esc(t('photo'))}</button><button class="btn" data-f="f">${icon('file', 22)}${esc(t('file'))}</button></div>
    ${boxHtml()}<div id="ups"></div>`;
const cutHtml = (k, l, c = '') => `<div class="hd"><h2>${esc(t(k))}</h2></div><div class="cut${c}">${l.map(([n, x]) => `<button data-x="${x}">${esc(t(n))}</button>`).join('')}</div>`;
const keyHtml = () => `<div class="hd"><h2>${esc(t('gKeys'))}</h2></div><div class="cut six">${[...Array(12)].map((_, i) => `<button data-x=",f${i + 1}">F${i + 1}</button>`).join('')}</div><div class="cut four">${KEYS.map(([n, x]) => `<button data-x=",${x}">${esc(n || t(x))}</button>`).join('')}</div>`;
function moreHtml(short) {
  const two = short ? [CUTS[3], CUTS[0], CUTS[2], CUTS[1]] : CUTS;      // sideways the page has two columns of about the same length
  return `<div class="col"><div class="fv">${favHtml()}</div>` + (short ? '' : `<div id="inbox"></div><div class="hd"><h2>${esc(t('sendT'))}</h2></div>${sendHtml()}<div class="hd"><h2>${esc(t('clip'))}</h2></div>${clipHtml()}`)
    + two.map(([k, l], i) => cutHtml(k, l) + (i === 1 ? '</div><div class="col">' : '')).join('') + keyHtml() + '</div>';
}
/* In a list that scrolls, a button answers when the finger lifts: otherwise every scroll would press something. */
function bindMore(b, short) {
  bindFavs(b, short); bindCuts(b);
  if (short) return;
  bindSend(b); drawInbox();
}
function bindCuts(b) {
  const lists = { '@outs': askOuts, '@wins': askWins };
  $$('[data-x]', b).forEach(e => { e.onclick = () => { const l = lists[e.dataset.x]; if (l) return l(); buzz(); act('k' + e.dataset.x); }; });
}
function bindSend(b) {
  $$('[data-f]', b).forEach(e => { e.onclick = () => { buzz(); pick(e.dataset.f === 'p'); }; });
  bindBox(b); drawUps();
}
function drawMore() { if (LAY) return; const e = $('more'), y = e.scrollTop; e.innerHTML = moreHtml(); bindMore(e); e.scrollTop = y; }
on.moreSheet = () => { editing = false; sheet(() => moreHtml(true), b => bindMore(b, true), null, 'cuts'); };
on.language = () => { drawMore(); drawPower(); showMode(); };
