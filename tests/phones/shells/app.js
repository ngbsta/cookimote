/* ---- the four parts that a platform brings, as an app of our own would (docs/layers.md) ----
   The app around this page does what only an app can: it holds the line, keeps small things, gives the tick under the finger and reads the code. It is spoken to in messages, in both
   directions. What is large or secret stays in the web view's own store: whether that works in an app is one of the things this is here to find out. */
const app = (() => {
  const waits = [], lines = new Map();
  let count = 0;
  const tell = o => {
    const text = JSON.stringify(o);
    if (window.webkit) webkit.messageHandlers.app.postMessage(text); else App.tell(text);
  };
  /* What the app has to say. */
  window.fromApp = v => {
    if (v.t === 'line') return lines.get(v.id) && lines.get(v.id)(v);
    const i = waits.findIndex(w => w.kind === v.t);
    if (i >= 0) waits.splice(i, 1)[0].ok(v.v);
  };
  return {
    tell,
    /* Promises its next answer of that kind. */
    ask: (t, more) => new Promise(ok => { waits.push({ kind: t, ok }); tell({ t, ...more }); }),
    /* Something like a WebSocket, which the app holds. */
    line(path) {
      const id = ++count, w = { readyState: 0, send(m) { tell({ t: 'say', id, m }); }, close() { w.readyState = 3; lines.delete(id); tell({ t: 'close', id }); } };
      lines.set(id, v => {
        if (v.do === 'open') { w.readyState = 1; if (w.onopen) w.onopen(); }
        if (v.do === 'said' && w.onmessage) w.onmessage({ data: v.m });
        if (v.do === 'closed') { w.readyState = 3; lines.delete(id); if (w.onclose) w.onclose(); }
      });
      tell({ t: 'open', id, path });
      return w;
    },
  };
})();
const line = {
  stun: [],
  open: (hub, slot) => app.line(`/1/${hub}/${slot}`),
  missing: async () => 'hub',
  asking: async () => false,
};
/* What the screens ask of their platform besides, see web/host.js and web/store.js. `window.KEPT` is what the app has kept of the small things. */
const HOST = {
  home: true,
  page: { at: '', own: false, link: '', anew() { location.reload(); }, go() {}, hold() {}, leave: async () => {} },
  tick() { app.tell({ t: 'tick' }); },
  awake(yes) { app.tell({ t: 'awake', v: !!yes }); },
};
const STORE = {
  get: (k, d) => k in window.KEPT ? window.KEPT[k] : d,
  set(k, v) { window.KEPT[k] = v; app.tell({ t: 'keep', k, v }); },
};

/* Whether the web view's own store takes a key that nobody can read, and gives it back so that it still works. */
async function keepsKeys() {
  const done = r => new Promise((ok, no) => { r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
  const mine = await crypto.subtle.generateKey({ name: 'ECDH', namedCurve: 'P-256' }, false, ['deriveBits']);
  const open = indexedDB.open('works', 1);
  open.onupgradeneeded = () => open.result.createObjectStore('keys');
  await done(open);
  const shelf = () => open.result.transaction('keys', 'readwrite').objectStore('keys');
  await done(shelf().put(mine.privateKey, 'mine'));
  const back = await done(shelf().get('mine'));
  return (await crypto.subtle.deriveBits({ name: 'ECDH', public: mine.publicKey }, back, 256)).byteLength === 32;
}

/* The start: a PC that is known, or one whose code the app has just read. Then the screens, which find their way under WAY. */
(async () => {
  const works = { secure: isSecureContext, subtle: !!(window.crypto && crypto.subtle), webrtc: typeof RTCPeerConnection === 'function', from: location.origin };
  try { await known.load(); works.store = true; } catch (e) { works.store = String(e); }
  works.keys = await keepsKeys().catch(String);
  let p = known.latest();
  works.known = !!(p && p.slot);
  app.tell({ t: 'note', v: JSON.stringify(works) });
  if (!works.known) {
    p = await known.read(await app.ask('scan'));
    p.me = await letters.pair();
    p.says = { name: 'App', tablet: false };
  }
  window.WAY = wayTo(p, { keep: () => known.keep(p), lose() { app.tell({ t: 'note', v: 'taken off the list' }); }, wait(d) { app.tell({ t: 'note', v: 'the PC asks: ' + d }); }, page: async () => true });
  for (const code of SCREENS) {
    const e = document.createElement('script');
    e.textContent = code;
    document.body.append(e);
  }
})().catch(e => app.tell({ t: 'note', v: 'broke: ' + e }));
