"""The number of a PC and its password: who gets in with them, who does not, and what a stranger learns. Needs root, for the networks, and MINIFLARE (see tests/hub.mjs).
    python3 test_number.py [part ...]"""
import queue
import threading
from two import *
from test_remote import Place, on, state, errors as page_errors
from common import sync_playwright
c = Check()
WORD = 'mavi kedi pencerede'
def number(s): ok = s.until(lambda st: st.get('number'), 8); assert ok, s.state.get('remote'); return s.state['number']
def password(s, **o):
    """Asks the program for the password, or gives it another one. What it answers."""
    s.last = {}; s.win.send(json.dumps(dict(t='password', **o))); until(lambda: s.last.get('t') == 'password' and ('v' in s.last or 'new' in s.last), 4); return s.last
def types(p, n, w=''):
    """Fills in the form on the phone and presses its button."""
    p.g.fill('#code', n); p.g.fill('#codep', w); p.g.click('#codeg')
def start(w): p = w.phone(w.door.url, standalone=True); p.g.wait_for_selector('#app.pair #codep', timeout=9000); return p
def tries(p, n, w):
    """What the form says to number and password: the words, and the seconds in them."""
    p.g.reload(); p.g.wait_for_selector('#app.pair #codep', timeout=9000); types(p, n, w); says = lambda: p.g.inner_text('#codee') if p.g.is_visible('#codee') else ''
    until(lambda: on(p, 50) if p.g.query_selector('#app.on') else says() and not says().startswith('Trying'), 14); t = says(); s = re.search(r'\d+', t); return dict(says=re.sub(r'\d+', 'N', t), s=int(s[0]) if s else 0, on=bool(p.g.query_selector('#app.on')))
BAD, WAIT = 'The number or password is incorrect, or the computer is offline. Try again in N seconds.', 'Too many wrong attempts. Try again in N s.'
def tries_(w, *a): p = start(w); r = tries(p, *a); p.close(); return r
def came(s): return [e['a'] for e in s.state['log'] if e['id'] == 'by-password']

def phone(pw):
    """A phone that is not at home, with nothing but number and password."""
    w = Place(pw); s = w.pc; n = number(s); w.net.listen(); old, _ = w.let(standalone=True); kept = json.load(open(s.home + '/access.json')); first = password(s, do='show')['v']
    c('the PC has a number of nine digits', re.fullmatch(r'[1-9]\d{8}', n), n); c('  … and a password at first that nobody guesses', re.fullmatch(r'(\w{4}-){2}\w{4}', first), first)
    c('on the disk the password is covered', first not in json.dumps(kept) and kept['number'] == n, kept); c('the state of the window does not have it, only who asks for it hears it', first not in json.dumps(s.state))
    c('one that is too short or easily guessed is refused', (password(s, v='kisa')['no'], password(s, v='password2027')['no'], password(s, v='1234567890123')['no'], password(s, do='show')['v']) == ('short', 'weak', 'weak', first))
    r = password(s, v=WORD); c('another one is taken', r['no'] is None and r['v'] == WORD, r); old.wait(1500); c('  … and whoever is paired stays connected', old.ev('live') and len(s.state['phones']) == 1)
    p = start(w); old.ev("window.CAME=[]; const cw = on.came; on.came = v => { CAME.push(v.l[0].name); if (cw) cw(v); }; 0")
    t = time.time(); types(p, n, WORD.replace(' ', '-')); ok = on(p); c('with number and password it is in, from another house', ok, state(p)); print('      after', round(time.time() - t, 2), 's')
    c('  … and nobody was asked', not s.state['remote']['ask'] and len(s.state['devices']) == 3, s.state['devices'])
    c('  … the PC says who came', came(s) == [['iPhone 3']] and any(isinstance(x, dict) and x.get('notify') == 'by-password' for x in s.log()), (came(s), s.log()[-4:])); c('  … the paired phone hears of it, the new one does not', old.ev('CAME') == ['iPhone 3'], old.ev('CAME'))
    p.g.reload(); c('it comes again without anything', on(p), state(p)); c('  … and is no news then', len(came(s)) == 1)
    # what others see
    time.sleep(.5); low = b'\n'.join(w.net.letters()); c('the service never hears the password, nor who that is', len(low) > 1500 and not any(x.encode() in low for x in (WORD, WORD.replace(' ', ''), 'iPhone', first)))
    # one that is away hears of it later
    old.g.goto('about:blank'); old.close(); s.until(lambda st: len(st['phones']) == 1, 20); q = start(w); types(q, n, WORD); on(q); time.sleep(1); left = json.load(open(s.home + '/access.json'))['news']
    c('who was away has it waiting', len(left) == 2 and len(left[1]['to']) == len(left[0]['to']) + 1, (left, s.state['phones'], [(d['id'], d['name']) for d in s.state['devices']])); c('no errors in the pages', not page_errors(p) and not page_errors(q), (page_errors(p), page_errors(q)))
    w.end()

def wrong(pw):
    """The wrong password, over and over, and all that a stranger could read out of the answers."""
    w = Place(pw); s = w.pc; n = number(s); password(s, v=WORD); own, _ = w.let(standalone=True); p = start(w); none = '999999998'
    a, b = tries(p, n, 'falsches Passwort'), tries(p, none, 'falsches Passwort'); c('wrong password and no such number: the same answer', a['says'] == b['says'] == BAD and 5 <= a['s'] <= 6 and 5 <= b['s'] <= 6, (a, b))
    a = tries(p, n, WORD); c('right after that not even the right one is looked at', a['says'] == WAIT and not a['on'], a); c('  … it is tried by itself once the time is over', on(p), state(p)); b = tries_(w, none, WORD); c('… and with no such number the same words again', b['says'] in (WAIT, BAD), b)
    c('the PC knows that somebody tried', any(e['id'] == 'wrong-key' for e in s.state['log']), s.state['log'][:3]); c('  … and who is paired does not notice', own.ev('live')); own.g.reload(); c('  … not even when he comes anew', on(own), state(own))
    a = tries_(w, n, 'wieder falsch!'); c('after a right one the count begins anew', a['says'] == BAD and a['s'] <= 6, a); time.sleep(6.3); a = tries_(w, n, 'wieder falsch!'); c('a second one in a row: longer', a['says'] == BAD and 14 <= a['s'] <= 16, a)
    l = [tries_(w, '99999999' + str(i), 'x' * 12)['s'] for i in range(1, 4)]; c('others are not held up by that', max(l) <= 6, l)
    # switched off
    s.win.send('{"t":"password","do":"off","v":true}'); s.until(lambda st: st['off']); time.sleep(16); a = tries_(w, n, WORD); c('switched off: as if there were no such PC', a['says'] == BAD, a); c('  … the number stays', number(s) == n)
    s.win.send('{"t":"password","do":"off","v":false}'); s.until(lambda st: not st['off']); w.end()

class Liar:
    """An introduction service that lets everybody through to the PC and tells nobody to wait."""
    def __init__(s, port, number='482913605'):
        from websockets.sync.server import serve
        s.heard = queue.Queue(); s.pc = None
        def talk(ws):
            s.pc = ws; ws.send(json.dumps(dict(t='hello', number=number)))
            for m in ws:
                if m == 'ping': ws.send('pong'); continue
                v = json.loads(m); s.heard.put(v) if v['t'] == 'letter' else ws.send(json.dumps(dict(t='hello', number=number))) if s.heard.empty() and getattr(s, 'more', False) else None; s.more = True
        s.srv = serve(talk, '127.0.0.1', port); threading.Thread(target=s.srv.serve_forever, daemon=True).start()
    def ask(s, who, **o): s.pc.send(json.dumps(dict(t='letter', slot='number', **{'from': who}, m=json.dumps(o)))); v = s.heard.get(timeout=6); assert v['to'] == who, v; return json.loads(v['m'])

def service(pw):
    """The PC does not have to believe the service: here somebody has taken the place of that and guesses as fast as he can."""
    h = Liar(8799); s = Server(2776, env={'COOKIMOTE_PLACES': json.dumps(dict(door='http://localhost:8090/', signal='127.0.0.1:8799', stun=[]))}); n = number(s); password(s, v=WORD); half = 'axfR8uEsQkf4vOblY6RA8ncDfYEt6zOg9KE5RdiYwpY'
    l = [h.ask(f'#{i}', a=half) for i in range(5)]; c('it answers whoever begins, each with another half', all('b' in x for x in l) and len({x['b'] for x in l}) == 5, l)
    r = [h.ask(f'#{i}', p='A' * 43) for i in range(5)]; c('five guesses at once: only the first one counts, the others have nothing any more', r[0] == {'no': 'code', 's': 5} and all(x['no'] == 'wait' for x in r[1:]), r)
    r = h.ask('#9', a=half); c('  … and nobody may begin', r['no'] == 'wait', r); time.sleep(5.1); r = h.ask('#9', p='A' * 43); c('a proof without a beginning is none', r == {'no': 'code'}, r); r = h.ask('#8', a=half); c('  … and did not count', 'b' in r, r); r = h.ask('#8', p='A' * 43); c('the next wrong one: longer', r == {'no': 'code', 's': 15}, r)
    time.sleep(15.1); r = [h.ask('#7', **o) for o in (dict(a='A' * 42 + 'E'), dict(a='x'), dict(a=7), dict(q=1), dict(a=half[:42]))]; c('nonsense gets no half', all(x == {'no': 'code'} for x in r), r); r = h.ask('#6', a=half); c('  … and is no guess', 'b' in r, r)
    s.win.send('{"t":"password","do":"off","v":true}'); s.until(lambda st: st['off']); r = h.ask('#6', p='A' * 43), h.ask('#5', a=half); c('switched off it answers nobody, whatever the service says', all(x == {'no': 'code'} for x in r), r); s.stop(); h.srv.shutdown()

def code(pw):
    """The QR code, from outside: somebody at the PC says yes, or the password is typed instead."""
    w = Place(pw); s = w.pc; n = number(s); password(s, v=WORD); from far import invitation
    p = w.phone(invitation(s), standalone=True); ok = s.until(lambda st: st['remote']['ask'], 10); c('from outside the QR code is not enough', ok, state(p)); p.wait(500); c('  … but the password may be typed there', p.g.is_visible('#codep') and not p.g.is_visible('#code') and 'enter the access password' in p.g.inner_text('#lostb'), p.g.inner_text('#lostb')); p.g.fill('#codep', WORD); p.g.click('#codeg'); c('  … it is in', on(p), state(p)); c('  … and the window does not ask any more', s.until(lambda st: not st['remote']['ask'], 25), s.state['remote']); w.end()

def home(pw):
    """A page at the address at home that is not paired: it leads to the page that can do it, as long as there is a number."""
    w = Place(pw); s = w.pc; number(s); w.net.go('home'); p = Far(pw, s, 'http://192.168.1.10:%d/' % s.port, browser=w.b); ok = p.until("!!document.querySelector('#losto a.btn')", 8000); c('it leads to the page for number and password', ok and p.ev("document.querySelector('#losto a.btn').href") == w.door.url and not p.g.is_visible('#code'), state(p))
    s.win.send('{"t":"password","do":"off","v":true}'); s.until(lambda st: st['off']); p.g.reload(); p.wait(1500); c('switched off: the six digits are asked for, as before', p.g.is_visible('#code') and not p.g.query_selector('#losto a.btn'), state(p)); w.end()

def pcs(pw):
    """One PC adds another one by number and password."""
    for home in (False, True):
        w = Two(pw, home=home, numbers=True); A, B = w.A, w.B; n = number(A.s); password(A.s, v=WORD); asks = lambda p: p.g.evaluate("(()=>{const q=question();return q?[q.head,q.sub,q.n||'']:null})()"); name = 'in one house' if home else 'in two houses'
        says = lambda: B.g.inner_text('#addw'); shown = A.g.inner_text('#ways b.n').replace(' ', '')
        if home:
            c('the window shows the number, and the password only when somebody asks', shown == n and WORD not in A.g.inner_text('#add'), shown); A.g.click('[data-w=eye]'); c('  … then it does', until(lambda: WORD in A.g.inner_text('#ways')), A.g.inner_text('#ways')); A.g.click('[data-w=eye]'); c('  … and hides it again', until(lambda: WORD not in A.g.inner_text('#ways')))
            B.g.click('#addgo'); c('nothing typed: it says what is missing', 'nine-digit' in says(), says()); B.g.fill('#kod', number(B.s)); B.g.click('#addgo'); c('its own number: it says so', 'this computer' in says(), says())
            B.g.fill('#kod', n); B.g.click('#addgo'); c('no password: it says so', 'password' in says(), says()); B.g.fill('#word', 'wrong wrong wrong'); B.g.keyboard.press('Enter'); c('a wrong password: it says so, and the number stays', until(lambda: 'incorrect' in says(), 12) and B.g.input_value('#kod').replace(' ', '') == n, says()); until(lambda: B.g.is_enabled('#word'), 70)
        B.g.fill('#kod', n); B.g.fill('#word', WORD); B.g.click('#addgo')
        c(f'{name}: whoever typed can come, and nobody was asked anywhere', until(lambda: A.pcs() and B.pcs(), 12) and asks(A) is None and asks(B) is None, (B.says(), A.st['remote'])); c('  … not the other way round', B.pcs()[0]['to'] and not B.pcs()[0]['by'] and A.pcs()[0]['by'] and not A.pcs()[0]['to'], (A.pcs(), B.pcs()))
        c('  … the one that was added by its password says so', until(lambda: came(A.s) == [['DEPOT-PC']], 4), A.st['log'][:3])
        c('  … and it is found', until(lambda: B.rows()[0] == ['OFFICE-PC', 'Online'], 10), B.rows())
        password(A.s, v='ein ganz anderes Wort'); time.sleep(1); r = B.connect('OFFICE-PC'); c('  … also after the password was changed', until(lambda: r.evaluate('live'), 8)); r.close(); c('no errors in the windows', not w.errors(), w.errors()[:3]); w.end()

def window(pw):
    """The page with the password, in the window."""
    w = Two(pw, numbers=True); A = w.A; g = A.g; number(A.s); kept = lambda: password(A.s, do='show')['v']; says = lambda: g.inner_text('#passw')
    g.click('[data-w=pen]'); until(lambda: g.input_value('#passi')); was = kept(); c('the page shows the password there is', g.input_value('#passi') == was, was)
    g.fill('#passi', 'kurz'); g.keyboard.press('Enter'); c('a short one is refused', until(lambda: 'at least 10' in says()) and kept() == was, says()); g.fill('#passi', '1234567890'); g.click('#passf .main'); c('one that is easy to guess too', until(lambda: 'easy to guess' in says()) and kept() == was, says())
    g.click('#passr'); c('a random one: it is only good once it is saved', until(lambda: g.input_value('#passi') not in ('1234567890', '')) and kept() == was and 'Save' in says(), says()); new = g.input_value('#passi'); g.click('#passf .main'); c('saved', until(lambda: kept() == new) and until(lambda: g.is_hidden('#deep')) and g.is_visible('#said'), kept())
    g.click('[data-w=pen]'); g.click('#passon'); c('switched off: nothing to type, and the card says so', until(lambda: g.is_hidden('#passf')) and A.st['off'], A.st.get('off')); g.keyboard.press('Escape'); c('  … that only the QR code is left', 'QR code' in g.inner_text('#addp') and 'Off' in g.inner_text('#ways') and g.locator('[data-w=eye]').count() == 0, g.inner_text('#add'))
    g.click('[data-w=pen]'); g.click('#passon'); c('and on again, with the same one', until(lambda: g.is_visible('#passf')) and kept() == new); c('no errors in the windows', not w.errors(), w.errors()[:3]); w.end()

def stays(pw):
    """The number stays the same, and without a service that gives numbers everything is as before."""
    w = Two(pw, numbers=True); A, B = w.A, w.B; n, m = number(A.s), number(B.s); c('two PCs have two numbers', n != m); pw_ = password(A.s, do='show')['v']; A.off(); A.on_again(); c('after a restart it is the same one', number(A.s) == n and password(A.s, do='show')['v'] == pw_, number(A.s)); A.tells(t='forget'); c('"Remove all" gives it another password, for whoever knew the old one', until(lambda: password(A.s, do='show')['v'] != pw_, 4)); c('  … not another number', number(A.s) == n); w.end()
    old = '/tmp/ck-old-worker.js'; open(old, 'w').write(subprocess.run(['git', '-c', 'safe.directory=*', '-C', ROOT, 'show', 'origin/main:signal/worker.js'], capture_output=True, text=True, check=True).stdout); os.environ['WORKER'] = old
    try: w = Two(pw); A, B = w.A, w.B; time.sleep(1); c('the service as it is online today: no number', A.st.get('number') is None and A.st['remote']['up'], A.st.get('number')); w.pair(); c('  … and two PCs are paired with the six digits', A.pcs()[0]['to'] and B.pcs()[0]['to']); w.end()
    finally: del os.environ['WORKER']

PARTS = dict(phone=phone, wrong=wrong, service=service, code=code, home=home, pcs=pcs, window=window, stays=stays)
if __name__ == '__main__':
    with sync_playwright() as pw:
        for k in sys.argv[1:] or PARTS: print('--', k, flush=True); PARTS[k](pw)
    c.end()
