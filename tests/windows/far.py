"""The window with the screen of another PC on a real Windows: far.py <Cookimote.exe> <other.exe, see other.py> <folder for pictures> [part …]
Both run on this machine and share its screen. The other one only writes down what the mouse and the keyboard would do there. Needs Pillow, and the internet, because the two are paired through the
real introduction service. Parts: opens sign moves whole typing layouts away carry looks large ends, and with a second monitor (screens.py) mons"""
import ctypes, json, os, re, subprocess, sys, time, winreg
from ctypes import wintypes as T
from PIL import ImageGrab
from look import Page, pages
from screens import SECOND, Second, monitors, scale
sys.stdout.reconfigure(encoding='utf-8', errors='replace')
EXE, OTHER, OUT = (os.path.abspath(a) for a in sys.argv[1:4]); PARTS = sys.argv[4:]; os.makedirs(OUT, exist_ok=True); W, K, D = ctypes.windll.user32, ctypes.windll.kernel32, ctypes.windll.dwmapi
W.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4)); P = ctypes.c_void_p
for f in ('FindWindowW', 'FindWindowExW', 'GetForegroundWindow', 'GetAncestor', 'WindowFromPoint', 'LoadKeyboardLayoutW', 'GetKeyboardLayout', 'GetWindow'): getattr(W, f).restype = P
bad = 0
def check(name, ok, info=''):
    global bad; print('ok   ' if ok else 'FAIL ', name, '' if ok else str(info)[:700], flush=True); bad += not ok; return ok
def until(f, sec=8, step=.03):
    e = time.time() + sec; t = time.time()
    while time.time() < e:
        try:
            if f(): return time.time() - t or 1e-6
        except Exception: pass
        time.sleep(step)
def shot(n): ImageGrab.grab(all_screens=True).save(os.path.join(OUT, n + '.png'))

# ---- windows ----
def find(kind): return W.FindWindowW(kind, None) or 0
def name(h): b = ctypes.create_unicode_buffer(300); W.GetWindowTextW(P(h), b, 300); return b.value
def kind(h): b = ctypes.create_unicode_buffer(300); W.GetClassNameW(P(h), b, 300); return b.value
def rect(h): r = T.RECT(); W.GetWindowRect(P(h), ctypes.byref(r)); return r.left, r.top, r.right - r.left, r.bottom - r.top
def seen_rect(h):
    """Without the edges that nobody sees."""
    r = T.RECT(); D.DwmGetWindowAttribute(P(h), 9, ctypes.byref(r), 16); return r.left, r.top, r.right - r.left, r.bottom - r.top
def visible(h): return bool(h and W.IsWindowVisible(P(h)))
def front(): return W.GetForegroundWindow() or 0
def style(h, n=-16): return W.GetWindowLongW(P(h), n) & 0xffffffff
def pid(h): p = T.DWORD(); W.GetWindowThreadProcessId(P(h), ctypes.byref(p)); return p.value
SCREEN = lambda: (W.GetSystemMetrics(0), W.GetSystemMetrics(1))

# ---- a mouse and a keyboard ----
class MI(ctypes.Structure): _fields_ = [('dx', T.LONG), ('dy', T.LONG), ('data', T.DWORD), ('flags', T.DWORD), ('time', T.DWORD), ('extra', ctypes.c_size_t)]
class KI(ctypes.Structure): _fields_ = [('vk', T.WORD), ('scan', T.WORD), ('flags', T.DWORD), ('time', T.DWORD), ('extra', ctypes.c_size_t)]
class U(ctypes.Union): _fields_ = [('mi', MI), ('ki', KI)]
class INPUT(ctypes.Structure): _fields_ = [('type', T.DWORD), ('u', U)]
def give(*l): a = (INPUT * len(l))(*l); W.SendInput(len(l), a, ctypes.sizeof(INPUT))
def move(x, y): sw, sh = SCREEN(); give(INPUT(0, U(mi=MI(int(x * 65536 / sw) + 1, int(y * 65536 / sh) + 1, 0, 0x8001, 0, 0)))); time.sleep(.03)
def button(f, data=0): give(INPUT(0, U(mi=MI(0, 0, data, f, 0, 0)))); time.sleep(.03)
def click(x, y, n=1):
    move(x, y); time.sleep(.12)
    for _ in range(n): button(2); button(4)
def drag(x, y, x2, y2):
    move(x, y); time.sleep(.15); button(2); time.sleep(.1)
    for i in range(1, 13): move(x + (x2 - x) * i / 12, y + (y2 - y) * i / 12)
    time.sleep(.1); button(4); time.sleep(.4)
SC = {'esc': 1, 'tab': 15, 'ctrl': 29, 'a': 30, 'shift': 42, 'alt': 56, 'space': 57, 'f4': 62, 'f5': 63, 'f10': 68, 'f11': 87, 'w': 17, 'p': 25, 'd': 32, 'r': 19, 'x': 45, 'c': 46, 'v': 47, 'enter': 28, 'up': 0xe048, 'left': 0xe04b, 'win': 0xe05b, 'altgr': 0xe038, 'prtsc': 0xe037, 'volup': 0xe030, 'caps': 58, 'one': 0x4f}
def key(k, down=None):
    s = SC.get(k, k)
    for d in ((True, False) if down is None else (down,)): give(INPUT(1, U(ki=KI(0, s & 0xff, 8 | (s > 0xff) | (0 if d else 2), 0, 0)))); time.sleep(.03)
def keys(*l):
    for k in l: key(k, True)
    for k in reversed(l): key(k, False)
def phone(s):
    """Letters as a phone types them into this PC: there is no key behind them."""
    for c in s:
        for up in (0, 2): give(INPUT(1, U(ki=KI(0, ord(c), 4 | up, 0, 0)))); time.sleep(.03)

# ---- the two programs ----
TEMP = os.environ['TEMP']; LOG, LAYOUT = os.path.join(TEMP, 'two-input.txt'), os.path.join(TEMP, 'two-keyboard.txt')
def layout(v): open(LAYOUT, 'w').write(v); time.sleep(.6)
class Pc:
    def __init__(s, exe, folder, port, main):
        s.exe, s.port, s.main = exe, port, main; s.dir = os.path.join(os.environ['APPDATA'], folder); s.p = None
        os.makedirs(s.dir, exist_ok=True); json.dump({'lang': 'en', 'skin': 'milk', 'favs': [], 'paired': True, 'tray_note': True}, open(os.path.join(s.dir, 'settings.json'), 'w')); subprocess.run(['netsh', 'advfirewall', 'firewall', 'add', 'rule', f'name={folder} in the tests', 'dir=in', 'action=allow', 'program=' + exe], capture_output=True)
    def start(s, *args):
        # So that this test can look into its pages. The program itself never opens such a door, and an administrator of this machine has to say so.
        with winreg.CreateKey(winreg.HKEY_LOCAL_MACHINE, r'Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments') as k: winreg.SetValueEx(k, os.path.basename(s.exe), 0, winreg.REG_SZ, f'--remote-debugging-port={s.port}')
        s.p = subprocess.Popen([s.exe, *args])
        if args: return s
        assert until(lambda: visible(find(s.main)), 20), 'no window'; assert until(lambda: s.page('/pc?') and s.page('/pc?').is_visible('#pc'), 20), 'nobody can look into the page'; s.g = s.page('/pc?'); return s
    known = {}
    def page(s, part):
        """The page with this in its address. It is only looked at: it does not notice."""
        id = next((i for u, i in pages(s.port) if part in u), None)
        if id and id not in s.known: s.known[id] = Page(s.port, id)
        return s.known.get(id)
    def browsers(s):
        """The browser processes behind the pages: how many, and how much memory they need, in MB."""
        r = subprocess.run(['powershell', '-NoProfile', '-Command', f"$a = Get-CimInstance Win32_Process; $l = @({s.p.pid}); do {{ $n = $l.Count; $l += @($a | Where-Object {{ $l -contains $_.ParentProcessId -and $l -notcontains $_.ProcessId }} | ForEach-Object ProcessId) }} while ($l.Count -gt $n); $w = $a | Where-Object {{ $l -contains $_.ProcessId -and $_.Name -eq 'msedgewebview2.exe' }}; \"$(@($w).Count) $([int](($w | Measure-Object -Property PrivatePageCount -Sum).Sum / 1MB))\""], capture_output=True, text=True).stdout.split(); return [int(x) for x in r] if len(r) == 2 else [0, 0]
    def stop(s):
        if s.p: subprocess.run(['taskkill', '/f', '/t', '/pid', str(s.p.pid)], capture_output=True)
class Log:
    """What the other PC would have done since somebody asked last."""
    at = 0
    def new(s):
        time.sleep(.35)
        try: l = open(LOG).read().split('\n')[:-1]
        except OSError: return []
        r, s.at = l[s.at:], len(l); return r
    def keys(s, nice=True):
        o = []
        for l in s.new():
            k, *v = l.split(); v = [int(x) for x in v]
            if k != 'k': continue
            vk, scan, f = v
            if f & 4: o += [] if f & 2 else ['"' + (chr(scan) if not 0xd800 <= scan < 0xe000 else '?') + '"']; continue
            s_ = scan | (0xe000 if f & 1 else 0); o.append(next((n for n, c in SC.items() if c == s_), hex(s_)) + ('-' if f & 2 else '+') + (f':{vk:x}' if vk and not f & 2 else ''))
        return o
log = Log()
FAR = 'CookimoteScreen'
def pair(A, B):
    """A types what B shows. A window that cannot be seen shows no code, so they stand side by side, and what was there before has a moment to go."""
    for k, x in ((B, 20), (A, 880)): W.SetWindowPos(P(find(k.main)), None, x, 40, 0, 0, 0x15)
    time.sleep(3); b = until(lambda: re.fullmatch(r'\d{3} \d{3}', B.g.inner_text('#dig6 b')), 30); assert b, B.g.inner_text('#say'); d = B.g.inner_text('#dig6 b').replace(' ', ''); t = time.time()
    if not A.g.is_visible('#kod'): A.g.evaluate("$('addb').click()")
    A.g.evaluate("d => { const f = $('kod'); f.value = d; f.dispatchEvent(new Event('input', { bubbles: true })); }", d)
    ok = until(lambda: 'Device added' in (A.g.inner_text('#head'), B.g.inner_text('#head')) or A.g.is_visible('#answer') and B.g.is_visible('#answer'), 30); assert ok, (A.g.inner_text('#say'), B.g.inner_text('#say'))
    if A.g.inner_text('#head') != 'Device added':
        print('      it asks:', repr(A.g.inner_text('#head')), A.g.inner_text('#dig'), '|', repr(B.g.inner_text('#head')), B.g.inner_text('#dig')); B.g.evaluate("$('yes').click()")      # only the one with the code is asked
    ok = until(lambda: A.g.inner_text('#head') == 'Device added' and B.g.inner_text('#head') == 'Device added', 30); check('two PCs pair from inside WebView2', ok, (A.g.inner_text('#say'), B.g.inner_text('#say'))); print('      after', round(time.time() - t, 2), 's'); shot('paired'); [p.g.evaluate("$('yes').click()") for p in (A, B)]
def open_(A, click_=True):
    """"Connect", as somebody does it. Gives the window, its page, and how long it took until it could be seen."""
    b = '#devs .dev:has([data-do=connect]) [data-do=connect]'; assert until(lambda: A.g.is_visible(b), 10); t = time.time(); A.g.click(b); n = until(lambda: visible(find(FAR)), 20, .01); h = find(FAR); assert n, A.g.inner_text('#devs')
    r = None
    def page():
        nonlocal r; r = A.page('/far?'); return r and r.evaluate("live && mirror.drawn > 0")
    assert until(page, 10), r and r.evaluate("[phase, why]"); return h, r, time.time() - t if not n else n
def at(h, r, sel):
    """Where the middle of something in the page is on the screen."""
    b = r.evaluate("s => { const b = document.querySelector(s).getBoundingClientRect(); return [(b.left + b.right) / 2 * devicePixelRatio, (b.top + b.bottom) / 2 * devicePixelRatio, parseFloat(document.documentElement.style.getPropertyValue('--rim') || 0) * devicePixelRatio]; }", sel)
    p = T.POINT(0, 0); W.ClientToScreen(P(h), ctypes.byref(p)); return p.x + b[0], p.y + b[1] + b[2]
def free(h, r):
    """A place on the bar where nothing is."""
    x, y = at(h, r, '#lag'); return x + 90, y

MOVED = False
def aside():
    """The sign of the other PC lies on top of everything, here also on what is not its own."""
    global MOVED; MOVED = True; W.SetWindowPos(P(find('TwomoteSign')), None, 30, SCREEN()[1] - 130, 0, 0, 0x15)

def opens(A, B, h, r):
    n, m = name(h), A.g.inner_text('#devs .dev b'); check('its name in the taskbar and with Alt+Tab is that of the other PC', n == m and n, (n, m)); check('it is a window like any other there', not style(h, -20) & 0x80 and not W.GetWindow(P(h), 4) and style(h, -20) & 8 == 0, hex(style(h, -20)))
    sw, sh = SCREEN(); x, y, w, hh = seen_rect(h); c = r.evaluate("[$('stage').clientWidth, $('stage').clientHeight, stage.monitor().w, stage.monitor().h]"); check('it is as wide as that screen is for its height: nothing black', abs(c[0] / c[1] - c[2] / c[3]) < .02, (c, (x, y, w, hh))); check('  … and stands on this screen', 0 <= x and 0 <= y and x + w <= sw and y + hh <= sh, (x, y, w, hh, sw, sh))
    check('it is in front, with the keyboard', front() == h and r.evaluate("keys.here"), (kind(front()), r.evaluate("[document.activeElement.id, document.hasFocus()]"))); b = r.evaluate("[getComputedStyle($('bar')).height, document.documentElement.style.getPropertyValue('--rim')]"); check('the bar is 44 high, with what the frame keeps for itself', b == ['39px', '5px'], b)
    q = r.evaluate("() => Promise.race([new Promise(ok => navigator.geolocation.getCurrentPosition(() => ok('yes'), e => ok(e.code))), new Promise(ok => setTimeout(ok, 4000, 'a question'))])"); check('what the page does not need it does not get, and nobody is asked', q == 1, q)
    check('the list leads back to it', A.g.inner_text('#devs [data-do=front]') == 'Return to session', A.g.inner_text('#devs')); W.SetForegroundWindow(P(find('CookimoteWindow'))); A.g.click('#devs [data-do=front]'); check('  … and there is only one', until(lambda: front() == h, 4) and not W.FindWindowExW(None, P(h), FAR, None), kind(front()))
    W.PostMessageW(P(find('CookimoteWindow')), 0x10, 0, 0); time.sleep(.8); check('the main window is closed: this one stays', visible(h) and r.evaluate("live") and not visible(find('CookimoteWindow'))); shot('opens')

def moves(A, B, h, r):
    x, y = free(h, r); a = rect(h); drag(x, y, x - 60, y + 25); b = rect(h); check('the bar moves the window', (b[0] - a[0], b[1] - a[1], b[2:]) == (-60, 25, a[2:]), (a, b)); a = b
    x, y = free(h, r); click(x, y, 2); time.sleep(.8); check('two clicks on it: as large as the screen allows', W.IsZoomed(P(h)), rect(h)); shot('large'); q = r.evaluate("[document.documentElement.style.getPropertyValue('--rim'), innerWidth * devicePixelRatio, innerHeight * devicePixelRatio, $('bar').getBoundingClientRect().top]"); wa = T.RECT(); W.SystemParametersInfoW(48, 0, ctypes.byref(wa), 0); check('  … nothing of it is cut off', q == ['0px', wa.right - wa.left, wa.bottom - wa.top, 0], (q, (wa.left, wa.top, wa.right, wa.bottom)))
    x, y = free(h, r); click(x, y, 2); time.sleep(.8); check('  … twice more: as before', not W.IsZoomed(P(h)) and rect(h) == a, (rect(h), a))
    x, y = free(h, r); move(x, y); button(8); button(16); m = until(lambda: visible(find('#32768')), 3); check('the right button brings the menu of the window', m); shot('menu'); key('esc'); time.sleep(.3)
    s = seen_rect(h); a = rect(h); drag(s[0] + s[2] // 2, s[1] + 2, s[0] + s[2] // 2, s[1] - 38); b = rect(h); check('the upper edge makes it taller', b[3] - a[3] == 40 and b[1] + b[3] == a[1] + a[3] and b[2] == a[2], (a, b)); a = b
    drag(a[0] + a[2] - 4, a[1] + a[3] // 2, a[0] + a[2] - 84, a[1] + a[3] // 2); b = rect(h); check('the right one narrower', (b[2] - a[2], b[0]) == (-80, a[0]), (a, b)); a = b; drag(a[0] + a[2] - 5, a[1] + a[3] - 5, a[0] + a[2] - 45, a[1] + a[3] - 35); b = rect(h); check('the lower corner both', (b[2] - a[2], b[3] - a[3]) == (-40, -30), (a, b)); time.sleep(.6)
    c = r.evaluate("[$$('canvas')[0].width, $$('canvas')[0].height, Math.round(stage.place.w * devicePixelRatio), Math.round(stage.place.h * devicePixelRatio)]"); check('  … and the picture is asked for anew, as large as it is now', c[:2] == c[2:], c); shot('moved')
    keys('win', 'left'); time.sleep(1); s = seen_rect(h); check('the Windows key and an arrow snap it to one side', s[0] == 0 and abs(s[2] - SCREEN()[0] / 2) < 12, (s, SCREEN())); shot('snapped'); key('esc'); key('esc'); W.SetForegroundWindow(P(h)); keys('win', 'up'); time.sleep(.5); W.ShowWindow(P(h), 9); time.sleep(.6); W.MoveWindow(P(h), *a, True); time.sleep(.5); log.new()

def whole(A, B, h, r):
    a = rect(h); click(*at(h, r, '#whole')); time.sleep(.9); check('the whole screen', rect(h) == (0, 0, *SCREEN()) and r.evaluate("[innerWidth * devicePixelRatio, innerHeight * devicePixelRatio]") == list(SCREEN()), (rect(h), r.evaluate("[innerWidth, innerHeight]"))); check('  … it says how to get back', r.is_visible('#tip'), r.evaluate("$('far').className")); shot('whole'); move(600, 400); log.new()
    x = r.evaluate("$('bar').getBoundingClientRect().bottom"); check('  … the bar is out of sight', x <= 0, x); move(SCREEN()[0] / 2, 3); time.sleep(.5); check('  … it comes when the mouse is at the top', r.evaluate("$('bar').getBoundingClientRect().top") == 0); shot('whole-bar'); move(600, 400); time.sleep(.5); check('  … and goes again', r.evaluate("$('bar').getBoundingClientRect().bottom") <= 0); log.new()
    keys('alt', 'tab'); time.sleep(.3); l = log.keys(); check('Alt+Tab goes over', l == ['alt+', 'tab+', 'tab-', 'alt-'] and front() == h, (l, kind(front()))); key('win'); l = log.keys(); check('so does the Windows key', l == ['win+', 'win-'] and front() == h, (l, kind(front())))
    key('esc'); l = log.keys(); check('Esc, short: over there', l == ['esc+', 'esc-'] and rect(h)[:2] == (0, 0), l); key('esc', True); time.sleep(.85); key('esc', False); time.sleep(.7); l = log.keys(); check('Esc, held: back to the window', l == [] and rect(h) == a, (l, rect(h), a)); check('  … the title is still not there twice', r.evaluate("document.documentElement.style.getPropertyValue('--rim')") == '5px'); shot('back')
    click(*at(h, r, '#whole')); time.sleep(.8); check('once more: no word about it', rect(h)[:2] == (0, 0) and not r.is_visible('#tip')); move(SCREEN()[0] / 2, 3); time.sleep(.5); click(*at(h, r, '#whole')); time.sleep(.8); check('  … the button leads back as well', rect(h) == a, (rect(h), a)); log.new()

TABLE = [('Alt+Tab', ('alt', 'tab')), ('Win', ('win',)), ('Win+D', ('win', 'd')), ('Esc', ('esc',)), ('Ctrl+Esc', ('ctrl', 'esc')), ('Ctrl+Shift+Esc', ('ctrl', 'shift', 'esc')), ('Alt+Esc', ('alt', 'esc')), ('Alt+F4', ('alt', 'f4')), ('Alt+Space', ('alt', 'space')), ('Alt', ('alt',)), ('Ctrl+W', ('ctrl', 'w')), ('Ctrl+P', ('ctrl', 'p')), ('Ctrl+R', ('ctrl', 'r')), ('F5', ('f5',)), ('F10', ('f10',)), ('F11', ('f11',)), ('Print Screen', ('prtsc',)), ('Volume up', ('volup',)), ('AltGr', ('altgr',))]
def typing(A, B, h, r):
    """Where the keys go, in the window and on the whole screen."""
    layout('0409'); said = {}; r.evaluate("() => { window.E = []; for (const n of ['keydown', 'keyup']) addEventListener(n, e => E.push([n[3], e.code, e.key, e.keyCode, (e.ctrlKey ? 'c' : '') + (e.altKey ? 'a' : '') + (e.shiftKey ? 's' : '') + (e.metaKey ? 'w' : '')].join(' ')), true); }")
    def again():
        for k in ('#32768', 'TaskManagerWindow'):
            if visible(find(k)): W.PostMessageW(P(find(k)), 0x10, 0, 0); time.sleep(.3)
        if front() != h or W.IsIconic(P(h)): key('esc'); time.sleep(.3); W.ShowWindow(P(h), 9 if W.IsIconic(P(h)) else 5); W.SetForegroundWindow(P(h)); time.sleep(.5)
        if front() != h: click(*free(h, r)); time.sleep(.4)
        r.evaluate("keys.focus()"); log.new()
    for where in ('window', 'whole'):
        if where == 'whole': again(); click(*at(h, r, '#whole')); time.sleep(.9); move(500, 400)
        for n, k in TABLE:
            again(); r.evaluate("E.length = 0"); keys(*k); time.sleep(.45); said[n, where] = (' '.join(log.keys()), front() == h and visible(h)); E = r.evaluate("E.splice(0).join(', ') + (says.open() ? '' : ', not open') + (keys.here ? '' : ', not here')"); print(f'      {where:8}{n:16}{said[n, where][0]}{"" if said[n, where][1] else "  (" + (kind(front()) + " came in front" if visible(h) else "the window is closed") + ")"}    [{E}]', flush=True)
    over = lambda *k: ' '.join([x + '+' for x in k] + [x + '-' for x in reversed(k)]); yes = lambda n, w, *k: check(f'{n}, {w}: over there', said[n, w] == (over(*k), True), said[n, w])
    for n, k in TABLE:
        if n in ('Esc', 'Ctrl+Shift+Esc', 'Alt+F4', 'Alt+Space', 'Alt', 'Ctrl+W', 'Ctrl+P', 'Ctrl+R', 'F5', 'F10', 'F11', 'AltGr') and n != 'Ctrl+Shift+Esc': yes(n, 'window', *k)
        if n not in ('Print Screen', 'Volume up'): yes(n, 'whole', *k)
    check('Alt+Tab and the Windows key stay here in a window', 'win' not in said['Win', 'window'][0] and 'tab' not in said['Alt+Tab', 'window'][0], (said['Win', 'window'], said['Alt+Tab', 'window'])); check('volume always stays here', said['Volume up', 'window'][0] == said['Volume up', 'whole'][0] == '', (said['Volume up', 'window'], said['Volume up', 'whole']))
    again(); phone('Iığ@€ş'); time.sleep(.3); l = log.keys(); check('what a phone types into this PC goes over as text, and once', l == [f'"{c}"' for c in 'Iığ@€ş'], l)
    again(); key('esc', True); time.sleep(.85); key('esc', False); time.sleep(.6)

LAYOUTS = {'041f': 'Turkish Q', 'f014': 'Turkish F', '0405': 'Czech', '0407': 'German', '0409': 'English'}; KLID = {'041f': '0000041F', 'f014': '0001041F', '0405': '00000405', '0407': '00000407', '0409': '00000409'}
PLACES = [*range(2, 14), *range(16, 28), *range(30, 42), 43, *range(44, 54), 86]
def wear(v, h):
    """Another layout for the keyboard of this PC, as somebody chooses it beside the clock."""
    k = W.LoadKeyboardLayoutW(KLID[v], 1); t = W.GetWindowThreadProcessId(P(h), None); W.PostMessageW(P(h), 0x50, 0, P(k)); focus = lambda: W.GetWindowThreadProcessId(P(under(h)), None)
    until(lambda: (W.GetKeyboardLayout(focus()) or 0) >> 16 & 0xffff == int(v, 16), 3); return k
def under(h):
    class G(ctypes.Structure): _fields_ = [('cb', T.DWORD), ('flags', T.DWORD), ('active', P), ('focus', P), ('capture', P), ('menu', P), ('move', P), ('caret', P), ('rc', T.RECT)]
    g = G(); g.cb = ctypes.sizeof(g); W.GetGUIThreadInfo(W.GetWindowThreadProcessId(P(h), None), ctypes.byref(g)); return g.focus or h
def writes(k, scan, shift=False, altgr=False):
    """What Windows makes of a key on this layout: its letter, or "dead" and which one."""
    st = (ctypes.c_ubyte * 256)(); vk = W.MapVirtualKeyExW(scan, 1, P(k)); b = ctypes.create_unicode_buffer(8)
    if shift: st[0x10] = st[0xa0] = 0x80
    if altgr: st[0x11] = st[0x12] = st[0xa2] = st[0xa5] = 0x80
    n = W.ToUnicodeEx(vk, scan, st, b, 8, 4, P(k)); return ('dead', b.value) if n < 0 else (None, b.value[:n] if n > 0 and b.value and ord(b.value[0]) >= 32 else '')
def sheet(k):
    """Every key that writes something, with nothing, with Shift and with AltGr. An accent stands before an e and before a space."""
    l, want = [], []
    for mod in ('', 'shift', 'altgr'):
        for s in PLACES:
            d, x = writes(k, s, mod == 'shift', mod == 'altgr')
            if d: 
                for after in (18, 57): l += [(mod, s), ('', after)]; want.append((x, after))
            elif x: l.append((mod, s)); want.append(x)
    return l, want
def press(l):
    held = ''
    for mod, s in l:
        if mod != held:
            if held: key(held, False)
            if mod: key(mod, True)
            held = mod
        give(INPUT(1, U(ki=KI(0, s, 8, 0, 0)))); give(INPUT(1, U(ki=KI(0, s, 10, 0, 0)))); time.sleep(.012)
    if held: key(held, False)
def layouts(A, B, h, r):
    """Five keyboards here, five over there: the same letters."""
    W.SetForegroundWindow(P(h)); r.evaluate("keys.focus()"); time.sleep(.3)
    for mine in LAYOUTS:
        k = wear(mine, h); l, want = sheet(k); behind = writes(k, 18)[1]; check(f'{LAYOUTS[mine]} here: the page knows', until(lambda: True, .1) and [time.sleep(.5)] and W.GetKeyboardLayout(W.GetWindowThreadProcessId(P(under(h)), None)) == k, hex(W.GetKeyboardLayout(W.GetWindowThreadProcessId(P(under(h)), None)) or 0))
        for theirs in LAYOUTS:
            layout(theirs); r.evaluate("$('field').value = ''"); log.new(); press(l); time.sleep(.6); got = log.keys()
            if mine == theirs:
                places = [int(g[:-1], 16) if g.startswith('0x') else SC[g[:-1]] for g in got if g.endswith('+') and g[:-1] not in ('shift', 'altgr')]; check(f'  … {LAYOUTS[theirs]} there: the keys themselves', places == [s for _, s in l] and not any(g.startswith('"') or ':' in g for g in got), (len(places), len(l), [g for g in got if g.startswith('"') or ':' in g][:9]))
                continue
            text = ''.join(g[1] for g in got if g.startswith('"')); expect = ''
            for w_ in want:
                if isinstance(w_, str): expect += w_
                else: expect += '\0'      # an accent and its letter: whatever Windows makes of them is one or two letters
            i, ok = 0, True
            for w_ in want:
                if isinstance(w_, str): ok = ok and text[i:i + 1] == w_; i += 1
                else:
                    import unicodedata
                    one = text[i:i + 1]; two = text[i:i + 2]; base = unicodedata.normalize('NFD', one)[:1] if one else ''
                    if w_[1] == 18 and base == behind and len(unicodedata.normalize('NFD', one)) > 1 or w_[1] == 57 and one.strip() and two[1:] != ' ': i += 1
                    elif two[:1].strip() and two[1:] in (behind, ' '): i += 2
                    else: ok = False
                if not ok: break
            check(f'  … {LAYOUTS[theirs]} there: {len(want)} letters as text', ok and i == len(text) and not any(g.startswith(('altgr', 'ctrl')) for g in got), (i, len(text), text[max(0, i - 4):i + 4], want[:3], [g for g in got if g.startswith(('altgr', 'ctrl'))][:4]))
        print('      wrote', len(l), 'keys:', ''.join(x if isinstance(x, str) else x[0] for x in want)[:160])
    wear('0409', h); layout('0409')

def away(A, B, h, r):
    r.evaluate("() => { window.N = 0; const f = on.frame; on.frame = b => { N++; f(b); }; }"); click(*at(h, r, '#small')); time.sleep(.8); check('the button makes it small', W.IsIconic(P(h))); check('  … and nothing is drawn any more', until(lambda: r.evaluate("stage.still"), 3)); time.sleep(.3); n = r.evaluate("N"); time.sleep(1.5); m = r.evaluate("N"); check('  … no pictures meanwhile', m - n <= 1, (n, m)); time.sleep(4); check('  … the session goes on', r.evaluate("live")); W.ShowWindow(P(h), 9); W.SetForegroundWindow(P(h)); check('  … it is back: so are they', until(lambda: r.evaluate("N") > m, 5)); time.sleep(.3); log.new(); key('f5'); l = log.keys(); check('  … and the keyboard', l == ['f5+', 'f5-'], l)
    r.evaluate("keys.focus()"); keys('win', 'd'); time.sleep(.8); check('the desktop is shown: it is small', W.IsIconic(P(h)) or front() != h, kind(front())); keys('win', 'd'); time.sleep(.8); W.SetForegroundWindow(P(h)); time.sleep(.3); log.new(); key('f5'); l = log.keys(); check('  … and once more: the keyboard is over there again', l == ['f5+', 'f5-'] and front() == h, (l, kind(front()), W.IsIconic(P(h)), 'the keyboard belongs to', kind(under(h)), r.evaluate("[document.hasFocus(), document.visibilityState, keys.here, live]")))
    host = find('CookimoteHost'); W.PostMessageW(P(host), 0x2b1, 7, 0); check('this PC is locked: nothing is pressed over there, no pictures', until(lambda: r.evaluate("stage.still"), 3)); W.PostMessageW(P(host), 0x2b1, 8, 0); check('  … and unlocked: they come again', until(lambda: not r.evaluate("stage.still"), 3))

# ---- the clipboard of this machine. Both PCs have the same one here, so what goes over comes back to where it was; but it goes the whole way ----
class Clip:
    """Puts something there as a program does it, or looks at what is there."""
    def __init__(s): U_, K_ = ctypes.WinDLL('user32'), ctypes.WinDLL('kernel32'); s.u, s.k = U_, K_; K_.GlobalAlloc.restype = K_.GlobalLock.restype = U_.SetClipboardData.restype = U_.GetClipboardData.restype = P; K_.GlobalLock.argtypes = K_.GlobalUnlock.argtypes = [P]; U_.SetClipboardData.argtypes = [T.UINT, P]
    def open(s): return until(lambda: s.u.OpenClipboard(None), 3)
    def named(s, n): return s.u.RegisterClipboardFormatW(n)
    def put(s, *l):
        assert s.open(), 'the clipboard does not open'; s.u.EmptyClipboard()
        for f, b in l: h = s.k.GlobalAlloc(2, max(1, len(b))); p = s.k.GlobalLock(h); ctypes.memmove(p, b, len(b)); s.k.GlobalUnlock(h); s.u.SetClipboardData(f, h)
        s.u.CloseClipboard()
    def text(s, t, *more): s.put((13, (t + '\0').encode('utf-16-le')), *more)
    def has(s, f): return bool(s.u.IsClipboardFormatAvailable(f))
    def now(s):
        if not s.open(): return
        h = s.u.GetClipboardData(13); t = ctypes.wstring_at(s.k.GlobalLock(h)) if h else None
        if h: s.k.GlobalUnlock(h)
        s.u.CloseClipboard(); return t
    def number(s): return s.u.GetClipboardSequenceNumber()
SECRET = 'ExcludeClipboardContentFromMonitorProcessing'
def into(page, files):
    """Gives files to a page of ours as if somebody had dropped them on its window: the page only hands them on."""
    page.evaluate("() => { const f = document.createElement('input'); f.type = 'file'; f.multiple = true; f.id = 'given'; f.style.display = 'none'; document.body.append(f); }"); n = page.ask('Runtime.evaluate', expression="$('given')")['result']['result']['objectId']; page.ask('DOM.setFileInputFiles', files=files, objectId=n)
    return page.evaluate("() => { const l = $('given').files, n = l.length; chrome.webview.postMessageWithAdditionalObjects('files', l); $('given').remove(); return n; }")
def carry(A, B, h, r):
    """Clipboards and files, both ways, and files without a window."""
    k = Clip(); words = lambda: r.inner_text('#notet') if r.is_visible('#note') else ''; W.SetForegroundWindow(P(h)); r.evaluate("keys.focus()"); time.sleep(.4); log.new()
    k.text('von hier ığ 🍪'); n = k.number(); keys('ctrl', 'v'); check('Ctrl+V: the clipboard goes over, then the key', until(lambda: k.number() != n and k.has(k.named('Cookimote')), 4) and k.now() == 'von hier ığ 🍪', (k.now(), n, k.number())); l = log.keys(); check('  … and the key is pressed there', l[:2] == ['ctrl+', 'v+'] and sorted(l) == sorted(['ctrl+', 'v+', 'v-', 'ctrl-']), l)
    k.text('geheim', (k.named(SECRET), b'1')); log.new(); keys('ctrl', 'v'); check('a secret: a question first', until(lambda: r.is_visible('#wordn'), 4), r.inner_text('#word')); shot('secret'); time.sleep(.7); check('  … and no key meanwhile', 'v+' not in log.keys()); r.evaluate("$('worda').click()"); check('  … yes: it goes, and stays a secret', until(lambda: k.has(k.named('Clipboard Viewer Ignore')), 4) and k.has(k.named(SECRET)) and k.now() == 'geheim', k.now()); time.sleep(.3); l = log.keys(); check('  … and is pasted', 'v+' in l, l)
    f = os.path.join(TEMP, 'carry small.txt'); open(f, 'w').write('x' * 5000); k.put((15, bytes([20, 0, 0, 0] + [0] * 12 + [1, 0, 0, 0]) + (f + '\0\0').encode('utf-16-le'))); log.new(); keys('ctrl', 'v'); check('a file on it: it says how that gets there', until(lambda: 'drag them' in words(), 4), words()); check('  … and nothing is pasted', 'v+' not in log.keys())
    # Both PCs have the same clipboard here. So something new over there is something new here as well, and that would stay as it is.
    r.evaluate("(() => { const w = ownClip.write; ownClip.write = async (v, s) => w.call(ownClip, v, s, await ownClip.number()); })()"); r.evaluate("keys.focus()"); log.new(); keys('ctrl', 'c'); k.text('dort kopiert'); n = k.number(); check('Ctrl+C: what is copied there comes here', until(lambda: k.has(k.named('Cookimote')) and k.number() != n, 5) and k.now() == 'dort kopiert', (k.now(), k.number() - n)); n = k.number(); time.sleep(1.5); check('  … once', k.number() == n, k.number() - n)
    pixels = bytes([40, 0, 0, 0, 64, 0, 0, 0, 48, 0, 0, 0, 1, 0, 32, 0] + [0] * 24) + b'\x10\x80\xf0\xff' * 64 * 48; k.put((8, pixels)); n = k.number(); keys('ctrl', 'v'); check('a picture goes over as well', until(lambda: k.has(k.named('PNG')) and k.number() != n, 6), k.number() - n)
    # files. What arrives over there is in the folder with the name of that one
    box = os.path.join(os.environ['USERPROFILE'], 'Downloads', 'Cookimote Two'); os.makedirs(box, exist_ok=True); had = set(os.listdir(box)); new = lambda: sorted(set(os.listdir(box)) - had); same = lambda n, f: open(os.path.join(box, n), 'rb').read() == open(f, 'rb').read()
    f = os.path.join(TEMP, 'taşınan ığüşöç.bin'); open(f, 'wb').write(os.urandom(30_000_000)); t = time.time(); check('a file is dropped on the window', into(r, [f]) == 1); check('  … it is over there', until(lambda: os.path.basename(f) in new(), 30), new()); print('      30 MB after', round(time.time() - t, 2), 's'); check('  … byte for byte', new() and same(new()[0], f)); check('  … marked as one that came from somewhere else', b'ZoneId=3' in open(os.path.join(box, new()[0]) + ':Zone.Identifier', 'rb').read()); check('  … the window says so', until(lambda: 'was sent' in words(), 4), words()); shot('sent')
    into(r, [TEMP]); check('a folder: it says why not', until(lambda: 'Folders cannot be sent' in words(), 4), words()); n = A.browsers(); r.evaluate("$('bye').click()"); until(lambda: not visible(find(FAR)), 5); time.sleep(2)
    W.PostMessageW(P(find('CookimoteHost')), 0x8003, 0, 0); until(lambda: visible(find('CookimoteWindow')), 5); A.g = until(lambda: A.page('/pc?'), 5) and A.page('/pc?'); had.update(new()); f = os.path.join(TEMP, 'ohne Fenster.bin'); open(f, 'wb').write(os.urandom(20_000_000)); into(A.g, [f]); t = time.time()
    if until(lambda: A.g.is_visible('#tol .dev'), 3): A.g.evaluate("$$('#tol .dev').find(e => e.querySelector('use').getAttribute('href').includes('pc')) ?.click()")
    check('no window is open: the file gets there all the same', until(lambda: os.path.basename(f) in new(), 40), (new(), A.g.inner_text('#pc'))); print('      20 MB after', round(time.time() - t, 2), 's'); check('  … byte for byte', new() and same(new()[0], f)); check('  … no window has opened, and nobody is controlled', not visible(find(FAR)) and not visible(find('TwomoteSign'))); m = [0, 0]
    def fewer(): nonlocal m; m = A.browsers(); return not A.page('/unseen?')
    check('  … and the page for it is gone', until(fewer, 15, .5), m); shot('carried'); W.PostMessageW(P(find('CookimoteWindow')), 0x10, 0, 0); time.sleep(.6); h, r, _ = reopen(A); return h, r
def reopen(A):
    W.PostMessageW(P(find('CookimoteHost')), 0x8003, 0, 0); until(lambda: visible(find('CookimoteWindow')), 5); A.g = until(lambda: A.page('/pc?'), 5) and A.page('/pc?'); o = open_(A); aside(); return o

def awake(p):
    """What this program asks of Windows: that the PC does not go to sleep, and that its screen stays on."""
    t = subprocess.run(['powercfg', '/requests'], capture_output=True, text=True).stdout; return [k for k, v in re.findall(r'^([A-Z]+):\s*\n(.*?)(?=^[A-Z]+:|\Z)', t, re.M | re.S) if os.path.basename(p.exe).lower() in v.lower()]
def sign(A, B, h, r):
    s = find('TwomoteSign'); check('the other PC says who controls it', visible(s)); check('  … and stays awake, with its screen on', set(awake(B)) == {'DISPLAY', 'SYSTEM'} and awake(A) == [], (awake(B), awake(A))); x = style(s, -20); check('  … above everything, without ever taking the keyboard, and not with Alt+Tab', x & 8 and x & 0x08000000 and x & 0x80, hex(x)); a, (sw, _) = rect(s), SCREEN(); MOVED or check('  … in the middle of the upper edge', abs(a[0] + a[2] / 2 - sw / 2) < 2 and 0 < a[1] < 30, a); print('      the sign:', a); ImageGrab.grab(bbox=(a[0] - 20, a[1] - 10, a[0] + a[2] + 20, a[1] + a[3] + 20)).save(os.path.join(OUT, 'sign.png'))
    f = front(); drag(a[0] + 60, a[1] + 20, 90, SCREEN()[1] - 110); b = rect(s); check('one can move it', abs(b[0] - 30) < 3 and abs(b[1] - SCREEN()[1] + 130) < 3, (a, b)); check('  … and nobody loses the keyboard by that', front() == f, (kind(front()), kind(f))); time.sleep(.5); k = json.load(open(os.path.join(B.dir, 'pcs.json')))['sign']; check('  … where it is stands written', k == [b[0], b[1]], (k, b))
    click(b[0] + b[2] - 40, b[1] + b[3] / 2); check('its button ends the session', until(lambda: 'session ended' in r.inner_text('#word'), 5), r.inner_text('#word')); time.sleep(.3); c = rect(s); ImageGrab.grab(bbox=(c[0] - 20, c[1] - 10, c[0] + c[2] + 20, c[1] + c[3] + 20)).save(os.path.join(OUT, 'sign-over.png')); check('  … the sign says so', visible(s) and c[2] < b[2], (b, c)); check('  … and goes', until(lambda: not visible(find('TwomoteSign')), 5)); check('  … that PC may sleep again', awake(B) == [], awake(B)); shot('ended'); check('  … nobody loses the keyboard', front() in (h, f), kind(front()))
    r.evaluate("$('worda').click()"); check('"Reconnect"', until(lambda: r.evaluate("live && $('word').hidden"), 10), r.inner_text('#word')); s = find('TwomoteSign'); check('  … the sign is where it was moved to', until(lambda: visible(find('TwomoteSign')) and rect(find('TwomoteSign'))[:2] == b[:2], 4), rect(s))

def looks(A, B, h, r):
    """The sign in all four themes, in another language, with a long name and on a screen of 150 %. Only pictures of it tell whether that is good."""
    W.PostMessageW(P(find('TwomoteHost')), 0x8003, 0, 0); until(lambda: visible(find('TwomoteWindow')) and B.page('/pc?').is_visible('#pc'), 15); g = B.page('/pc?'); id = g.evaluate("st.devices.find(d => d.pc).id"); at_ = 200, 700
    def take(n): time.sleep(1.2); s = find('TwomoteSign'); W.SetWindowPos(P(s), None, *at_, 0, 0, 0x15); time.sleep(.4); c = rect(s); ImageGrab.grab(bbox=(c[0] - 16, c[1] - 12, c[0] + c[2] + 16, c[1] + c[3] + 16)).save(os.path.join(OUT, 'sign-' + n + '.png')); return c
    wear = lambda k, n='': (g.evaluate("v => tell({ t: 'skin', v })", k), take(k + n))[1]
    a = take('milk'); d = [wear(k) for k in ('oven', 'pixel', 'plain')]; check('every theme has letters of its own', len({a[2], *(x[2] for x in d)}) == 4, (a, d)); g.evaluate("tell({ t: 'lang', v: 'tr' })"); take('plain-tr'); g.evaluate("v => tell({ t: 'rename', id: v[0], v: v[1] })", [id, 'DESKTOP-7K2QF9L Werkstatt der Familie Müller im Erdgeschoss']); take('plain-long'); b = wear('milk', '-long'); check('a long name is cut short', a[2] < b[2] < SCREEN()[0] * .6, (a, b))
    if scale(0, 150) == 150: [wear(k, '-150') for k in ('oven', 'pixel', 'plain')]; c = wear('milk', '-150'); check('at 150 % it is half as large again', abs(c[3] - b[3] * 1.5) < 3, (b, c)); scale(0, 100); time.sleep(1); d = take('milk-back'); check('  … and back', d[2:] == b[2:], (b, d))
    g.evaluate("v => tell({ t: 'rename', id: v[0], v: v[1] })", [id, 'Masaüstü']); take('milk-tr')
    if scale(0, 150) == 150: take('milk-tr-150'); scale(0, 100); time.sleep(1)
    g.evaluate("v => tell({ t: 'rename', id: v[0], v: v[1] })", [id, name(h)]); g.evaluate("tell({ t: 'lang', v: 'en' })"); W.PostMessageW(P(find('TwomoteWindow')), 0x10, 0, 0)

def large(A, B, h, r):
    """A pointer that is larger than a browser would draw it. The real mouse stays outside of the window: this machine has only one for both PCs. Its size is chosen before the session."""
    go = lambda x, y: r.ask('Input.dispatchMouseEvent', type='mouseMoved', x=x, y=y); now = lambda: r.evaluate("[$('stage').style.cursor.slice(0, 9), $('cur').hidden, Math.round($('cur').getBoundingClientRect().width)]")
    def size(v):
        """The arrow of this PC, as large as this, as somebody can have it who does not see well. 0: as it was."""
        if not v: return W.SystemParametersInfoW(0x57, 0, None, 0)
        W.LoadCursorW.restype = W.CopyImage.restype = P; c = W.CopyImage(P(W.LoadCursorW(None, P(32512))), 2, v, v, 0x4000); check('the arrow is made larger', c and W.SetSystemCursor(P(c), 32512))
    def anew():
        nonlocal h, r
        W.PostMessageW(P(h), 0x10, 0, 0); until(lambda: not visible(find(FAR)), 5); W.PostMessageW(P(find('CookimoteHost')), 0x8003, 0, 0); until(lambda: visible(find('CookimoteWindow')), 5); A.g = until(lambda: A.page('/pc?'), 5) and A.page('/pc?'); h, r, _ = open_(A); aside(); W.MoveWindow(P(h), 100, 60, 1100, 680, True); time.sleep(.6); move(1500, 500); move(1510, 520); go(300, 300)
    anew(); check('an ordinary pointer: the browser draws it', until(lambda: now()[0] == 'image-set' and now()[1], 4), now()); size(96); time.sleep(.5); anew(); check('a large one: the page does, and there is no other', until(lambda: now()[0] == 'none' and not now()[1] and now()[2] > 32, 5), now()); w, y = r.evaluate("[innerWidth, innerHeight]")
    for n, x, z in (('corner', w - 6, y - 6), ('edge', w - 14, 200)): go(x, z); time.sleep(.3); check(f'  … at the {n} of the window as well', now()[0] == 'none' and not now()[1], now()); shot('large-' + n)
    size(0); time.sleep(.5); anew(); return h, r

def ends(A, B, h, r):
    W.MoveWindow(P(h), 140, 90, 700, 480, True); time.sleep(.6); move(500, 300); drag(*free(h, r), free(h, r)[0] + 10, free(h, r)[1] + 5); a = rect(h); n = A.browsers(); t = time.time(); click(*at(h, r, '#bye')); u = until(lambda: not visible(h), 4); check('the button closes it', u); print('      out of sight after', round(u or 9, 2), 's'); check('  … and the session', until(lambda: not visible(find('TwomoteSign')), 9))
    m = [0, 0]
    def fewer(): nonlocal m; m = A.browsers(); return m[0] < n[0]
    check('its browser process is gone, and its memory', until(fewer, 15, .5) and m[1] < n[1], (n, m)); print('      browser processes and MB before and after:', n, m)
    W.PostMessageW(P(find('CookimoteHost')), 0x8003, 0, 0); until(lambda: visible(find('CookimoteWindow')), 5); A.g = until(lambda: A.page('/pc?'), 5) and A.page('/pc?'); h2, r2, t = open_(A); check('the next time it is where it was', rect(h2) == a, (rect(h2), a)); print('      again after', round(t, 2), 's')
    W.PostMessageW(P(h2), 0x10, 0, 0); check('closed from the taskbar: the same', until(lambda: not visible(find(FAR)), 4) and until(lambda: not visible(find('TwomoteSign')), 9))
    W.PostMessageW(P(find('CookimoteWindow')), 0x10, 0, 0); e = until(lambda: A.browsers()[0] == 0, 85, 2); check('with the main window gone for a minute there is no browser left at all', e, A.browsers()); print('      after', round(e or 0), 's')

def mons(A, B, h, r):
    """Two monitors over there, each with a scale of its own. This window may be on either of them."""
    if not SECOND: return print('      there is no second monitor')
    vx, vy, vw, vh = (W.GetSystemMetrics(i) for i in (76, 77, 78, 79)); two = Second(); check('a second monitor is plugged in: one can choose', two.plug() and until(lambda: r.is_visible('#mons') and r.evaluate("$('mons').children.length") == 2, 10), r.evaluate("$('mons').innerHTML"))
    def lands(m):
        """The mouse goes to a few places of the picture. How far from the right place over there it was, in points of that monitor."""
        vx, vy, vw, vh = (W.GetSystemMetrics(i) for i in (76, 77, 78, 79)); p = T.POINT(0, 0); W.ClientToScreen(P(h), ctypes.byref(p)); k = r.evaluate("(b => [b.left, b.top, b.width, b.height, parseFloat(document.documentElement.style.getPropertyValue('--rim') || 0)].map(v => v * devicePixelRatio))($('plane').getBoundingClientRect())"); left, top = p.x + k[0], p.y + k[1] + k[4]; far = []
        for a, b in ((.01, .02), (.99, .03), (.5, .5), (.02, .98), (.98, .97), (.31, .77)):
            x, y = int(left + k[2] * a), int(top + k[3] * b); move(x + 3, y); log.new(); W.SetCursorPos(x, y); l = [[int(v) for v in t.split()[1:]] for t in log.new() if t[0] == 'm']; l = [t for t in l if t[3] & 0x8000]
            if not l: far.append(None); continue
            got = l[-1][0] * vw / 65536 + vx - m['x'], l[-1][1] * vh / 65536 + vy - m['y']; want = (x + .5 - left) / k[2] * m['w'], (y + .5 - top) / k[3] * m['h']; far.append(round(max(abs(got[0] - want[0]), abs(got[1] - want[1])), 1))
        return far, m['w'] / k[2]
    for a, b in ((100, 100), (100, 150), (150, 200), (175, 100)):
        got = scale(0, a), scale(1, b); time.sleep(1.2); l = monitors(); print(f'      scales {got}:', [(m['x'], m['y'], m['w'], m['h']) for m in l])
        for on in (0, 1):
            m = l[on]; W.SetWindowPos(P(h), None, m['x'] + 60, m['y'] + 30, 0, 0, 0x15); time.sleep(.4); W.SetWindowPos(P(h), None, 0, 0, m['w'] - 200, m['h'] - 180, 0x16); time.sleep(.6); q = r.evaluate("[devicePixelRatio * 100, $('bar').getBoundingClientRect().height, $$('canvas', $('plane'))[0].width, Math.round(stage.place.w * devicePixelRatio)]"); check(f'{a} and {b} %, the window on monitor {on + 1}: it has that scale, and its picture as many points as it is wide', round(q[0]) == got[on] and until(lambda: r.evaluate("Math.abs($$('canvas', $('plane'))[0].width - stage.place.w * devicePixelRatio) < 1.5"), 4), (q, got))
            for i, o in enumerate(l):
                r.evaluate("i => $('mons').children[i].click()", i); ok = until(lambda: r.evaluate("[stage.monitor().w, stage.monitor().h]") == [o['w'], o['h']] and r.evaluate("$('word').hidden"), 5); time.sleep(.6); far, k = lands(o); check(f'  … monitor {i + 1} over there: the mouse lands where it points', ok and all(v is not None and v <= k + 1.6 for v in far), (far, k)); print('       ', 'points off:', far, ' one point here is', round(k, 2), 'there')
    shot('two'); scale(0, 100); scale(1, 100); time.sleep(1); r.evaluate("$('mons').children[1].click()"); time.sleep(.8); W.SetWindowPos(P(h), None, monitors()[1]['x'] + 200, 200, 0, 0, 0x15); time.sleep(.6); a = rect(h); n = r.evaluate("mirror.drawn")
    check('the monitor that is watched is pulled out', two.pull()); check('  … the session goes on with the other one', until(lambda: r.evaluate("live && $('word').hidden") and not r.is_visible('#mons') and r.evaluate("stage.monitor().w") == SCREEN()[0], 10), (r.evaluate("[live, $('word').innerText, $('mons').innerHTML, JSON.stringify(stage.monitor())]"))); b = rect(h); check('  … and the window is where somebody can see it', 0 <= b[0] < SCREEN()[0] - 60 and 0 <= b[1] < SCREEN()[1] - 60, b)
    check('it is plugged in again: one can choose again', two.plug() and until(lambda: r.is_visible('#mons'), 10)); W.SetWindowPos(P(h), None, monitors()[1]['x'] + 200, 200, 0, 0, 0x15); time.sleep(.3); drag(*free(h, r), free(h, r)[0] + 10, free(h, r)[1] + 5); a = rect(h); W.PostMessageW(P(h), 0x10, 0, 0); until(lambda: not visible(find(FAR)), 5); two.pull(); time.sleep(1)
    W.PostMessageW(P(find('CookimoteHost')), 0x8003, 0, 0); until(lambda: visible(find('CookimoteWindow')), 5); A.g = until(lambda: A.page('/pc?'), 5) and A.page('/pc?'); h2, r2, t = open_(A); b = seen_rect(h2); sw, sh = SCREEN(); check('the monitor where it was is not there any more: it opens on this one', a[0] >= sw and 0 <= b[0] and b[0] + b[2] <= sw + 1 and 0 <= b[1] and b[1] + b[3] <= sh + 1, (a, b)); shot('moved-in')

PART = dict(opens=opens, sign=sign, moves=moves, whole=whole, typing=typing, layouts=layouts, away=away, carry=carry, looks=looks, large=large, ends=ends, mons=mons)
def main():
    for f in (LOG, LAYOUT):
        if os.path.exists(f): os.remove(f)
    layout('0409'); A, B = Pc(EXE, 'Cookimote', 9223, 'CookimoteWindow'), Pc(OTHER, 'Cookimote Two', 9224, 'TwomoteWindow'); print('      the screen:', SCREEN())
    try:
        B.start(); A.start(); shot('start'); pair(A, B); W.PostMessageW(P(find('TwomoteWindow')), 0x10, 0, 0); h, r, t = open_(A); check('from "Connect" to the picture in less than two seconds', t < 2, t); print('      after', round(t, 2), 's'); time.sleep(.5)
        for p in PARTS or [p for p in PART if p != 'mons']:
            print(p)
            if p not in ('opens', 'sign'): aside()
            try: h, r = PART[p](A, B, h, r) or (h, r)
            except Exception as e:
                import traceback
                traceback.print_exc(); check(p + ' came to its end', False, e); shot('broke-' + p)
    finally:
        for p in (A, B): p.stop()
        for f in ('Cookimote', 'Cookimote Two'):
            l = os.path.join(os.environ['APPDATA'], f, 'cookimote.log')
            if os.path.exists(l): print(f'---- log of {f}'); print('\n'.join(open(l, encoding='utf-8', errors='replace').read().split('\n')[-40:]))
    print('\nall good' if not bad else f'\n{bad} failed'); sys.exit(1 if bad else 0)
if __name__ == '__main__': main()
