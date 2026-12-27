"""Two PCs become each other's, and stop being that. Each has its own window; what is typed and clicked here is typed and clicked there. Needs root, for the networks, and MINIFLARE (see tests/hub.mjs).
    python3 test_pairing.py [part ...]"""
from two import *
from common import sync_playwright
c = Check()
def nothing(p):
    """Nothing of the other PC is left: not on the list, not on the disk."""
    return not p.pcs() and not p.kept() and not json.load(open(p.home + '/settings.json')).get('begun')
def fine(w): c('no errors in either window', not w.errors(), w.errors()[:3])
def asks(p): return p.g.evaluate("(()=>{const q=question();return q?[q.head,q.sub,q.n||'',q.yes||'',q.no||'']:null})()")
def word(p, k, *a): return p.g.evaluate("([k,a])=>t(k,...a)", [k, list(a)])

def together(pw):
    """In one house the code is enough, for both directions."""
    w = Two(pw); A, B = w.A, w.B
    B.types('12'); c('two digits: nothing happens yet', B.says() == ''); d = A.digits(); t = time.time(); B.types(d)
    c('the sixth digit: each has the other one on its list', until(lambda: A.pcs() and B.pcs(), 8), (B.says(), A.st['remote'])); print('      after', round(time.time() - t, 2), 's')
    c('  … without a question', asks(A) is None and asks(B) is None, (asks(A), asks(B)))
    c('  … both windows say so, each with the name of the other', until(lambda: A.head() == B.head() == 'Device added' and 'DEPOT-PC' in A.g.inner_text('#sub') and 'OFFICE-PC' in B.g.inner_text('#sub')), (A.head(), B.head()))
    A.g.click('#yes'); B.g.click('#yes'); c('  … until somebody has read it', until(lambda: A.head() == B.head() == 'No device connected'), (A.head(), B.head()))
    c('each is shown as a PC that is online', until(lambda: A.rows()[0] == ['DEPOT-PC', 'Online'] and B.rows()[0] == ['OFFICE-PC', 'Online'], 8), (A.rows(), B.rows()))
    a, b = A.kept()[0], B.kept()[0]
    c('both ways are written down, each with a pair of keys of its own', a['pc']['hub'] and b['pc']['hub'] and a['pc']['key'] != b['pc']['key'] and a['pc']['slot'] == b['far'][0]['slot'] and b['pc']['slot'] == a['far'][0]['slot'])
    raw = open(A.home + '/pcs.json').read() + open(A.home + '/settings.json').read(); mine = bytes.fromhex(a['pc']['me'].removeprefix('test:')).decode()
    c('no private key stands there as it is', len(mine) > 30 and mine not in raw and b['pc']['me'] not in raw, a['pc']['me'][:20])
    c('settings.json, which older versions tidy up, says nothing about it', 'OFFICE' not in open(B.home + '/settings.json').read() and 'pcs' not in open(B.home + '/settings.json').read())
    c('the log names nobody', 'OFFICE' not in open(B.home + '/cookimote.log').read() and 'DEPOT' not in open(A.home + '/cookimote.log').read())
    # once more: no second row
    d = A.digits(); keys = B.kept()[0]['far'][0]['key']; B.types(d)
    c('the code of one that is on the list already: "Device added" again', until(lambda: B.head() == 'Device added' and A.head() == 'Device added', 8), (B.head(), B.says()))
    c('  … still one row in each list', len(A.pcs()) == len(B.pcs()) == 1 and len(A.kept()) == len(B.kept()) == 1, (A.rows(), B.rows())); c('  … with new keys', B.kept()[0]['far'][0]['key'] != keys)
    A.g.click('#yes'); B.g.click('#yes'); time.sleep(.3)
    # its own code, and another PC's words
    own = B.digits(); B.types(own); c('its own code: it says so', B.says() == word(B, 'pOwn'), B.says()); c('  … and asks nobody for that', not B.g.evaluate("adding.question()") and B.g.input_value('#kod') == '')
    fine(w); w.end()

def apart(pw):
    """In two houses both have to say yes, with the same four digits in front of them."""
    w = Two(pw, home=False); A, B = w.A, w.B
    def begin():
        B.types(A.digits()); ok = until(lambda: asks(A) and asks(B), 12); assert ok, (B.says(), A.st['remote']); return asks(A), asks(B)
    a, b = begin(); c('both ask', a[0] == 'Pair with DEPOT-PC?' and b[0] == 'Pair with OFFICE-PC?', (a, b)); c('  … with the same four digits', len(a[2]) == 4 and a[2] == b[2], (a[2], b[2]))
    c('  … the one that typed says what it means', 'will also be able to access this computer' in b[1] and 'only if it is your own' in b[1], b[1]); c('  … the other one too', 'access this computer remotely' in a[1], a[1]); c('until then nothing is written down', nothing(A) and nothing(B))
    # no, on either side
    B.g.click('#no'); c('no at the one that typed: both are as before', until(lambda: asks(A) is None and asks(B) is None, 6), (asks(A), asks(B))); time.sleep(.5); c('  … and nothing is left', nothing(A) and nothing(B))
    begin(); A.g.click('#no'); c('no at the other one: whoever typed hears so', until(lambda: B.says() == word(B, 'pNo'), 6), B.says()); c('  … and nothing is left', nothing(A) and nothing(B)); c('  … the field is empty and has the cursor', B.g.input_value('#kod') == '' and B.g.evaluate("document.activeElement.id") == 'kod')
    # one says yes, the other one thinks about it
    n = begin()[0][2]; B.g.click('#yes'); q = asks(B); c('one has said yes: its digits stay, and it says for whom it waits', until(lambda: B.g.inner_text('#sub') == word(B, 'pAsk'), 4) and B.g.inner_text('#dig') == n, (q, B.g.inner_text('#sub'))); c('  … nothing is written down yet', nothing(A) and nothing(B))
    B.g.click('#no'); c('  … and may still go back on it', until(lambda: asks(B) is None and asks(A) is None, 6), (asks(A), asks(B))); time.sleep(.5); c('  … then nothing is left', nothing(A) and nothing(B))
    n = begin()[0][2]; A.g.click('#yes'); c('the same at the other one', until(lambda: A.g.inner_text('#sub') == word(A, 'pAsk'), 4) and A.g.inner_text('#dig') == n and asks(B)[3] == 'Approve', (asks(A), asks(B)))
    B.g.click('#yes'); c('both have said yes: each has the other one on its list', until(lambda: A.pcs() and B.pcs(), 8), (B.says(), A.st['remote'])); c('  … and says so', until(lambda: A.head() == B.head() == 'Device added', 4), (A.head(), B.head()))
    A.g.click('#yes'); B.g.click('#yes'); c('they find each other from one house to the other', until(lambda: A.rows()[0] == ['DEPOT-PC', 'Online'] and B.rows()[0] == ['OFFICE-PC', 'Online'], 8), (A.rows(), B.rows())); fine(w); w.end()

def breaks(pw):
    """The connection breaks, a window is closed, a PC goes off in between: nothing is left on either side."""
    w = Two(pw, home=False); A, B = w.A, w.B
    def begin(): B.types(A.digits()); ok = until(lambda: asks(A) and asks(B), 12); assert ok, (B.says(), A.st['remote'])
    begin(); B.g.close(); c('the window in which the code was typed is closed: the other PC stops asking', until(lambda: asks(A) is None, 20), asks(A)); c('  … and nothing is left', nothing(A) and nothing(B)); B.g = B.window()
    begin(); A.g.click('#yes'); w.net.go('none'); c('the line breaks: whoever typed hears so', until(lambda: B.says() in (word(B, 'pBroke'), word(B, 'pLate')), 40), (B.says(), asks(B))); c('  … the other one stops waiting', until(lambda: asks(A) is None, 40), asks(A)); c('  … and nothing is left', nothing(A) and nothing(B)); w.net.go('wifi'); B.s.until(lambda st: st['remote']['up'], 40)
    begin(); w.net.go('none'); A.g.click('#yes'); c('it is broken already when somebody says yes: the question goes as well', until(lambda: asks(A) is None, 40), asks(A)); until(lambda: B.says(), 40); c('  … and nothing is left', nothing(A) and nothing(B)); w.net.go('wifi'); B.s.until(lambda st: st['remote']['up'], 40)
    begin(); A.off(); c('the PC with the code goes off: whoever typed hears so', until(lambda: B.says() in (word(B, 'pBroke'), word(B, 'pLate')), 40), (B.says(), asks(B))); c('  … and nothing is left', nothing(B)); A.on_again(); c('  … nor there', nothing(A)); fine(w); w.end()

def digits(pw):
    """The six digits: wrong ones, none at all, too many, and what they cost."""
    w = Two(pw); A, B = w.A, w.B; d = A.digits(); wrong = d[:2] + f'{(int(d[2:]) + 1) % 10000:04}'
    B.types(wrong); c('a wrong code: it says so, and to look at the new one', until(lambda: B.says() == word(B, 'pWrong'), 8), B.says()); c('  … the field is empty and has the cursor', B.g.input_value('#kod') == '' and B.g.evaluate("document.activeElement.id") == 'kod'); c('  … the other window shows new digits', until(lambda: A.st['code'] and A.st['code']['d'] != d, 8), A.st['code'])
    c('typing anew takes the words away', (B.types('1'), B.says() == '')[1]); d = A.digits(); B.types(d); c('after a wrong one it asks, also in one house', until(lambda: asks(A) and asks(B), 10), (B.says(), asks(A), asks(B))); B.g.click('#yes'); A.g.click('#yes'); c('  … and then it works', until(lambda: A.pcs() and B.pcs(), 8), B.says()); A.g.click('#yes'); B.g.click('#yes')
    none = next(f'{i}0000' for i in range(10, 99) if not any((p.st['code'] or {'d': ''})['d'].startswith(str(i)) for p in (A, B))); B.types(none); c('nobody shows these digits: it says where to look', until(lambda: B.says() == word(B, 'pEmpty'), 12), B.says())
    for i in range(4):
        d = A.digits(); B.types(d[:2] + f'{(int(d[2:]) + 7) % 10000:04}'); until(lambda: B.says() not in ('', word(B, 'pairing')), 10)
        if 'Too many' in B.says(): break
        A.s.until(lambda st: st['code'] and st['code']['d'] != d, 8)
    c('too many wrong ones: it has to wait, and says how long', re.search(r'Too many.* \d+ s', B.says()), B.says()); a = B.says(); c('  … the seconds go down', until(lambda: B.says() != a and 'Too many' in B.says(), 4), B.says()); c('  … meanwhile nobody can type', B.g.is_disabled('#kod')); fine(w); w.end()

def visible(pw):
    """The digits are there as long as somebody can see them, and no longer: each of them costs the service a line."""
    w = Two(pw); A = w.A; hid = "v=>{Object.defineProperty(document,'hidden',{get:()=>v,configurable:true});document.dispatchEvent(new Event('visibilitychange'))}"
    A.digits(); A.g.evaluate(hid, True); c('the window is made small: the digits are gone', until(lambda: A.st['code'] is None, 4), A.st['code']); time.sleep(1.5); c('  … and stay away', A.st['code'] is None); A.g.evaluate(hid, False); c('  … it is back: so are they', until(lambda: A.st['code'], 4))
    p, _ = A.s.join('iPhone 9'); c('somebody connects: no digits are needed', until(lambda: A.st['code'] is None and A.head() == 'Connected', 5), (A.st['code'], A.head())); A.g.click('#addb'); c('"Add device": there they are', until(lambda: A.st['code'] and A.g.inner_text('#dig6').endswith(A.st['code']['d'][3:]), 5), A.g.inner_text('#dig6')); A.g.click('#addx'); c('"Cancel": gone', until(lambda: A.st['code'] is None and A.head() == 'Connected', 5), A.st['code'])
    A.g.click('#addb'); until(lambda: A.st['code'], 4); A.g.close(); c('the window is closed: gone as well', until(lambda: A.st['code'] is None, 5), A.st['code']); A.g = A.window()
    A.g.click('#addb'); until(lambda: A.st['code'], 4); A.g.evaluate("(()=>{const now=performance.now.bind(performance);performance.now=()=>now()+15*60000+5000})()"); was = A.st['code']['d']; c('a quarter of an hour without a touch: a button instead of new digits', until(lambda: A.g.inner_text('#dig6') == 'Show code', 6), (A.g.inner_text('#dig6'), A.st['code'])); time.sleep(1.2); c('  … and nothing is asked for meanwhile', A.st['code'] is None or A.st['code']['d'] == was, A.st['code']); A.g.click('#dig6 button'); c('  … which brings them back', until(lambda: re.search(r'\d{3} \d{3}', A.g.inner_text('#dig6')), 5), A.g.inner_text('#dig6')); fine(w); w.end()

def removed(pw):
    """Taken off the list on one side, it is gone on the other one as well: at once, or as soon as the two hear from each other again."""
    w = Two(pw); A, B = w.A, w.B; w.pair()
    def drop(p, how='remove'):
        if how == 'forget': p.tells(t='forget')
        else: p.tells(t='remove', id=p.pcs()[0]['id'])
    drop(A); c('taken off the list: the other one, which is on, forgets it too', until(lambda: not A.pcs() and not B.pcs(), 15), (A.rows(), B.rows())); c('  … on the disk as well', until(lambda: nothing(A) and nothing(B), 3)); c('  … and says so among the events', any(e['id'] == 'pc-gone' for e in B.st['log']), B.st['log'][:3])
    w.pair(); B.off(); drop(A); time.sleep(.5); c('while the other one is off, that still has it', not A.pcs() and len(B.kept()) == 1); B.on_again(); c('  … and hears of it as soon as its window asks who is there', until(lambda: not B.pcs(), 20), B.rows()); c('  … on the disk as well', until(lambda: nothing(B), 3))
    w.pair(); drop(A, 'forget'); c('"Remove all": the other PC forgets it too', until(lambda: not A.pcs() and not B.pcs(), 15), (A.rows(), B.rows())); c('there is no way to ask for access again: only a new code', 'Request' not in B.g.inner_text('body')); fine(w); w.end()

def offline(pw):
    """No internet, or no introduction service: at home two that are paired find each other all the same. A first pairing needs the service, and it says so."""
    w = Two(pw); A, B = w.A, w.B; w.pair()
    w.hub.stop(); c('the service is gone', A.s.until(lambda st: not st['remote']['up'], 60) and B.s.until(lambda st: not st['remote']['up'], 60)); B.g.reload(); time.sleep(1); c('they still see each other', until(lambda: B.rows()[0] == ['OFFICE-PC', 'Online'], 12), B.rows()); n = len(B.pcs())
    B.types('482913'); c('a code cannot be tried, and it says why', until(lambda: B.says() in (word(B, 'pNet'), word(B, 'pHub')), 25), B.says()); c('nothing got lost', len(B.pcs()) == n)
    B.off(); A.off(); A.on_again(on=False); B.on_again(on=False); c('both start without the internet: they find each other', until(lambda: B.rows()[0] == ['OFFICE-PC', 'Online'] and A.rows()[0] == ['DEPOT-PC', 'Online'], 25), (A.rows(), B.rows())); fine(w); w.end()

class Others:
    """Other PCs at home, of which only the names count. `taken(name)`: whether one of them goes by this one."""
    def __init__(s, taken):
        import socket, struct, threading
        def go():
            k = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); k.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1); k.bind(('0.0.0.0', 5353)); me = socket.inet_aton('192.168.1.1'); k.setsockopt(socket.IPPROTO_IP, socket.IP_ADD_MEMBERSHIP, socket.inet_aton('224.0.0.251') + me); k.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_IF, me); return k
        s.taken, s.asked, s.k = taken, [], within('ck-r-pc', go)
        def hear():
            while True:
                try: b, _ = s.k.recvfrom(4096)
                except OSError: return
                if b[2] & 0x80: continue
                i, l = 12, []
                while b[i]: l.append(b[i + 1:i + 1 + b[i]].decode()); i += b[i] + 1
                n = '.'.join(l); s.asked.append(n)
                if s.taken(n): s.k.sendto(b'\0\0\x84\0\0\0\0\1\0\0\0\0' + b[12:i + 1] + b'\0\1\x80\1\0\0\0\x78\0\4' + socket.inet_aton('192.168.1.99'), ('224.0.0.251', 5353))
        threading.Thread(target=hear, daemon=True).start()
def names(pw):
    """Many PCs in one house: every one gets a name of its own. And one that the router has given another address is found by a name that only it has."""
    w = Two(pw, env={'COOKIMOTE_MDNS': '1'}); A, B = w.A, w.B; c('two PCs: two names', until(lambda: {A.st['host'], B.st['host']} == {'cookimote.local', 'cookimote2.local'}, 12), (A.st['host'], B.st['host'])); w.pair(); A.off()
    o = Others(lambda n: n in ('cookimote.local', *(f'cookimote{i}.local' for i in range(2, 9)))); A.on_again(); c('the ninth in the house: the ninth name', until(lambda: A.st['host'] == 'cookimote9.local', 12), (A.st['host'], o.asked)); A.off()
    o.taken = lambda n: re.fullmatch(r'cookimote\d*\.local', n); A.on_again(); c('all of them are gone: one that nobody else can have', until(lambda: re.fullmatch(r'cookimote-[0-9a-f]{12}\.local', A.st['host'] or ''), 16), A.st['host']); own = A.st['host']; A.off(); A.on_again(); c('  … and that stays the same', until(lambda: A.st['host'] == own, 16), A.st['host'])
    w.hub.stop(); A.s.until(lambda st: not st['remote']['up'], 60); c('without the internet the two still see each other', until(lambda: A.rows()[0] == ['DEPOT-PC', 'Online'], 75), A.rows())
    sh('ip netns exec ck-phone sh -c "ip addr del 192.168.1.20/24 dev eth2; ip addr add 192.168.1.44/24 dev eth2; ip route replace default via 192.168.1.1"'); B.move('192.168.1.44', 'aabbccddee01'); time.sleep(4); o.asked.clear()
    r = A.connect('DEPOT-PC'); c('the other one has another address by now: found, by its own name', r.evaluate('live') and any(n.startswith('cookimote-') for n in o.asked), o.asked); c('  … and the new address is written down', until(lambda: A.kept()[0]['pc']['home']['at'] == ['192.168.1.44:2772'], 4), A.kept()[0]['pc']['home']); r.close(); fine(w); w.end()

def older(pw):
    """A PC that is older than this kind of pairing: it says who has to update, and nothing is left. And the one who goes back to 3.2.1 and returns."""
    old = '/home/claude/tools/exe/cookimote-3.2.1' if os.path.exists('/home/claude/tools/exe/cookimote-3.2.1') else os.environ.get('COOKIMOTE_321')
    if not old: return print('      (no 3.2.1 here: COOKIMOTE_321)')
    import common
    w = Two(pw); A, B = w.A, w.B; w.pair(); keep = json.load(open(B.home + '/pcs.json'))
    B.off(); new, common.EXE = common.EXE, old
    try:
        s = w.net.pc(B.port, at=B.at, ip=B.ip, home=B.home, live=False); c('3.2.1 starts with these settings', any(d['name'] == 'iPhone' for d in s.state['devices']) and all(d['name'] != 'OFFICE-PC' for d in s.state['devices']), [d['name'] for d in s.state['devices']]); s.win.send('{"t":"rename","id":"%s","v":"Pocket"}' % s.state['devices'][0]['id']); s.until(lambda st: st['devices'][0]['name'] == 'Pocket')
        s.win.send('{"t":"code"}'); ok = s.until(lambda st: st['code'], 5); time.sleep(.8); A.types(s.state['code']['d']); c('its code, typed at a new one: that says who has to update', until(lambda: A.says() == word(A, 'oldPc'), 12), A.says()); c('  … nothing was written down for it', len(A.kept()) == 1 and len(s.state['devices']) == 1, s.state['devices']); s.p.kill(); s.p.wait()
    finally: common.EXE = new
    B.on_again(); c('back in the new version: the other PC is still there', len(B.pcs()) == 1 and json.load(open(B.home + '/pcs.json'))['l'][0]['pc']['me'] == keep['l'][0]['pc']['me'], B.rows()); c('  … and so is what the old one changed', any(d['name'] == 'Pocket' for d in B.st['devices'])); c('  … and it can still be reached', until(lambda: ['OFFICE-PC', 'Online'] in B.rows(), 12), B.rows()); fine(w); w.end()

PARTS = [together, apart, breaks, digits, visible, removed, offline, names, older]
if __name__ == '__main__':
    with sync_playwright() as pw:
        for f in PARTS:
            if len(sys.argv) < 2 or f.__name__ in sys.argv[1:]: print('---', f.__name__); f(pw)
    c.end()
