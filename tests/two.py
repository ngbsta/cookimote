"""Two PCs, each with its own window, in the networks of far.py. A stands in one house. B stands in another one (`far`), or is carried into the house of A (`home`)."""
import json, os, re, sys, time
from far import *
from common import Check, until

HOLD = "(W=>{window.WebSocket=function(...a){return window.ws=new W(...a)}})(WebSocket)"      # the page keeps its socket to itself
class Pc:
    """One PC and its window. `s` is the program (see common.Server), `g` the page in the window."""
    def __init__(s, two, name, at, ip, port, home=None, on=True, **k):
        s.two, s.name, s.at, s.ip, s.port, s.k = two, name, at, ip, port, k
        s.b = two.net.browser(two.pw, at=at); s.start(home, on)
    def start(s, home=None, on=True):
        s.s = s.two.net.pc(s.port, at=s.at, ip=s.ip, home=home, on=on, **s.k); s.s.set(name=s.name); s.home = s.s.home; s.g = s.window()
    def window(s, page=None, **q):
        """Opens a window of the program, or another one."""
        g = s.b.new_page(viewport=dict(width=720, height=585), device_scale_factor=1); g.errors = []
        g.on('pageerror', lambda e: g.errors.append(str(e))); g.add_init_script(HOLD)
        g.goto(f'http://127.0.0.1:{s.port}/pc?t={s.s.info["pc"]}'); g.wait_for_timeout(400); return g
    def off(s, keep=True):
        """The PC is switched off. What it has written down stays."""
        s.g.close(); s.s.p.kill(); s.s.p.wait()
    def on_again(s, on=True): s.start(s.home, on)
    def move(s, ip, net):
        """It is carried into another network."""
        s.ip = ip; s.s.set(ip=ip, nets=[[ip, net]])
    @property
    def st(s): return s.s.state
    def digits(s):
        """What stands below the QR code."""
        ok = s.s.until(lambda st: st['code'] and st['code']['d'], 8); assert ok, s.st.get('code'); time.sleep(.6); return s.st['code']['d']
    def says(s): return s.g.inner_text('#addw').replace('\u2060', '')
    def types(s, d):
        if not s.g.is_visible('#kod'): s.g.click('#addb')
        s.g.fill('#kod', ''); s.g.locator('#kod').press_sequentially(d)
    def head(s): return s.g.inner_text('#head').replace('\u00a0', ' ')
    def rows(s):
        """Name and what is said about it, for every device on the list."""
        return s.g.evaluate("[...document.querySelectorAll('#devs .dev')].map(e=>[e.querySelector('b')?e.querySelector('b').textContent:'',[...e.querySelectorAll('.dn span')].map(x=>x.textContent).join(' | ')])")
    def pcs(s): return [d for d in s.st['devices'] if d['pc']]
    def kept(s):
        """What of other PCs is written down."""
        try: return json.load(open(s.home + '/pcs.json')).get('l', [])
        except OSError: return []
    def tells(s, **o): s.s.win.send(json.dumps(o))
class Two:
    def __init__(s, pw, home=True, hub={}, names=('OFFICE-PC', 'DEPOT-PC'), on=True, **net):
        s.pw = pw; s.net = Net(**net); s.hub = s.net.hub(**hub) if on else None; s.door = s.net.door()
        if home: s.net.go('home')
        time.sleep(.5)
        s.A = Pc(s, names[0], 'ck-pc', '192.168.1.10', 2770, on=on); s.B = Pc(s, names[1], 'ck-phone', '192.168.1.20' if home else '10.0.0.10', 2772, on=on)
    def pair(s):
        """B types what A shows. In one house that is all of it, otherwise both have to say yes. In the end somebody has read what both windows say."""
        s.B.types(s.A.digits())
        ok = until(lambda: s.B.pcs() and s.A.pcs() or s.B.g.evaluate("!!adding.question()") and s.A.st['remote']['ask'], 15); assert ok, (s.B.says(), s.A.st['remote'])
        if not s.B.pcs(): s.B.g.click('#yes'); s.A.g.click('#yes')
        ok = until(lambda: s.B.pcs() and s.A.pcs() and s.A.head() == s.B.head() == 'Device added', 10); assert ok, (s.B.says(), s.A.st['remote'], s.A.pcs(), s.B.pcs(), s.A.head(), s.B.head())
        s.A.g.click('#yes'); s.B.g.click('#yes')
    def errors(s): return s.A.g.errors + s.B.g.errors
    def end(s):
        for p in (s.A, s.B): p.b.close(); p.s.stop()
        if s.hub: s.hub.stop()
        s.door.stop(); s.net.close()
