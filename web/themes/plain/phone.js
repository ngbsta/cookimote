/* ---- Plain: a layout of its own ----
   Two surfaces, the touchpad and a panel below it, and four keys at the bottom that never move: the cookie, the keyboard, the volume, play. Whatever opens does so because the panel
   grows. It is the page's own sheet, which stands behind the keys here. The cookie opens it and closes it, wherever somebody is.
   The things themselves are those of the page, with the code they have anyway, put somewhere else. New are only the line with the film, that for a remote which is open below, and the list "More". */
const el = (tag, id, html = '') => { const e = document.createElement(tag); e.id = id; e.innerHTML = html; return e; };
const shed = el('div', 'p-shed'), key = el('button', 'p-key'), line = el('button', 'p-line', `<b></b><small></small>${icon('up', 18)}<u></u>`), down = el('button', 'p-board'), float = el('button', 'p-float', cookie('ck', 38));
const list = el('div', 'p-list'), bare = el('span', 'p-bare'), acts = el('div', 'p-acts'), more = el('button', 'p-more');
shed.hidden = true;      // what this layout has no place for, or another one
let moved = [];      // where everything was
const put = (e, to, before = null) => { moved.push([e, e.parentNode, e.nextSibling]); to.insertBefore(e, before); };
const up = () => app.classList.contains('sheet'), wide = matchMedia('(orientation:landscape) and (max-height:599.98px),(min-width:600px) and (min-height:600px)');

/* ---- pages, one behind the other ----
   { id, make, ready, gone, y }: what sheet() got, and how far it was scrolled. The first one has no way back, as the cookie is enough there; nor has one that was opened from the menu. */
let trail = [], from = 0, quiet = false, waiting = 0, counting = false;
const IN = ['play', 'board'];      // what stands in the panel itself, and not on a page in it
const at = id => up() && trail.length > 0 && trail[trail.length - 1].id === id, LISTS = ['more', 'track', 'outs', 'sources', 'speed'];      // these take the place of the cover
const boxOf = p => p.inside ? list : $('sheetb');
const listed = is => { $('v-play').classList.toggle('listed', is); more.classList.toggle('on', is); more.setAttribute('aria-expanded', is); if (!is) list.textContent = ''; };
/* The panel grows, or gets smaller, from where its edge was. */
function rise() {
  const s = $('sheet'), h = s.offsetHeight, was = from; from = 0; tall();
  if (was && !wide.matches && !calm.matches && Math.abs(h - was) > 1) s.animate([{ transform: `translateY(${h - was}px)` }, { transform: 'none' }], { duration: 240, easing: 'cubic-bezier(.2,.8,.2,1)' });
}
/* The live picture stands in the middle of what the panel leaves free. */
let height = -1;
function tall() { const h = up() && S.view === 'scr' && !wide.matches ? $('sheet').offsetHeight : 0; if (h === height) return; height = h; app.style.setProperty('--ph', h + 'px'); if (S.view === 'scr') measure(); }
const layout = {
  shows: v => v === 'scr' || v === 'board' ? S.view === v : S.view !== 'scr',
  go(v) {
    if (v === 'board' && !S.board) v = 'pad';
    if (IN.includes(v)) {
      from = up() ? $('sheet').offsetHeight : 0; trail = trail.filter(p => up() && p.id === 'menu'); trail.push({ id: v });
      sheetGone = null; sheetFill = () => {}; $('sheetb').textContent = ''; $('sheet').dataset.in = $('sheet').dataset.of = sheetId = v; listed(false); app.classList.add('sheet');
    } else if (up() && !quiet && v !== S.view) closeSheet();
    return v;
  },
  went() { if (S.view === 'play') fits(); if (IN.includes(S.view)) rise(); keyNow(); },
  opens(p) {
    from = up() ? $('sheet').offsetHeight : 0; if (!up()) trail = []; const last = trail[trail.length - 1]; if (last) last.y = boxOf(last).scrollTop;
    const n = trail.findIndex(x => x.id && x.id === p.id); if (n >= 0) { p.y = trail[n].y; trail.length = n; }
    p.inside = up() && S.view === 'play' && LISTS.includes(p.id);
    if (!p.inside) { if (IN.includes(S.view)) { trail = trail.filter(x => x.id === 'menu' || x.id === 'board'); quiet = true; go('pad'); quiet = false; } listed(false); $('sheet').dataset.in = 'page'; } else listed(true);
    trail.push(p); return boxOf(p);
  },
  fills(b) {
    const h = [...b.children].find(e => e.tagName === 'H2'), before = trail[trail.length - 2]; if (!h) return; pulls(h);
    if (!before || before.id === 'menu') return;
    const x = document.createElement('button'); x.className = 'bk'; x.innerHTML = icon('left', 26); x.setAttribute('aria-label', say('back')); x.onclick = () => { buzz(); layout.back(); }; h.prepend(x); h.classList.add('b');
  },
  opened() { const p = trail[trail.length - 1]; if (p.y) boxOf(p).scrollTop = p.y; rise(); keyNow(); },
  closed() { trail = []; if (IN.includes(S.view)) go('pad'); tall(); keyNow(); },
  back(then) {
    const n = trail.length, p = trail[n - 2]; if (!p || p.id === 'menu') return (p && then || closeSheet)();
    if (p.id === 'play') return cover_();
    if (p.id === 'board') return go('board');
    trail.length = p.id ? n - 1 : n - 2; sheet(p.make, p.ready, p.gone, p.id);
  },
  sees: id => live && at(id),
  /* ---- what is told ---- */
  waits() { waiting = inbox.filter(x => waits(x) && x.id !== noteOf).reduce((n, x) => n + x.f.length, 0); keyNow(); },      // what stands at the top right now is not waiting
  step: s => esc(s).replace(/^(.{12,}?[.。]) (.+)$/, '<div>$1<small>$2</small></div>'), timer: () => keyNow(), placed,
  /* ---- the menu: where to go stands above what the page has in it, and which PC it is below ---- */
  over: () => S.view === 'scr' ? scrRows() : `<div class="p-top">${[['pad', 'pad'], ['play', 'play'], ['scr', 'scr']].map(([v, w]) => `<button data-go="${v}"${v === 'pad' ? ' aria-pressed="true"' : ''}>${esc(t(w))}</button>`).join('')}<i></i>${top_('power', 'power', W ? brief(wLeft()) : '', soon())}${top_('settings', 'gear')}</div>`,
  under: () => live && info.pc ? row('conn', info.pc, t('on'), 'pc') : '',
  binds(b) {
    bindRows(b); bind(b); const e = b.querySelector('.p-top'); if (!e) return;      // in every language they stand in one line
    const fit = () => { e.style.flexWrap = 'nowrap'; for (const [size, pad] of [[14.5, 11], [13.5, 9], [12.5, 7], [11.5, 5]]) { e.style.setProperty('--size', size + 'px'); e.style.setProperty('--pad', pad + 'px'); if (e.scrollWidth <= e.clientWidth + 1) return; } e.style.flexWrap = 'wrap'; };
    fit(); requestAnimationFrame(fit);      // the sheet may only now get the width that it has for a menu
  },
  devs(v) { if (!counting) return false; counting = false; if (at('rest') && $('devs')) $('devs').firstChild.textContent = dec(v.l.length); return true; },
  tapped(box, x, y, n) {
    const i = document.createElement('i'); i.className = n > 1 ? 'p-halo p-full' : 'p-halo'; i.style.left = x + 'px'; i.style.top = y + 'px'; box.append(i);
    i.animate(calm.matches ? [{ opacity: .5 }, { opacity: 0 }] : [{ opacity: .5, transform: 'scale(.4)' }, { opacity: 0, transform: 'scale(1)' }], { duration: 320, easing: 'ease-out' }).onfinish = () => i.remove();
  },
  /* ---- pages that are the page's own ones, put together in another way ---- */
  settings() { sheet(() => `<h2>${esc(t('settings'))}</h2>` + setRows('skin', 'lang', 'speed', 'scroll') + rowSw('buzz', 'buzz') + row('hands', say('hands')) + row('rest', say('rest')), b => { bindSets(b); bind(b); }, null, 'settings'); },
  power() { sheet(() => `<div id="pwbox"></div><h2>${esc(t('pwT'))}</h2>${soonHtml()}${pwFar()}<p>${esc(t('hold'))}</p><div class="eats">${eatHtml('sleep', 'sleep')}${eatHtml('off', 'shut')}${againHtml('')}</div>${lessHtml('')}${row('dial', say('later'), duration(wMin))}`, b => { bindPower(b); bind(b); }, null, 'power'); },
};
/* An open page once more, because something on it has changed. */
const again = (...ids) => { const p = trail[trail.length - 1]; if (p && ids.some(at)) sheet(p.make, p.ready, p.gone, p.id); };

/* ---- lines that lead somewhere ---- */
const row = (to, name, now = '', pic = '', yellow = false) => `<button class="r" data-go="${to}">${pic && icon(pic, 25)}<span>${esc(name)}</span>${now ? `<em${yellow ? ' class="y"' : ''}>${esc(now)}</em>` : ''}</button>`;
const then = f => () => { buzz(); f(); }, page_ = (id, make, ready = bind) => then(() => sheet(make, ready, null, id)), title = s => `<h2>${esc(s)}</h2>`;
const GO = {
  play: then(() => go('play')), scr: then(() => go('scr')), pad: then(() => { closeSheet(); go('pad'); }), power: then(() => powerSheet()), settings: then(() => settings()),
  dial: page_('dial', () => `<div id="pwbox"></div>${title(t('pick'))}${dialHtml()}<div class="eats">${eatHtml('timer', '', 'hold')}</div>`, bindPower), hands: page_('hands', () => title(say('hands')) + HANDS().map(([a, b]) => `<div class="r"><span>${esc(a)}</span><em>${esc(b)}</em></div>`).join('')), rest: page_('rest', restHtml, b => { bindSets(b); if (live) { counting = true; ask({ t: 'devs' }); } }),
  sub: () => askSub('sub'), lang: () => askSub('lang'), rate: () => turnRate(), speed: () => askSpeed(), wide: then(() => onPage('wide')), mini: then(() => onPage('mini')), mix: () => turnMix(), loop: () => turnLoop(), prev: then(() => act('Pprev')), next: then(() => act('Pnext')), b10: then(() => skip(-10000)), f10: then(() => skip(10000)), outs: () => askOuts(), sources: () => askSource(),
  conn: page_('conn', () => title(info.pc) + places().map((p, i) => `<button class="r" data-pc="${i}">${icon('pc', 25)}<span>${esc(sayPc(p))}</span></button>`).join('') + row('cut', t('cutOff'), '', 'x'), b => { bind(b); const l = places(); $$('[data-pc]', b).forEach(e => { e.onclick = then(() => { closeSheet(); way.to(l[e.dataset.pc].id); }); }); }), cut: then(() => { closeSheet(); hangUp(); }),
};
function bind(b) { $$('[data-go]', b).forEach(e => { e.onclick = () => { GO[e.dataset.go](); if (e.closest('#p-list')) moreNow(); }; }); }
const HANDS = () => [['slide', t('asPad')], ['tap', t('left')], ['tap2', t('right')], ['tap3', say('middle')], ['slide2', say('scrolls')], ['hold', t('right')], ['hold2', say('drags')], ['spread', say('zooms')]].map(([k, v]) => [say(k), v]);
function restHtml() {
  const w = way.where(), l = [`Cookimote ${info.ver || '%VER%'}` + (live ? ', ' + say('delay', Math.max(1, Math.round(rtt))) : ''), info.pc, ...(info.mons || []).map(m => (m.name ? m.name + ', ' : '') + m.w + '×' + m.h), w.at + (w.lasts === undefined ? '' : ` (${t(w.lasts ? 'lasting' : 'changing')})`), rate && say('rate', rate)];
  return title(say('rest')) + setRows('devs', 'add', 'name') + rowSw('natural', 'natural') + rowSw('glide', 'glide') + `<p class="foot">${l.filter(Boolean).map(esc).join('<br>')}</p>`;
}
const soon = () => W ? t({ sleep: 'willSleep', restart: 'willAgain' }[W.do] || 'willShut', span(wLeft())) : '';
/* On the live screen what belongs to that comes first. */
const scrRows = () => rowSeg('touch', 'how', [[true, t('asTouch')], [false, t('asPad')]]) + rowSeg('quality', 'quality', [[0, t('q0')], [1, t('q1')], [2, t('q2')]]) + ((info.mons || []).length > 1 ? rowSeg('mon', 'monitor', info.mons.map((m, i) => [i, String(i + 1)]), info.mons.indexOf(mon())) : '') + row('pad', t('exit'), '', 'x');
const top_ = (to, pic, says = '', whole = '') => `<button class="ib" data-go="${to}" aria-label="${esc(whole || t(to))}">${icon(pic, 25)}${says ? `<small>${esc(says)}</small>` : ''}</button>`;
/* The PC only stands in there while it is connected. */
after('state', () => { if (LAY !== layout) return; if (!live && at('conn')) closeSheet(); else drawMenu(); });

/* ---- the four keys ---- */
const brief = ms => ms >= 36e5 ? Math.floor(ms / 36e5) + ':' + String(Math.floor(ms / 6e4) % 60).padStart(2, '0') : span(ms);
function keyNow() {
  const c = !!(W && W.timer), h = cookie(c ? 'ch' + clamp(Math.floor((1 - wLeft() / wAll) * 4), 0, 3) : 'ck', c ? 34 : 42) + (c ? `<small>${esc(brief(wLeft()))}</small>` : '') + (waiting ? `<b>${waiting > 99 ? '99+' : waiting}</b>` : '');
  if (key.dataset.is !== h) { key.dataset.is = h; key.innerHTML = h; }
  key.classList.toggle('time', c); const page = up() && !inPanel(); key.classList.toggle('on', page); key.setAttribute('aria-expanded', page);
  key.setAttribute('aria-label', [page ? t('close') : t('menu'), waiting ? filesWait(waiting) : '', c ? soon() : ''].filter(Boolean).join(', ')); float.setAttribute('aria-label', t('menu'));
  if (at('menu')) drawMenu();
  // An open remote that is not looked at has the place of the film.
  const b = S.board && S.view !== 'board' && boards.find(S.board), is = b ? icon(esc(b.icon), 21) + `<b>${esc(b.text)}</b><small>${esc((boards.said || {}).to || '')}</small>` + icon('up', 17) : '';
  app.classList.toggle('low_', !!b); if (down.dataset.is !== is) { down.dataset.is = is; down.innerHTML = is; }
}
const inPanel = () => up() && IN.includes(S.view), press_ = () => { buzz(); if (up() && !inPanel()) closeSheet(); else openMenu(); };
key.onclick = press_; float.onclick = press_; line.onclick = then(() => go('play')); down.onclick = then(() => go('board'));
const cover_ = () => { from = $('sheet').offsetHeight; trail.length = trail.findIndex(p => p.id === 'play') + 1; listed(false); fitCover(); rise(); }, isListed = () => $('v-play').classList.contains('listed');
more.onclick = () => { buzz(); if (isListed()) cover_(); else sheet(moreHtml_, b => { moreWas = moreHtml_(); bind(b); }, null, 'more'); };
$('veil').addEventListener('touchstart', e => { if (LAY !== layout) return; e.preventDefault(); closeSheet(); }, { passive: false });      // that touch is for the panel, and nothing of it gets to the PC

/* ---- what is playing ----
   Windows calls nearly everything music. So it is music if it has an album, or comes from a program that plays nothing else. */
const MUSIC = /spotify|apple ?music|itunes|aimp|foobar|winamp|musicbee|tidal|deezer|mediamonkey|amazon ?music|youtube ?music|groove|strawberry|clementine/i, isSong = () => !!P && (!!P.album || MUSIC.test(P.app || ''));
function moreHtml_() {
  const l = [], add = (is, ...a) => { if (is) l.push(row(...a)); }, yes = v => say(v ? 'on' : 'off'), s = P && P.subs, g = P && P.langs, now_ = v => v && v.l ? (v.i < 0 ? say('off') : trackName(v.l[v.i] || '', v.i)) : '';
  const words = () => { add(P ? s : web, 'sub', t('ccL'), now_(s)); add(g, 'lang', t('langT'), now_(g)); add(P && P.rates, 'rate', t('rate'), P && dec(P.rate) + '×'); add(has('faster'), 'speed', t('rate')); add(has('wide'), 'wide', t('pgWide')); add(has('mini'), 'mini', t('pgMini')); }, turns = () => { add(P && P.mix !== null, 'mix', t('mix'), P && yes(P.mix)); add(P && P.loop !== null, 'loop', t('loop'), P && say({ 0: 'off', 1: 'one', 2: 'every' }[P.loop] || 'off')); };
  if (isSong()) { turns(); add(P.seek || P.skip, 'b10', t('b10')); add(P.seek || P.skip, 'f10', t('f10')); words(); }
  else { words(); add(P ? P.prev : web, 'prev', t('prev')); add(P ? P.next : web, 'next', t('next')); turns(); }
  add(true, 'outs', t('outNo'), outName(V.d)); add(P && P.list.length > 1, 'sources', t('play'), P && P.app); return l.join('');
}
let moreWas = '';
const moreNow = () => { if (at('more') && moreHtml_() !== moreWas) again('more'); };
function filmNow() {
  if (LAY !== layout) return; const song = isSong();
  app.classList.toggle('song', song); app.classList.toggle('web', !P && web); app.classList.toggle('line', !!P); line.classList.toggle('endless', !P || !P.dur);
  if (P) line.firstChild.textContent = P.title || P.app || t('unknown');
  bare.innerHTML = icon(song ? 'note' : 'film', 40); timeNow(); fits(); if (!P && !web && isListed()) cover_(); else moreNow();
}
function timeNow() { if (LAY !== layout || !P) return; line.style.setProperty('--p', filmAt()); line.children[1].textContent = P.dur ? $('tleft').textContent : ''; }

/* ---- the live screen ----
   Only the picture and the cookie. Where the picture is behind it, the cookie lets it shine through. */
let rate = 0, seenAt = '', spot = null, room = null;
setInterval(() => { if (S.view === 'scr' && live && mirror.lately) rate = mirror.lately; }, 950);
function placed() {
  if (S.view !== 'scr') return; const is = [bw, bh, innerWidth, innerHeight, up()].join();
  if (is !== seenAt || !spot || !spot.width) { seenAt = is; spot = float.getBoundingClientRect(); room = $('vbox').getBoundingClientRect(); }
  const x = room.left + Z.x, y = room.top + Z.y; float.classList.toggle('over', spot.left < x + pw * Z.z - 1 && spot.right > x + 1 && spot.top < y + ph * Z.z - 1 && spot.bottom > y + 1);
}

/* ---- on and off ---- */
function size() {
  if (LAY !== layout) return;
  const c = $('lostc').querySelector('use'); if (c) c.setAttribute('href', '#ck');
  tall(); keyNow(); placed(); fits();
}
/* The word, or three dots where the key is too small for it. */
let fitsAt = '';
function fits() {
  const w = more.clientWidth, is = LANG + w; if (!w || is === fitsAt) return; fitsAt = is;
  more.innerHTML = `<span>${esc(say('more'))}</span>`; if (more.firstChild.scrollWidth > w - 12) more.innerHTML = icon('dots', 26); more.setAttribute('aria-label', say('more'));
}
/* What was open goes on in the other layout, as far as there is something like it. */
const ANEW = { menu: () => openMenu(), looks: () => { settings(); looks(); }, tongues: () => { settings(); tongues(); }, settings: () => settings(), rest: () => settings(), power: () => powerSheet(), dial: () => powerSheet(), clip: () => clipSheet() };
function on_() {
  const view = S.view, first = !page.dataset.live, was = up() ? sheetId : ''; stops.forEach(f => f()); app.classList.remove('sheet');
  app.append(shed); for (const id of ['clicks', 'keys', 'xport', 'opts', 'besc', 'chips', 'tabs']) put($(id), shed);
  const thumb = $('thumb'); put($('bkb'), thumb, thumb.firstChild); thumb.prepend(key); $('bkb').after(line, down);
  put($('v-play'), $('sheet'), $('sheetb')); put($('v-board'), $('sheet'), $('sheetb')); $('seek').before(list); $('art').append(bare); $('v-play').append(acts); for (const id of ['bprev', 'bnext', 'bb10', 'bf10', 'bintro', 'bfull']) put($(id), acts); acts.append(more); $('scr').append(float);
  $('none').firstElementChild.innerHTML = cookie('ck', 84); height = -1; trail = []; const n = store.get('hands', 0); store.set('hands', n + 1); app.classList.toggle('told', n > 2); $('pad').classList.remove('used');
  if (S.view !== 'scr' || first) go('pad'); else measure();
  boardWas = ''; drawBoard(); if (was) (ANEW[was] || closeSheet)(); else if (IN.includes(view) && (!first || view === 'board')) go(view);
  filmNow(); drawInbox();
}
function off_() {
  const was = up() && trail.length ? trail[trail.length - 1].id : '', view = S.view; stops.forEach(f => f()); app.classList.remove('sheet'); sheetGone = null;
  LAY = null; for (const [e, p, n] of moved.reverse()) p.insertBefore(e, n); moved = []; [key, line, down, float, list, bare, acts, shed].forEach(e => e.remove()); listed(false);
  app.classList.remove('song', 'web', 'line', 'told', 'low_'); app.style.removeProperty('--ph'); delete $('sheet').dataset.in; $('sheetb').textContent = ''; trail = [];
  $('none').firstElementChild.innerHTML = cookie('ckl', 116); boardWas = ''; drawBoard();
  go(view); if (ANEW[was]) ANEW[was]();
}
return { on: on_, off: off_, size, film: filmNow, time: timeNow, layout };
