"""What the mouse and the keyboard of another PC do on this one, on a real Windows: there.py <Cookimote.exe> <folder for pictures> [part …]
A bare client sends the messages of docs/protocol.md, and a plain text field shows what has come of them. What a real keyboard would have written is found out the same way, by pressing the same places.
What the window at the other end makes of its keys is tried by far.py. Parts: letters shortcuts locks held mouse, and with a second monitor (screens.py) screens"""
import ctypes, os, subprocess, sys, time
from ctypes import wintypes as T
W, P = ctypes.windll.user32, ctypes.c_void_p
for f in ('CreateWindowExW', 'LoadKeyboardLayoutW', 'GetKeyboardLayout', 'GetForegroundWindow', 'FindWindowExW', 'FindWindowW', 'SetFocus'): getattr(W, f).restype = P
W.SetProcessDpiAwarenessContext(P(-4)); FIELD = 'CookimoteField'
if sys.argv[1] == '--field':
    # A window with nothing but a text field. It tells what only the program in front knows: message 0x8001 gives the two locks.
    PROC = ctypes.WINFUNCTYPE(ctypes.c_ssize_t, P, T.UINT, ctypes.c_size_t, ctypes.c_ssize_t); W.DefWindowProcW.argtypes = [P, T.UINT, ctypes.c_size_t, ctypes.c_ssize_t]; W.DefWindowProcW.restype = ctypes.c_ssize_t; edit = 0
    def proc(h, m, w, l):
        if m == 0x8001: return W.GetKeyState(0x14) & 1 | (W.GetKeyState(0x90) & 1) << 1
        if m == 7: W.SetFocus(P(edit)); return 0
        if m == 2: W.PostQuitMessage(0); return 0
        return W.DefWindowProcW(h, m, w, l)
    class Class(ctypes.Structure): _fields_ = [('style', T.UINT), ('proc', PROC), ('a', ctypes.c_int), ('b', ctypes.c_int), ('inst', P), ('icon', P), ('cur', P), ('back', P), ('menu', T.LPCWSTR), ('name', T.LPCWSTR)]
    c = Class(0, PROC(proc), 0, 0, None, None, None, P(6), None, FIELD); assert W.RegisterClassW(ctypes.byref(c)); top = W.CreateWindowExW(8, FIELD, 'Field', 0x10cf0000, 60, 60, 900, 500, None, None, None, None)
    edit = W.CreateWindowExW(0, 'EDIT', '', 0x50200004, 0, 0, 880, 460, P(top), None, None, None); W.SetForegroundWindow(P(top)); W.SetFocus(P(edit)); m = T.MSG()
    while W.GetMessageW(ctypes.byref(m), None, 0, 0) > 0: W.TranslateMessage(ctypes.byref(m)); W.DispatchMessageW(ctypes.byref(m))
    sys.exit()

import pc
from pc import check, shot, start, until
from screens import SECOND, Second, monitors, scale
PARTS = sys.argv[3:]
class KI(ctypes.Structure): _fields_ = [('vk', T.WORD), ('scan', T.WORD), ('flags', T.DWORD), ('time', T.DWORD), ('extra', ctypes.c_size_t)]
class INPUT(ctypes.Structure): _fields_ = [('type', T.DWORD), ('ki', KI), ('pad', ctypes.c_ubyte * 8)]
def real(scan, down): i = INPUT(1, KI(0, scan & 0xff, 8 | (scan > 0xff) | (0 if down else 2), 0, 0)); W.SendInput(1, ctypes.byref(i), ctypes.sizeof(INPUT)); time.sleep(.004)

class Field:
    def __init__(s):
        s.p = subprocess.Popen([sys.executable, os.path.abspath(__file__), '--field']); s.top = until(lambda: W.FindWindowW(FIELD, None)); assert s.top; time.sleep(.5); s.edit = W.FindWindowExW(P(s.top), None, 'Edit', None); s.front()
    def front(s): W.keybd_event(0x87, 0, 0, 0); W.keybd_event(0x87, 0, 2, 0); W.SetForegroundWindow(P(s.top)); return until(lambda: W.GetForegroundWindow() == s.top, 3)
    def clear(s): W.SendMessageW(P(s.edit), 12, 0, '')
    def text(s, wait=.25):
        """What stands there once nothing more comes."""
        b = ctypes.create_unicode_buffer(4000); last = None; e = time.time() + 3
        while time.time() < e:
            W.SendMessageW(P(s.edit), 13, 4000, b)
            if b.value == last: return last
            last = b.value; time.sleep(wait)
        return last
    def locks(s): v = W.SendMessageW(P(s.top), 0x8001, 0, 0); return f'{v & 1}{v >> 1 & 1}'
    def layout(s, v):
        k = W.LoadKeyboardLayoutW(KLID[v], 1); W.PostMessageW(P(s.top), 0x50, 0, P(k)); t = W.GetWindowThreadProcessId(P(s.top), None); assert until(lambda: W.GetKeyboardLayout(t) == k, 3), (v, W.GetKeyboardLayout(t)); return k
KLID = {'Turkish Q': '0000041F', 'Turkish F': '0001041F', 'Czech': '00000405', 'German': '00000407', 'English': '00000409'}
ROWS = {2: 'Digit1 Digit2 Digit3 Digit4 Digit5 Digit6 Digit7 Digit8 Digit9 Digit0 Minus Equal', 16: 'KeyQ KeyW KeyE KeyR KeyT KeyY KeyU KeyI KeyO KeyP BracketLeft BracketRight', 30: 'KeyA KeyS KeyD KeyF KeyG KeyH KeyJ KeyK KeyL Semicolon Quote Backquote', 43: 'Backslash KeyZ KeyX KeyC KeyV KeyB KeyN KeyM Comma Period Slash', 86: 'IntlBackslash'}
CODES = [(a + i, c) for a, l in ROWS.items() for i, c in enumerate(l.split())]; MODS = {'': [], 'Shift': [(42, 'ShiftLeft')], 'AltGr': [(0xe038, 'AltRight')], 'Shift+AltGr': [(42, 'ShiftLeft'), (0xe038, 'AltRight')]}
def held(): return [v for v in range(8, 255) if W.GetAsyncKeyState(v) & 0x8000]

def letters(f, e):
    """Every key that writes, on five keyboards, alone and with Shift and AltGr, with an E and a space behind it for the accents. By a real keyboard and from the other PC: the same."""
    say = {'real': real, 'there': lambda scan, down: f.say(f'K{NAMES[scan]},{int(down)}')}; NAMES = {s: c for s, c in CODES} | {42: 'ShiftLeft', 0xe038: 'AltRight', 57: 'Space', 28: 'Enter'}
    for name in KLID:
        e.layout(name)
        for m, l in MODS.items():
            got = {}
            for how, do in say.items():
                e.clear()
                for s, _ in CODES:
                    for x, _ in l: do(x, True)
                    do(s, True); do(s, False)
                    for x, _ in reversed(l): do(x, False)
                    for x in (18, 57): do(x, True); do(x, False)
                got[how] = e.text()
            check(f'{name}{", " + m if m else ""}: {len(got["real"].split(" "))} places write the same', got['real'] == got['there'] and len(got['real']) > 40, (got['real'], got['there']))
            if m in ('', 'AltGr'): print('     ', got['there'][:150])
        all_ = 'ğüşıöçĞÜŞİÖÇ ěščřžýáíéůúťďňó äöüß @€#$[]{}\\|~^`´¨ "\'<>&%/ 🍪'; e.clear(); f.say('t' + all_); got = e.text(); check(f'{name}: letters that come as text', got == all_, got)
    e.layout('English'); check('nothing is held', held() == [], held())

def shortcuts(f, e):
    """Where the two keyboards are different, a shortcut goes by what the key means at the other end."""
    e.layout('Turkish F'); e.clear(); f.say('tone two'); e.text()
    def chord(*l): [f.say(f'K{c},1' + (f',{v}' if v else '')) for c, v in l]; [f.say(f'K{c},0') for c, _ in reversed(l)]; time.sleep(.15)
    chord(('ControlLeft', 17), ('KeyA', 65)); chord(('ControlLeft', 17), ('KeyX', 88)); check('Ctrl+A and Ctrl+X, from an English keyboard to a Turkish F', e.text() == '', e.text()); chord(('ControlLeft', 17), ('KeyV', 86)); chord(('ControlLeft', 17), ('KeyV', 86)); check('  … and Ctrl+V', e.text() == 'one twoone two', e.text())
    chord(('Home', 36)); chord(('ShiftLeft', 16), ('ArrowRight', 39)); chord(('Delete', 46)); chord(('End', 35)); chord(('Backspace', 8)); check('the arrows and their neighbours', e.text() == 'ne twoone tw', e.text())
    e.clear(); f.say('L01'); [chord((f'Numpad{i}', 96 + i)) for i in range(10)]; chord(('NumpadAdd', 107)); chord(('NumpadDivide', 111)); check('the number pad', e.text().startswith('0123456789+/'), e.text()); e.layout('English'); e.clear(); [chord((f'Numpad{i}', 0)) for i in range(10)]; chord(('NumpadAdd', 0)); chord(('NumpadDivide', 0)); check('  … also by its places', e.text() == '0123456789+/', e.text())
    f.say('L00'); time.sleep(.3); e.clear(); f.say('tab'); e.text(); chord(('Numpad7', 0)); f.say('tx'); check('  … without Num Lock it moves', e.text() == 'xab', e.text()); f.say('L01'); check('nothing is held', until(lambda: held() == [], 2), held())

def locks(f, e):
    """The two locks follow the ones at the other end, whatever they were before."""
    e.clear()
    for v in ('00', '10', '11', '01', '10', '00', '01'): f.say('L' + v); check(f'locks {v}', until(lambda: e.locks() == v, 2), e.locks())
    for i in range(3):
        real(58, True); real(58, False); time.sleep(.1); was = e.locks(); f.say('KShiftLeft,1'); f.say('KShiftLeft,0'); check('somebody here has pressed Caps Lock: the next key takes it back', was == '11' and until(lambda: e.locks() == '01', 2), (was, e.locks()))
    f.say('L10'); [f.say(m) for m in ('KKeyA,1', 'KKeyA,0')]; check('  … and letters are large', e.text() == 'A', e.text()); f.say('L01'); time.sleep(.2)

def held_(f, e):
    """What is held goes on, and stops."""
    e.clear(); [(f.say('KKeyA,1'), time.sleep(.03)) for _ in range(20)]; f.say('KKeyA,0'); check('a key that is held writes again and again', e.text() == 'a' * 20, e.text())
    for c in ('ShiftLeft', 'ControlLeft', 'AltLeft', 'KeyA', 'F5'): f.say(f'K{c},1')
    f.say('b l1'.replace(' ', '')); check('five keys and a button are down', until(lambda: len(held()) >= 6, 2), held()); f.say('K'); f.say('bl0'); check('let go of all of them', until(lambda: held() == [], 2), held())
    e.clear()
    import client
    w = client.Ws('127.0.0.1', f.port, f.key); [w.send(m) for m in ('KShiftLeft,1', 'KAltRight,1', 'KKeyB,1')]; check('another one holds three', until(lambda: held(), 2), held()); w.close(); t = time.time(); check('  … and is gone: so are they', until(lambda: held() == [], 6), held()); print('      after', round(time.time() - t, 2), 's')
    w = client.Ws('127.0.0.1', f.port, f.key); [w.send(m) for m in ('KControlLeft,1', 'KKeyB,1')]; until(lambda: held(), 2); t = time.time(); check('one that only falls silent: they come up as well', until(lambda: held() == [], 6), held()); print('      after', round(time.time() - t, 2), 's'); w.close()
    [(f.say('KMetaLeft,1'), time.sleep(.05), f.say('K'), time.sleep(.35)) for _ in range(3)]; check('the Windows key that is only let go of opens no menu', W.GetForegroundWindow() == e.top, W.GetForegroundWindow()); [(f.say('KAltLeft,1'), time.sleep(.05), f.say('K')) for _ in range(3)]; f.say('KKeyC,1'); f.say('KKeyC,0'); check('  … and neither does Alt', e.text().endswith('c'), e.text())

def mouse(f, e):
    """A place on a monitor is that very place, on all of them."""
    p = T.POINT(); at = lambda: (W.GetCursorPos(ctypes.byref(p)), (p.x, p.y))[1]
    for i, m in enumerate(monitors()):
        f.say(dict(t='mon', i=i)); bad = []
        for x, y in [(0, 0), (m['w'] - 1, 0), (0, m['h'] - 1), (m['w'] - 1, m['h'] - 1), *[(m['w'] * a // 13, m['h'] * b // 11) for a in range(1, 13, 3) for b in range(1, 11, 3)]]:
            f.say(f'a{(x + .5) / m["w"]:.6f},{(y + .5) / m["h"]:.6f}'); want = (m['x'] + x, m['y'] + y)
            if not until(lambda: at() == want, .6): bad.append((want, at()))
        check(f'monitor {i + 1}, {m["w"]}×{m["h"]} at {m["scale"]} %: 20 places, each to the point', not bad, bad)
    f.say(dict(t='mon', i=0))

def screens(f, e):
    if not SECOND: return print('      there is no second monitor')
    two = Second(); known = lambda: len((f.last('mons') or f.info)['l' if f.last('mons') else 'mons']); check('a second monitor is plugged in: the other side hears of it', two.plug() and until(lambda: known() == 2, 8), known())
    for a, b in ((100, 100), (100, 150), (150, 200), (175, 100)): scale(0, a); scale(1, b); time.sleep(.5); mouse(f, e)
    scale(0, 100); scale(1, 100); check('it is pulled out: so is that', two.pull() and until(lambda: known() == 1, 8), known()); mouse(f, e)

PART = dict(letters=letters, shortcuts=shortcuts, locks=locks, held=held_, mouse=mouse)
if SECOND: PART['screens'] = screens
if __name__ == '__main__':
    p, f = start(); e = Field(); time.sleep(.5)
    try:
        for n in PARTS or PART:
            print(n); e.front()
            try: PART[n](f, e)
            except Exception as x:
                import traceback
                traceback.print_exc(); check(n + ' came to its end', False, x); shot('there-' + n)
    finally: e.p.kill(); subprocess.run(['taskkill', '/f', '/t', '/pid', str(p.pid)], capture_output=True)
    print('\nall good' if not pc.bad else f'\n{pc.bad} failed'); sys.exit(1 if pc.bad else 0)
