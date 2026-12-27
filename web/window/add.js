/* ---- adding a device ----
   A phone scans the QR code. Another PC shows six digits like the ones here, and whoever types them can come to that PC from then on. Not the other way round: for that
   the same has to be done there.
   How that goes is told at the top of src/remote/pairing.rs; this here is the side where the digits are typed.

   A code costs the introduction service a line, so there is only one as long as somebody can see it, and nobody keeps it up by leaving the window open: after a quarter of an hour without
   a touch there is a button in its place. */
const adding = (() => {
  const IDLE = 15 * 60000;
  let open = false, touched = performance.now(), asked = 0;
  let added = null;      // the PC that was added just now: its name, and whether it was the other one that did it
  let deal = null;       // what is going on with another PC, see begin()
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
    return `<div><svg width="172" height="172" viewBox="0 0 ${n} ${n}" shape-rendering="crispEdges"><path d="${d}" fill="#101a40"/></svg>${cookie('ck', Math.round(172 / n * 6.6))}</div>`;
  }
  /* They are good for three minutes. */
  const digits = () => st.code && performance.now() - at < st.code.left * 1000 ? st.code.d : '';
  /* Whether somebody can see them right now. */
  const wanted = () => !!st && shown() && !question() && !document.hidden;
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
    fill($('qr'), qr(st.qr));
    const d = digits();
    fill($('dig6'), d ? `${esc(t('code'))} <b>${d.slice(0, 3)} ${d.slice(3)}</b>` : idle() ? `<button class="lk">${esc(t('codeShow'))}</button>` : '');
    const again = $$('button', $('dig6'))[0];
    if (again) again.onclick = () => { touch(); code(); };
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
    $('addw').className = k === 'pairing' ? 'calm' : '';
    fit();
  }
  function lock() {
    const f = $('kod'), on = !!deal || waiting > 0;
    f.readOnly = !!deal;
    f.disabled = waiting > 0;
    f.classList.toggle('busy', on);
    $('addx').hidden = !deal && alone();
  }
  const WHY = {
    code: 'pWrong', empty: 'pEmpty', refused: 'pNo', late: 'pLate', used: 'pLate', old: 'oldPc', new: 'newPc', net: 'pNet', hub: 'pHub', busy: 'many', direct: 'pDirect', away: 'pLate', lost: 'pBroke',
  };
  function fail(why, s) {
    deal = null;
    $('kod').value = '';
    if (why === 'wait') count(s || 30); else say(WHY[why] || 'pBroke');
    render();
    if (shown() && document.hasFocus()) $('kod').focus();
  }
  /* After too many wrong ones the other PC lets nobody try for a while. */
  function count(s) {
    clearInterval(wait);
    waiting = s;
    const step = () => {
      say(waiting > 0 ? 'pWait' : '', waiting);
      if (waiting-- <= 0) { waiting = 0; clearInterval(wait); }
      lock();
    };
    step();
    wait = setInterval(step, 1000);
  }
  function typed() {
    const f = $('kod'), d = f.value.replace(/\D/g, '').slice(0, 6), text = d.length > 3 ? d.slice(0, 3) + ' ' + d.slice(3) : d;
    if (f.value !== text) f.value = text;
    if (d && said && !waiting) say('');
    if (d.length < 6 || deal || waiting) return;
    if (digits() === d) { f.value = ''; return say('pOwn'); }
    begin(d);
  }

  /* One attempt, with number and password or with six digits. `over` is set as soon as nobody wants it any more, whatever still comes in then. */
  async function begin(number, password) {
    const byPassword = password !== undefined;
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
      if (e.why === 'wait' || e.why === 'code' && e.s) { end(mine); fail('wait', e.s); } else done(e.why || 'hub');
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
    $('kod').value = '';
    say('');
    render();
  }

  $('kod').oninput = typed;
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
      const on = shown() && !q;
      $('add').hidden = !on;
      $('addp').textContent = t(st.local ? 'addPhoneL' : 'addPhoneB');
      renderCode();
      lock();
      code();
    },
  };
  function render_() { queueMicrotask(render); }
})();
/* The number of the conversation between two PCs, see src/mates.rs. */
const MATE = /*MATE*/0;
