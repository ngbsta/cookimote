"""Two PCs, each with its own window, in the networks of far.py. A stands in one house. B stands in another one (`far`), or is carried into the house of A (`home`)."""
import json, os, re, sys, time
from far import *
from common import Check, menu, row, until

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
        g = s.b.new_page(viewport=dict(width=900, height=700), device_scale_factor=1); g.errors = []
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
        """What stands below the QR code. If the other PC gets one that begins with the same two digits, which happens once in a hundred times, this one moves on to another."""
        while True:
            ok = s.s.until(lambda st: st['code'] and st['code']['d'], 8); assert ok, s.st.get('code'); d = s.st['code']['d']; time.sleep(1.2)
            if (s.st['code'] or {}).get('d') == d: return d
    def says(s):
        """What stands below the field: nothing, if it is only what always stands there."""
        return '' if not s.g.evaluate("adding.busy()") else s.g.inner_text('#addw').replace('\u2060', '')
    def types(s, d):
        if not s.g.is_visible('#kod'): s.g.click('#addb')
        s.g.fill('#kod', ''); s.g.locator('#kod').press_sequentially(d)
    def head(s): return s.g.inner_text('#addh' if s.g.is_visible('#add') else '#head').replace('\u00a0', ' ')
    def rows(s):
        """Name and what is said about it, for every device on the list."""
        return s.g.evaluate("[...document.querySelectorAll('#devs .dev')].map(e=>[e.querySelector('b')?e.querySelector('b').textContent:'',[...e.querySelectorAll('.dn span')].map(x=>x.textContent).join(' | ')])")
    def pcs(s): return [d for d in s.st['devices'] if d['pc']]
    def kept(s):
        """What of other PCs is written down."""
        try: return json.load(open(s.home + '/pcs.json')).get('l', [])
        except OSError: return []
    def tells(s, **o): s.s.win.send(json.dumps(o))
    def did(s):
        """What happened on this PC since somebody asked last, without the movements of the mouse."""
        l = s.s.log(); new = l[s.seen:]; s.seen = len(l); return [x for x in new if isinstance(x, dict) and not set(x) & {'far', 'sign', 'awake', 'at', 'notify'}]
    seen = 0; scripts = ()
    def connect(s, to, size=(1120, 674), dots=1, take=False, wait=True):
        """"Connect" in the list, or "Take over". What Windows does then the test does: it opens the window that the program wants, with the address it would have."""
        d = next(d for d in s.pcs() if d['name'] == to); n = len(s.s.log('far')); b = row(s.g, to); b.locator(f'[data-do={"take" if take else "connect"}]').click()
        if take: b.locator('[data-do=take].sure').click()
        assert until(lambda: len(s.s.log('far')) > n, 5), 'no window'
        l = [x for x in s.s.log() if isinstance(x, dict) and 'far' in x][-1]; assert l['far'] == d['id'] and l.get('take') == take, l; return s.opens(d['id'], size, dots, take, wait)
    def opens(s, id, size=(1120, 674), dots=1, take=False, wait=True):
        r = s.b.new_page(viewport=dict(width=size[0], height=size[1]), device_scale_factor=dots); r.errors = []; r.on('pageerror', lambda e: r.errors.append(str(e))); r.id = id; [r.add_init_script(x) for x in s.scripts]
        r.goto(f'http://127.0.0.1:{s.port}/far?t={s.s.info["pc"]}&far={id}' + ('&take=1' if take else ''))
        if wait: assert until(lambda: r.evaluate("live && mirror.drawn > 0"), 12), r.evaluate("[phase, why, live]"); time.sleep(.15)
        return r
    # Pages that nobody sees, which the program opens for files. Windows does that in reality, here it is `carries`, whenever a test has a moment.
    unseen = None; told = 0
    def carries(s):
        s.unseen = s.unseen or {}
        if s.s.p.poll() is not None: return True
        l = [x for x in s.s.log() if isinstance(x, dict) and 'unseen' in x]; new = l[s.told:]; s.told = len(l)
        for x in new:
            if x.get('do') == 'close':
                if g := s.unseen.pop(x['unseen'], None): s.two.old += g.errors; g.close()
            elif x['unseen'] not in s.unseen:
                g = s.b.new_page(); g.errors = []; g.on('pageerror', lambda e, g=g: g.errors.append(str(e))); [g.add_init_script(k) for k in s.scripts]; s.unseen[x['unseen']] = g; g.goto(f'http://127.0.0.1:{s.port}/unseen?t={s.s.info["pc"]}&unseen={x["unseen"]}')
        return True
def word(r):
    """What stands in the middle of a window with another PC's screen: title, text and button. None while there is only the picture."""
    return r.evaluate("$('word').hidden ? null : ['wordt','wordb','worda'].map(i => $(i).hidden ? '' : $(i).textContent.replace(/\u2060/g, ''))")
class Two:
    """`numbers`: the service gives each of them a number. Without that they show six digits, which is the shorter way to a pair for tests that are about something else."""
    def __init__(s, pw, home=True, numbers=False, hub={}, names=('OFFICE-PC', 'DEPOT-PC'), on=True, env=None, **net):
        s.old = []; s.pw = pw; s.net = Net(**net); os.environ['NUMBERS'] = '1' if numbers else '0'; s.hub = s.net.hub(**hub) if on else None; del os.environ['NUMBERS']; s.door = s.net.door()
        if home: s.net.go('home')
        time.sleep(.5)
        s.A = Pc(s, names[0], 'ck-pc', '192.168.1.10', 2770, on=on, env=env or {}); s.B = Pc(s, names[1], 'ck-phone', '192.168.1.20' if home else '10.0.0.10', 2772, on=on, env=env or {})
    def pair(s, A=None, B=None, both=True):
        """B types what A shows, and may come to A then. `both`: and the other way round. In one house that is all of it, otherwise somebody at the PC with the digits has to say yes. In the end somebody has read
        what both windows say."""
        A, B = A or s.A, B or s.B; way = lambda: any(d['to'] for d in B.pcs() if d['name'] == A.name) and any(d['by'] for d in A.pcs() if d['name'] == B.name); B.types(A.digits())
        ok = until(lambda: way() or A.st['remote']['ask'], 15); assert ok, (B.says(), A.st['remote'])
        if not way(): A.g.click('#yes')
        ok = until(lambda: way() and A.head() == B.head() == 'Device added', 10); assert ok, (B.says(), A.st['remote'], A.pcs(), B.pcs(), A.head(), B.head())
        A.g.click('#yes'); B.g.click('#yes')
        if both: time.sleep(.3); s.pair(B, A, False)
    def third(s, name='STUDIO-PC'):
        """One more, in the house of A."""
        s.C = Pc(s, name, 'ck-pc', '192.168.1.10', 2774); return s.C
    C = None; old = ()
    def until(s, f, sec=10):
        """The same as `until`, but the pages that nobody sees come and go meanwhile."""
        return until(lambda: all(p.carries() for p in s.pcs()) and f(), sec)
    def pcs(s): return [p for p in (s.A, s.B, s.C) if p]
    def errors(s): return [e for p in s.pcs() for e in p.g.errors] + s.old + [e for p in s.pcs() for g in (p.unseen or {}).values() for e in g.errors]
    def end(s):
        for p in s.pcs(): p.b.close(); p.s.stop()
        if s.hub: s.hub.stop()
        s.door.stop(); s.net.close()
