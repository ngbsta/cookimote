/* ---- the sound of the PC ----
   It comes in small packets on a channel of its own, and one that gets lost is not asked for again: see "Sound" in docs/protocol.md. The browser unpacks them, and
   what comes out waits for a moment before it is played, because a network does not deliver in time with the music. How long that has to be follows from how they come.
     sound.play(on)     whether somebody wants to hear it. Nothing comes over as long as nobody does
     sound.barred       the PC cannot send it over this way: nothing there can pack it
     sound.begin()      there is a connection, sound.end() it is over
     sound.late()       promises by how many ms what is heard here is behind what the PC plays, as far as this side knows, and how often it was interrupted */

/* Plays what it is handed, one piece after the other. This function goes over to the thread that feeds the loudspeaker: it may use nothing from outside. */
function speaker() {
  const RATE = 48000, ROOM = 1 << 17;      // values that find room, which is more than two seconds
  const FADE = 128;                        // so many a sound takes to come and to go, or it would crack
  const MOST = RATE / 10;                  // more than this is not caught up with little by little
  registerProcessor('speaker', class extends AudioWorkletProcessor {
    constructor() {
      super();
      this.sides = [new Float32Array(ROOM), new Float32Array(ROOM)];
      this.at = this.end = 0;              // the value that is played next, and the place of the next one that comes
      this.on = this.dry = false;
      this.fade = 0;
      this.speed = 1;
      this.first = RATE * .06;             // so much has to be there before it begins
      this.spare = RATE * .024;            // and so much is to be left over when it is scarcest
      this.gaps = 0;
      this.count();
      this.port.onmessage = e => { if (e.data.l) this.take(e.data); else this.port.postMessage({ level: this.end - this.at, gaps: this.gaps }); };
    }
    count() {
      this.least = Infinity;
      this.counted = 0;
    }
    take({ l, r, goesOn }) {
      if (this.dry) this.more(goesOn && l.some(v => v));
      for (let i = 0; i < l.length; i++) {
        this.sides[0][(this.end + i) % ROOM] = l[i];
        this.sides[1][(this.end + i) % ROOM] = r[i];
      }
      this.end += l.length;
      // Nothing was played for a while, although it should have been.
      if (this.end - this.at > ROOM / 2) this.at = this.end - this.first;
    }
    process(inputs, [[l, r = l]]) {
      const n = l.length, level = this.end - this.at;
      if (!this.on && level < this.first) return true;
      this.on = true;
      this.watch(level, n);
      // The last of it goes quietly.
      const left = Math.floor(level / this.speed) - 1, scarce = left < n;
      for (let i = 0; i < n && i < left; i++) {
        this.fade = Math.min(1, scarce ? Math.min(this.fade + 1 / FADE, (left - i) / FADE) : this.fade + 1 / FADE);
        l[i] = this.value(0) * this.fade;
        r[i] = this.value(1) * this.fade;
        this.at += this.speed;
      }
      if (scarce) { this.on = false; this.dry = true; this.fade = 0; }
      return true;
    }
    value(side) {
      const i = Math.floor(this.at), part = this.at - i, s = this.sides[side], a = s[i % ROOM];
      return part ? a + (s[(i + 1) % ROOM] - a) * part : a;
    }
    /* There was nothing left, and now something comes. If the music simply goes on, it came too late: next time more has to be there. If not, it had come to an end. */
    more(goesOn) {
      this.dry = false;
      if (!goesOn) return;
      this.gaps++;
      this.first = Math.min(this.first + RATE * .01, RATE * .2);
      this.spare = Math.min(this.spare + RATE * .004, RATE * .06);
      this.count();
    }
    /* Every second: is more left over than there has to be? The two PCs also do not agree by a hair on how long a second is. */
    watch(level, n) {
      this.least = Math.min(this.least, level);
      this.counted += n;
      if (this.counted < RATE) return;
      const extra = this.least - this.spare;
      if (extra > MOST) { this.at = Math.round(this.at + extra); this.fade = 0; }
      const speed = extra > RATE * .004 ? 1.004 : extra < -RATE * .004 ? .996 : 1;
      if (speed === 1) this.at = Math.round(this.at);
      this.speed = speed;
      this.count();
    }
  });
}

const sound = (() => {
  const HEAD = 5;                          // bytes in front of a packet: which turn it belongs to, and where in it
  let wanted = false, barred = false, channel = null, context = null, player = null, decoder = null;
  let about = null, next = -1, goesOn = false;      // what the PC has said about the packets, where the next one should stand, and whether what comes out next follows on what was before

  /* ---- what plays it ---- */
  async function open() {
    const mine = context = new AudioContext({ latencyHint: 'interactive', sampleRate: 48000 });
    const code = URL.createObjectURL(new Blob([`(${speaker})()`], { type: 'text/javascript' }));
    await mine.audioWorklet.addModule(code);
    URL.revokeObjectURL(code);
    if (context !== mine) return;
    player = new AudioWorkletNode(mine, 'speaker', { numberOfInputs: 0, outputChannelCount: [2] });
    player.connect(mine.destination);
  }
  function shut() {
    if (context) context.close();
    context = player = null;
  }

  /* ---- from the packets to what can be played ---- */
  function unpack(v) {
    if (decoder && decoder.state !== 'closed') decoder.close();
    about = v;
    next = -1;
    decoder = new AudioDecoder({ output: ready, error: e => oops.add('sound: ' + e.message) });
    decoder.configure({ codec: v.codec, sampleRate: v.rate, numberOfChannels: v.ch, ...(v.d && { description: unb64(v.d) }) });
  }
  function ready(data) {
    const [l, r] = [0, 1].map(planeIndex => {
      const side = new Float32Array(data.numberOfFrames);
      data.copyTo(side, { planeIndex, format: 'f32-planar' });
      return side;
    });
    next = (next + data.numberOfFrames) >>> 0;
    data.close();
    if (player) player.port.postMessage({ l, r, goesOn }, [l.buffer, r.buffer]);
    goesOn = true;
  }
  function packet(b) {
    if (!about || b[0] !== about.n || !decoder || decoder.state !== 'configured') return;
    // There was silence in between, or packets were lost: neither has to be waited for. Up to a fifth of a second it may only be the browser that has not unpacked everything yet.
    const at = new DataView(b.buffer, b.byteOffset).getUint32(1);
    if (Math.abs(at - next) > about.rate / 5) { next = at; goesOn = false; }
    decoder.decode(new EncodedAudioChunk({ type: 'key', timestamp: 0, data: b.subarray(HEAD) }));
  }
  on.sound = v => {
    barred = !!v.no;
    if (channel && !barred) unpack(v);
    if (on.muted) on.muted();
  };

  /* ---- whether it is wanted, and whether there is a way ---- */
  function begin() {
    end();
    if (!wanted || !live) return;
    open().catch(e => oops.add('sound: ' + e.message));
    channel = way.beside('sound', packet);
  }
  function end() {
    if (channel) channel.close();
    channel = about = null;
    barred = false;
    shut();
  }
  async function late() {
    if (!player) return null;
    const mine = player, heard = new Promise(ok => { mine.port.onmessage = e => ok(e.data); mine.port.postMessage({}); }), { level, gaps } = await heard;
    return { ms: Math.round(rtt / 2 + level / 48 + (context.baseLatency + (context.outputLatency || 0)) * 1000), gaps };
  }
  return {
    begin, end, late,
    get wanted() { return wanted; },
    get barred() { return barred; },
    play(v) { wanted = v; begin(); },
  };
})();
