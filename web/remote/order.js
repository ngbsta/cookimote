/* ---- what the keys and the buttons say, one after the other ----
   Sometimes something else has to be over there before the next of them, see clips.js. Until then they wait here, and nothing gets ahead. */
const order = (() => {
  let waiting = null;
  const comesUp = m => /^K$|^K\w+,0|^b.0/.test(m);
  function put(m) { if (waiting) waiting.push(m); else if (typeof m === 'function') m(); else send(m); }
  async function wait(job) {
    const mine = waiting = [], good = await job().catch(() => false);
    if (waiting !== mine) return;
    waiting = null;
    for (const m of mine) if (good || comesUp(m)) put(m);
  }
  return {
    get waits() { return !!waiting; },
    put,
    /* When it is its turn, everything behind it waits until `job` is done. If that promises false, nobody wants any more what has been pressed meanwhile, but what was held before still comes up. */
    after(job) { put(() => wait(job)); },
    /* There is a new connection: whatever was meant for the old one is gone. */
    begin() { waiting = null; },
  };
})();
