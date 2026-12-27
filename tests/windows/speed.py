"""How fast the screen of another PC is, on a real Windows: speed.py <Cookimote.exe> <other.exe, see other.py> <folder for pictures>
Both run on this machine and share it, so everything is done twice here: a real pair of PCs is faster. The other program controls this one, which really presses the keys. Needs a second monitor (screens.py), so
that the window with the picture does not show itself. Says how long it takes from a key to the picture with its letter, and how text that scrolls and a film come over in 1080p and 1440p."""
import json, os, subprocess, sys, time
import far
from far import *
PAGE = '''<!doctype html><title>Moving</title><body style="margin:0;overflow:hidden;background:#fff;font:17px/1.5 Segoe UI;color:#111"><div id="t" style="position:absolute;left:8%;width:84%"></div><canvas id="c" style="position:absolute;inset:0;width:100vw;height:100vh;display:none"></canvas><script>
let moved = 0; setInterval(() => { document.title = 'Moving ' + moved; moved = 0; }, 1000);
const film = location.hash === '#film', words = 'the quick brown fox jumps over a lazy dog while Çiğdem reads a long page of text about cookies and remote screens 0123456789'.split(' '); let n = 7; const some = m => (n = (n * 48271) % 2147483647) % m;
if (!film) { t.innerHTML = Array.from({ length: 400 }, () => '<p>' + Array.from({ length: 40 + some(40) }, () => words[some(words.length)]).join(' ') + '</p>').join(''); let y = 0; const go = () => { y = (y + 5) % (t.offsetHeight - innerHeight); t.style.transform = `translateY(${-y}px)`; moved++; requestAnimationFrame(go); }; go(); }
else { c.style.display = 'block'; c.width = 1280; c.height = 720; const x = c.getContext('2d'), s = document.createElement('canvas'); s.width = 2600; s.height = 1500; const g = s.getContext('2d');
  for (let i = 0; i < 900; i++) { const a = some(2600), b = some(1500), r = 30 + some(260), f = g.createRadialGradient(a, b, 0, a, b, r), h = some(360); f.addColorStop(0, `hsla(${h},60%,${25 + some(50)}%,.55)`); f.addColorStop(1, `hsla(${h},60%,30%,0)`); g.fillStyle = f; g.fillRect(a - r, b - r, 2 * r, 2 * r); }
  let k = 0; const go = now => { if (++k % 2 === 0) { const p = now / 4000, z = 1.15 + .15 * Math.sin(p); x.setTransform(z, 0, 0, z, 0, 0); x.drawImage(s, -500 - 400 * Math.sin(p * 1.3), -300 - 250 * Math.cos(p)); moved++; } requestAnimationFrame(go); }; requestAnimationFrame(go); }      // thirty pictures a second, as most films have about that
</script>'''
KEY = '''async n => { const out = [], raf = () => new Promise(requestAnimationFrame), rest = ms => new Promise(r => setTimeout(r, ms)), f = $('field'), say = (t, code) => f.dispatchEvent(new KeyboardEvent(t, { code, key: 'a', keyCode: 65, bubbles: true, cancelable: true }));
  for (let i = 0; i < n; i++) { let was = -1; for (let n = 0; n < 12 && was !== mirror.drawn; n++) { was = mirror.drawn; await rest(260); } const t = performance.now(); say('keydown', 'KeyA'); while (mirror.drawn === was && performance.now() - t < 2000) await raf(); out.push(performance.now() - t); say('keyup', 'KeyA'); await rest(40 + i % 7 * 11); } return out; }'''
def busy(p):
    """Seconds of processor time that a program has needed so far, with everything it has started."""
    r = subprocess.run(['powershell', '-NoProfile', '-Command', f"$a = Get-CimInstance Win32_Process; $l = @({p.p.pid}); do {{ $n = $l.Count; $l += @($a | Where-Object {{ $l -contains $_.ParentProcessId -and $l -notcontains $_.ProcessId }} | ForEach-Object ProcessId) }} while ($l.Count -gt $n); $w = $a | Where-Object {{ $l -contains $_.ProcessId }}; ($w | Measure-Object -Property KernelModeTime -Sum).Sum + ($w | Measure-Object -Property UserModeTime -Sum).Sum"], capture_output=True, text=True).stdout.strip(); return int(r or 0) / 1e7
def moves():
    """How many pictures the page itself has made in the last second: it says so in the title of its window. This machine has no graphics card, so that may be few."""
    l = []; f = ctypes.WINFUNCTYPE(ctypes.c_int, P, P)(lambda h, _: l.append(name(h)) or 1); W.EnumWindows(f, None); return next((t.split('Moving ')[1].split()[0] for t in l if t.startswith('Moving ')), '?')
def main():
    layout('0409'); A, B = Pc(EXE, 'Cookimote', 9223, 'CookimoteWindow'), Pc(OTHER, 'Cookimote Two', 9224, 'TwomoteWindow'); two = Second(); edge = None; page = os.path.join(OUT, 'moving.html'); open(page, 'w', encoding='utf-8').write(PAGE); check('a second monitor', two.plug()); l = monitors(); print('      the monitors:', [(m['w'], m['h']) for m in l], ' processors:', os.cpu_count())
    try:
        B.start(); A.start(); pair(A, B); far.FAR = 'TwomoteScreen'; h, r, t = open_(B); print('      from "Connect" to the picture:', round(t, 2), 's'); W.PostMessageW(P(find('CookimoteWindow')), 0x10, 0, 0); W.PostMessageW(P(find('TwomoteWindow')), 0x10, 0, 0); time.sleep(1)
        def place(on):
            """The window with the picture covers one monitor, and what moves the other one."""
            m = l[on]; W.SetWindowPos(P(h), None, m['x'], m['y'], m['w'], m['h'] - 48, 0x14); r.evaluate("i => $('mons').children[i].click()", 1 - on); time.sleep(1.5)
        # from a key to its letter
        sys.argv[1:] = [EXE, OUT]; import there
        there.W.SetCaretBlinkTime(0xffffffff); e = there.Field(); W.SetWindowPos(P(e.top), None, 100, 100, 700, 400, 0x14); place(1); e.front(); r.evaluate("keys.focus()"); v = sorted(x for _ in range(8) for x in r.evaluate(KEY, 5)); text = e.text(); check('a key that is pressed in the window is typed on the other PC', text.count('a') >= 38, text); print(f'      from a key to its letter in the picture: {v[len(v) // 2]:.0f} ms, 95 of 100 within {v[int(len(v) * .95)]:.0f} ms'); shot('key'); e.p.kill(); there.W.SetCaretBlinkTime(530)
        for what in ('text', 'film'):
            for name, on, points in (('1080p', 1, 0), ('1440p', 0, 2560)):
                r.evaluate("w => { window.real = window.real || Object.getOwnPropertyDescriptor(window, 'devicePixelRatio'); Object.defineProperty(window, 'devicePixelRatio', w ? { value: w / innerWidth, configurable: true } : real); dispatchEvent(new Event('resize')); }", points); place(on); m = l[1 - on]
                edge = subprocess.Popen([r'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe', '--user-data-dir=' + os.path.join(TEMP, 'edge-' + what + name), '--no-first-run', '--disable-features=msEdgeSidebarV2', f'--window-position={m["x"]},{m["y"]}', f'--window-size={m["w"]},{m["h"]}', '--app=file:///' + page.replace('\\', '/') + '#' + what]); time.sleep(5)
                r.evaluate("() => { window.N = 0; window.BY = 0; window.S = []; if (!window.was) { window.was = on.frame; on.frame = b => { BY += b.byteLength; was(b); }; } }"); a = r.evaluate("[mirror.drawn, performance.now(), BY, $$('canvas', $('plane'))[0].width, $$('canvas', $('plane'))[0].height]"); c = busy(A), busy(B); time.sleep(8); b = r.evaluate("[mirror.drawn, performance.now(), BY]"); d = busy(A), busy(B); s = (b[1] - a[1]) / 1000; own = moves()
                print(f'      {what} in {name} ({a[3]}×{a[4]}): {(b[0] - a[0]) / s:.0f} pictures a second (the page there made {own}), {(b[2] - a[2]) / s / 1024:.0f} KB a second, {r.evaluate("Math.round(rtt)")} ms there and back; processor: {(d[0] - c[0]) / s * 100:.0f} % of one for the PC that is watched, {(d[1] - c[1]) / s * 100:.0f} % for the one that watches'); shot(what + name); subprocess.run(['taskkill', '/f', '/t', '/pid', str(edge.pid)], capture_output=True); time.sleep(1.5)
                r.evaluate("() => { ask({ t: 'view', on: false }); stage.rest(true); }"); time.sleep(.6); r.evaluate("stage.rest(false)"); time.sleep(.6)      # what this one was like now stands in the log
    finally:
        for p in (A, B): p.stop()
        f = os.path.join(os.environ['APPDATA'], 'Cookimote', 'cookimote.log'); print('\n'.join(x for x in open(f, encoding='utf-8', errors='replace').read().split('\n') if ' looked for ' in x))
    print('\nall good' if not far.bad else f'\n{far.bad} failed'); sys.exit(1 if far.bad else 0)
if __name__ == '__main__': main()
