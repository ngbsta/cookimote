"""On a real Windows: the phone as a gamepad, and the shared folders. Parts of pc.py."""
import ctypes, json, os, subprocess, time
import pc
from pc import check, until, U
KEYS = dict(space=0x20, w=0x57, a=0x41, s=0x53, d=0x44, c=0x43, up=0x26, shift=0x10, left=1, right=2)
down = lambda *l: [k for k in l if U.GetAsyncKeyState(KEYS[k]) & 0x8000]
def cursor(): p = ctypes.wintypes.POINT(); U.GetCursorPos(ctypes.byref(p)); return p.x, p.y
class XPad(ctypes.Structure): _fields_ = [('packet', ctypes.c_uint32), ('buttons', ctypes.c_uint16), ('lt', ctypes.c_uint8), ('rt', ctypes.c_uint8), ('lx', ctypes.c_int16), ('ly', ctypes.c_int16), ('rx', ctypes.c_int16), ('ry', ctypes.c_int16)]
def xpads():
    """What a game with XInput sees."""
    X = ctypes.windll.LoadLibrary('XInput1_4.dll'); l = []
    for i in range(4):
        s = XPad()
        if X.XInputGetState(i, ctypes.byref(s)) == 0: l.append(s)
    return l
def gamepad(f):
    import players; pad = players.Pad(); f.say('tq'); types = until(lambda: 'q' in pad.text(), 2); U.SetCursorPos(300, 300); say = lambda b=0, *a: f.say('Gk,' + ','.join(map(str, [b, *(a or (0, 0, 0, 0))])))
    def hold(sec, *a):
        e = time.time() + sec
        while time.time() < e: say(*a); time.sleep(.1)
    say(1, 700, -700, 0, 0); check('a button and a stick: three keys are down at once', until(lambda: down('space', 'w', 'd') == ['space', 'w', 'd'], 1), down(*KEYS)); hold(1.2, 1, 700, -700, 0, 0); check('  … and stay down', down('space', 'w', 'd') == ['space', 'w', 'd'], down(*KEYS)); say(); check('  … and up', until(lambda: not down(*KEYS), 1), down(*KEYS)); time.sleep(.3); types and check('Notepad has got them', set('q wd') == set(pad.text().lower()), pad.text())
    a = cursor(); hold(.5, 0, 0, 0, 1000, 0); say(); b = cursor(); check('the right stick moves the mouse, and only sideways', b[0] - a[0] > 150 and abs(b[1] - a[1]) < 5, (a, b)); time.sleep(.2); check('  … and it stands still again', cursor() == b, (b, cursor()))
    say(1 << 12); check('an arrow key is the one beside the number pad', until(lambda: down('up'), 1), down(*KEYS)); say(); say(2, 0, -1000, 500, 0); t = time.time(); until(lambda: down('c', 'w') == ['c', 'w'], 1); until(lambda: not down(*KEYS), 3); t = time.time() - t; check('the phone falls silent: all of it is up after half a second', .3 < t < 1, round(t, 2)); a = cursor(); time.sleep(.2); check('  … the mouse too', cursor() == a)
    d = []
    for i in range(20):
        t = time.perf_counter(); say(1)
        while not U.GetAsyncKeyState(0x20) & 0x8000 and time.perf_counter() - t < 1: pass
        d.append((time.perf_counter() - t) * 1000); say(); until(lambda: not down('space'), 1)
    print('      from the word of the phone to the key:', round(sorted(d)[10], 2), 'ms, the slowest', round(max(d), 2)); check('  … without delay', sorted(d)[10] < 8, d); f.say('G'); pad.end()
    # a pad that games take for a real one
    f.say({'t': 'pad', 'do': 'open'}); r = until(lambda: next((m for m in reversed(f.heard) if m.get('t') == 'pad' and m.get('xbox') is not None), None), 40); print('      a pad for games:', r and r['xbox'], flush=True); check('it is known whether this PC can show games a pad', r)
    if not (r and r['xbox']): f.say('Gx,1,0,0,0,0'); return check('  … it cannot, and no key is pressed instead', not down(*KEYS), down(*KEYS))
    X = lambda b=0, *a: f.say('Gx,' + ','.join(map(str, [b, *(a or (0, 0, 0, 0))]))); before = len(xpads()); X(1, 500, 0, 0, -1000); s = until(lambda: next((s for s in xpads() if s.buttons == 0x1000), (X(1, 500, 0, 0, -1000), time.sleep(.1), None)[2]), 12); check('XInput sees it: A, half to the right, and the other stick all the way up', s and 14000 < s.lx < 18500 and s.ry > 32000, s and (s.buttons, s.lx, s.ly, s.rx, s.ry)); check('  … one pad more', len(xpads()) == before + 1, len(xpads())); check('  … and no key is pressed', not down(*KEYS), down(*KEYS))
    X(0xffff); s = until(lambda: next((s for s in xpads() if s.buttons == 0xf3ff), None), 2); check('every button, and both triggers', s and s.lt == 255 and s.rt == 255, [(hex(s.buttons), s.lt, s.rt) for s in xpads()]); time.sleep(.8); check('silence: let go of, but still there', [s.buttons for s in xpads()] == [0], [s.buttons for s in xpads()]); d = []
    for i in range(20):
        t = time.perf_counter(); X(2)
        while not any(s.buttons & 0x2000 for s in xpads()) and time.perf_counter() - t < 1: pass
        d.append((time.perf_counter() - t) * 1000); X(); until(lambda: not any(s.buttons for s in xpads()), 1)
    print('      from the word of the phone to the pad:', round(sorted(d)[10], 2), 'ms, the slowest', round(max(d), 2)); f.say('G'); check('put away: gone for the games as well', until(lambda: len(xpads()) == before, 6), len(xpads()))
    ok = 0
    for i in range(6): X(1); ok += bool(until(lambda: (X(1), any(s.buttons == 0x1000 for s in xpads()))[1], 12)); f.say('G'); until(lambda: len(xpads()) == before, 6)
    check('it comes every time', ok == 6, ok)

def folders(f):
    """Shared folders: what is hidden, a junction, a link. The file with them was put there before the start."""
    say = lambda a: f.say('Bfiles,' + a); board = lambda: f.last('board') or {}; rows = lambda: next((r for r in board().get('rows', []) if r['row'] == 'list'), {}).get('items', []); names = lambda: [x['text'] for x in rows()]; go = lambda n: (say('open,' + next(x['v'] for x in rows() if x['text'] == n)), time.sleep(.8))
    f.say({'t': 'boards', 'lang': 'en'}); f.say({'t': 'board', 'id': 'files'}); check('the folder that is shared', until(lambda: 'Shared here' in names(), 6), board()); go('Shared here'); until(lambda: 'Deep' in names(), 6); check('only what may be seen: no hidden or system file, no junction, no link, no program', names() == ['Deep', 'Grüße 2.txt', 'Grüße 10.txt'], names())
    pc.U.EnumWindows; go('Grüße 2.txt'); h = until(lambda: next((w for w in __import__('players').windows() if 'Grüße 2' in w[3]), None), 10); check('a file opens here, with its own program', h, [w[3] for w in __import__('players').windows() if w[3]][:8]); check('  … and the phone hears of it', (f.last('opened') or {}).get('ok') is True, f.last('opened')); subprocess.run(['taskkill', '/F', '/IM', 'notepad.exe'], capture_output=True)
    go('Deep'); until(lambda: 'inside.txt' in names(), 6); check('a folder in it', names() == ['inside.txt'] and board()['back'], board()); say('up'); time.sleep(.6); D = SHARED; os.rename(D + '\\Deep', D + '\\Was'); subprocess.run(['cmd', '/c', 'mklink', '/J', D + '\\Deep', SECRET], capture_output=True); v = next(x['v'] for x in rows() if x['text'] == 'Deep'); say('open,' + v); time.sleep(1); check('a folder that has become a junction meanwhile leads nowhere', 'secret.txt' not in names() and 'secret' not in json.dumps(board()), board()); subprocess.run(['cmd', '/c', 'rmdir', D + '\\Deep']); os.rename(D + '\\Was', D + '\\Deep'); f.say({'t': 'board', 'id': ''})
SHARED, SECRET = (os.path.join(os.environ.get('RUNNER_TEMP', os.environ.get('TEMP', '.')), f'play {os.getpid()}', n) for n in ('Shared here', 'Not shared'))
def before():
    """The folders, and the file that says that one of them is shared."""
    for d in (SHARED, SHARED + '\\Deep', SECRET): os.makedirs(d, exist_ok=True)
    subprocess.run(['attrib', '-h', '-s', SHARED + '\\*.txt'])      # no second run could write to them
    for n in ('Grüße 10.txt', 'Grüße 2.txt', 'hidden.txt', 'system.txt', 'tool.exe', 'run.bat', 'Deep\\inside.txt'): open(os.path.join(SHARED, n), 'w').write('x')
    open(SECRET + '\\secret.txt', 'w').write('x'); subprocess.run(['attrib', '+h', SHARED + '\\hidden.txt']); subprocess.run(['attrib', '+s', SHARED + '\\system.txt']); subprocess.run(['cmd', '/c', 'mklink', '/J', SHARED + '\\Way out', SECRET], capture_output=True); subprocess.run(['cmd', '/c', 'mklink', SHARED + '\\link.txt', SECRET + '\\secret.txt'], capture_output=True)
    json.dump({'open': [], 'own': [{'id': 't1', 'path': SHARED, 'on': True}]}, open(os.path.join(os.environ['APPDATA'], 'Cookimote', 'folders.json'), 'w'))
