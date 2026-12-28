/* ---- the number and the password of a PC, or the six digits ----
   Whoever has no camera at hand types what the window of the PC shows, and out of that this device gets an invitation, as if it had scanned the QR code.
   The password never leaves this device, nor does anything out of which it could be found. How that goes is called CPace (draft-irtf-cfrg-cpace), here on the curve P-256 and
   with nothing but the first half of each point, as that is what a browser gives out. Both make the same starting point out of number and password, each multiplies it with a
   number of its own, and what both get out of the two results is their key. Whoever listens learns nothing that a list of passwords could be tried on. Whoever takes the place
   of one of them, the introduction service included, has one guess, and after a wrong one the PC lets nobody try for a while. On the PC: src/remote/password.rs.

   PCs before 3.3, and those that have no number yet, show six digits instead. With these it goes the same way. The first two only say where the two meet: in one of a hundred
   rooms at the introduction service, which anybody may enter. The other four are what nobody else may know (src/remote/code.rs). */
const curve = (() => {
  const P = 2n ** 256n - 2n ** 224n + 2n ** 192n + 2n ** 96n - 1n;
  const B = 0x5ac635d8aa3a93e7b3ebbd55769886bc651d06b0cc53b0f63bce3c3e27d2604bn;
  const number = bytes => bytes.reduce((n, x) => n * 256n + BigInt(x), 0n);
  const bytes = n => Uint8Array.from(n.toString(16).padStart(64, '0').match(/../g), h => parseInt(h, 16));
  function power(n, e) {
    let r = 1n;
    for (; e; e >>= 1n) {
      if (e & 1n) r = r * n % P;
      n = n * n % P;
    }
    return r;
  }
  /* The whole point out of its first half: y² = x³ − 3x + b. odd: which of the two. Null if there is none. */
  function lift(half, odd = 0) {
    const x = number(half);
    if (x >= P) return null;
    const square = ((x ** 3n - 3n * x + B) % P + P) % P, y = power(square, (P + 1n) / 4n);
    if (y * y % P !== square) return null;
    return letters.join([4], half, bytes((y & 1n) === BigInt(odd) ? y : P - y));
  }
  return { lift };
})();

/* What is said over a line, one after the other. until(is) waits for something, for nine seconds at most, and says whether it came. */
function talkOver(w) {
  const said = [];
  let open = false, shut = false, wake = null;
  const stir = () => { if (wake) wake(); };
  w.onopen = () => { open = true; stir(); };
  w.onmessage = e => { said.push(JSON.parse(e.data)); stir(); };
  w.onerror = w.onclose = () => { shut = true; stir(); };
  async function until(is) {
    const end = Date.now() + 9000;
    while (!is() && !shut && Date.now() < end) await Promise.race([new Promise(r => { wake = r; }), pause(end - Date.now())]);
    return is();
  }
  return {
    opened: () => until(() => open),
    say: o => w.send(JSON.stringify({ t: 'letter', m: JSON.stringify(o) })),
    hear: async () => { await until(() => said.length); return said.shift(); },
    end() { w.onopen = w.onmessage = w.onerror = w.onclose = null; w.close(); },
  };
}

const digest = async s => new Uint8Array(await crypto.subtle.digest('SHA-256', letters.raw(s)));
/* Both promise { i, pc }: the invitation as it would stand in the QR code, and what the PC is called. Or they fail with { why, s }: code (wrong; for so many seconds nobody may
   try again), empty (nobody is there who shows these digits), wait for so many seconds, or what is in the way of a call. */
async function meet(digits) {
  const near = digits.slice(0, 2), room = 'cookimote-code-' + near, name = async s => b64((await digest(s)).slice(0, 16));
  const to = [await name(room), await name(room + '-slot')];
  return agree('cookimote code 1', near, digits, () => line.open(...to));
}
/* Spaces and dashes in a password do not count, so nobody has to type them. A number that nobody has, a PC that is off and a wrong password are answered in the same way. */
function meetBy(number, password) {
  const word = number + '\n' + password.normalize('NFC').replace(/[\s-]/gu, '');
  return agree('cookimote password 1', '', word, () => line.dial(number));
}

/* kind: what it is about. word: what only the two may know, and near: what of that everybody may. */
async function agree(kind, near, word, open) {
  const { raw, join, mac } = letters, fail = (why, s) => { throw { why, s }; };
  let start = null;
  for (let i = 0; !start; i++) start = curve.lift(await digest([kind, word, i].join('\n')));
  const me = await letters.pair(), mine = await letters.meet(me.k, start), talk = talkOver(open());

  /* What the PC answers. If nobody is there who shows these digits, the service says so at once. */
  async function answer() {
    const v = await talk.hear();
    if (!v || v.t !== 'letter') fail(v ? { away: 'empty', busy: 'busy' }[v.t] || 'code' : 'code');
    const a = JSON.parse(v.m);
    if (a.no) fail(a.no === 'wait' ? 'wait' : 'code', a.s);
    return a;
  }
  async function unseal(key, sealed) {
    const k = await crypto.subtle.importKey('raw', (await mac(key, raw('key'))).slice(0, 16), 'AES-GCM', false, ['decrypt']);
    const iv = (await mac(key, raw('iv'))).slice(0, 12);
    try { return JSON.parse(textOf(await crypto.subtle.decrypt({ name: 'AES-GCM', iv }, k, sealed))); } catch (e) { return fail('code'); }
  }
  try {
    if (!await talk.opened()) fail(await line.missing());
    talk.say({ v: 1, a: b64(mine) });
    const theirs = unb64((await answer()).b), point = theirs.length === 32 && curve.lift(theirs);
    if (!point) fail('code');
    const key = await mac(await letters.meet(me.k, point), join(raw(kind + '\n' + near + '\n'), mine, theirs));
    talk.say({ p: b64(await mac(key, raw('phone'))) });
    return await unseal(key, unb64((await answer()).i));
  } finally { talk.end(); }
}
