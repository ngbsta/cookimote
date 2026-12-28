/* ---- the clipboards of both PCs ----
   Ctrl+V: what has been copied here goes over first, and then the key. Ctrl+C and Ctrl+X: what they copy over there comes here as well. That is all: nobody looks into either of them at any
   other time. Where the other PC has something newer, copied with the mouse for example, that is what is pasted. For this it remembers moments, by the numbers they get here: see "mark" in
   docs/protocol.md. */
const clips = (() => {
  const SLOW = 400, AT_ONCE = 700, WAITS = 3000;      // ms: until somebody hears that it takes a while, how long a copy that has only just begun is waited for, and how long the other PC waits for one
  let seen = -1, known = -1;                  // the number of the clipboard here, when it was looked at last, and which of them is on the other PC as well
  let marks = 0, newer = 0;                   // the moments, and the one at which what is here was newer than what is there
  let copied = null, stop = false;            // what is being copied there, and whether nobody wants to wait for it any longer

  const mark = () => { ask({ t: 'mark', n: ++marks }); return marks; };
  /* Whether something has been copied there since that moment. */
  const changed = async (n, wait) => textOf(new Uint8Array(await way.get(`/clip?since=${n}${wait ? '&wait=1' : ''}`))) === 'y';
  const fetched = async sure => clipping(await way.get('/clip' + (sure ? '?sure=1' : '')));
  const tooBig = v => says.note('clipBig', [weight(v.size)]);

  async function look() {
    const n = await ownClip.number();
    if (n === seen) return;
    seen = n;
    if (n === known) return;
    newer = mark();
    copied = null;
  }

  /* ---- from here to there ---- */
  /* Ctrl+C has only just been pressed there. Then that is what is meant, if anything comes of it. */
  function copying() {
    const since = copied ? now() - copied.at : WAITS;
    return since < WAITS && Promise.race([copied.done, pause(Math.max(0, AT_ONCE - since), false)]);
  }
  /* Promises whether the key may go. */
  async function paste() {
    await look();
    if (seen === known || await copying() || await changed(newer)) return true;
    let v = await ownClip.read();
    const secret = v.k === 's';
    if (secret) {
      if (!await says.ask()) return false;
      v = await ownClip.read(true);
    }
    if (v.k === 'n') return true;
    if (v.k === 'f') says.note('clipFiles');
    if (v.k === 'b') tooBig(v);
    if (v.k !== 't' && v.k !== 'i') return false;
    await over(v, secret);
    known = v.n;
    return true;
  }
  async function over(v, secret) {
    const slow = setTimeout(() => says.note('clipGoes'), SLOW);
    stop = false;
    try {
      await way.post(`/clip?k=${v.k}${secret ? '&secret=1' : ''}`, clipped(v), () => { if (stop) throw { why: 'stop' }; });
    } finally {
      clearTimeout(slow);
      says.note('');
    }
  }
  async function pasted() {
    try {
      return await paste();
    } catch (e) {
      if (live && !stop) says.note('clipNo');
      return false;
    }
  }

  /* ---- from there to here ---- */
  async function copy() {
    await look();
    const mine = copied = { at: now(), was: seen, done: changed(mark(), true).catch(() => false) };
    mine.done.then(yes => { if (yes) take(mine); });
    return true;
  }
  /* If somebody has copied something else meanwhile, there or here, that counts. */
  async function take(mine, sure) {
    try {
      const v = await fetched(sure);
      if (copied !== mine) return;
      if (v.k === 's') says.note('secIn', [], { k: 'secInY', go: () => take(mine, true) });
      if (v.k === 'b') tooBig(v);
      if (v.k === 't' || v.k === 'i') seen = known = await ownClip.write(v, sure, mine.was);
    } catch (e) {
      if (live && e.why !== 'other') says.note('clipNoIn');
    }
  }

  addEventListener('focus', () => { if (live) look(); });
  return {
    paste() { order.after(pasted); },
    copy() { order.after(copy); },
    /* Nobody wants to wait for it. */
    stop() { stop = true; },
    /* There is a new connection, and the other PC remembers nothing. */
    begin() {
      seen = known = -1;
      marks = 0;
      copied = null;
      look();
    },
  };
})();
