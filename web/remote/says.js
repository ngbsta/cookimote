/* ---- why there is no picture ----
   One reason in the middle of the window, and what can be done about it. A connection that breaks is looked for anew by itself, and for a while there is nothing else to say about it. The
   last picture stays meanwhile, only paler. But if somebody has ended it on purpose, nothing of it stays. */
const says = (() => {
  const LONG = 15000, QUICK = 500;
  /* The other PC has said why it goes. It comes back by itself. */
  const LEAVES = { sleep: 'sleepT', shut: 'shutT', again: 'againT', signed: 'signedT' };
  /* It is over, and somebody has to want to come back, if that is possible at all. */
  const GONE = ['goneT', 'goneB', ''], OVER = { ended: ['endT', '', 'rejoin'], taken: ['takenT', '', 'rejoin'], gone: GONE, key: GONE, refused: GONE, used: GONE };
  /* Another PC has the place there, or that PC controls one itself. */
  const BUSY = { busy: 'dBusy', managing: 'dManaging' };
  /* What is in the way. Some of it does not go away by waiting, and is said at once. */
  const WHY = { net: 'fNet', hub: 'fHub', busy: 'many', direct: 'fDirect', oldPc: 'oldPc', oldPhone: 'newPc', here: 'fHere', same: 'fSame' }, STAYS = ['oldPc', 'oldPhone', 'here', 'same'];
  /* It is there, but nobody can see its screen from here. */
  const DARK = { lock: ['lockT', 'lockB', ''], ask: ['askT', 'askB', ''], none: ['noneT', '', ''], other: ['noT', 'noB', ''] };

  let phase = 'wait', why = '', who = '', since = 0, limit = 0;      // how the connection is, and since when there is none
  const over = () => phase === 'off' && !!OVER[why];
  let left = '', shut = '', blind = '', shown = '', noted = 0;
  let name = '', asked = null;                // what the other PC is called, and who waits for an answer to the question

  /* Title, text and button, and whether it goes on by itself. Nothing at all while everything is as it should be. */
  function word() {
    if (phase === 'on') return shut || blind ? DARK[shut || blind] : asked && ['secT', 'secOut', 'secY'];
    if (phase === 'off' && OVER[why]) return OVER[why];
    if (phase === 'off' && BUSY[why] && (who || why === 'managing')) return [BUSY[why], '', 'retry'];
    if (left) return [left, 'comesB', '', true];
    if (performance.now() - since < LONG && !STAYS.includes(why)) return ['again', '', '', true];
    return ['brokeT', WHY[why] || 'fAway', 'retry'];
  }
  function render() {
    const w = word();
    if (asked && (!w || w[0] !== 'secT')) answer(false);
    $('far').classList.toggle('dim', !!w && !asked && !over());
    $('word').hidden = !w;
    bar.render();
    const is = w ? [LANG, SKIN, name, who, ...w].join('|') : '';
    if (is === shown) return;
    shown = is;
    if (!w) return keys.focus();
    const [title, text, button, goes] = w, called = who || name;
    $('wordi').innerHTML = cookie(goes ? 'ckl' : 'ckm', 84);
    $('wordt').textContent = t(title, called);
    $('wordb').textContent = text && t(text, called);
    $('wordb').hidden = !text;
    $('worda').textContent = button && t(button);
    $('worda').hidden = !button;
    $('wordn').textContent = t(asked ? 'cancel' : 'shutW');
    $('wordn').hidden = !asked && !over();
    if (button) $('worda').focus();
  }
  $('worda').onclick = () => {
    if (asked) return answer(true);
    since = performance.now();
    rejoin();
  };
  $('wordn').onclick = () => { if (asked) answer(false); else leave(); };
  $('word').onkeydown = e => { if (e.key === 'Escape') answer(false); };
  function answer(v) {
    const tell = asked;
    if (!tell) return;
    asked = null;
    render();
    tell(v);
  }
  return {
    render,
    /* What the other PC is called on this one. */
    about(n) { name = n; render(); },
    /* Whether anything that is done here gets somewhere. */
    open: () => phase === 'on' && !shut && !blind && !asked,
    state(p, reason, more) {
      if (phase === 'on' && p !== 'on') since = performance.now();
      [phase, why, who] = [p, reason, more && more.who || ''];
      if (LEAVES[why]) left = LEAVES[why];
      if (over()) stage.wipe();
      if (p === 'on') left = shut = blind = '';
      clearTimeout(limit);
      if (p !== 'on') limit = setTimeout(render, since + LONG - performance.now() + 20);
      render();
    },
    /* Its lock screen or the question for an administrator's permission is there: "lock", "ask", or "" when that is over. */
    shut(v) { shut = v; if (v) keys.free(); render(); },
    /* There is no picture: "none" if there is no screen at all. It ends with the next picture. */
    blind(v) { if (blind === v) return; blind = v; if (v) keys.free(); render(); },
    /* Whether what a password manager has marked as secret may go over. Promises the answer. Whoever is typing has not read the question yet, so for a moment there is no answer to it. */
    ask() {
      answer(false);
      return new Promise(ok => {
        asked = ok;
        render();
        const l = [$('worda'), $('wordn')];
        l.forEach(b => { b.disabled = true; });
        setTimeout(() => { l.forEach(b => { b.disabled = false; }); if (asked === ok) l[0].focus(); }, QUICK);
      });
    },
    /* A word that leaves the picture where it is, with a button if there is something to be done about it: { k, go }. Without a word the last one goes. */
    note(k, a = [], button = null) { this.text(k && t(k, ...a), button); },
    /* The same in words that come from the program. */
    text(words, button = null) {
      clearTimeout(noted);
      const hide = () => { $('note').hidden = true; };
      $('notet').textContent = words;
      $('notea').textContent = button && t(button.k);
      $('notea').hidden = !button;
      $('notea').onclick = () => { hide(); keys.focus(); button.go(); };
      $('note').hidden = !words;
      noted = setTimeout(hide, button ? 14000 : 8000);
    },
  };
})();
