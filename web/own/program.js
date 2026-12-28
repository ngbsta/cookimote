/* ---- a page in a window of our own, and the program around it ----
   The program hands the page what it needs and does what it says. Nobody else can speak to it this way: the address only exists on this PC, and there is a word in it that is new
   with every start. The pages that open here are the main window (window/) and the screen of another PC (remote/). */
const program = (() => {
  const query = new URLSearchParams(location.search), word = query.get('t');
  const unseen = query.get('unseen') || '', far = query.get('far') || unseen;      // which other PC this page is about, and whether nobody sees it
  const waiting = [];
  let socket = null;
  const address = (path, more) => `ws://${location.host}${path}?${new URLSearchParams({ t: word, ...more })}`;
  /* Whoever asked first gets the first answer of that kind. */
  function answered(v) {
    const i = waiting.findIndex(w => w.kind === v.t);
    if (i < 0) return false;
    waiting.splice(i, 1)[0].ok(v);
    return true;
  }
  return {
    far, address, take: query.has('take'),      // take: whoever is there now has to go
    /* hear(message) gets everything that nobody has asked for. lost(ever) comes when the program is gone, and says whether it was ever there. */
    open(hear, lost) {
      let ever = false;
      socket = new WebSocket(address('/pcws', unseen ? { unseen } : far && { far }));
      socket.onmessage = e => {
        ever = true;
        const v = JSON.parse(e.data);
        if (!answered(v)) hear(v);
      };
      socket.onclose = () => { waiting.length = 0; lost(ever); };
    },
    tell(o) { if (socket && socket.readyState === 1) socket.send(JSON.stringify(o)); },
    /* What only our own windows may ask for, see src/local/own.rs. Promises the bytes and what was said about them. They are read to the end in any case: until then a browser keeps everything
       that went out with the question as well, and with files that is a lot. */
    async fetch(path, more, how) {
      const r = await fetch(`${path}?${new URLSearchParams({ t: word, ...more })}`, how), bytes = await r.arrayBuffer();
      if (r.ok) return { bytes, says: k => r.headers.get(k) };
      let why = r.status;
      try { why = JSON.parse(textOf(new Uint8Array(bytes))).why || why; } catch (e) {}
      throw { why };
    },
    /* Tells it something and promises the next message of that kind. */
    ask(o, kind = o.t) {
      return new Promise(ok => { waiting.push({ kind, ok }); this.tell(o); });
    },
  };
})();

/* ---- what the core asks of a platform, see docs/layers.md ---- */
const host = {
  hidden: () => document.hidden, home: false, agent: navigator.userAgent,
  seen(f) { document.addEventListener('visibilitychange', () => { if (!document.hidden) f(); }); addEventListener('focus', f); },
  leaves(f) { addEventListener('pagehide', f); },
  moved(f) { addEventListener('online', f); },
  /* With the whole screen the page can have every key, also those that Windows would take for itself. Promises that it has. */
  allKeys: () => navigator.keyboard.lock(),
};
/* The program carries the letters: over the home network, or to the introduction service. */
const line = {
  stun: /*STUN*/[],
  open: (hub, slot) => new WebSocket(program.address('/line', { hub, slot })),
  dial: number => new WebSocket(program.address('/line', { number })),
  missing: () => program.ask({ t: 'missing' }).then(v => v.v),
  asking: async () => false,
};
/* The paired PCs. The program keeps them, with the keys locked by Windows, and a page only has them for as long as its window is open. */
const mates = {
  /* A pair of keys as the core uses it. The browser does not give the private one out again. */
  async pair(jwk) {
    const k = await crypto.subtle.importKey('jwk', jwk, { name: 'ECDH', namedCurve: 'P-256' }, false, ['deriveBits']);
    return { k, p: letters.join([4], unb64(jwk.x), unb64(jwk.y)) };
  },
  read: async m => ({ ...m, pc: unb64(m.pc), me: await mates.pair(m.me) }),
  keep: p => { program.tell({ t: 'keep', id: p.id, n: p.n }); return Promise.resolve(); },
};
/* A place on the page that only changes when there is something new, so nothing in it loses the focus. */
function fill(e, html) { if (e.html !== html) { e.html = html; e.innerHTML = html; } }
/* A switch, on or off. */
function flip(e, on) { e.classList.toggle('on', on); e.setAttribute('aria-checked', on); }
