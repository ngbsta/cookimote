"""What goes from one PC to the other besides picture, sound and keys. Needs root, for the networks, and MINIFLARE (see tests/hub.mjs). What Windows does is only written down here, see two.py.
    python3 test_share.py [part ...]
`huge` (5 GB in either direction, a quarter of an hour, 10 GB of room in /tmp) only runs when it is asked for."""
from two import *
from common import sync_playwright
c = Check()
HERE = os.path.dirname(os.path.abspath(__file__))
def fine(w, *far): c('no errors in any window', not (l := w.errors() + [e for r in far for e in r.errors]), l[:3])
def says(r, k, *a): return r.evaluate("([k, a]) => t(k, ...a).replace(/\\u2060/g, '')", [k, list(a)])
def note(r): return r.inner_text('#notet').replace('\u2060', '') if r.is_visible('#note') else ''

# ---- the clipboards ----
def clip(p): return p.s.get()['clip']
def secret(p): return p.s.get()['secret']
def pastes(p): return [x['pasted'][:2] for x in p.s.log() if isinstance(x, dict) and 'pasted' in x]
def written(p): return p.s.log().count('clip')
def press(r, k): r.keyboard.press(k)
def picture(path, size):
    """A picture of about so many bytes, that cannot be made smaller."""
    from PIL import Image
    n = int((size / 3) ** .5); Image.frombytes('RGB', (n, n), os.urandom(n * n * 3)).save(path, compress_level=0); return os.path.getsize(path)

def clips(pw):
    """Ctrl+V, Ctrl+C and Ctrl+X, and that nothing goes anywhere at any other time."""
    w = Two(pw); A, B = w.A, w.B; w.pair(); B.s.set(clip=dict(text='from here')); A.s.set(clip=dict(text='old')); r = B.connect('OFFICE-PC'); asked = []; r.on('request', lambda q: asked.append(q.url) if '/own/clip' in q.url and 'look=1' not in q.url else None)
    r.keyboard.type('abc'); time.sleep(1); c('nobody looks into it while somebody writes', not asked and clip(A) == ['text', 'old'], asked)
    press(r, 'Control+v'); c('Ctrl+V: what was copied here is pasted there', until(lambda: pastes(A) == [['text', 'from here']], 3), (pastes(A), clip(A))); press(r, 'Control+v'); c('once more: pasted again', until(lambda: len(pastes(A)) == 2, 3) and pastes(A)[1] == ['text', 'from here'], pastes(A)); c('  … without sending it again', written(A) == 1 and len(asked) == 1, (written(A), asked))
    B.s.set(clip=dict(text='çok yeni\nşey 🍪')); press(r, 'Control+V'); c('something new: that goes over as well', until(lambda: pastes(A)[-1] == ['text', 'çok yeni\nşey 🍪'], 3) and written(A) == 2, pastes(A)[-1]); down = A.s.get()['places']; c('nothing stays pressed', down == [], down)
    # from there
    A.s.set(copy=dict(text='from there', after=150)); press(r, 'Control+c'); c('Ctrl+C there: it is here as well', until(lambda: clip(B) == ['text', 'from there'], 3), clip(B)); c('  … and no secret', not secret(B)); n = written(A); press(r, 'Control+v'); c('  … pasted there again without a detour', until(lambda: pastes(A)[-1] == ['text', 'from there'], 3) and written(A) == n, (pastes(A)[-1], written(A)))
    A.s.set(copy=dict(text='cut out', after=20)); press(r, 'Control+x'); c('Ctrl+X the same', until(lambda: clip(B) == ['text', 'cut out'], 3), clip(B))
    A.s.set(copy=None); press(r, 'Control+c'); time.sleep(3.4); c('Ctrl+C with nothing chosen there: all stays as it is, and nobody is told', clip(B) == ['text', 'cut out'] and not note(r), (clip(B), note(r)))
    # one right behind the other
    B.s.set(clip=dict(text='something else')); A.s.set(copy=dict(text='twice', after=250)); r.keyboard.down('Control'); press(r, 'c'); press(r, 'v'); r.keyboard.up('Control'); c('copied and pasted at once: that is what is pasted, however slow the program is', until(lambda: pastes(A)[-1] == ['text', 'twice'], 3), pastes(A)[-1]); c('  … and it is here as well', until(lambda: clip(B) == ['text', 'twice'], 3), clip(B))
    A.s.set(copy=None); B.s.set(clip=dict(text='mine')); time.sleep(.1); press(r, 'Control+c'); time.sleep(.1); n = time.time(); press(r, 'Control+v'); c('nothing chosen, and pasted right behind it: what is here goes over', until(lambda: pastes(A)[-1] == ['text', 'mine'], 3), pastes(A)[-1]); print('      after', round(time.time() - n, 2), 's')
    # what is newer counts, wherever it is
    B.s.set(clip=dict(text='an hour ago')); r.evaluate("dispatchEvent(new Event('focus'))"); time.sleep(.2); A.s.set(clip=dict(text='with the mouse')); n = written(A); press(r, 'Control+v'); c('copied there with the mouse, and nothing here since then: that is pasted', until(lambda: pastes(A)[-1] == ['text', 'with the mouse'], 3) and written(A) == n, pastes(A)[-1]); A.s.set(clip=dict(files=['/tmp/x.txt'])); press(r, 'Control+v'); c('  … files as well', until(lambda: pastes(A)[-1] == ['files', '/tmp/x.txt'], 3), pastes(A)[-1])
    B.s.set(clip=dict(text='and now here')); r.evaluate("dispatchEvent(new Event('focus'))"); time.sleep(.2); press(r, 'Control+v'); c('  … then something here: that', until(lambda: pastes(A)[-1] == ['text', 'and now here'], 3), pastes(A)[-1])
    # pictures and what is no picture
    f = '/tmp/share-one.png'; n = picture(f, 3_000_000); B.s.set(clip=dict(png=f)); press(r, 'Control+v'); c('a picture', until(lambda: pastes(A)[-1] == ['png', n], 6), (pastes(A)[-1], n)); A.s.set(copy=dict(png=f)); B.s.set(clip=dict(text='-')); press(r, 'Control+c'); c('  … and back', until(lambda: clip(B) == ['png', n], 6), clip(B)); A.s.set(copy=None)
    k = len(pastes(A)); B.s.set(clip=dict(files=['/tmp/a.txt'])); press(r, 'Control+v'); c('files here: it says how they get there', until(lambda: note(r) == says(r, 'clipFiles'), 3), note(r)); time.sleep(.3); c('  … and nothing old is pasted instead', len(pastes(A)) == k)
    B.s.set(clip=dict(text='x', times=1 << 20)); press(r, 'Control+v'); c('one MB of text goes', until(lambda: len(pastes(A)) == k + 1, 5) and len(clip(A)[1]) == 1 << 20)
    B.s.set(clip=dict(text='x', times=(1 << 20) + 1)); press(r, 'Control+v'); c('one letter more does not, and it says so', until(lambda: note(r).startswith('The clipboard content is too large'), 3), note(r)); time.sleep(.3); c('  … nothing is pasted', len(pastes(A)) == k + 1); B.s.set(clip=dict(text='small')); press(r, 'Control+v'); c('after that it goes on as before', until(lambda: pastes(A)[-1] == ['text', 'small'], 3), pastes(A)[-1])
    A.s.set(copy=dict(text='y', times=2 << 20)); press(r, 'Control+c'); c('too much from there: it says so as well', until(lambda: '2.0' in note(r), 3), note(r)); c('  … and what is here stays', clip(B) == ['text', 'small'], clip(B)[0]); A.s.set(copy=None)
    # other keys
    k = len(pastes(A)); n = len(asked); press(r, 'Control+b'); press(r, 'v'); press(r, 'Alt+v'); time.sleep(.5); c('other keys have nothing to do with it', len(asked) == n and len(pastes(A)) == k, asked[n:])
    r.close(); fine(w, r); w.end()

def secrets(pw):
    """What a password manager has marked does not go anywhere without a question, and stays marked where it arrives."""
    w = Two(pw); A, B = w.A, w.B; w.pair(); A.s.set(clip=dict(text='old')); B.s.set(clip=dict(text='hunter2', secret=True)); r = B.connect('OFFICE-PC'); word_ = lambda: word(r) and word(r)[0]
    press(r, 'Control+v'); c('a secret here: a question', until(lambda: word_() == says(r, 'secT'), 3), word(r)); press(r, 'Enter'); time.sleep(.3); c('  … that nobody answers by typing on', word_() == says(r, 'secT') and clip(A) == ['text', 'old'] and not pastes(A), (word(r), clip(A)))
    time.sleep(.5); r.click('#wordn'); time.sleep(.4); c('no: nothing goes over, nothing is pasted', clip(A) == ['text', 'old'] and not pastes(A) and word(r) is None, (clip(A), pastes(A), word(r))); r.keyboard.type('ab'); c('  … and the keys go on', until(lambda: A.s.get()['text'].endswith('ab'), 3), A.s.get()['text'])
    press(r, 'Control+v'); until(lambda: word_(), 3); time.sleep(.6); press(r, 'Escape'); time.sleep(.3); c('Esc is no as well', word(r) is None and not pastes(A), word(r))
    press(r, 'Control+v'); until(lambda: word_(), 3); time.sleep(.6); press(r, 'Enter'); c('yes: it is pasted', until(lambda: pastes(A) == [['text', 'hunter2']], 3), pastes(A)); c('  … and still a secret there', secret(A)); c('  … nothing stays pressed', until(lambda: A.s.get()['places'] == [], 2), A.s.get()['places'])
    B.s.set(clip=dict(text='mine')); A.s.set(copy=dict(text='pa55', secret=True)); press(r, 'Control+c'); c('a secret there: it stays there, and a word about it', until(lambda: note(r) == says(r, 'secIn'), 3) and clip(B) == ['text', 'mine'], (note(r), clip(B))); press(r, 'Control+v'); c('  … there it can be pasted', until(lambda: pastes(A)[-1] == ['text', 'pa55'], 3), pastes(A)[-1])
    r.click('#notea'); c('  … the button brings it here', until(lambda: clip(B) == ['text', 'pa55'], 3), clip(B)); c('  … still a secret', secret(B)); c('  … and the word is gone', not note(r)); r.close(); fine(w, r); w.end()

def slowly(pw):
    """From afar, over a line that is not fast: the key waits, and everything behind it."""
    w = Two(pw, home=False, ms=20, rate=12); A, B = w.A, w.B; w.pair(); r = B.connect('OFFICE-PC'); f = '/tmp/share-slow.png'; n = picture(f, 5_000_000); A.s.set(clip=dict(text='old')); B.s.set(clip=dict(png=f)); A.did(); t = time.time()
    press(r, 'Control+v'); r.keyboard.type('xy'); r.mouse.click(300, 300); r.mouse.move(700, 500); c('a large picture: it says that it is under way', until(lambda: note(r) == says(r, 'clipGoes'), 3), note(r)); at = [x for x in A.did() if 'at' in x]; c('  … the keys wait', not pastes(A) and A.s.get()['text'] == '')
    c('  … then it is pasted', until(lambda: pastes(A) == [['png', n]], 30), pastes(A)); print('      after', round(time.time() - t, 1), 's'); c('  … and the word is gone', until(lambda: not note(r), 2), note(r)); time.sleep(.3); l = [k for x in A.s.log() if isinstance(x, dict) for k in (['paste'] if 'pasted' in x else [x['text']] if 'text' in x else ['click'] if x.get('button') == 'l' and x['down'] else [])]; c('  … before everything that came after it', l == ['paste', 'x', 'y', 'click'], l[-6:]); c('  … nothing stays pressed', A.s.get()['places'] == [] and A.s.get()['held'] == '', A.s.get()['places'])
    click = [x for x in A.s.log() if isinstance(x, dict) and ('at' in x or 'button' in x)]; i = next(i for i, x in enumerate(click) if 'button' in x); print('      the click', click[i - 1:i + 1])
    # not after all
    n = picture(f, 9_000_000); B.s.set(clip=dict(png=f)); r.keyboard.down('Control'); press(r, 'v'); until(lambda: note(r), 3); press(r, 'q'); press(r, 'Escape'); c('Esc: nobody waits any longer', until(lambda: not note(r) and not r.evaluate("order.waits"), 2), note(r)); time.sleep(.5); c('  … nothing is pasted, and what was typed meanwhile is gone', len(pastes(A)) == 1 and not any(isinstance(x, dict) and x.get('press') == 0x10 and x['down'] for x in A.s.log()), pastes(A))
    B.s.set(clip=dict(text='short')); press(r, 'v'); r.keyboard.up('Control'); c('  … Ctrl is still down, and the next one goes', until(lambda: pastes(A)[-1] == ['text', 'short'], 3), pastes(A)[-1]); c('  … nothing stays pressed', until(lambda: A.s.get()['places'] == [], 2), A.s.get()['places'])
    # another window comes to the front meanwhile
    n = picture(f, 5_000_000); B.s.set(clip=dict(png=f)); press(r, 'Control+v'); time.sleep(.3); r.evaluate("dispatchEvent(new Event('blur'))"); c('somebody goes to another window meanwhile: it is pasted all the same', until(lambda: pastes(A)[-1] == ['png', n], 30), pastes(A)[-1]); c('  … nothing stays pressed', until(lambda: A.s.get()['places'] == [], 2), A.s.get()['places'])
    # it breaks
    n = picture(f, 9_000_000); B.s.set(clip=dict(png=f)); k = len(pastes(A)); press(r, 'Control+v'); until(lambda: note(r), 3); w.net.go('none'); time.sleep(6); w.net.go('wifi'); time.sleep(2); c('the connection breaks meanwhile: nothing is pasted', len(pastes(A)) == k, pastes(A)[k:]); r.close(); fine(w, r); w.end()

def meanwhile(pw):
    """Something else is copied here while something large is still under way from there: what is newer stays."""
    w = Two(pw, home=False, ms=20, rate=12); A, B = w.A, w.B; w.pair(); r = B.connect('OFFICE-PC'); f = '/tmp/share-slow.png'; n = picture(f, 5_000_000); A.s.set(copy=dict(png=f)); press(r, 'Control+c'); time.sleep(1); B.s.set(clip=dict(text='newer')); time.sleep(8); c('what is copied here meanwhile stays', clip(B) == ['text', 'newer'], clip(B)); c('  … and nobody complains', not note(r), note(r)); r.close(); fine(w, r); w.end()

def door(pw):
    """Only our own windows get at the clipboard of this PC this way."""
    w = Two(pw); A, B = w.A, w.B; B.s.set(clip=dict(text='private'))
    def go(path, at='ck-phone', host='127.0.0.1', more=()): return subprocess.run(['ip', 'netns', 'exec', at, 'curl', '-s', '-m', '4', '-o', '/dev/null', '-w', '%{http_code}', *more, f'http://{host}:{B.port}{path}'], capture_output=True, text=True).stdout
    t = B.s.info['pc']; c('our own window gets it', go(f'/own/clip?t={t}') == '200'); c('without the word: no', go('/own/clip') == '403' and go('/own/clip?t=' + 'x' * len(t)) == '403'); c('from the network: no, not even with it', go(f'/own/clip?t={t}', 'ck-pc', '192.168.1.20') == '403', go(f'/own/clip?t={t}', 'ck-pc', '192.168.1.20'))
    c('a page from elsewhere: no', go(f'/own/clip?t={t}', more=['-H', 'Origin: https://example.com']) == '403'); c('nor can it put anything there', go('/own/clip?k=t&was=1', more=['-X', 'POST', '-d', 'evil']) == '403' and go(f'/own/clip?t={t}&k=t&was=1', 'ck-pc', '192.168.1.20', ['-X', 'POST', '-d', 'evil']) == '403' and clip(B) == ['text', 'private'], clip(B)); w.end()

# ---- files ----
import hashlib, shutil, urllib.parse
def make(name, size, seed=0):
    """A file with something in it that is different everywhere, so that nothing can get into the wrong place unnoticed."""
    p = '/tmp/share-from/' + name; os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, 'wb') as f:
        block = os.urandom(1 << 20); i = 0
        while size > 0: b = (i.to_bytes(8, 'big') + block[8:])[:min(size, 1 << 20)]; f.write(b); size -= len(b); i += 1
    return p
def digest(p):
    h = hashlib.sha256()
    with open(p, 'rb') as f:
        while b := f.read(1 << 20): h.update(b)
    return h.hexdigest()
def send(p, *files, to=''): p.s.get('/test/send?' + (f'to={to}&' if to else '') + 'j=' + urllib.parse.quote(json.dumps(files)))
def inbox(p): return p.home + '/Downloads/Cookimote'
def got(p, name=None):
    d = inbox(p); l = sorted(os.listdir(d)) if os.path.isdir(d) else []; return l if name is None else name in l
def halves(p): return [x for x in got(p) if x.endswith('.part')]
def sends(p): return [(x['name'], x['s'], x['on'], round(x['p'], 2)) for x in p.g.evaluate('st.sends')]
def lists(p): return p.g.evaluate("[...document.querySelectorAll('#files .dev')].map(e => [e.querySelector('b').textContent, e.querySelector('.dn span').textContent])")
def came(p): return [x['says'] for x in p.s.log() if isinstance(x, dict) and x.get('notify') == 'files']

def files(pw):
    """From one PC to another one: with the window that is open, in either direction, or without any."""
    w = Two(pw); A, B = w.A, w.B; w.pair(); a = B.pcs()[0]['id']; b = A.pcs()[0]['id']; r = B.connect('OFFICE-PC')
    f = make('rapor ığüşöç 🍪.pdf', 3_300_000); send(B, f, to=a); c('dropped on the window: it says so', until(lambda: note(r) == says(r, 'fGo', 'rapor ığüşöç 🍪.pdf'), 3), note(r)); c('  … and it is there', until(lambda: got(A, 'rapor ığüşöç 🍪.pdf'), 8), got(A)); c('  … letter for letter', got(A) and digest(inbox(A) + '/' + got(A)[0]) == digest(f)); c('  … which the window says', until(lambda: note(r) == says(r, 'fThere', 'rapor ığüşöç 🍪.pdf'), 3), note(r))
    c('  … Windows says it over there, once', until(lambda: len(came(A)) == 1, 5) and 'rapor' in str(came(A)[0]), came(A)); A.g.click('#t-files'); B.g.click('#t-files'); c('  … it stands in both lists', until(lambda: lists(A) and lists(B), 3) and 'DEPOT-PC' in lists(A)[0][1] and lists(B)[0][1].startswith('Delivered to OFFICE-PC'), (lists(A), lists(B)))
    send(B, f, to=a); c('the same name once more: nothing is replaced', until(lambda: got(A) == ['rapor ığüşöç 🍪 (2).pdf', 'rapor ığüşöç 🍪.pdf'], 6), got(A))
    f = make('back.bin', 9_000_000); send(A, f, to=b); c('from the PC that is controlled to the one that controls it', until(lambda: got(B, 'back.bin'), 8), (got(B), sends(A))); c('  … letter for letter', digest(inbox(B) + '/back.bin') == digest(f)); c('  … Windows says it here', until(lambda: len(came(B)) == 1, 5), came(B)); c('  … nothing is left half', not halves(A) and not halves(B)); c('  … and the list says that it has arrived', until(lambda: sends(A)[0][1] == 'there', 3), sends(A))
    l = [make(f'viele/{i}.txt', 100 * i) for i in range(40)]; n = len(came(A)); send(B, *l, to=a); c('forty small ones, one of them empty', until(lambda: all(got(A, f'{i}.txt') for i in range(40)), 20), len(got(A))); c('  … one word about all of them', until(lambda: len(came(A)) == n + 1, 5) and '40' in str(came(A)[-1]), came(A)[n:]); c('  … and the empty one is empty', os.path.getsize(inbox(A) + '/0.txt') == 0)
    os.makedirs('/tmp/share-from/folder', exist_ok=True); send(B, '/tmp/share-from/folder', to=a); c('a folder: it says why not', until(lambda: 'Folders cannot be sent' in note(r), 3), note(r))
    r.close(); until(lambda: rowof(B, 'OFFICE-PC')[1] == 'Online', 8); fine(w, r)
    # nothing is open
    f = make('ohne Fenster.bin', 5_000_000); n = len(B.s.log('far')); send(B, f); whom = lambda: B.g.evaluate("[...document.querySelectorAll('#tol .dev')].map(e => [e.querySelector('b').textContent, e.querySelector('.dn span').textContent, !!e.querySelector('use') && e.querySelector('use').getAttribute('href')])"); c('no window with it: the question whom it is for knows the PC', until(lambda: len(whom()) == 2 and ['OFFICE-PC', 'Online'] in [x[:2] for x in whom()], 4), whom()); B.g.click('#tol .dev:has-text("OFFICE-PC")'); c('  … and it goes there', w.until(lambda: got(A, 'ohne Fenster.bin'), 15), (got(A), sends(B))); c('  … letter for letter', digest(inbox(A) + '/ohne Fenster.bin') == digest(f)); c('  … no window opens for that', len(B.s.log('far')) == n); c('  … the other PC does not count as being controlled', A.s.log('sign') == ['DEPOT-PC', None] and rowof(A, 'DEPOT-PC')[1] != 'Controlling this computer', (A.s.log('sign'), A.rows())); no = [list(B.unseen.values())[0].evaluate("p => way.get(p).then(() => 'yes', e => e.why)", p) for p in ('/clip', '/', '/theme/milk/phone')]; c('  … such a connection gets nothing but files', no == [403] * 3, no); c('  … the page goes when it has nothing left to do', w.until(lambda: not B.unseen, 8), B.unseen); c('  … and both have written down no more than the file', [e['id'] for e in A.st['log'][-2:]].count('pc-on') == 0, [e['id'] for e in A.st['log']][-4:]); fine(w); w.end()

def rowof(p, name): return next((r for r in p.rows() if r[0] == name), None)
def later(pw):
    """The other PC is not there: the file waits, and goes as soon as it can."""
    w = Two(pw); A, B = w.A, w.B; w.pair(); B.g.click('#t-files'); A.off(); f = make('spaeter.bin', 2_000_000); a = B.pcs()[0]['id']; send(B, f, to=a); ok = w.until(lambda: any(isinstance(x, dict) and 'notify' in x for x in B.s.log()) or 'send-later' in [e['id'] for e in B.st['log']], 20); c('it is switched off: the PC says that it takes longer', ok, B.st['log'][-3:]); c('  … and the list as well', until(lambda: lists(B)[0][1] == 'Waiting, will be sent when OFFICE-PC is online', 4), lists(B)); c('  … nobody tries again and again', w.until(lambda: not B.unseen, 5) and not time.sleep(3) and w.until(lambda: not B.unseen, 1), B.unseen)
    A.on_again(); t = time.time(); c('it is switched on, in the same house: the file comes by itself', w.until(lambda: got(A, 'spaeter.bin'), 30), (got(A), sends(B))); print('      after', round(time.time() - t, 1), 's'); c('  … letter for letter', digest(inbox(A) + '/spaeter.bin') == digest(f)); w.until(lambda: not B.unseen, 8)
    # a window comes in between
    f = make('gross.bin', 700_000_000); send(B, f, to=a); c('a large one is on its way without a window', w.until(lambda: sends(B)[0][1] == 'go' and .03 < sends(B)[0][3] < .7, 20), sends(B)); B.g.click('#t-devs'); r = B.connect('OFFICE-PC'); part = sends(B)[0][3]; c('  … somebody opens the window: it goes on in there', w.until(lambda: not B.unseen, 5) and until(lambda: got(A, 'gross.bin'), 60), (B.unseen, sends(B))); c('  … letter for letter', digest(inbox(A) + '/gross.bin') == digest(f)); print('      it changed at', part)
    f = make('gross 2.bin', 700_000_000); t = time.time(); send(B, f, to=a); until(lambda: sends(B)[0][3] > .05, 20); r.close(); part = sends(B)[0][3]; c('and the other way round: the window is closed, and it goes on without it', w.until(lambda: got(A, 'gross 2.bin'), 90), (got(A), sends(B))); print('      it changed at', part, 'and took', round(time.time() - t, 1), 's'); c('  … letter for letter', digest(inbox(A) + '/gross 2.bin') == digest(f)); c('  … nothing is left half', not halves(A), halves(A)); w.until(lambda: not B.unseen, 8); fine(w); w.end()

def broken(pw):
    """What can go wrong on the way."""
    w = Two(pw, home=False, ms=10, rate=60); A, B = w.A, w.B; w.pair(); a = B.pcs()[0]['id']; b = A.pcs()[0]['id']; r = B.connect('OFFICE-PC')
    for n, (p, q, to) in enumerate(((B, A, a), (A, B, b))):
        way = 'there' if p is B else 'back'; f = make(f'bricht {n}.bin', 30_000_000); send(p, f, to=to); until(lambda: sends(p)[0][3] > .3, 20); x = sends(p)[0][3]; w.net.go('none'); time.sleep(6); w.net.go('wifi'); c(f'{way}: the connection breaks, and it goes on where it was', until(lambda: got(q, f'bricht {n}.bin'), 60), (sends(p), got(q))); c('  … letter for letter', digest(inbox(q) + f'/bricht {n}.bin') == digest(f)); print('      it broke at', x)
        f = make(f'nicht mehr {n}.bin', 40_000_000); send(p, f, to=to); until(lambda: sends(p)[0][3] > .2, 20); p.g.click('#t-files'); p.g.click('#files [data-no]'); c('  … somebody does not want it any more: nothing stays', until(lambda: not halves(q), 8) and not got(q, f'nicht mehr {n}.bin'), got(q))
        f = make(f'anders {n}.bin', 40_000_000); send(p, f, to=to); until(lambda: sends(p)[0][3] > .1, 20); os.truncate(f, 1000); c('  … the file is changed meanwhile: it is not sent', until(lambda: sends(p)[0][1] == 'changed', 10), sends(p)); c('  … and nothing half gets its name', not got(q, f'anders {n}.bin'), got(q))
    r.close(); fine(w, r); w.end()

KEYS = """async () => { const l = []; for (let i = 0; i < 60; i++) { const t = performance.now(), n = seq + 1; ping(); while (sent[n]) await new Promise(r => setTimeout(r, 1)); l.push(performance.now() - t); await new Promise(r => setTimeout(r, 25)); } l.sort((a, b) => a - b); return [l[30], l[57]]; }"""
def measure(r):
    """There and back in ms (half of them, and 19 of 20), and pictures a second."""
    k = r.evaluate(KEYS); n = r.evaluate('mirror.drawn'); t = time.time(); time.sleep(4); return round(k[0], 1), round(k[1], 1), round((r.evaluate('mirror.drawn') - n) / (time.time() - t), 1)
def rss(pid): return int(next(l for l in open(f'/proc/{pid}/status') if l.startswith('VmRSS')).split()[1]) // 1024
def of(p, what):
    """The processes in the network of that PC that have this in their command line, and how much memory all of them take, in MB."""
    n = 0
    for i in subprocess.run(['ip', 'netns', 'pids', p.at], capture_output=True, text=True).stdout.split():
        try: n += rss(i) if what in open(f'/proc/{i}/cmdline').read() else 0
        except (OSError, StopIteration): pass
    return n
HOME = '/tmp/share-browser'
def bare(w, p, to):
    """The window of `p` with the screen of `to`, in a browser that this test does not look into as closely as Playwright does: with that, every byte that a page gets or sends costs time, and stays there."""
    sys.path.append(os.path.join(HERE, 'windows')); from look import Page, pages as tabs
    row(p.g, to).locator('[data-do=connect]').click(); shutil.rmtree(HOME, ignore_errors=True)
    q = subprocess.Popen(['ip', 'netns', 'exec', p.at, w.pw.chromium.executable_path, '--headless=new', '--no-sandbox', '--remote-debugging-port=9333', '--remote-allow-origins=*', '--autoplay-policy=no-user-gesture-required', '--window-size=1120,674', '--user-data-dir=' + HOME, f'http://127.0.0.1:{p.port}/far?t={p.s.info["pc"]}&far={next(d["id"] for d in p.pcs() if d["name"] == to)}'], stdout=-3, stderr=-3)
    ok = until(lambda: within(p.at, lambda: next(i for u, i in tabs(9333) if '/far?' in u)), 15); assert ok; r = within(p.at, lambda: Page(9333, next(i for u, i in tabs(9333) if '/far?' in u))); c('the window is there', until(lambda: r.evaluate('live && mirror.drawn > 0'), 12)); return r, q
def busy(pw):
    """A large file is on its way: the keys, the picture and the sound go on as before."""
    for name, net in (('at home', dict()), ('from afar, 40 Mbit/s', dict(home=False, ms=20, rate=40))):
        w = Two(pw, **net); A, B = w.A, w.B; w.pair(); a = B.pcs()[0]['id']; b = A.pcs()[0]['id']; r, q = bare(w, B, 'OFFICE-PC'); A.s.set(anim=1, tone=440); time.sleep(3); was = measure(r); print('     ', name, 'without a file', *was)
        for p, o, to, way in ((B, A, a, 'there'), (A, B, b, 'back')):
            f = make('schwer.bin', 1_500_000_000 if not net else 200_000_000); g = r.evaluate('sound.late()')['gaps']; send(p, f, to=to); until(lambda: sends(p)[0][3] > .01, 20); t = time.time(); x = sends(p)[0][3]; now = measure(r); y = sends(p)[0][3]; v = r.evaluate('sound.late()'); print(f'      {way}:', *now, '; the file', round((y - x) * os.path.getsize(f) / 1e6 / (time.time() - t), 1), 'MB a second; the sound', v['ms'], 'ms behind,', v['gaps'] - g, 'gaps')
            c(f'{name}, a file goes {way}: the keys are as fast', now[0] < was[0] + 15 and now[1] < was[1] + 60, (was, now)); c('  … the picture as well', now[2] > was[2] * .7, (was, now)); c('  … the sound goes on', v['gaps'] - g <= 1 and v['ms'] < 200, v); p.g.evaluate("tell({ t: 'unsend', id: st.sends[0].id })"); until(lambda: not halves(o), 5)
        q.kill(); c('no errors in the page', not r.errors, r.errors[:3]); fine(w); w.end()

def huge(pw):
    """5 GB in either direction: it arrives whole, and nobody has it in the memory meanwhile."""
    w = Two(pw); A, B = w.A, w.B; w.pair(); a = B.pcs()[0]['id']; b = A.pcs()[0]['id']; r, q = bare(w, B, 'OFFICE-PC'); f = make('riesig.bin', 5 * 1024 ** 3); sum_ = digest(f); exe = os.path.basename(os.environ['COOKIMOTE_EXE']); now = lambda: (of(A, exe), of(B, exe), of(B, HOME))
    for x, y, to, way in ((B, A, a, 'there'), (A, B, b, 'back')):
        was = top = now(); send(x, f, to=to); t = time.time()
        while not got(y, 'riesig.bin') and time.time() - t < 900: time.sleep(5); top = tuple(max(v) for v in zip(top, now()))
        s = time.time() - t; c(f'5 GB {way}', got(y, 'riesig.bin'), sends(x)); print(f'      in {s:.0f} s, {5368 / s:.0f} MB a second; memory of the two programs and of the browser before, and at most: {was}, {top} MB'); c('  … byte for byte', got(y, 'riesig.bin') and digest(inbox(y) + '/riesig.bin') == sum_); c('  … nobody keeps it in the memory', all(n - o < 100 for n, o in zip(top, was)), (was, top)); os.remove(inbox(y) + '/riesig.bin')
    q.kill(); os.remove(f); c('no errors in the page', not r.errors, r.errors[:3]); fine(w); w.end()

PARTS = dict(files=files, later=later, broken=broken, busy=busy, huge=huge, clips=clips, secrets=secrets, slowly=slowly, meanwhile=meanwhile, door=door)
if __name__ == '__main__':
    for n in sys.argv[1:] or [n for n in PARTS if n != 'huge']:
        print('---', n)
        with sync_playwright() as pw: PARTS[n](pw)
    c.end()
