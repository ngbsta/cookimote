/* ---- the introduction service ----
   Brings a phone and a PC together that are not in the same network. It passes on letters that it cannot open: once the two have found each other they talk
   directly, and nothing of that goes through here. Whoever takes this over can keep them apart, but not come between them, see docs/remote.md.
   One thing it keeps for good: which number of nine digits belongs to which hub. No names, no addresses, no passwords.

   A PC takes a hub by showing the key whose hash is the hub's name. It says which slots it knows, one for each phone and each open invitation. For a slot it did
   not name the answer is the same as for a PC that is switched off, so nobody can find out from here whether there is one. */
import { DurableObject } from 'cloudflare:workers';

const LONGEST = 16000, LETTERS = 12, PHONES = 24, SLOTS = 200, ID = /^[\w-]{22}$/, NUMBER = /^[1-9]\d{8}$/, DAY = 864e5;
const say = o => JSON.stringify(o), older = (a, b) => { const [x, y] = [a, b].map(v => v.split('.').map(Number)); for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return !(x[i] > y[i]); return false; };
/* A number below n, each of them as likely as the others. */
function below(n) { const top = Math.floor(2 ** 32 / n) * n, a = new Uint32Array(1); do crypto.getRandomValues(a); while (a[0] >= top); return a[0] % n; }
async function nameOf(key) { const h = new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(key))); return btoa(String.fromCharCode(...h.slice(0, 16))).replace(/\+/g, '-').replace(/\//g, '_').slice(0, 22); }
/* Says one thing and hangs up. A browser cannot see the status of a connection that was refused, only that there was none. */
function only(o) { const [mine, theirs] = Object.values(new WebSocketPair()); theirs.accept(); theirs.send(say(o)); theirs.close(1000); return new Response(null, { status: 101, webSocket: mine }); }

export default {
  async fetch(q, env) {
    const [, v, hub, slot, more] = new URL(q.url).pathname.split('/');
    if (q.headers.get('Upgrade') !== 'websocket') return new Response('Cookimote\n', { status: v ? 404 : 200 });
    const number = v === '2' && NUMBER.test(hub) && slot === undefined;
    if (!number && (v !== '1' || !ID.test(hub) || more !== undefined || (slot !== undefined && !ID.test(slot)))) return new Response(null, { status: 404 });
    // No other page may send its visitors here.
    const from = q.headers.get('Origin'); if (from && !env.DOORS.split(' ').includes(from)) return new Response(null, { status: 403 });
    // One home, not one device: a provider hands out whole ranges of the long addresses.
    const ip = (q.headers.get('CF-Connecting-IP') || '').split(':'), who = ip.length > 1 ? ip.slice(0, 4).join(':') : ip[0];
    if (!(await env.CALLS.limit({ key: who })).success) return slot || number ? only({ t: 'busy' }) : new Response(null, { status: 429 });
    return number ? env.NUMBERS.get(env.NUMBERS.idFromName(hub)).fetch(q) : env.HUBS.get(env.HUBS.idFromName(hub)).fetch(q);
  },
};

/* One for each PC. It sleeps while nobody writes, so what it has to know hangs on the connections themselves. */
export class Hub extends DurableObject {
  // Asked by a PC now and then whether anybody is still there. Answered without waking anything.
  constructor(ctx, env) { super(ctx, env); ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair('ping', 'pong')); }
  open(tag) { return this.ctx.getWebSockets(tag).filter(s => s.readyState === 1); }
  async fetch(q) {
    const [, , hub, slot] = new URL(q.url).pathname.split('/'), [mine, theirs] = Object.values(new WebSocketPair());
    if (!slot) {
      if (await nameOf(q.headers.get('X-Cookimote-Key') || '') !== hub) return new Response(null, { status: 404 });
      for (const s of this.open('pc')) s.close(4001, 'replaced');
      const ip = (q.headers.get('CF-Connecting-IP') || '').split(':');
      this.ctx.acceptWebSocket(theirs, ['pc']); theirs.serializeAttachment({ slots: [], who: ip.length > 1 ? ip.slice(0, 4).join(':') : ip[0], hub });
    } else {
      const [pc] = this.open('pc'), all = this.open('phone'); if (!pc || !pc.deserializeAttachment().slots.includes(slot)) return only({ t: 'away' });
      if (all.length >= PHONES) all[0].close(4002, 'too many');
      const n = crypto.randomUUID(); this.ctx.acceptWebSocket(theirs, ['phone', n]); theirs.serializeAttachment({ n, slot, left: LETTERS });
    }
    return new Response(null, { status: 101, webSocket: mine });
  }
  /* The number of this PC: always the same one. It is drawn once, and one that anybody ever had is not drawn again. A few in a minute for one home, as nobody needs more. */
  async number({ who, hub }) {
    const mine = await this.ctx.storage.get('number'); if (mine) return mine;
    if (!(await this.env.NEW.limit({ key: who || '-' })).success) return '';
    for (let i = 0; i < 20; i++) {
      const n = String(1e8 + below(9e8)); if (!await this.env.NUMBERS.get(this.env.NUMBERS.idFromName(n)).claim(hub)) continue;
      await this.ctx.storage.put('number', n); return n;
    }
    return '';
  }
  /* Somebody calls by the number. False if nobody is there who would answer. */
  calls(from, m) {
    const [pc] = this.open('pc'); if (!pc || !pc.deserializeAttachment().byNumber) return false;
    pc.send(say({ t: 'letter', from: '#' + from, slot: 'number', m })); return true;
  }
  async webSocketMessage(s, m) {
    let v; try { v = JSON.parse(m); } catch (e) {}
    if (typeof m !== 'string' || m.length > LONGEST || !v) return s.close(1008, 'nonsense');
    const me = s.deserializeAttachment();
    if (me.slots) {
      if (v.t === 'hello') {
        // The one thing that can be done to a PC from here: telling it that its version is no longer safe. It switches remote access off then.
        if (typeof v.ver !== 'string' || older(v.ver, this.env.OLDEST_SAFE)) { s.send(say({ t: 'unsafe' })); return s.close(1000); }
        s.serializeAttachment({ ...me, slots: (Array.isArray(v.slots) ? v.slots : []).filter(x => ID.test(x)).slice(0, SLOTS), byNumber: v.number === true && v.open !== false });
        // Versions before 3.3 do not ask for a number, and are told nothing of it.
        const number = v.number === true ? await (this.drawn ||= this.number(me).finally(() => { this.drawn = null; })) : ''; s.send(say(number ? { t: 'hello', number } : { t: 'hello' }));
      } else if (v.t === 'letter' && typeof v.to === 'string' && v.to[0] === '#') {
        const n = await this.ctx.storage.get('number'); if (n) await this.env.NUMBERS.get(this.env.NUMBERS.idFromName(n)).answers(v.to.slice(1), String(v.m));
      } else if (v.t === 'letter' && typeof v.to === 'string') for (const p of this.open(v.to)) p.send(say({ t: 'letter', m: String(v.m) }));
    } else if (v.t === 'letter') {
      if (--me.left < 0) return s.close(1008, 'too many');
      s.serializeAttachment(me); const [pc] = this.open('pc');
      if (pc) pc.send(say({ t: 'letter', from: me.n, slot: me.slot, m: String(v.m) })); else { s.send(say({ t: 'away' })); s.close(1000); }
    }
  }
  webSocketClose(s, code) { try { s.close(code === 1005 || code === 1006 ? 1000 : code); } catch (e) {} }
}

/* ---- one for each number, whether a PC has it or not ----
   Whoever types a number and a password talks to this one, and it passes on what is said, see "The number and the password" in docs/protocol.md. The password is never part of it.
   A number that nobody has, a PC that is off and a wrong password look the same from outside: the same answers, in the same order, after about the same time. So this one plays a PC
   whenever none is there. It also counts who came with a wrong password and makes them wait. The PC does that by itself as well: it does not have to believe what is said here. */
const AGAIN = [5, 15, 30, 60, 120, 240, 480, 960, 1920, 3600], half = v => typeof v === 'string' && /^[\w-]{43}$/.test(v);
const P = 2n ** 256n - 2n ** 224n + 2n ** 192n + 2n ** 96n - 1n, B = 0x5ac635d8aa3a93e7b3ebbd55769886bc651d06b0cc53b0f63bce3c3e27d2604bn;
/* Whether these are the first half of a point of P-256. A PC does not answer anything else, so nobody may find out here who looks at that. */
function onCurve(b64) {
  let x = 0n; for (const c of atob(b64.replace(/-/g, '+').replace(/_/g, '/') + '=')) x = x * 256n + BigInt(c.charCodeAt(0));
  const y2 = ((x ** 3n - 3n * x + B) % P + P) % P; let r = 1n, n = y2; for (let e = (P + 1n) / 4n; e; e >>= 1n) { if (e & 1n) r = r * n % P; n = n * n % P; }
  return x < P && r * r % P === y2;
}
export class Numbered extends DurableObject {
  /* Whether it belongs to this hub. The first one to ask gets it, for good. */
  async claim(hub) { const has = await this.ctx.storage.get('hub'); if (!has) await this.ctx.storage.put('hub', hub); return !has || has === hub; }
  async fetch() {
    const [mine, theirs] = Object.values(new WebSocketPair()), all = this.ctx.getWebSockets().filter(s => s.readyState === 1), n = crypto.randomUUID();
    if (all.length >= PHONES) all[0].close(4002, 'too many');
    this.ctx.acceptWebSocket(theirs, [n]); theirs.serializeAttachment({ n, step: 0 }); return new Response(null, { status: 101, webSocket: mine });
  }
  /* How often somebody was wrong, when that was last, and how long a PC would take to answer if there were one. */
  async known() { return await this.ctx.storage.get('known') || { wrong: 0, last: 0, lag: 40 + below(220) }; }
  async keep(k) { await this.ctx.storage.put('known', k); await this.ctx.storage.setAlarm(Date.now() + DAY); }
  async alarm() { await this.ctx.storage.delete('known'); }
  /* So many seconds nobody may try. A little longer than the PC would say. */
  left(k) { return k.wrong ? Math.max(0, Math.ceil((k.last - Date.now()) / 1000 + AGAIN[Math.min(k.wrong, AGAIN.length) - 1] + 1)) : 0; }
  tell(s, o) { try { s.send(say({ t: 'letter', m: say(o) })); } catch (e) {} }
  end(s, o) { this.tell(s, o); try { s.close(1000); } catch (e) {} }
  async webSocketMessage(s, m) {
    let v, o; try { v = JSON.parse(m); o = JSON.parse(v.m); } catch (e) {}
    const me = s.deserializeAttachment(), k = await this.known(), wait = this.left(k);
    if (typeof m !== 'string' || m.length > LONGEST || !o || v.t !== 'letter' || me.step > 1 || me.busy) return s.close(1008, 'nonsense');
    if (wait) return this.end(s, { no: 'wait', s: wait });
    const said = me.step ? { p: o.p } : { a: o.a }, first = !me.step;
    if (first && (!half(o.a) || !onCurve(o.a))) return this.end(s, { no: 'code', s: 0 });
    // The proof is the one guess that somebody has. It counts before anybody has looked at it: who hangs up now has guessed all the same.
    if (!first) { k.wrong++; k.last = Date.now(); }
    await this.keep(k); s.serializeAttachment({ ...me, step: me.step + 1, busy: true });
    const hub = await this.ctx.storage.get('hub'), there = hub && half(said.p || said.a) && await this.env.HUBS.get(this.env.HUBS.idFromName(hub)).calls(me.n, say(said));
    // Nobody is there, or nobody says anything for too long: then this one answers, as a PC would. A PC that has lost its connection looks for a while as if it were still there. After the first time that is known, and the wait
    // does not give away again that the number belongs to somebody.
    const mute = there && Date.now() - (await this.ctx.storage.get('mute') || 0) < 300000;
    setTimeout(async () => { if (await this.plays(me.n, me.step + 1) && there && !mute) await this.ctx.storage.put('mute', Date.now()); }, there && !mute ? 7000 : k.lag + below(50));
  }
  async plays(n, step) {
    const [s] = this.ctx.getWebSockets(n), me = s && s.readyState === 1 && s.deserializeAttachment(); if (!me || !me.busy || me.step !== step) return;
    if (step > 1) { this.end(s, { no: 'code', s: this.left(await this.known()) }); return true; }
    const pair = await crypto.subtle.generateKey({ name: 'ECDH', namedCurve: 'P-256' }, true, ['deriveBits']), { x } = await crypto.subtle.exportKey('jwk', pair.publicKey);
    s.serializeAttachment({ ...me, busy: false }); this.tell(s, { b: x }); return true;
  }
  /* The PC has answered. */
  async answers(n, m) {
    const [s] = this.ctx.getWebSockets(n), me = s && s.readyState === 1 && s.deserializeAttachment(); let o; try { o = JSON.parse(m); } catch (e) {} if (!o) return;
    await this.ctx.storage.delete('mute');
    // The right password: what was counted before is forgotten, also if nobody waits for the answer any more.
    if (typeof o.i === 'string') await this.ctx.storage.delete('known');
    if (!me || !me.busy) return;
    if (me.step === 1 && half(o.b)) { s.serializeAttachment({ ...me, busy: false }); return this.tell(s, { b: o.b }); }
    if (me.step === 2 && typeof o.i === 'string') return this.end(s, { i: o.i });
    this.end(s, { no: o.no === 'wait' ? 'wait' : 'code', s: Math.max(this.left(await this.known()), o.no === 'wait' ? Math.min(3600, +o.s || 0) : 0) });
  }
  webSocketClose(s, code) { try { s.close(code === 1005 || code === 1006 ? 1000 : code); } catch (e) {} }
}
