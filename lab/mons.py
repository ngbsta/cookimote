"""What Windows says about monitors: with one more, with that one taken away again, and with none at all."""
import ctypes, glob, json, os, subprocess, sys, time
from ctypes import wintypes as T
sys.path.insert(0, 'tests/windows')
W, G, P = ctypes.windll.user32, ctypes.windll.gdi32, ctypes.c_void_p; W.SetProcessDpiAwarenessContext(P(-4)); D = r'C:\drv\video\IndirectDisplay\x64\Release'
def sh(*a): r = subprocess.run(a, capture_output=True, text=True, errors='replace'); print('>', ' '.join(a), '\n', (r.stdout + r.stderr).strip()[-900:], flush=True)
class Info(ctypes.Structure): _fields_ = [('cb', T.DWORD), ('mon', T.RECT), ('work', T.RECT), ('flags', T.DWORD), ('dev', ctypes.c_wchar * 32)]
def paths():
    np, nm = T.UINT(), T.UINT(); a = W.GetDisplayConfigBufferSizes(2, ctypes.byref(np), ctypes.byref(nm)); p, m = (ctypes.c_ubyte * (72 * max(1, np.value)))(), (ctypes.c_ubyte * (64 * max(1, nm.value)))(); n = np.value, nm.value
    b = W.QueryDisplayConfig(2, ctypes.byref(np), p, ctypes.byref(nm), m, None); return dict(sizes=a, first=n, query=b, paths=np.value, modes=nm.value)
def monitors():
    l = []
    @ctypes.WINFUNCTYPE(ctypes.c_int, P, P, P, ctypes.c_ssize_t)
    def each(h, *_):
        i = Info(); i.cb = ctypes.sizeof(i); W.GetMonitorInfoW(P(h), ctypes.byref(i)); x, y = T.UINT(), T.UINT(); ctypes.windll.shcore.GetDpiForMonitor(P(h), 0, ctypes.byref(x), ctypes.byref(y)); r = i.mon; l.append((i.dev, r.left, r.top, r.right - r.left, r.bottom - r.top, x.value, i.flags)); return 1
    W.EnumDisplayMonitors(None, None, each, 0); return l
def grab(n):
    try:
        from PIL import ImageGrab
        im = ImageGrab.grab(all_screens=True); im.save(f'pictures/{n}.png'); return im.size, len(im.convert('L').resize((64, 36)).getcolors(9999) or [])
    except Exception as e: return repr(e)
def desk():
    W.OpenInputDesktop.restype = P; h = W.OpenInputDesktop(0, False, 1); e = ctypes.GetLastError(); W.CloseDesktop(P(h)) if h else None; return bool(h)
def look(what): print(f'== {what}:', monitors(), paths(), 'count', W.GetSystemMetrics(80), 'screen', W.GetSystemMetrics(0), W.GetSystemMetrics(1), 'desktop opens', desk(), 'picture', grab(what.replace(' ', '-')), flush=True)
if __name__ == '__main__':
    os.makedirs('pictures', exist_ok=True); look('one'); sh('certutil', '-addstore', '-f', 'root', D + r'\IddSampleDriver.cer'); sh('certutil', '-addstore', '-f', 'TrustedPublisher', D + r'\IddSampleDriver.cer'); sh('pnputil', '/add-driver', D + r'\IddSampleDriver\IddSampleDriver.inf', '/install')
    app = subprocess.Popen([D + r'\IddSampleApp.exe'], stdin=subprocess.PIPE, creationflags=0x10); time.sleep(12); look('two'); sh('pnputil', '/enum-devices', '/class', 'Display')
    app.kill(); time.sleep(6); look('one again')
    app = subprocess.Popen([D + r'\IddSampleApp.exe'], stdin=subprocess.PIPE, creationflags=0x10); time.sleep(10); look('two again')
    old = subprocess.run(['powershell', '-NoProfile', '-Command', "(Get-PnpDevice -Class Display | Where-Object FriendlyName -like '*Hyper-V*').InstanceId"], capture_output=True, text=True).stdout.strip(); sh('pnputil', '/disable-device', old); time.sleep(8); look('only the new one')
    app.kill(); time.sleep(8); look('none')
    time.sleep(20); look('none after a while'); app = subprocess.Popen([D + r'\IddSampleApp.exe'], stdin=subprocess.PIPE, creationflags=0x10); time.sleep(10); look('the new one again'); sh('pnputil', '/enable-device', old); time.sleep(8); look('both')
    app.kill()
