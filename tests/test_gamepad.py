"""The phone as a gamepad: four fingers at once, what arrives on the PC, and that nothing stays pressed.  test_gamepad.py [hands] [quiet] [keys] [turned] [pads] [looks]"""
import json, os, sys, time
from common import *
WIDE, SIDE = dict(width=844, height=390), dict(top=0, bottom=21, left=47, right=47)
def phone(pw, s): return Phone(pw, s, size=WIDE, safe=SIDE, url=s.base + '/#t=' + s.get('/test/code?home=1')['u'].split('#t=')[1])      # each is a device of its own
def pad(p): p.ev('pads.open()'); p.wait(350)
def at(p, part, dx=0, dy=0):
    """Where a part of the pad is on the glass, wherever that lies."""
    return tuple(p.ev("""([k,dx,dy])=>{const g=gamepad.at,q=g[k],[x,y]=q.middle||q,i=$('gpi'),a=x+dx+i.offsetLeft,b=y+dy+i.offsetTop;return innerWidth<innerHeight?[innerWidth-b,a]:[a,b]}""", [part, dx, dy]))
class Hand:
    """Fingers that come and go one by one."""
    def __init__(s, p): s.p = p; s.l = {}
    def points(s): return [(*xy, k) for k, xy in s.l.items()]
    def down(s, k, xy): s.l[k] = xy; s.p.touch('touchStart', s.points()); s.p.wait(60)
    def move(s, k, xy): s.l[k] = xy; s.p.touch('touchMove', s.points()); s.p.wait(60)
    def up(s, k): xy = s.l.pop(k); s.p.touch('touchEnd', [(*xy, k)] if s.l else []); s.p.wait(60)
    def none(s): s.l = {}; s.p.touch('touchEnd', []); s.p.wait(80)
SCAN = dict(Space=0x39, C=0x2e, W=0x11, A=0x1e, S=0x1f, D=0x20, R=0x13, F=0x21, Shift=0x2a, J=0x24, up=0xe048, right=0xe04d, Q=0x10)
def held(s):
    """Everything that is down on the PC: keys by their place, buttons of the mouse."""
    v = s.get(); return sorted([k for k, n in SCAN.items() if n in v['places']] + [f'mouse {b}' for b in v['held']])

def hands(pw, s, c):
    p = phone(pw, s).on(); p.ev("go('play')"); pad(p); h = Hand(p); s.clear(); c('it says how one plays', 'Keyboard and mouse' in p.ev("document.querySelector('.g-bar p').textContent"))
    h.down(1, at(p, 'A')); h.down(2, at(p, 'L')); h.move(2, at(p, 'L', 40, -40)); h.down(3, at(p, 'RT')); h.down(4, at(p, 'R')); h.move(4, at(p, 'R', 60, 0)); p.wait(120)
    c('four fingers: two sticks and two buttons at once', held(s) == ['D', 'Space', 'W', 'mouse l'], held(s)); n = [x for x in s.log('nudge')]; time.sleep(.3); m = s.log('nudge'); c('the mouse goes on as long as the stick is held, without a word from the phone', len(m) - len(n) > 12 and all(x[0] > 0 and abs(x[1]) < 1e-9 for x in m), (len(n), len(m)))
    h.up(1); c('one finger up: only that button', held(s) == ['D', 'W', 'mouse l'], held(s)); h.none(); c('all of them up: nothing', held(s) == [], held(s)); k = len(s.log('nudge')); time.sleep(.2); c('  … and the mouse stands still', len(s.log('nudge')) == k)
    h.down(1, at(p, 'A')); h.move(1, at(p, 'B')); c('from A to B without lifting', held(s) == ['C'], held(s)); h.move(1, at(p, 'Y')); c('  … and on to Y', held(s) == ['F'], held(s)); h.none(); h.down(1, at(p, 'LT')); h.move(1, at(p, 'LB')); c('from LT to LB', held(s) == ['Q'], held(s)); h.none()
    h.down(1, at(p, 'A', 0, 40)); c('a little beside the button: still that one', held(s) == ['Space'], held(s)); h.none(); h.down(1, at(p, 'A', 0, 75)); c('far away from all: none', held(s) == [], held(s)); h.none()
    h.down(1, at(p, 'D', 30, -30)); c('between two of the four: both', held(s) == ['right', 'up'], held(s)); h.move(1, at(p, 'D', 0, -40)); c('  … and one of them', until(lambda: held(s) == ['up'], 1), held(s)); h.none()
    h.down(1, at(p, 'L')); h.move(1, at(p, 'L', 0, 300)); c('a stick goes on outside of its place', held(s) == ['S'], held(s)); h.none(); s.clear(); p.tap(at(p, 'L')); p.wait(60); a = held(s); p.wait(250); c('one tap on a stick: down for a moment', a == ['Shift'] and held(s) == [], (a, held(s))); p.tap(at(p, 'L')); h.down(1, at(p, 'L')); h.move(1, at(p, 'L', 0, -40)); c('tapped and pulled at once: it stays down', held(s) == ['Shift', 'W'], held(s)); h.none()
    # the wheel of a mouse
    p.ev("ask({t:'pad',do:'keys',keys:{X:'@up'}})"); p.wait(200); s.clear(); h.down(1, at(p, 'X')); time.sleep(.5); h.none(); n = len(s.log('wheel')); c('a wheel turns while it is held', 3 <= n <= 7, n); p.ev("ask({t:'pad',do:'reset'})"); p.wait(200)
    # how much is said
    p.ev("window.L=[];const o=send;0"); s.clear(); t = p.ev("(async()=>{let n=0;const w=way.send;way.send=m=>{if(m[0]==='G')n++;w(m)};await new Promise(r=>setTimeout(r,1000));way.send=w;return n})()"); c('nothing changes: a few words a second', 5 <= t <= 9, t)
    # the way out
    p.tap('.g-exit'); p.wait(200); c('a short tap on the cross only says how to leave', p.ev('pads.open_') and 'Hold to exit' in p.ev("document.querySelector('.g-bar p').textContent")); x, y = p.mid('.g-exit'); p.touch('touchStart', [(x, y)]); p.wait(850); p.touch('touchEnd', []); p.wait(200); c('held: back where one was', not p.ev('pads.open_') and p.ev("S.view") == 'play' and p.g.is_visible('#app'), p.ev('S.view'))
    pad(p); p.ev('backOut()'); p.wait(80); a = p.ev('pads.open_'); p.ev('backOut()'); p.wait(80); c("Android's way back: first a word, then out", a and not p.ev('pads.open_')); return p

def quiet(pw, s, c):
    """Whatever happens to the phone, nothing stays pressed."""
    p = phone(pw, s).on(); pad(p); h = Hand(p); h.down(1, at(p, 'A')); h.down(2, at(p, 'R')); h.move(2, at(p, 'R', 60, 0)); c('something is held', held(s) == ['Space'], held(s))
    p.ev("way.send=(w=>m=>{if(!window.mute)w(m)})(way.send);window.mute=1;0"); t = time.time(); until(lambda: held(s) == [], 3); t = time.time() - t; c('the phone falls silent: half a second', .3 < t < .75, round(t, 2)); k = len(s.log('nudge')); time.sleep(.2); c('  … the mouse as well', len(s.log('nudge')) == k); p.ev("window.mute=0"); p.wait(400); c('  … it speaks again: what is held counts', held(s) == ['Space'], held(s))
    p.ev("Object.defineProperty(document,'hidden',{value:true,configurable:true});document.dispatchEvent(new Event('visibilitychange'))"); p.wait(120); c('the phone is locked: let go at once', held(s) == [], held(s)); p.ev("Object.defineProperty(document,'hidden',{value:false,configurable:true});document.dispatchEvent(new Event('visibilitychange'))"); h.none()
    h.down(1, at(p, 'B')); a = held(s); p.close(); until(lambda: held(s) == [], 2); time.sleep(2); c('the page is closed: let go', a == ['C'] and held(s) == [], (a, held(s)))
    p = phone(pw, s).on(); pad(p); h = Hand(p); h.down(1, at(p, 'A')); p.ev('pads.close()'); p.wait(150); c('the gamepad is closed: let go', held(s) == [], held(s)); h.none()
    # the line breaks and comes back
    pad(p); h.down(1, at(p, 'A')); says = p.ev("lost();pads.draw();document.querySelector('.g-bar p').textContent"); p.wait(120); c('the line breaks: let go, and it says so', held(s) == [] and 'lost' in says, (held(s), says)); h.none(); p.until('live', 9000); p.wait(400); h.down(1, at(p, 'A')); c('  … back: it goes on', held(s) == ['Space'], held(s)); h.none()
    s.set(wins=[[13, 'Game', 'Game', 'admin']]); h.down(1, at(p, 'A')); p.wait(200); c('a game that runs as administrator: it says why nothing happens', 'administrator' in p.ev("document.querySelector('.g-bar p').textContent"), p.ev("document.querySelector('.g-bar p').textContent")); h.none(); s.set(wins=[]); return p

def keys(pw, s, c):
    """Other keys, chosen on the pad itself, and kept by the PC for all phones."""
    p = phone(pw, s).on(); q = phone(pw, s); q.on(); pad(p); say = lambda g: p.ev("g=>document.querySelector(`#gpad [data-g=${g}] small`).textContent", g); c('every button says what it presses', [say(x) for x in ('A', 'B', 'LT', 'RT', 'View')] == ['Space', 'C', 'Right click', 'Left click', 'Tab'], [say(x) for x in ('A', 'B', 'LT', 'RT', 'View')])
    p.tap('[data-do=asks]'); p.wait(250); p.tap('.g-box [data-do=edits]'); p.wait(250); s.clear(); p.tap(at(p, 'A')); p.wait(300); c('a tap on a button asks for its key, and presses nothing', p.ev("document.querySelector('.g-box b').textContent") == 'A button' and held(s) == [] and not s.log('button'), s.log()); p.ev("document.querySelector('[data-key=KeyJ]').click()"); p.wait(250); c('the new one stands on it', say('A') == 'J', say('A')); p.tap(at(p, 'D', 0, -35)); p.wait(300); p.ev("document.querySelector('[data-key=\"\"]').click()"); p.wait(200); p.tap('.g-done'); p.wait(250)
    h = Hand(p); h.down(1, at(p, 'A')); c('and it is pressed', held(s) == ['J'], held(s)); h.none(); h.down(1, at(p, 'D', 0, -40)); c('a button without a key presses none', held(s) == [], held(s)); h.none(); k = json.load(open(s.home + '/gamepad.json')); c('kept by the PC, in a file of its own', k['keys']['A'] == 'KeyJ' and k['keys']['up'] == '' and k['keys']['B'] == 'KeyC', k)
    pad(q); c('another phone has the same', q.ev("document.querySelector('#gpad [data-g=A] small').textContent") == 'J'); p.ev("ask({t:'pad',do:'keys',keys:{A:'nonsense',Z:'KeyA',B:'../x'}})"); p.wait(200); c('what is no key is not taken', json.load(open(s.home + '/gamepad.json')) == k); h.down(1, at(p, 'A')); p.ev("ask({t:'pad',do:'reset'})"); p.wait(250); c('changed while it is held: nothing is left hanging', 'J' not in held(s), held(s)); h.none(); c('as at first', say('A') == 'Space' and q.ev("document.querySelector('#gpad [data-g=A] small').textContent") == 'Space')
    # one keyboard, one player
    g = Hand(q); h.down(1, at(p, 'A')); g.down(1, at(q, 'B')); c('one keyboard: whoever came first plays', held(s) == ['Space'] and 'Another device' in q.ev("document.querySelector('.g-bar p').textContent"), (held(s), q.ev("document.querySelector('.g-bar p').textContent"))); h.none(); g.none(); p.ev('pads.close()'); q.wait(400); g.down(1, at(q, 'B')); q.wait(100); c('  … and then the other one', held(s) == ['C'] and 'Keyboard' in q.ev("document.querySelector('.g-bar p').textContent"), held(s)); g.none(); q.close(); return p

def turned(pw, s, c):
    """A phone that keeps the page upright: the pad is drawn turned by a quarter, and so is all that opens on it."""
    p = Phone(pw, s, size=dict(width=390, height=844), safe=dict(top=47, bottom=34, left=0, right=0)).on(); pad(p); r = p.ev("[...document.querySelectorAll('#gpad button,#gpad .g-stick,#gpad .g-round')].map(e=>{const r=e.getBoundingClientRect();return [r.left,r.top,r.right,r.bottom]})"); c('everything is on the glass, away from the camera and the line at the end', all(a >= 0 and b >= 47 and x <= 390 and y <= 844 - 34 for a, b, x, y in r), [x for x in r if not (x[0] >= 0 and x[1] >= 47 and x[2] <= 390 and x[3] <= 810)])
    h = Hand(p); h.down(1, at(p, 'A')); h.down(2, at(p, 'L')); x, y = at(p, 'L'); h.move(2, (x + 40, y)); c('up is up for whoever holds it on its side', held(s) == ['Space', 'W'], held(s)); h.move(2, (x, y + 40)); c('  … and right is right', held(s) == ['D', 'Space'], held(s)); h.none()
    p.tap('[data-do=asks]'); p.wait(300); r = p.ev("$('gps').getBoundingClientRect().toJSON()"); X = r['x'] + r['width'] / 2; p.touch('touchStart', [(X, r['y'] + r['height'] * .5)]); p.touch('touchMove', [(X, r['y'] + r['height'] * .9)]); p.touch('touchEnd', []); p.wait(250); v = json.load(open(s.home + '/gamepad.json'))['speed']; c('the slider follows the finger', 86 <= v <= 94, v)
    p.tap('.g-box [data-do=edits]'); p.wait(250); p.tap(at(p, 'X')); p.wait(300); c('the list of keys', p.ev("document.querySelector('.g-box b').textContent") == 'X button'); a = p.ev("document.querySelector('.g-box').scrollTop"); b = p.ev("(()=>{const r=document.querySelector('.g-box').getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]})()"); p.touch('touchStart', [tuple(b)]); [(p.touch('touchMove', [(b[0] + i * 12, b[1])]), p.wait(16)) for i in range(1, 9)]; p.touch('touchEnd', []); p.wait(300); c('  … can be pushed up like any other', p.ev("document.querySelector('.g-box').scrollTop") > a + 20, p.ev("document.querySelector('.g-box').scrollTop")); p.ev('pads.backs();pads.backs()')
    # the page does turn
    p.g.set_viewport_size(dict(width=844, height=390)); p.wait(300); h.down(1, at(p, 'B')); c('turned after all: it is drawn anew', held(s) == ['C'] and not p.ev("$('gpad').classList.contains('g-turned')"), held(s)); h.none(); p.ev("ask({t:'pad',do:'speed',v:50})"); p.wait(100); return p

def pads(pw, s, c):
    """As a pad that games take for a real one: a player for each phone, up to four."""
    s.set(xbox=False); p = phone(pw, s).on(); pad(p); p.tap('[data-do=asks]'); p.wait(300); c('a PC that cannot do it: it says so', p.ev("document.querySelector('[data-kind=x]').disabled") and 'Not available' in p.ev("document.querySelector('.g-box').textContent")); s.set(xbox=True); p.ev("document.querySelector('[data-do=asks]').click()"); p.wait(200); p.ev("document.querySelector('[data-do=asks]').click()"); p.wait(300); s.clear(); p.tap('[data-kind=x]'); p.wait(300); p.ev("document.querySelector('[data-do=asks]').click()"); p.wait(200)
    c('the names of the keys are gone, and it says which player one is', p.ev("document.querySelectorAll('#gp .g-big small').length") == 0 and 'Player 1' in p.ev("document.querySelector('.g-bar p').textContent"), p.ev("document.querySelector('.g-bar p').textContent")); h = Hand(p); h.down(1, at(p, 'A')); h.down(2, at(p, 'L')); h.move(2, at(p, 'L', 22, 0)); v = s.log('pad')[-1]; c('the stick goes by degrees, and no key is pressed', v[1] == 1 and .3 < v[2] < .7 and v[3] == 0 and held(s) == [], (v, held(s)))
    p.ev("way.send=(w=>m=>{if(!window.mute)w(m)})(way.send);window.mute=1;0"); time.sleep(.8); v = s.log('pad')[-1]; c('silence: the pad is let go of, and stays', v[1:] == [0, 0, 0, 0, 0] and not s.log('padgone'), v); p.ev('window.mute=0'); h.none()
    l = [phone(pw, s) for _ in range(4)]; said = lambda q: q.ev("document.querySelector('.g-bar p').textContent")
    for q in l: q.on(); q.ev("store.set('pad','x')"); q.g.reload(); q.until("typeof live==='boolean'&&live"); q.wait(400); q.ev('closeSheet()'); pad(q); q.wait(300)
    c('each phone is a player of its own, up to four', all(f'Player {i + 2},' in said(q) for i, q in enumerate(l[:3])) and 'Four players' in said(l[3]), [said(q) for q in l]); l[0].ev('pads.close()'); until(lambda: s.log('padgone'), 2); c('one leaves: its pad is gone', len(s.log('padgone')) == 1); l[3].wait(400); c('  … and the next one has its place', 'Player 2' in said(l[3]), said(l[3])); [q.close() for q in l]; p.ev('pads.close();store.set("pad","k")'); return p

def looks(pw, s, c):
    """Every theme, every language, every size: nothing sticks out, nothing lies on something else."""
    J = """()=>{const bad=[],g=$('gpi').getBoundingClientRect(),W=innerWidth,H=innerHeight,turn=W<H,R=e=>{const r=e.getBoundingClientRect();return [r.left,r.top,r.right,r.bottom]},l=[...document.querySelectorAll('#gpad .g-top,#gpad .g-big,#gpad .g-small,#gpad .g-stick,#gpad .g-round,#gpad .g-bar')];
      for(const e of document.querySelectorAll('#gpad small,#gpad .g-bar p,#gpad .g-key span,#gpad .g-box p,#gpad .g-box header b,#gpad .g-keys button')){if(!e.textContent)continue;if(e.closest('.g-box')&&e.scrollWidth>e.clientWidth+1&&getComputedStyle(e).display!=='inline')bad.push('cut '+e.textContent.slice(0,20));const n=document.createRange();n.selectNodeContents(e);const r=n.getBoundingClientRect(),q=e.closest('.g-big,.g-small');if(q){const o=q.getBoundingClientRect();if(Math.max(o.left-r.left,o.top-r.top,r.right-o.right,r.bottom-o.bottom)>3)bad.push('beside its button '+e.textContent)}const b=e.closest('.g-box');if(!b&&(r.left<0||r.top<0||r.right>W||r.bottom>H))bad.push('off the glass '+e.textContent)}
      for(const e of l){const r=R(e);if(r[0]<-1||r[1]<-1||r[2]>W+1||r[3]>H+1)bad.push('off the glass '+e.className)}
      for(let i=0;i<l.length;i++)for(let j=i+1;j<l.length;j++){const a=R(l[i]),b=R(l[j]),x=Math.min(a[2],b[2])-Math.max(a[0],b[0]),y=Math.min(a[3],b[3])-Math.max(a[1],b[1]);if(x>14&&y>4&&!/g-(big|stick|round)/.test(l[i].className.baseVal||l[i].className))bad.push(l[i].className+' on '+(l[j].className.baseVal||l[j].className))}return bad}"""
    langs = LAID; bad = {}
    for skin in ('milk', 'oven', 'pixel', 'plain'):
        s.wear(skin)
        for size in ((568, 320), (390, 844), (932, 430), (1180, 820)):
            p = Phone(pw, s, size=dict(width=size[0], height=size[1]), scale=1).on(); pad(p); p.ev(longest('phone'))
            for l in langs:
                p.ev("async l=>{await bringWords(l);LANG=l;document.documentElement.lang=l;pads.draw()}", 'en' if l == 'long' else l); p.wait(40); r = [('', p.ev(J))]
                p.ev("document.querySelector('[data-do=asks]').click()"); p.wait(40); r.append(('settings', p.ev(J))); p.ev("document.querySelector('.g-box [data-do=edits]').click()"); p.wait(40); r.append(('keys', p.ev(J))); p.ev("document.querySelector('#gpad button[data-g=LT]').dispatchEvent(new MouseEvent('click',{bubbles:true}))"); p.wait(40); r.append(('list', p.ev(J))); p.ev('pads.backs();pads.backs()'); [bad.setdefault((x, w), []).append(f'{skin} {size[0]} {l}') for w, b in r for x in b]
            p.close()
    for k, v in sorted(bad.items(), key=lambda x: -len(x[1]))[:25]: print('     ', len(v), k, v[:4])
    c(f'four themes, four sizes, {len(langs)} languages', not bad, len(bad)); s.wear('milk')

def main():
    P = dict(hands=hands, quiet=quiet, keys=keys, turned=turned, pads=pads, looks=looks); c = Check(); only = [a for a in sys.argv[1:] if a in P] or P
    with sync_playwright() as pw:
        for n in only:
            print('--', n, flush=True)
            with Server(2741) as s:
                p = P[n](pw, s, c)
                if p: bad = [e for e in p.errors if 'net::' not in e and 'WebSocket' not in e]; c('no errors in the page', not bad, bad[:3]); p.close()
    c.end()
if __name__ == '__main__': main()
