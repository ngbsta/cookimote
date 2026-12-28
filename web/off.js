/* ---- the screen while there is no connection ----
   There is one, and two places where it is seen: the page that comes from the PC, and the little page on the internet as long as that one is not here (door/). Both show it with this file,
   off.html and off.css. It says what is the matter, leads to every PC that this phone knows and to a new connection. Nobody is ever left without a button.
   What can be done depends on where it stands. `off.at` is told by whoever uses it, and what is missing there is left out:
     name()           what the PC is called, "" if nobody knows yet
     pcs()            all that this phone knows, the one that was used last first: [{ id, name, used, gone, me }]
     look(id)         promises whether one of them is there: true, false, or null if that cannot be found out
     drop(id)         takes one of them off the list of this phone, promises when that is done
     home()           the PC's address at home
     turn(why, more)  shows another reason. Goes through whoever uses this, as there is more on the page than this screen
     rest()           nothing may try to connect by itself now: somebody types, or waits for an answer
     again()          tries to connect now
     to(id)           connects to another PC
     meet(number, password)  promises to connect to the PC that has this number, or fails with { why, s }. Without a password: the six digits that it shows
     take(invitation) connects to the PC whose QR code says this. Only where a page may use the camera, see scan.js
     beg(tell)        asks the PC to let this phone in again, gives what takes that back. tell.wait(digits), tell.yes(), tell.no(why, ms)
     sized()          it has another size now
     alone            there is nothing else on the page. steady: it tries all the time. aside: a word of advice for a PC that is not there */
const off = (() => {
  /* title, text, and what can be done, in the order in which it stands there. What comes first is the main thing. */
  const WHY = {
    wait: ['wait', '', ''], late: ['wait', '', 'pcs new'], asks: ['askT', 'askB', 'stop'], pair: ['pairT', 'pairB', 'scan'],
    away: ['awayT', 'awayB', 'again:tryNow home pcs new'], ended: ['endedT', 'endedB', 'again:rejoin pcs new'], used: ['usedT', 'usedB', 'new pcs'],
    gone: ['goneT', 'goneB', 'beg new pcs'], refused: ['refusedT', 'refusedB', 'new pcs'],
    net: ['netT', 'netB', 'again home'], hub: ['hubT', 'hubB', 'again home'], busy: ['busyT', 'busyB', 'again home'], faroff: ['farOffT', 'farOffB', 'again home pcs new'],
    direct: ['directT', '', 'tips again home pcs new'], oldPc: ['oldT', 'oldPc', 'again pcs new'], oldPhone: ['oldT', 'oldPhone', 'again pcs new'], fake: ['fakeT', 'fakeB', 'again pcs new'],
    key: ['keyT', 'keyB', 'new'], ask: ['netAskT', 'netAskB', 'again'], blocked: ['waitT', '', 'again'], box: ['boxT', 'boxB', 'again'],
  }, SLEEPS = { sleep: 'sleepT', shut: 'shutT', again: 'againT', signed: 'signedT' };
  let is = '', more = {}, was = '', drawn = '', seen = {}, rows = [], slow = 0, busy = 0, door = '', empty = 0, bad = false, tidies = false, sure = '';
  const me = { at: {}, get why() { return is; }, get more() { return more; } }, note = s => { $('lostw').textContent = s; $('lostw').hidden = !s; };
  /* With the name of the PC. As long as nobody knows that, some texts have another form. */
  const named = k => { const n = me.at.name ? me.at.name() : ''; return !n && t(k + '0') !== k + '0' ? t(k + '0') : t(k, n || 'PC'); };
  const button = (k, label, look) => `<button class="btn${look}" data-do="${k}">${esc(t(label))}</button>`, tip = k => `<div class="tip"><b>${esc(t(k + 'T'))}</b><span>${esc(t(k + 'B'))}</span></div>`;

  /* ---- the PCs that this phone knows. Whether they are there is asked once for each, when the screen opens: every such question costs somebody a call ---- */
  const told = p => { const on = seen[p.id], at = p.used ? ago(p.used) : ''; return p.gone ? t('goneT') : on ? t('pcOn') : on === false ? at ? t('pcOffAt', at) : t('pcOff') : at ? t('pcAt', at) : ''; };
  const row = (p, i) => `<button class="dev${seen[p.id] === false ? ' no' : ''}" data-do="${tidies ? 'drop' : 'to'}" data-n="${i}"><i class="dk">${icon('pc', 21)}</i><span class="dn"><b>${esc(p.name || 'PC')}</b><span>${esc(tidies && sure === p.id ? t('dropSure') : told(p))}</span></span>${icon(tidies ? 'bin' : 'right', 18)}</button>`;
  function look() {
    for (const p of rows.slice(0, 8)) if (!(p.id in seen)) { seen[p.id] = null; me.at.look(p.id).then(v => { seen[p.id] = v; const i = rows.findIndex(q => q.id === p.id), e = $('losto').querySelector(`.dev[data-n="${i}"]`); if (!e) return; e.classList.toggle('no', v === false); e.querySelector('.dn span').textContent = told(rows[i]); drawn = ''; }, () => {}); }
  }

  /* ---- all of it ---- */
  function show(why, m = {}) {
    clearTimeout(slow); if (why !== 'pair') scan.close(); if (why !== is) { note(''); tidies = false; sure = ''; } const sleeps = SLEEPS[why]; is = why; more = m; let [title, text, does] = WHY[sleeps ? 'away' : why] || WHY.away; does = does.split(' ').filter(Boolean); const goesOn = why === 'away' || !!sleeps;
    rows = does.includes('pcs') && me.at.pcs ? me.at.pcs().filter(p => why === 'used' || !p.me) : []; const can = { beg: !!me.at.beg, home: !!(me.at.home && me.at.home()), pcs: rows.length > 0, new: !!me.at.meet, scan: !!me.at.take };
    if (why === 'pair' && !me.at.numbers) text = door ? 'pairBD' : 'pairBL'; if (why === 'pair' && me.at.door) me.at.door().then(d => { if (d !== door && is === 'pair') { door = d; show('pair', more); } }); if (why === 'used' && !rows.length) text = 'usedNo'; if (why === 'gone' && !can.beg) text = 'goneNo';
    $('app').classList.toggle('out', why !== 'wait' || !!me.at.alone); $('lost').dataset.why = why; delete $('lost').dataset.hint;
    const calm = ['wait', 'late', 'asks', 'pair'].includes(why); if ($('lostc').dataset.c !== (calm ? 'ckl' : 'ckm')) $('lostc').innerHTML = cookie($('lostc').dataset.c = calm ? 'ckl' : 'ckm', 98);
    const say = (id, s) => { if ($(id).textContent !== s) $(id).textContent = s; }; say('lostt', named(title)); say('lostb', (sleeps ? t(sleeps) + '. ' : '') + (m.text || (text ? named(text) : ['wait', 'late'].includes(why) && me.at.name ? me.at.name() : '')) + (why === 'asks' && m.number ? ' ' + t('askP') : ''));
    $('lostn').hidden = !m.n; $('lostn').innerHTML = m.n ? `<b aria-hidden="true">${esc(m.n)}</b><span class="hear">${esc([...m.n].join(' '))}</span>` : ''; if (m.note) note(m.note()); else if (goesOn && me.at.steady) note(t('trying'));
    const list = does.map(d => d.split(':')).filter(([d]) => can[d] !== false); if (!list.length && (!calm || why === 'late')) list.push(['again']);
    if (why === 'pair' && door) list.unshift(['door']);
    const html = list.map(([d, label], i) => {
      const main = d !== 'stop' && i === list.findIndex(x => x[0] !== 'tips') ? ' main' : '';
      return d === 'door' ? `<a class="btn main" href="${esc(door)}">${esc(t('codeDoor'))}</a>` : d === 'tips' ? tip('beside') + tip('else') : d === 'home' ? `<a class="btn" href="${esc(me.at.home())}">${esc(t('homeGo'))}</a>` : d === 'pcs' ? `<div class="lh"><h2>${esc(t('pcs'))}</h2>${me.at.drop ? `<button data-do="tidy">${esc(t(tidies ? 'editDone' : 'dropPc'))}</button>` : ''}</div>` + rows.map(row).join('')
        : button(d, { again: label || 'retry', beg: 'beg', new: 'pairT', stop: 'askStop', scan: 'qr' }[d], main || (d === 'new' && i === list.length - 1 ? ' ghost' : ''));
    }).join('') + (why === 'pair' && m.back ? button('back', 'goBack', ' ghost') : '') + (goesOn && me.at.aside ? `<div class="tip"><span>${esc(t(me.at.aside))}</span></div>` : '');
    if (html !== drawn) { drawn = html; $('losto').innerHTML = html; $$('[data-do]', $('losto')).forEach(e => { e.onclick = () => DO[e.dataset.do](e.dataset.n); }); }
    form(why, m);
    if (rows.length) look(); if (why === 'wait') slow = setTimeout(() => me.at.turn('late', m), 4000); if (me.at.sized) me.at.sized();
  }
  const DO = {
    again() { note(t('trying')); me.at.again(); },
    /* One that is no longer there would stand on the list for good. It is asked once more, on the line itself. */
    tidy() { tidies = !tidies; sure = ''; me.at.turn(is, more); },
    drop(i) { const p = rows[i]; if (sure !== p.id) { sure = p.id; return me.at.turn(is, more); } sure = ''; me.at.drop(p.id).then(() => { tidies = tidies && rows.length > 1; me.at.turn(is, more); }); },
    to(i) { me.at.to(rows[i].id); }, stop() { more.stop(); },
    /* The keyboard only comes for somebody who has just tapped, so the field has it at once. Where there is the QR code to choose as well, it would only cover that. */
    new() { was = is; me.at.rest(); me.at.turn('pair', { back: true }); if (!me.at.take) $('code').focus({ preventScroll: true }); },
    /* What the QR code brings is an invitation, as if somebody had opened its link here. */
    scan() { scan.open(i => { me.at.turn('wait'); me.at.take(i); }); },
    back() { busy++; if (more.back.call) return more.back(); me.at.turn(was); if (/^(late|away|sleep|shut|again|signed|net|hub|busy|direct|faroff|ask)$/.test(was)) me.at.again(); },
    beg() {
      me.at.rest(); me.at.turn('wait'); let over = false; const end = f => (...a) => { if (!over) { over = true; f(...a); } }, stop = end(() => { back_(); me.at.turn('gone'); });
      const back_ = me.at.beg({ wait: n => { if (!over) me.at.turn('asks', { n, stop }); }, yes: end(() => { me.at.turn('wait'); me.at.again(); }),
        no: end((why, ms) => { if (why === 'old') { was = 'gone'; me.at.turn('pair', { back: true }); } else if (why === 'late') me.at.turn('gone', { note: () => t('begLate', span(Math.max(1000, ms || 0))) }); else me.at.turn(why); }) });
    },
  };

  /* ---- the next attempt comes by itself, see core/retry.js. What there is to say about that stands below ---- */
  const later = go => retry.later(is, go, ms => { if (is === 'away' || is in SLEEPS) note(ms ? t('nextTry', t('secs', Math.ceil(ms / 1000))) : t('trying')); });

  /* ---- the number and the password of a PC. One that has no number yet shows six digits instead: they stand alone. A page at home knows its PC already and asks only for those, and with the
     last one it tries by itself. While a PC asks somebody (`asks`) the password alone will do: its number has come along ---- */
  const fault = (s, calm, quiet) => { const e = $('codee'); bad = false; e.textContent = s; e.classList.toggle('calm', !!calm); if (!quiet) $('losth').textContent = calm ? '' : s; };
  const typed = () => $('code').value.replace(/\D/g, ''), lock = on => { for (const id of ['code', 'codep']) $(id).readOnly = on; $('codeg').disabled = on; };
  function form(why, m) {
    const asks = why === 'asks' && !!m.number && !!me.at.meet, on = (why === 'pair' && !door) || asks, key = on ? why : ''; $('codef').dataset.of = m.number || '';
    if ($('codef').dataset.on !== key) { $('codef').dataset.on = key; $('code').value = $('codep').value = ''; fault(''); lock(false); }
    $('codef').hidden = !on; $('code').hidden = asks; $('codep').hidden = $('codeg').hidden = !me.at.numbers; $('codeg').textContent = t('codeGo'); $('codep').placeholder = t('codeP'); $('code').placeholder = me.at.numbers ? t('codeN') : '000 000'; $('code').classList.toggle('n', !!me.at.numbers);
    if (on && m.fault) fault(t(m.fault));
  }
  async function enter(d, word) {
    const mine = ++busy, was_ = is, over = () => mine !== busy || is !== was_; document.activeElement.blur(); lock(true); fault(t('trying'), true); let e = null;
    try { await (word ? me.at.meet(d, word) : me.at.meet(d)); } catch (x) { e = x || {}; }
    if (mine === busy) lock(false); if (!e || over()) return;
    // Nobody is there who shows this code. Most likely it is a slip or too old. If the next one leads nowhere either, the PC cannot be found this way: it has no internet, or an older version.
    empty = e.why === 'empty' ? empty + 1 : 0; const known = { far: 'codeFar', net: 'netT', hub: 'hubT', busy: 'busyT' }[e.why];
    if (e.why === 'wait' || (word && !known && e.s)) return count(e.s, e.why === 'wait', d, word, over);
    fault(t(known || (word ? 'codeBad' : empty > 1 ? 'codeFar' : 'codeNo'))); bad = !word;
  }
  /* For so long nobody may try. If nobody has looked at this one yet, it is tried by itself afterwards. A wrong one stays wrong. */
  function count(sec, anew, d, word, over) {
    const end = Date.now() + sec * 1000, same = () => (is === 'asks' || typed() === d) && (!word || $('codep').value === word);
    $('codeg').disabled = true;
    const step = first => { const s = Math.ceil((end - Date.now()) / 1000); if (over()) return; if (s <= 0) { lock(false); if (anew && same()) return enter(d, word); return fault(anew ? '' : t('codeBad')); } fault(t(anew ? 'codeWait' : 'codeBadS', s), false, !first); setTimeout(step, 1000); }; step(true);
  }
  function go() { const d = is === 'asks' ? $('codef').dataset.of : typed(), w = me.at.numbers ? $('codep').value.trim() : ''; if ($('code').readOnly || $('codeg').disabled) return; if (d.length === 9 && w) enter(d, w); else if (d.length === 6 && !w) enter(d); else (d.length === 9 ? $('codep') : $('code')).focus(); }
  $('code').addEventListener('input', e => { const f = e.target, d = f.value.replace(/\D/g, '').slice(0, me.at.numbers ? 9 : 6); f.value = d.replace(/(\d{3})(?=\d)/g, '$1 '); if (!$('codeg').disabled) fault(''); if (d.length === 6 && !me.at.numbers) enter(d); });
  $('codep').addEventListener('input', () => { if (!$('codeg').disabled) fault(''); });
  $('code').addEventListener('focus', e => { if (bad) e.target.value = ''; });      // what was wrong is gone as soon as somebody touches the field
  $('codef').addEventListener('submit', e => { e.preventDefault(); go(); });

  return Object.assign(me, {
    show, later, note,
    /* What the browser may be asking right now, which nobody understands without a word about it. */
    hint(k) { if (is !== 'wait' && is !== 'late') return; $('lostb').textContent = t(k); $('lost').dataset.hint = k; },
    /* Somebody asked for the next attempt, or something has changed: no more waiting. */
    soon: retry.anew, stop() { retry.stop(); clearTimeout(slow); scan.close(); busy++; rows = []; },
    /* It gives way. With `on` there is a connection, and the next time everything is asked anew. */
    hide(on) { clearTimeout(slow); scan.close(); is = drawn = ''; more = {}; $('app').classList.remove('out'); note(''); if (on) { retry.anew(); seen = {}; } },
  });
})();
