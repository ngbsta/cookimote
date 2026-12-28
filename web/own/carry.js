/* ---- files from this PC to another one, and back ----
   What is meant for the other PC comes out of our program piece by piece and goes into theirs, and what they have for us comes the same way: see "Files between two PCs" in docs/protocol.md.
   However large a file is, no more than a few pieces of it are in this page at a time. If the connection breaks, the next one goes on where it was. */
const carry = (() => {
  const PIECE = 1 << 20, SIDE = 4;      // so much is asked for and written down at once, and so many of those are on their way
  const SMALL = 1 << 17;                // and so much at once while somebody uses the window for something else
  const LOCKED = 3000, TRIES = 20;      // ms: another program holds on to a file, and so often it is tried again
  const TAKEN = 5000, WRONG = 30000;    // ms until the next attempt: somebody else carries it, or it did not work
  let by = 0;                           // which page this is: there may be another one that carries something
  let mine = [], theirs = [];           // what waits here for them, and what waits there for us
  const skips = new Map();              // what is not to be carried from here now, and until when
  const news = { begins() {}, done() {} };

  const answer = async r => JSON.parse(textOf(new Uint8Array(await r)));
  const own = async (path, more, body) => (await program.fetch('/own/' + path, more, body && { method: 'POST', body })).bytes;
  const next = l => l.find(x => !(skips.get(x.id) > now()));
  /* Nobody goes on with it: somebody has thought better of it, or the file is no longer what it was. What is there of it is of no use to anybody. */
  const over = (l, x, e) => !l.some(m => m.id === x.id) || ['left', 'gone', 'changed'].includes(e.why);

  /* One after the other, as long as there is a connection. */
  function turns(list, go) {
    let busy = false;
    return async function run() {
      if (busy) return;
      busy = true;
      for (let x; live && (x = next(list()));) {
        news.begins(x, go === give);
        const why = await go(x).then(() => '', e => e.why || String(e));
        if (why && live && !['goes', 'left'].includes(why)) oops.add(`a file ${go === give ? 'there' : 'here'}: ${why}`);
        if (live || !why) skip(x, why, go, run);
        news.done(x, go === give, why);
      }
      busy = false;
    };
  }
  function skip(x, why, go, run) {
    const ms = !why ? Infinity : why === 'goes' ? TAKEN : WRONG;      // what has arrived is off the list in a moment
    skips.set(x.id, now() + ms);
    if (!why) return;
    if (go === give && why !== 'goes') program.tell({ t: 'file', id: x.id, do: 'back' });
    setTimeout(run, ms + 10);
  }

  /* ---- from here to there ---- */
  async function give(x) {
    for (let i = 0; i < x.f.length; i++) await giveOne(x, i);
    program.tell({ t: 'file', id: x.id, do: 'got' });
  }
  async function giveOne(x, i) {
    const [name, size] = x.f[i], key = `k=${x.id}.${i}&all=${size}`, had = await answer(way.get('/up?' + key));
    if (had.name) return;               // it was there already, only nobody here had heard of it
    const wanted = () => { if (!mine.some(m => m.id === x.id)) throw { why: 'left' }; };
    const from = had.at, rest = { size: size - from, gently: carry.gently, slice: (a, b) => ({ arrayBuffer: () => { wanted(); return pieces(a, b); } }) };
    let ahead = null;                   // while one piece goes, the next one is on its way out of the program
    const pieces = (a, b) => {
      const now_ = ahead && ahead.a === a ? ahead.piece : read(x.id, i, from + a, b - a);
      ahead = b < rest.size ? { a: b, piece: read(x.id, i, from + b, b - a) } : null;
      if (ahead) ahead.piece.catch(() => {});
      return now_;
    };
    try {
      await way.put(rest, name, wanted, `&${key}&from=${from}`);
    } catch (e) {
      if (e.why === 'full') program.tell({ t: 'file', id: x.id, do: 'full' });
      if (over(mine, x, e)) way.post(`/up?${key}&drop=1`, '').catch(() => {});
      throw e;
    }
  }
  /* A piece of one of our files. Another program may hold on to it for a moment. */
  async function read(id, i, from, n) {
    for (let k = 0; ; k++) {
      try {
        return await own('get', { id, i, from, n, by });
      } catch (e) {
        if (e.why !== 'locked' || k > TRIES) throw e;
        await pause(LOCKED);
      }
    }
  }

  /* ---- from there to here ---- */
  async function take(x) {
    for (let i = 0; i < x.f.length; i++) await takeOne(x, i);
    ask({ t: 'file', id: x.id, do: 'got' });
  }
  async function takeOne(x, i) {
    const about = { pc: program.far, k: x.id + '.' + i, all: x.f[i][1] };
    try {
      await fetchOne(x, i, about);
    } catch (e) {
      if (live && over(theirs, x, e)) own('in', { ...about, drop: 1 }, new ArrayBuffer(0)).catch(() => {});
      throw e;
    }
  }
  async function fetchOne(x, i, about) {
    const [n, all] = x.f[i], had = await answer(own('in', about));
    if (had.name) return;
    const size = carry.gently ? SMALL : PIECE, flow = carry.gently ? careful(SMALL, SIDE * PIECE) : { room: SIDE * PIECE, took() {} };
    const asked = [];
    let at = had.at, got = at, ahead = at, parts = [];      // what is written down, what is here, and what has been asked for
    do {
      for (; ahead < all && (!asked.length || ahead - got < flow.room); ahead += size) asked.push(piece(x.id, i, ahead, size, flow));
      const b = asked.length ? new Uint8Array(await asked.shift()) : new Uint8Array(0);
      if (!theirs.some(m => m.id === x.id)) throw { why: 'left' };
      parts.push(b);
      got += b.length;
      if (got - at < PIECE && got < all) continue;
      await own('in', { ...about, n, from: at }, letters.join(...parts));      // as it is: a browser keeps every Blob until it has time to tidy up, and 2 GB of them at most
      at = got;
      parts = [];
    } while (at < all);
  }
  function piece(id, i, from, size, flow) {
    const t = now(), p = way.get(`/get?id=${id}&i=${i}&from=${from}&n=${size}`);
    p.then(() => flow.took(now() - t), () => {});      // whoever waits for it hears it if it fails. If an earlier one has failed, nobody does
    return p;
  }

  const gives = turns(() => mine, give), takes = turns(() => theirs, take);
  return {
    news,
    /* Whether somebody uses the same connection for something else meanwhile. */
    gently: false,
    /* Which page this is, as our program calls it. */
    set by(v) { by = v; },
    get busy() { return !!(next(mine) || next(theirs)); },
    /* What our program says: what waits for them. */
    ours(l) {
      mine = l;
      for (const id of skips.keys()) if (!mine.some(x => x.id === id) && !theirs.some(x => x.id === id)) skips.delete(id);
      gives();
    },
    /* What they say: what waits for us. What is on its way already is somebody else's business. */
    their(l) {
      theirs = l.filter(x => x.s === 'wait' || x.s === 'go' && theirs.some(y => y.id === x.id));
      takes();
    },
    /* There is a new connection. */
    begin(l) {
      skips.clear();
      theirs = [];
      this.their(l || []);
      gives();
    },
  };
})();
on.files = v => carry.their(v.l);
