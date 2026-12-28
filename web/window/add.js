/* ---- adding a device ----
   On the one card stands what a phone or another PC needs to come to this one: the QR code, the number of this PC and its password. On the other one somebody types the number and the password
   of another PC, and may come to that one from then on. Not the other way round: for that the same has to be done there. How that goes is told at the top of src/remote/pairing.rs.

   As long as the introduction service gives out no numbers, or without the internet, there are six digits instead, on both cards. A code costs the service a line, so there is only one as
   long as somebody can see it, and nobody keeps it up by leaving the window open: after a quarter of an hour without a touch there is a button in its place. */
const adding = (() => {
  const IDLE = 15 * 60000;
  let open = false, touched = performance.now(), asked = 0;
  let added = null;      // the PC that was added just now: its name, and whether it was the other one that did it
  let deal = null;       // what is going on with another PC, see begin()
  let word = '';         // the password of this PC, as long as somebody wants to see it
  let said = '', wait = 0, waiting = 0;      // what stands below the field, and how long nobody may try

  const alone = () => st.phones.length === 0;
  const shown = () => !added && (open || alone()) && !st.ask;
  const idle = () => performance.now() - touched > IDLE;

  /* ---- the QR code and the digits of this PC ---- */
  function qr(q) {
    if (!q) return '';
    const n = q.n, c = (n - 1) / 2, dark = (x, y) => q.m[y * n + x] === '1' && Math.max(Math.abs(x - c), Math.abs(y - c)) > 3.5;
    let d = '';
    for (let y = 0; y < n; y++) {
      for (let x = 0; x < n; x++) {
        if (!dark(x, y)) continue;
        let w = 1;
        while (x + w < n && dark(x + w, y)) w++;
        d += `M${x} ${y}h${w}v1h-${w}z`;
        x += w - 1;
      }
    }
    return `<div><svg viewBox="0 0 ${n} ${n}" shape-rendering="crispEdges"><path d="${d}" fill="#101a40"/></svg>${cookie('ck', 30)}</div>`;
  }
  /* They are good for three minutes. */
  const digits = () => st.code && performance.now() - at < st.code.left * 1000 ? st.code.d : '';
  /* Whether somebody can see them right now, and needs them. */
  const wanted = () => !!st && !st.number && !deep.is && shown() && !question() && !document.hidden;
  function code() {
    const want = wanted();
    if (!want) {
      if (st && st.code) tell({ t: 'nocode' });
      return;
    }
    if (digits() || idle() || performance.now() - asked < 1500) return;
    asked = performance.now();
    tell({ t: 'code' });
  }
  function renderCode() {
    $$('.qrc').forEach(e => fill(e, qr(st.qr)));
    fill($('ways'), st.number ? number() : code6());
    $$('[data-w]', $('ways')).forEach(b => { b.onclick = DO[b.dataset.w]; });
  }
  const DO = {
    async eye() { word = word ? '' : await pass.show(); renderCode(); $$('[data-w=eye]')[0].focus(); },
    pen: () => pass.open(),
    code() { touch(); code(); },
  };
  const small = (what, i, k, on) => `<button type="button" class="ic" data-w="${what}" aria-label="${esc(t(k))}" title="${esc(t(k))}"${on === undefined ? '' : ` aria-pressed="${on}"`}>${icon(i, 20)}</button>`;
  function number() {
    const n = st.number.replace(/(\d{3})(?=\d)/g, '$1 '), secret = word ? `<b>${esc(word)}</b>` : `<b aria-label="${esc(t('hiddenW'))}">••••••••••</b>`;
    return `<dt>${esc(t('num'))}</dt><dd><b class="n">${n}</b></dd><dt>${esc(t('pass'))}</dt><dd>${st.off ? `<span>${esc(t('offW'))}</span>` : secret + small('eye', 'eye', word ? 'hideW' : 'showW', !!word)}${small('pen', 'pen', 'passEdit')}</dd>`;
  }
  function code6() {
    const d = digits();
    return `<dt>${esc(t('code'))}</dt><dd id="dig6">${d ? `<b class="n">${d.slice(0, 3)} ${d.slice(3)}</b>` : idle() ? `<button type="button" class="lk" data-w="code">${esc(t('codeShow'))}</button>` : ''}</dd>`;
  }
  function touch() {
    const was = idle();
    touched = performance.now();
    if (was && st) { renderCode(); code(); }
  }
  for (const e of ['pointerdown', 'keydown']) addEventListener(e, touch, { passive: true });
  document.addEventListener('visibilitychange', () => { if (!document.hidden) touch(); code(); });
  setInterval(() => { if (st) { code(); renderCode(); } }, 1000);

  /* ---- the digits of another PC ---- */
  function say(k, ...a) {
    said = k ? t(k, ...a) : '';
    $('addw').textContent = said;
    $('addw').className = said && k !== 'pairing' ? 'bad' : '';
    if (!said) $('addw').textContent = t(st && st.number ? 'otherB' : 'addPcB');
    fit();
  }
  function lock() {
    const on = !!deal || waiting > 0;
    for (const f of [$('kod'), $('word')]) {
      f.readOnly = !!deal;
      f.disabled = waiting > 0;
      f.classList.toggle('busy', on);
    }
    $('addgo').disabled = on;
    $('addx').hidden = !deal && alone();
  }
  const WHY = {
    code: 'pWrong', empty: 'pEmpty', refused: 'pNo', late: 'pLate', used: 'pLate', old: 'oldPc', new: 'newPc', net: 'pNet', hub: 'pHub', busy: 'many', direct: 'pDirect', away: 'pLate', lost: 'pBroke',
  };
  function fail(why, s) {
    deal = null;
    // A number that was right stays, whatever was wrong with the password.
    if (!byNumber) $('kod').value = '';
    if (why === 'wait' || why === 'number' && s) count(s || 30, why === 'wait' ? 'pWait' : 'numBadS'); else say(why === 'number' ? 'numBad' : WHY[why] || 'pBroke');
    render();
    if (shown() && document.hasFocus()) $(byNumber ? 'word' : 'kod').focus();
  }
  /* After too many wrong ones the other PC lets nobody try for a while. */
  function count(s, k) {
    clearInterval(wait);
    waiting = s;
    const step = () => {
      say(waiting > 0 ? k : k === 'numBadS' ? 'numBad' : '', waiting);
      lock();
      if (waiting <= 0) clearInterval(wait);
    };
    step();
    wait = setInterval(() => { waiting--; step(); }, 1000);
  }
  function typed() {
    const f = $('kod'), d = f.value.replace(/\D/g, '').slice(0, st.number ? 9 : 6), text = d.replace(/(\d{3})(?=\d)/g, '$1 ');
    if (f.value !== text) f.value = text;
    if (said && !waiting) say('');
    if (st.number || d.length < 6 || deal || waiting) return;
    if (digits() === d) { f.value = ''; return say('pOwn'); }
    begin(d);
  }
  let byNumber = false;
  $('other').onsubmit = e => {
    e.preventDefault();
    const d = $('kod').value.replace(/\D/g, ''), w = $('word').value.trim();
    if (deal || waiting || !st.number) return;
    const no = d.length < 9 ? ['kod', 'numShort'] : d === st.number ? ['kod', 'numOwn'] : !w ? ['word', 'numWord'] : null;
    if (no) { say(no[1]); $(no[0]).focus(); return; }
    begin(d, w);
  };
  /* One attempt, with number and password or with six digits. `over` is set as soon as nobody wants it any more, whatever still comes in then. */
  async function begin(number, password) {
    const byPassword = byNumber = password !== undefined;
    const mine = deal = { name: '', digits: '', call: null, over: false };
    say('pairing');
    render();
    const done = why => { if (deal !== mine) return; end(mine); if (why) fail(why); };
    try {
      const found = await (byPassword ? meetBy(number, password) : meet(number));
      if (mine.over) return;
      if (found.mate !== MATE) return done(found.mate > MATE ? 'new' : 'old');
      mine.name = found.pc;
      const p = await known.read(found.i);
      if (!p) return done('old');
      const own = (await program.ask({ t: 'mate', do: 'begin', hub: p.hub, pc: b64(p.pc) })).v;
      if (mine.over) return;
      if (!own) return done('hub');
      p.me = await mates.pair(own.me);
      converse(mine, p, own.card, done);
    } catch (e) {
      if (mine.over) return;
      if (e.why === 'wait' || byPassword && e.why === 'code') { end(mine); fail(e.why === 'wait' ? 'wait' : 'number', e.s); } else done(e.why || 'hub');
    }
  }
  /* The two PCs speak to each other, encrypted from end to end. Nothing is written down before the other one has let this one in. */
  function converse(mine, p, card, done) {
    let theirs = null, slot = '', at = '', kept = false;
    const says = v => mine.call.send(JSON.stringify({ t: 'mate', ...v }));
    async function up(answer) {
      slot = answer.slot;
      at = await mine.call.at();
      if (!mine.over) says(card);
    }
    async function heard(text) {
      const v = JSON.parse(text);
      if (v.t !== 'mate') return;
      if (v.no) return done(v.no);
      if (v.name) theirs = v;
      if (v.keep && theirs && !kept) {
        kept = true;
        const id = (await program.ask({ t: 'mate', do: 'keep', card: theirs, slot, n: p.n, at })).v;
        if (id) says({ kept: true });
        // Said is said: from here on it stands on the list, whatever happens to the connection.
        mine.id = id;
        setTimeout(finish, 1500);
      }
      if (v.done) finish();
    }
    function finish() {
      if (deal !== mine || !mine.id) return;
      end(mine);
      mated(mine.id);
    }
    const on = {
      // Somebody is asked over there, and compares these digits.
      wait: digits => { mine.digits = digits; render(); }, up, text: heard, silent: () => done('lost'), frame() {}, hint() {},
      // Once the digits stand there, a way had been found.
      over: why => { if (mine.id) finish(); else done(why === 'gone' ? 'old' : why === 'direct' && mine.digits ? 'lost' : why); },
    };
    mine.call = call(p, () => Promise.resolve(), on, { mate: MATE, name: card.name });
  }
  function end(mine) {
    mine.over = true;
    if (mine.call) setTimeout(() => mine.call.close(true), 300);      // what was said last may still be on its way
    if (deal === mine) deal = null;
    if (!mine.id) tell({ t: 'mate', do: 'stop' });
    say('');
  }
  function mated(id, by) {
    const d = st.devices.find(x => x.id === id);
    if (!d) return void setTimeout(() => { if (st.devices.some(x => x.id === id)) mated(id, by); }, 200);
    added = { name: nameOf(d.name), by: !!by };
    open = false;
    devices.said(id, 'here');      // the two have just spoken to each other
    $('kod').value = $('word').value = '';
    say('');
    render();
  }

  $('kod').oninput = typed;
  $('word').oninput = () => { if (said && !waiting) say(''); };
  $('addx').onclick = () => adding.cancel();
  $('addb').onclick = () => { open = true; touch(); render(); $('kod').focus({ focusVisible: false }); };
  return {
    shown, mated, begin,
    busy: () => !!deal || !!said,
    added: () => added,
    /* Somebody at the other PC still has to say yes. The digits stay for him to compare. */
    question: () => deal && deal.digits ? waits(deal.name, deal.digits, adding.cancel) : null,
    cancel() {
      if (deal) { end(deal); $('kod').value = ''; render(); $('kod').focus(); return; }
      if (open) { open = false; say(''); render(); }
    },
    /* Somebody has connected, or has read what it says. */
    done() { open = false; added = null; if (st) render_(); },
    render(q) {
      const on = shown() && !q, six = !st.number;
      if (!on) word = '';
      $('add').hidden = !on;
      $('addh').textContent = t(alone() ? 'none' : 'add');
      $('addp').textContent = t(st.local ? 'addPhoneL' : six ? 'mineCode' : st.off ? 'mineOff' : 'mineB');
      $('kod').maxLength = six ? 7 : 11;
      $('kod').placeholder = t(six ? 'code' : 'num');
      $('kod').setAttribute('aria-label', $('kod').placeholder);
      $('word').placeholder = t('pass');
      $('word').setAttribute('aria-label', t('pass'));
      $('word').hidden = $('addgo').hidden = six;
      if (!said && !deal) say('');
      renderCode();
      lock();
      code();
    },
  };
  function render_() { queueMicrotask(render); }
})();
/* The number of the conversation between two PCs, see src/mates.rs. */
const MATE = /*MATE*/0;
