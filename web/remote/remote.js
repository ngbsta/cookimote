/* ---- the window with the screen of another PC ----
   It is about one PC only, and the program around it says which. It opens before anybody sees it, and can be seen from the first picture on. If there is no way to that PC, the list in
   the main window says why, and this one was never there. But once there was a connection it stays, whatever happens. How its parts belong together says docs/layers.md. */
const offer = { mate: /*MATE*/0, talk: { v: SPEAKS, min: SPEAKS } };      // what this PC says about itself in every letter
let way = { open() {}, close() {}, send() {}, paired: () => true };      // the way there. This one leads nowhere: the program has not said yet which PC it is
let seen = false, away = false;                  // whether somebody can see this window, and whether nobody is at this PC
let taken = false;                               // somebody else has the place there

/* ---- the connection: what core/link.js asks for, and what the program wants to know about it ---- */
const view = {
  state(s, why, more) {
    taken = !!(more && more.who) || why === 'managing';
    if (s === 'off' && !seen) return program.tell({ t: 'failed', why, ...more });
    says.state(s, why, more);
    if (s === 'on') return;
    if (GIVEN_UP.includes(why)) program.tell({ t: 'rests' }); else tellHow();
  },
  delay: ms => bar.delay(ms),
  /* Whoever is there now is not to be driven away by somebody who tries again and again. */
  later(go) { if (!taken) retry.later(why, go); },
  road() {}, hint() {}, left() {},
};
const oops = { add: what => program.tell({ t: 'oops', v: what }), say() {} };
const tellHow = more => program.tell({ t: 'stands', live, ms: Math.round(rtt), ...more });
setInterval(() => { if (live) tellHow(); }, 2000);

on.arrived = v => {
  offer.take = false;                            // only the first time: whoever has come since then may stay
  tellHow({ size: [stage.monitor().w, stage.monitor().h] });
  way.at().then(at => program.tell({ t: 'been', at, addr: v.addr }));
  setTimeout(appear, 800);
};
/* Files on their way to the other PC, or on the way here: how far they are says the main window. */
carry.gently = true;
carry.news.begins = (x, out) => { if (out) says.note('fGo', [x.name]); };
carry.news.done = (x, out, why) => { if (out && live && why !== 'left') says.note(why ? 'fBad' : 'fThere', [x.name]); };
/* The last word, before the window goes away. */
function leave() {
  keys.free();
  stopTrying();
  setTimeout(() => program.tell({ t: 'close' }), 50);
}
on.away = () => {
  keys.free();
  drop();
};
on.live = v => {
  keys.begin();
  stage.begin();
  sound.begin();
  carry.begin(v.files);
};
on.gone = sound.end;
on.muted = () => bar.render();
/* Somebody wants to go back there. This PC may have something else going on by now. */
async function rejoin(take) {
  const no = (await program.ask({ t: 'call' })).v;
  if (no) return hangUp('here', { who: no.who });
  offer.take = !!take;
  tryAgain();
}
function appear() {
  if (seen) return;
  seen = true;
  tellHow({ show: true });
  keys.focus();
}

/* ---- what the other PC says ---- */
on.shut = v => says.shut(v.v);
on.noscreen = v => says.blind(v.why || 'other');
on.barred = () => says.note('barred');
on.mons = v => {
  stage.changed(v.l);
  bar.render();
};
on.pictured = () => {
  says.blind('');
  appear();
};

/* ---- what the program around the page says ---- */
function dress(v) {
  speak(v.lang, () => dress(v));
  paint();
  change(v.skin, says.render);
  says.render();
}
const HEARS = {
  async pc(v) {
    dress(v);
    called(v.p);
    carry.by = v.by;
    if (!v.p) return state('off', 'gone');
    const { q = 2, mon = 0, sound: heard = true } = v.p.window || {}, p = await mates.read(v.p);
    stage.look(q, mon);
    sound.play(heard);
    Object.assign(offer, { at: v.at, take: program.take });
    way = wayTo(p, { keep: () => mates.keep(p), lose: () => program.tell({ t: 'lost' }), wait() {}, page: async () => true, says: offer });
    connect();
  },
  looks: dress,
  name: v => called(v),
  again(v) { if (!live) rejoin(v.take); },
  /* What waits here for the other PC, and what is to be said about it. */
  sends: v => carry.ours(v.l),
  says: v => says.text(v.v),
  /* The layout of the keyboard on this PC, as it is right now. */
  keyboard: v => keys.mine(v.v),
  /* This PC is locked, or no longer. */
  away(v) {
    away = v.v;
    keys.free();
    noticed();
  },
  /* How much of the bar the frame of the window keeps for itself. */
  rim: v => page.style.setProperty('--rim', v.v + 'px'),
  /* Somebody on this side has ended it: the pairing is gone, or another PC controls this one now. */
  end: v => hangUp(v.why, { who: v.who }),
  /* The window is about to close. */
  leave,
};
const called = p => {
  const name = p ? p.name : '';
  bar.name(name);
  says.about(name);
};
const noticed = () => stage.rest(away || seen && document.hidden);
document.addEventListener('visibilitychange', noticed);

/* a picture of a theme, now and later */
const themeFile = p => Promise.resolve(p + '?v=%BUILD%'), wordsFile = l => themeFile(`/lang/${l}/remote`);
draw();
change(THEMES.map(k => k.id).find(k => page.classList.contains(k)));
fontsReady(() => skinSay('size'));
page.dataset.live = 1;
program.open(v => { if (HEARS[v.t]) HEARS[v.t](v); }, () => {});
