"""After how long, and in which way, Chrome and Edge see the pad that Cookimote makes with ViGEmBus: browserpad.py <Cookimote.exe>"""
import subprocess, sys, time
from playwright.sync_api import sync_playwright
exe = sys.argv[1]
import ctypes, ctypes.wintypes as W
U = ctypes.windll.user32; XI = ctypes.windll.LoadLibrary('xinput1_4.dll')
U.GetForegroundWindow.restype = W.HWND; U.GetWindowTextW.argtypes = [W.HWND, W.LPWSTR, ctypes.c_int]; U.GetWindowRect.argtypes = [W.HWND, ctypes.POINTER(W.RECT)]; U.GetClassNameW.argtypes = [W.HWND, W.LPWSTR, ctypes.c_int]; U.IsWindowVisible.argtypes = [W.HWND]; U.ShowWindow.argtypes = [W.HWND, ctypes.c_int]
def title(h): b = ctypes.create_unicode_buffer(200); U.GetWindowTextW(h, b, 200); return b.value
def cls(h): b = ctypes.create_unicode_buffer(200); U.GetClassNameW(h, b, 200); return b.value
def front(): h = U.GetForegroundWindow(); return f'{title(h)[:50]!r} {cls(h)}' if h else 'nothing'
def click():
    """A real click into the window of the browser."""
    l = []; F = ctypes.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM); cb = F(lambda h, _: (l.append(h) if U.IsWindowVisible(h) and cls(h) == 'Chrome_WidgetWin_1' and title(h).startswith('pad') else None) or True); U.EnumWindows(cb, 0)
    if not l: return 'no window'
    r = W.RECT(); U.GetWindowRect(l[0], ctypes.byref(r)); U.SetCursorPos((r.left + r.right) // 2, (r.top + r.bottom) // 2); time.sleep(.1); U.mouse_event(2, 0, 0, 0, 0); U.mouse_event(4, 0, 0, 0, 0); time.sleep(.4); return front()
def clear():
    """The browser in front: whatever this machine shows over it in its first hour is ended."""
    f = click()
    for _ in range(6):
        if 'Chrome_WidgetWin_1' in f: break
        n = W.DWORD(); U.GetWindowThreadProcessId(W.HWND(U.GetForegroundWindow()), ctypes.byref(n)); r = subprocess.run(['taskkill', '/f', '/pid', str(n.value)], capture_output=True, text=True); subprocess.run(['taskkill', '/f', '/im', 'SearchHost.exe', '/im', 'WWAHost.exe'], capture_output=True); time.sleep(.6); f = click()
    return f
class ST(ctypes.Structure): _fields_ = [('n', W.DWORD), ('b', W.WORD), ('lt', ctypes.c_ubyte), ('rt', ctypes.c_ubyte), ('lx', ctypes.c_short), ('ly', ctypes.c_short), ('rx', ctypes.c_short), ('ry', ctypes.c_short)]
def xi(): x = ST(); r = XI.XInputGetState(0, ctypes.byref(x)); return (r, x.n, hex(x.b), x.lx)
PAGE = """<title>pad</title><body>pads<script>window.seen=[];window.t0=performance.now();addEventListener('gamepadconnected',e=>{window.came=(window.came||0)+1});
let was='';(function f(){const g=[...navigator.getGamepads()].filter(Boolean).map(g=>g.id+' '+g.buttons.map((b,i)=>b.pressed?i:-1).filter(i=>i>=0)+' '+g.axes.map(x=>x.toFixed(1))).join('|');if(g!==was){was=g;if(seen.length<4)seen.push([Math.round(performance.now()-t0),g])}window.n=(window.n||0)+1;requestAnimationFrame(f)})()</script>"""
def plug():
    p = subprocess.Popen([exe, '--pad', '--bus'], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True); print('   pad:', p.stdout.readline().strip(), flush=True); return p
def say(p, b, *s): p.stdin.write(f"{b} {' '.join(map(str, s or (0, 0, 0, 0)))}\n"); p.stdin.flush()
WGI = 'EnableWindowsGamingInputDataFetcher'
def press(g, p, secs):
    i = 0; t1 = time.time(); heard = set()
    while time.time() - t1 < secs and g.evaluate('seen.length') < 3:
        i += 1; say(p, i % 2, .5 * (i % 2), 0, 0, 0); g.wait_for_timeout(200); heard.add(xi()[2:])
    print(f"      {i} presses; XInput here {sorted(heard)}; seen {g.evaluate('seen')}; events {g.evaluate('window.came||0')}", flush=True)
def run(pw, ch, first):
    print('==', ch, '| first the', first, flush=True); p = plug() if first == 'pad' else None
    b = pw.chromium.launch(channel=ch, headless=False); g = b.new_page(); g.route('**/*', lambda r: r.fulfill(body=PAGE, content_type='text/html')); g.goto('https://pad.test/'); g.bring_to_front(); g.wait_for_timeout(700)
    if not p: print('   before the pad:', clear()); p = plug()
    for i in range(8):
        f = clear()
        if 'Chrome_WidgetWin_1' in f: break
        time.sleep(.5)
    print('   in front:', f, flush=True); press(g, p, 8)
    p.stdin.close(); p.wait(15); b.close(); time.sleep(1)
with sync_playwright() as pw:
    for ch in ('chrome', 'msedge'):
        for first in ('browser', 'pad', 'browser'):
            try: run(pw, ch, first)
            except Exception as e: print('   stopped:', str(e)[:300], flush=True)
