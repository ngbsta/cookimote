/* ---- a remote of one's own: a name, the program it is for, and up to 24 buttons ----
   It is put together here and kept by the PC, for every phone. A key is never typed but chosen, and a program comes from the list of those that the PC has.
   `mine` is what is being made or changed. It lives until it is saved or given up, whatever sheet lies over it meanwhile. */
let mine = null, mineAt = -1, apps = null;
const MANY = 24, MODS = [['c', 'Ctrl'], ['a', 'Alt'], ['s', 'Shift'], ['w', 'Win']];
const KEYS = [...'abcdefghijklmnopqrstuvwxyz0123456789', ...[...Array(12)].map((_, i) => 'f' + (i + 1)), 'enter', 'space', 'esc', 'tab', 'back', 'del', 'ins', 'home', 'end', 'pgup', 'pgdn', 'left', 'up', 'right', 'down', 'plus', 'minus', 'prtsc', 'play', 'next', 'prev'];
const NAMES = { esc: 'Esc', back: 'Bksp', tab: 'Tab', enter: 'Enter', del: 'Del', ins: 'Ins', home: 'Home', end: 'End', pgup: 'PgUp', pgdn: 'PgDn', prtsc: 'PrtSc', left: '←', up: '↑', right: '→', down: '↓', plus: '+', minus: '−' };
const keyName = k => NAMES[k] || (k.length < 4 ? k.toUpperCase() : t({ space: 'mkSpace', play: 'playpause', next: 'next', prev: 'prev' }[k]));
const comboName = w => { const [m, k] = w.split(','); return [...MODS.filter(x => m.includes(x[0])).map(x => x[1]), keyName(k)].join(' + '); };
const pushSays = b => b.kind === 'keys' ? comboName(b.what) : b.kind === 'program' ? b.says || '' : b.what;
const field = (id, k, max, more = '') => `<label class="fld"><span>${esc(t(k))}</span><input id="${id}" maxlength="${max}" autocomplete="off" ${more}></label>`;

function makeRemote(id) {
  if (id) { ask({ t: 'own', do: 'read', id }); return; }
  mine = { id: '', name: '', exe: '', app: '', buttons: [] }; mineSheet();
}
function mineSheet() {
  const b = mine.buttons; mineAt = -1;
  sheet(() => `<h2>${esc(t(mine.id ? 'mkEdit' : 'mkNew'))}</h2>${field('mk-mn', 'fName', 24)}
    <button class="pick" id="mk-ma"><span>${esc(t('mkFor'))}<small>${esc(mine.app ? t('mkForB', mine.app) : t('mkForAny'))}</small></span>${icon('right', 18)}</button>
    <h3 class="b-title">${esc(t('mkButtons'))}</h3><div class="b-keys" style="--n:3">${b.map((x, i) => `<button class="b-key strong" data-at="${i}"><span>${esc(x.name)}</span></button>`).join('')}${b.length < MANY ? `<button class="b-key new" id="mk-mb">${icon('plus', 20)}<span>${esc(t('mkButton'))}</span></button>` : ''}</div>
    <p class="b-text">${esc(t('mkB'))}</p><div class="acts">${mine.id ? `<button class="btn bad" id="mk-md"><span>${esc(t('mkDel'))}</span></button>` : ''}<button class="btn main" id="mk-ms">${esc(t('saveF'))}</button></div>`, e => {
    $('mk-mn').value = mine.name; $('mk-mn').oninput = () => { mine.name = $('mk-mn').value; };
    $('mk-ma').onclick = () => { buzz(); ask({ t: 'own', do: 'open' }); };
    $$('[data-at]', e).forEach(x => { x.onclick = () => { buzz(); pushSheet(+x.dataset.at); }; }); if ($('mk-mb')) $('mk-mb').onclick = () => { buzz(); pushSheet(b.length); };
    if ($('mk-md')) twice($('mk-md'), $('mk-md').firstElementChild, t('mkDelSure'), () => { ask({ t: 'own', do: 'remove', id: mine.id }); if (S.board === mine.id) closeBoard(); chosen(); });
    $('mk-ms').onclick = () => { buzz(); if (!mine.name.trim()) return $('mk-mn').focus(); if (!b.length) return toast(t('mkNone'), true); ask({ t: 'own', do: 'save', b: mine }); };
  }, null, 'make');
}
/* One button: what it is called, what kind it is, and what it does. */
const KIND = { keys: 'mkKeys', text: 'mkText', program: 'mkProgram', file: 'mkFile', page: 'mkPage' };
function pushSheet(i, was) {
  const b = was || { ...(mine.buttons[i] || { name: '', kind: 'keys', what: ',enter', says: '' }) }, l = mine.buttons, old = i < l.length; mineAt = i;
  const [m, k] = b.kind === 'keys' ? b.what.split(',') : ['', 'enter'];
  const value = { keys: () => `<div class="mods">${MODS.map(([x, n]) => `<button class="btn${m.includes(x) ? ' main' : ''}" data-m2="${x}" aria-pressed="${m.includes(x)}">${n}</button>`).join('')}</div><div class="keys2" role="radiogroup" aria-label="${esc(t('mkKeys'))}">${KEYS.map(x => `<button role="radio" aria-checked="${x === k}" data-k2="${x}">${esc(keyName(x))}</button>`).join('')}</div>`,
    text: () => field('mk-pv', 'mkText', 2000), file: () => field('mk-pv', 'mkPath', 500, 'autocorrect="off" autocapitalize="off" spellcheck="false"'), page: () => field('mk-pv', 'mkUrl', 500, 'inputmode="url" autocorrect="off" autocapitalize="off" spellcheck="false"'),
    program: () => `<button class="pick" id="mk-pp"><span>${esc(t('mkProgram'))}<small>${esc(b.says || t('mkPick'))}</small></span>${icon('right', 18)}</button>` }[b.kind]();
  sheet(() => `<h2>${esc(t(old ? 'mkPushE' : 'mkPush'))}</h2>${field('mk-pn', 'fName', 24)}<div class="kinds" role="radiogroup">${Object.entries(KIND).map(([x, n]) => `<button class="btn${x === b.kind ? ' main' : ''}" role="radio" data-kd="${x}" aria-checked="${x === b.kind}">${esc(t(n))}</button>`).join('')}</div>${value}
    <div class="acts">${old ? `<button class="btn bad" id="mk-pd">${esc(t('del'))}</button><button class="btn sq" id="mk-pl" data-a="earlier"${i ? '' : ' disabled'}>${icon('left', 22)}</button><button class="btn sq" id="mk-pr" data-a="later"${i < l.length - 1 ? '' : ' disabled'}>${icon('right', 22)}</button>` : ''}<button class="btn main" id="mk-ps">${esc(t('done'))}</button></div>`, e => {
    const read = () => { b.name = $('mk-pn').value; if ($('mk-pv')) b.what = $('mk-pv').value; }, again = () => { read(); pushSheet(i, b); };
    $('mk-pn').value = b.name; if ($('mk-pv')) $('mk-pv').value = b.what;
    $$('[data-kd]', e).forEach(x => { x.onclick = () => { if (x.dataset.kd === b.kind) return; buzz(); read(); b.kind = x.dataset.kd; b.what = b.kind === 'keys' ? ',enter' : ''; b.says = ''; pushSheet(i, b); }; });
    $$('[data-m2]', e).forEach(x => { x.onclick = () => { buzz(); const [m, k] = b.what.split(','), y = x.dataset.m2; b.what = (m.includes(y) ? m.replace(y, '') : m + y) + ',' + k; x.setAttribute('aria-pressed', !m.includes(y)); x.classList.toggle('main', !m.includes(y)); }; });
    $$('[data-k2]', e).forEach(x => { x.onclick = () => { buzz(); b.what = b.what.split(',')[0] + ',' + x.dataset.k2; $$('[data-k2]', e).forEach(y => y.setAttribute('aria-checked', y === x)); }; });
    const on_ = $$('.keys2 [aria-checked=true]', e)[0]; if (on_) on_.parentElement.scrollTop = on_.offsetTop - on_.parentElement.offsetTop - 60;
    if ($('mk-pp')) $('mk-pp').onclick = () => { buzz(); read(); choosing = { i, b }; ask({ t: 'own', do: 'programs' }); };
    $('mk-ps').onclick = () => { read(); buzz(); if (!b.name.trim() && b.kind !== 'program') return $('mk-pn').focus(); if (!b.what.trim()) return $('mk-pv') ? $('mk-pv').focus() : toast(t('mkPick'), true); if (!b.name.trim()) b.name = [...b.says].slice(0, 24).join(''); l[i] = b; mineSheet(); };
    if (!old) return;
    $('mk-pd').onclick = () => { buzz(); l.splice(i, 1); mineSheet(); };
    const mv = d => { read(); buzz(); l[i] = l[i + d]; l[i + d] = b; pushSheet(i + d); }; $('mk-pl').onclick = () => mv(-1); $('mk-pr').onclick = () => mv(1);
  }, null, 'push');
}
let choosing = null;
/* A list to choose one of, with something to look for it. */
function oneOf(title, l, take, none) {
  sheet(() => `<h2>${esc(title)}</h2>${l.length > 12 ? `<label class="b-field">${icon('find', 20)}<input id="mk-of" type="search" aria-label="${esc(title)}" autocomplete="off"></label>` : ''}${none ? `<button class="pick" data-n="-1"><span>${esc(none)}</span></button>` : ''}${l.map((x, i) => `<button class="pick" data-n="${i}"><span>${esc(x[1])}</span></button>`).join('')}`, e => {
    $$('.pick', e).forEach(x => { x.onclick = () => { buzz(); take(l[x.dataset.n] || ['', '']); }; });
    if ($('mk-of')) $('mk-of').oninput = () => { const s = plain($('mk-of').value.trim()); $$('.pick', e).forEach(x => { x.hidden = !plain(x.textContent).includes(s); }); };
  }, null, 'oneof');
}
on.own = v => {
  if (v.b) { mine = v.b; mineSheet(); }
  if (v.open && mine) oneOf(t('mkFor'), v.open, ([exe, app]) => { mine.exe = exe; mine.app = app; mineSheet(); }, t('mkForAny'));
  if ('programs' in v && choosing) {
    // The PC may still be looking for them.
    if (!v.programs) { setTimeout(() => { if (choosing && live) ask({ t: 'own', do: 'programs' }); }, 700); return; }
    const { i, b } = choosing; choosing = null; oneOf(t('mkProgram'), v.programs, ([k, n]) => { b.what = k; b.says = n; if (!b.name.trim()) b.name = [...n].slice(0, 24).join(''); pushSheet(i, b); });
  }
  if ('saved' in v) { if (v.saved) { mine = null; toast(t('mkSaved')); chosen(); } else toast(t('mkBad'), true); }
};
