/* ---- a page that nobody sees ----
   It connects to another PC for nothing but files (carry.js), and closes once there is nothing left to do or it does not get there. The other PC does not take that for being controlled. */
const offer = { mate: /*MATE*/0, carry: true, talk: { v: SPEAKS, min: SPEAKS } };
let way = { open() {}, close() {}, send() {}, paired: () => true };      // the way there, once the program has said which PC it is
const REST = 3000;                       // ms: something more may come right behind
const oops = { add: what => program.tell({ t: 'oops', v: what }), say() {} };
const close = () => program.tell({ t: 'close' });
const view = {
  state(s) { if (s === 'off') close(); },
  later: close,
  road() {}, delay() {}, hint() {}, left() {},
};
on.live = v => {
  program.tell({ t: 'stands', live: true });
  carry.begin(v.files);
};
on.gone = () => program.tell({ t: 'stands', live: false });

let idle = 0;
setInterval(() => {
  idle = carry.busy || !live ? 0 : idle + 1000;
  if (idle >= REST) { ask({ t: 'leave' }); close(); }
}, 1000);
const HEARS = {
  async pc(v) {
    if (!v.p) return close();
    carry.by = v.by;
    const p = await mates.read(v.p);
    offer.at = v.at;
    way = wayTo(p, { keep: () => mates.keep(p), lose: () => program.tell({ t: 'lost' }), wait() {}, page: async () => true, says: offer });
    connect();
  },
  sends: v => carry.ours(v.l),
};
program.open(v => { if (HEARS[v.t]) HEARS[v.t](v); }, () => {});
