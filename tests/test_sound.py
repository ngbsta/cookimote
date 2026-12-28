"""The sound of a PC that is controlled, heard on the one that controls it. Needs root, for the networks, and MINIFLARE (see tests/hub.mjs). What Windows takes off the loudspeaker is a tone here;
the real thing is tried by tests/windows/sound.py.
    python3 test_sound.py [part ...]
`long` (ten minutes) only runs when it is asked for."""
from two import *
from common import sync_playwright
c = Check()
TONE = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'tone.aac')
# Whatever a page plays goes past a meter as well: how loud it is right now, how high, and when it could be heard first.
METER = """(() => {
  const plug = AudioNode.prototype.connect; window.EARS = { at: 0, first: 0 };
  AudioNode.prototype.connect = function (to, ...more) {
    if (to !== this.context.destination) return plug.call(this, to, ...more);
    const m = EARS.meter = this.context.createAnalyser(); m.fftSize = 8192; m.smoothingTimeConstant = 0; plug.call(this, m); plug.call(m, to); EARS.context = this.context;
    const last = this.context.createAnalyser(); last.fftSize = 128; plug.call(this, last);      // the one above says how high it is, but what it holds is a sixth of a second old
    const look = () => { if (EARS.meter !== m) return; const v = new Float32Array(128); last.getFloatTimeDomainData(v); if (!EARS.first && v.some(x => Math.abs(x) > .02)) EARS.first = Date.now() + (this.context.outputLatency || 0) * 1000; setTimeout(look, 2); }; look(); return to;
  };
  window.pitch = () => { const m = EARS.meter; if (!m) return 0; const v = new Uint8Array(m.frequencyBinCount); m.getByteFrequencyData(v); const top = Math.max(...v); return top < 60 ? 0 : Math.round(v.indexOf(top) * m.context.sampleRate / m.fftSize); };
})()"""
near = lambda v, w: abs(v - w) < 8
def fine(w, *far): c('no errors in any window', not (l := w.errors() + [e for r in far for e in r.errors]), l[:3])
def pitch(r): return r.evaluate("pitch()")
def hears(r, hz, s=4): return until(lambda: near(pitch(r), hz), s)
def late(r): return r.evaluate("sound.late()")
def two(pw, home=True, **k):
    w = Two(pw, home=home, env=dict(COOKIMOTE_AAC=TONE), **k); w.B.scripts = (METER, KEEP); w.pair(); return w, w.A, w.B
def talk(r): return r.evaluate("(async () => { let n = 0; for (const s of (await kept.getStats()).values()) if (s.type === 'data-channel' && s.label === 'sound') n += s.bytesReceived; return n; })()")
# The page keeps its connection to itself.
KEEP = "(R => { window.RTCPeerConnection = function (...a) { return window.kept = new R(...a); }; })(RTCPeerConnection)"

def home(pw):
    """In one house: as it is, at once, and not a byte while nothing plays."""
    w, A, B = two(pw); r = B.connect('OFFICE-PC'); time.sleep(1)
    c('nothing plays: nothing comes over', talk(r) == 0 and pitch(r) == 0, talk(r)); l = []
    for i in range(5):
        r.evaluate("EARS.first = 0"); t = time.time() * 1000; A.s.set(tone=440); ok = until(lambda: r.evaluate("EARS.first"), 3); l.append(round(r.evaluate("EARS.first") - t)) if ok else None
        if not i: c('it plays: that can be heard, as high as it is there', ok and hears(r, 440), pitch(r))
        A.s.set(tone=0); time.sleep(.9)
    c('  … less than 150 ms later', l and sorted(l)[len(l) // 2] < 150, l); print('      after', l, 'ms')
    n = talk(r); time.sleep(1); c('silence again: nothing comes over', talk(r) == n and pitch(r) == 0, (n, talk(r)))
    A.s.set(tone=880); c('without a click into the window before', hears(r, 880)); time.sleep(3); v = late(r); c('  … nothing is missing', v['gaps'] == 0, v); print('      this side says', v)
    A.s.set(speaker=2); time.sleep(.6); c('another output is chosen there: it goes on', hears(r, 880)); A.s.set(speaker=0); c('there is none any more: silence', until(lambda: pitch(r) == 0, 3)); A.s.set(speaker=1); c('  … it is plugged in again: so is the sound', hears(r, 880))
    r.click('#optb'); on = lambda: r.get_attribute('#hear', 'aria-checked'); c('the options say that it is on', on() == 'true'); r.click('#hear'); c('switched off: silence', until(lambda: pitch(r) == 0 or r.evaluate("EARS.context.state") == 'closed', 3) and on() == 'false');
    n = talk(r); time.sleep(1); c('  … and nothing comes over', talk(r) == n, (n, talk(r))); r.close(); until(lambda: rowof(B, 'OFFICE-PC')[1] == 'Online', 8)
    r = B.connect('OFFICE-PC'); time.sleep(.6); c('the next time it is still off', not r.evaluate("sound.wanted") and talk(r) == 0); r.click('#optb'); r.click('#hear'); c('  … and on again with a click', hears(r, 880)); r.click('#optb')
    A.s.set(tone=440); r.evaluate("Object.defineProperty(document, 'hidden', { get: () => true }); document.dispatchEvent(new Event('visibilitychange'))"); time.sleep(1); c('the window is made small: the picture rests, the sound goes on', hears(r, 440)); r.close(); fine(w, r); w.end()

def far(pw):
    """From one house to another: packed, which takes a tenth of it. And if it changes which of the two it is, it changes as well."""
    w, A, B = two(pw, home=False); r = B.connect('OFFICE-PC'); A.s.set(tone=440); c('from afar it can be heard as well', hears(r, 440), pitch(r)); time.sleep(1); n = talk(r); time.sleep(3); k = (talk(r) - n) / 3000; c('  … packed', 5 < k < 30, k); print('      ', round(k, 1), 'KB a second')
    v = late(r); c('  … nothing is missing', v['gaps'] == 0, v); print('      this side says', v); r.close(); fine(w, r); w.end()
    w = Two(pw, home=False); w.B.scripts = (METER, KEEP); w.pair(); r = w.B.connect('OFFICE-PC'); w.A.s.set(tone=440); time.sleep(1.5); r.click('#optb'); c('a PC that has nothing to pack it with sends none', pitch(r) == 0 and talk(r) == 0, (pitch(r), talk(r)))
    c('  … and the options say why', r.is_visible('#mute') and 'encoder' in r.inner_text('#mute') and r.is_disabled('#hear') and r.get_attribute('#hear', 'aria-checked') == 'false', r.inner_text('#menu')); fine(w, r); w.end()

def busy(pw):
    """The sound does not suffer from the picture, nor the keys from the sound."""
    w, A, B = two(pw); r = B.connect('OFFICE-PC'); keys = lambda: r.evaluate("""async () => { const l = []; for (let i = 0; i < 40; i++) { const t = performance.now(), n = seq + 1; ping(); while (sent[n]) await new Promise(r => setTimeout(r, 1)); l.push(performance.now() - t); await new Promise(r => setTimeout(r, 25)); } return l.sort((a, b) => a - b)[20]; }""")
    A.s.set(anim=1); time.sleep(1); a = keys(); n = r.evaluate("mirror.drawn"); time.sleep(3); f = (r.evaluate("mirror.drawn") - n) / 3; A.s.set(tone=440); hears(r, 440); time.sleep(1); b = keys(); n = r.evaluate("mirror.drawn"); time.sleep(3); g = (r.evaluate("mirror.drawn") - n) / 3
    c('a key takes no longer with sound', b < a + 6, (a, b)); c('  … nor are there fewer pictures', g > f * .85, (f, g)); print(f'      there and back {a:.1f} ms, with sound {b:.1f}; {f:.0f} pictures a second, with sound {g:.0f}')
    time.sleep(20); v = late(r); c('half a minute with pictures all the time: at most one gap', v['gaps'] <= 1, v); c('  … and not late', v['ms'] < 150, v); print('      this side says', v); A.s.set(anim=0); r.close(); fine(w, r); w.end()

def long(pw):
    w, A, B = two(pw); r = B.connect('OFFICE-PC'); A.s.set(tone=440); hears(r, 440); l = []
    for i in range(60): time.sleep(10); l.append(late(r)); assert near(pitch(r), 440), (i, pitch(r))
    c('ten minutes: nothing is missing', l[-1]['gaps'] <= 1, l[-1]); c('  … and it does not fall behind', max(x['ms'] for x in l) < 150, [x['ms'] for x in l][::6]); fine(w, r); w.end()

def rowof(p, name): return next((r for r in p.rows() if r[0] == name), None)
PARTS = dict(home=home, far=far, busy=busy, long=long)
if __name__ == '__main__':
    for n in sys.argv[1:] or ['home', 'far', 'busy']:
        print(n)
        with sync_playwright() as pw: PARTS[n](pw)
    c.end()
