/* ---- the open windows: to the front, down, to the other monitor, closed. The PC answers with a new list every time ---- */
let winsAt = 0, winsNow = [], winWas = '';
const winsOpen = () => app.classList.contains('sheet') && !!$('winbox');
function askWins() { buzz(); winsAt = now(); ask({ t: 'wins' }); }
setInterval(() => { if (winsOpen() && live && !document.hidden) ask({ t: 'wins' }); }, 2000);
on.wins = v => {
  winsNow = v.l;
  if (winsOpen()) return drawWins();
  if (now() - winsAt > 4000) return; winsAt = 0;
  sheet(() => `<h2>${esc(t('winT'))}</h2><div id="winbox"></div>`, () => { winWas = ''; drawWins(); }, null, 'wins');
};
const winTitle = w => { const n = w.title.length - w.app.length; return (w.app && n > 3 && w.title.endsWith(w.app) && / [-–—|] $/.test(w.title.slice(0, n)) ? w.title.slice(0, n - 3) : w.title) || w.app; };
function drawWins() {
  const is = JSON.stringify([winsNow, (info.mons || []).length]), e = $('winbox'); if (is === winWas) return; winWas = is;
  const more = (info.mons || []).length > 1, b = (d, i) => `<button class="ib" data-d="${d}" data-a="${{ move: 'winMove', min: 'winMin', close: 'close' }[d]}">${icon(i, 21)}</button>`;
  e.innerHTML = winsNow.map(w => `<div class="win${w.min ? ' min' : ''}${w.front ? ' on' : ''}" data-n="${esc(w.i)}"><button data-d="front"><span><b>${esc(winTitle(w))}</b><small>${esc(w.app)}${w.admin ? ', ' + esc(t('winAdmin')) : w.min ? ', ' + esc(t('winDown')) : ''}</small></span></button>${w.admin ? '' : (more ? b('move', 'other') : '') + (w.min ? '' : b('min', 'minus')) + b('close', 'x')}</div>`).join('') || `<p>${esc(t('winNone'))}</p>`;
  paint(e);
  $$('[data-d]', e).forEach(x => { x.onclick = () => { buzz(); const d = x.dataset.d, i = x.closest('.win').dataset.n; ask({ t: 'win', i, do: d }); if (d === 'front') closeSheet(); }; });
}
on.win = v => { if (!v.ok) toast(t(v.do === 'front' ? 'winNoFront' : 'winNo'), true); };
/* The lock screen and the question for an administrator's permission belong to Windows alone. */
on.shut = v => { if (v.v) toast(t(v.v === 'lock' ? 'lockT' : 'uacT') + '. ' + t(v.v === 'lock' ? 'lockB' : 'uacB'), true, 9000); };
/* A window of an administrator: Windows drops whatever the phone sends there. */
on.barred = () => toast(t('barred'), true, 9000, [t('winOther'), askWins]);
