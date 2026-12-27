"""The monitors of a real Windows, for the other tests: which there are, at which scale, and a second one that can be plugged in and out.
The second one is Microsoft's own example of a display driver ("IddSampleDriver" in github.com/microsoft/Windows-driver-samples). second.ps1 builds and installs it; COOKIMOTE_SECOND is where its program is then."""
import ctypes, os, subprocess, time
from ctypes import wintypes as T
W, P = ctypes.windll.user32, ctypes.c_void_p; STEPS = [100, 125, 150, 175, 200, 225, 250, 300, 350, 400, 450, 500]; SECOND = os.environ.get('COOKIMOTE_SECOND')
class Info(ctypes.Structure): _fields_ = [('cb', T.DWORD), ('mon', T.RECT), ('work', T.RECT), ('flags', T.DWORD), ('dev', ctypes.c_wchar * 32)]
def monitors():
    """The main one first, as the program counts them."""
    l = []
    @ctypes.WINFUNCTYPE(ctypes.c_int, P, P, P, ctypes.c_ssize_t)
    def each(h, *_):
        i = Info(); i.cb = ctypes.sizeof(i); W.GetMonitorInfoW(P(h), ctypes.byref(i)); x, y = T.UINT(), T.UINT(); ctypes.windll.shcore.GetDpiForMonitor(P(h), 0, ctypes.byref(x), ctypes.byref(y)); r = i.mon
        l.append(dict(x=r.left, y=r.top, w=r.right - r.left, h=r.bottom - r.top, main=bool(i.flags & 1), scale=x.value * 100 // 96, dev=i.dev)); return 1
    W.EnumDisplayMonitors(None, None, each, 0); return sorted(l, key=lambda m: (not m['main'], m['x'], m['y']))
class Head(ctypes.Structure): _fields_ = [('type', ctypes.c_int), ('size', T.DWORD), ('low', T.DWORD), ('high', ctypes.c_long), ('id', T.DWORD)]
def about(kind, extra, src):
    class A(ctypes.Structure): _fields_ = [('h', Head), *extra]
    return A(Head(kind, ctypes.sizeof(A), *src))
def scale(i, percent):
    """Gives monitor i another scale, as somebody does it in the settings of Windows. That is what the settings themselves call: Windows has no other way to do it at once."""
    dev = monitors()[i]['dev']; np, nm = T.UINT(), T.UINT(); W.GetDisplayConfigBufferSizes(2, ctypes.byref(np), ctypes.byref(nm)); p, m = (T.DWORD * (18 * np.value))(), (T.DWORD * (16 * nm.value))(); assert W.QueryDisplayConfig(2, ctypes.byref(np), p, ctypes.byref(nm), m, None) == 0
    for k in range(np.value):
        src = (p[18 * k], ctypes.c_long(p[18 * k + 1]).value, p[18 * k + 2]); n = about(1, [('name', ctypes.c_wchar * 32)], src)
        if W.DisplayConfigGetDeviceInfo(ctypes.byref(n)) or n.name != dev: continue
        g = about(-3, [('least', ctypes.c_int), ('now', ctypes.c_int), ('most', ctypes.c_int)], src); assert W.DisplayConfigGetDeviceInfo(ctypes.byref(g)) == 0
        s = about(-4, [('to', ctypes.c_int)], src); s.to = STEPS.index(percent) + g.least; assert g.least <= s.to <= g.most, (percent, g.least, g.now, g.most); assert W.DisplayConfigSetDeviceInfo(ctypes.byref(s)) == 0; e = time.time() + 5
        while monitors()[i]['scale'] != percent and time.time() < e: time.sleep(.05)
        time.sleep(.5); return monitors()[i]['scale']
class Second:
    """As long as this runs there is one more monitor."""
    def __init__(s): s.p = None
    def plug(s): s.p = subprocess.Popen([SECOND], stdin=subprocess.PIPE, creationflags=0x08000000); return s.wait(2)
    def pull(s): s.p.kill(); s.p.wait(); return s.wait(1)
    def wait(s, n):
        e = time.time() + 25
        while len(monitors()) != n and time.time() < e: time.sleep(.1)
        time.sleep(1.5); return len(monitors()) == n
