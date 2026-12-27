"""The way to the home screen: Android's own question, the instructions on an iPhone, and what happens once the icon is there. Needs root, for the networks, and MINIFLARE (see tests/hub.mjs).
What a phone really does with it only a phone can say, see tests/phones."""
from test_remote import *
from common import until
c = Check()
IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) %s Mobile/15E148 Safari/604.1'
DROID = 'Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Mobile Safari/537.36'
# Chrome asks while the little page is still the only one there. What it is answered stands in ANSWER.
ASKS = """window.ANSWER='dismissed'; window.ASKED=0;
window.offered=()=>dispatchEvent(Object.assign(new Event('beforeinstallprompt',{cancelable:true}),{prompt(){ASKED++},get userChoice(){return Promise.resolve({outcome:ANSWER})}}));
addEventListener('load',()=>setTimeout(offered,0));"""
HOME = "matchMedia=(m=>q=>/display-mode: standalone/.test(q)?{matches:true,addEventListener(){}}:m.call(window,q))(matchMedia);"
def row_(p): return bool(p.ev('iconRow()'))
def open_(p): return p.ev("sheetId === 'add' && app.classList.contains('sheet')")
def steps(p): return p.ev("[...document.querySelectorAll('#sheetb .steps li')].map(e => e.textContent)")
def start(w, u, ua, script=''):
    p = w.phone('about:blank', standalone=False, ua=ua); p.c.add_init_script(script); p.g.goto(u); letin(w.pc, p); assert on(p), state(p); p.wait(500); return p

def android(w):
    s = w.pc; p = start(w, invitation(s), DROID, ASKS)
    c("Android has asked before the page of the PC was there: it knows", p.ev('host.asks()')); p.until("sheetId === 'add'"); p.wait(500)
    c('  … one button, and no instructions', p.g.inner_text('#sheetb #ok') == 'Add to Home Screen' and not steps(p), p.g.inner_text('#sheetb'))
    p.tap('#sheetb #ok'); p.wait(500); c('  … it opens the question of the phone', p.ev('ASKED') == 1); c('no is the answer: nothing changes', open_(p) and row_(p)); p.ev('closeSheet()'); p.wait(900); p.ev('closeSheet()'); p.wait(400)
    p.ev('iconSheet()'); p.wait(500); c('  … and as the phone asks once only, the instructions are there then', len(steps(p)) == 2, steps(p)); p.ev('closeSheet()'); p.wait(400)
    p.ev("ANSWER = 'accepted'; offered()"); p.ev('settings()'); p.wait(700); p.ev("$('addicon').scrollIntoView({block:'center'})"); p.wait(400); p.tap('#sheetb #addicon'); p.wait(600)
    c('from the settings the question comes at once', p.ev('ASKED') == 2); c('yes: from then on nothing offers it any more', not row_(p) and p.ev("store.get('icon')") == 1); p.ev("closeSheet(); store.set('add', 0); addHint(); 0"); p.wait(2200); c('  … not by itself either', not open_(p))
    h = p.c.new_page(); h.add_init_script(HOME); h.goto(w.door.url); ok = until(lambda: h.evaluate("!!document.querySelector('#app.on')"), 15); c('the icon is in without pairing', ok and not s.state['remote']['ask'], h.inner_text('body')[:200]); c('  … as the same device', len([d for d in s.state['devices'] if d['on']]) == 1, s.state['devices']); h.close()
    p.ev('offered()'); p.wait(200); c('Android asks once more, so somebody has removed it: it is offered again', row_(p)); c('no errors', not errors(p), errors(p)[:3]); p.close()

def iphone(w):
    s = w.pc; pads = [('Safari', IPHONE % 'Version/18.1', 'low mid', 2), ('Chrome', IPHONE % 'CriOS/140.0', 'above r0', 2), ('Edge', IPHONE % 'EdgiOS/140.0', '', 2)]
    for name, ua, at, n in pads:
        p = start(w, invitation(s), ua); p.ev('closeSheet()'); p.wait(900); p.ev('closeSheet()'); p.wait(400); p.ev("CSS.supports = () => false; addSheet(host.menu); 0"); p.wait(600); l = steps(p)
        c(f'{name}: {n} short steps', len(l) == n and all(len(x) < 60 for x in l), l); c('  … the arrow is where the button is', p.ev("$('here').className") == at and p.g.is_visible('#here') == bool(at), p.ev("$('here').className"))
        if at: r = p.ev("(()=>{const r=$('here').getBoundingClientRect(),b=$('ok').getBoundingClientRect();return [r.left,r.right,r.top,r.bottom,innerWidth,innerHeight,r.top>=b.bottom-2||r.bottom<b.top]})()"); c('  … inside of the page, on nothing else', r[0] >= 0 and r[1] <= r[4] and r[2] >= -6 and r[3] <= r[5] + 6 and r[6], r)
        if name == 'Safari':
            p.ev("CSS.supports = () => true; addSheet(host.menu); 0"); p.wait(500); c('Safari of iOS 26: three', len(steps(p)) == 3 and p.ev("$('here').className") == 'low r0', steps(p))
            p.ev('closeSheet()'); p.wait(500); c('  … closed, and the arrow is gone', not p.g.is_visible('#here')); p.until("location.hash.startsWith('#m=')", 16000); u = p.g.url; p.ev('addSheet(host.menu)'); p.wait(500)
            i = w.phone(u, standalone=True); c('  … the icon is in without pairing', on(i) and not s.state['remote']['ask'], state(i)); c('  … Safari hears of it: the instructions close, and nothing offers it any more', until(lambda: not open_(p) and not row_(p), 6), (open_(p), row_(p)))
            p.g.reload(); on(p); p.wait(500); c('  … also the next time', not row_(p)); i.close()
        c('no errors', not errors(p), errors(p)[:3]); p.close()

if __name__ == '__main__':
    with sync_playwright() as pw:
        w = Place(pw); android(w); iphone(w); w.end()
    c.end()
