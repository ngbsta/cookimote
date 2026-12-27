"""The empty Android app, tried on an emulator that runs already: android.py APK ADDRESS PICTURES. ADDRESS is this computer as the emulator reaches it, but not 10.0.2.2: the direct connection has to find it. Needs MINIFLARE, see hub.mjs."""
import json, os, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
from serve import Pc
from common import Check
APK, ADDRESS, OUT = sys.argv[1:4]; os.makedirs(OUT, exist_ok=True); check = Check(); APP = 'test.cookimote.shell'
def adb(*a, raw=False): r = subprocess.run(['adb', *a], capture_output=True, timeout=120); return r.stdout if raw else (r.stdout + r.stderr).decode(errors='replace').strip()
def until(f, s=20):
    e = time.time() + s
    while time.time() < e:
        r = f()
        if r: return r
        time.sleep(.25)
def shot(n): open(f'{OUT}/shell-{n}.png', 'wb').write(adb('exec-out', 'screencap', '-p', raw=True))
def notes(): return [l.split('shell   : ')[-1] for l in adb('logcat', '-d', '-s', 'shell').split('\n') if 'shell' in l and 'beginning' not in l]
def go(code):
    adb('shell', 'am', 'force-stop', APP); adb('logcat', '-c'); print('     ', adb('shell', 'am', 'start', '-n', APP + '/.Shell', '-e', 'invite', "'" + code + "'", '-e', 'service', 'ws://10.0.2.2:8787').split('\n')[-1])
pc = Pc(ADDRESS); print('     ', adb('install', '-r', '-g', APK)); w, h = (int(v) for v in adb('shell', 'wm', 'size').split()[-1].split('x'))
phones = lambda: pc.state['phones']
try:
    code = until(lambda: next((u for u in [pc.get('/test/code')['u']] if '#i=' in u), ''), 15).split('#i=')[1]; go(code)
    ok = until(lambda: phones() or pc.state['remote']['ask'], 60); check('an app of our own finds the PC, by a line of its own', ok, notes())
    if not phones(): pc.win.send('{"t":"allow","v":true}')
    check('  … and is paired', until(phones, 30), (notes(), pc.state['remote'])); time.sleep(3); shot('1-in'); print('      what works in there:', notes()[:1])
    # The question for a name covers the lower half. "Done" is the last thing on it.
    tap = lambda x, y: adb('shell', 'input', 'tap', str(int(w * x)), str(int(h * y))); tap(.5, .95); time.sleep(1.5); shot('2-pad'); moved = lambda: len(pc.log('move')) > 1
    for _ in range(3): moved() or (pc.clear(), adb('shell', 'input', 'swipe', *[str(int(v)) for v in (w * .3, h * .3, w * .7, h * .42)], '1200'), until(moved, 4))
    check('  … a finger moves the pointer', moved(), pc.log()[-5:]); pc.clear(); tap(.5, .36); check('  … a tap is a click', until(lambda: pc.log('button'), 5), pc.log()[-5:])
    tap(.62, .152); check('  … the live screen', until(lambda: phones() and phones()[0].get('live'), 15), phones()); time.sleep(3); shot('3-screen')
    n = len(pc.state['devices']); adb('shell', 'am', 'force-stop', APP); check('closed: it is gone', until(lambda: not phones(), 40)); go(''); check('opened again: it knows the PC, with the key from its own store', until(phones, 40) and len(pc.state['devices']) == n, (notes(), n, len(pc.state['devices']))); time.sleep(2); shot('4-again'); print('      what works in there:', notes()[:1])
finally: pc.stop(); hasattr(pc, 'hub') and pc.hub.stop()
check.end()
