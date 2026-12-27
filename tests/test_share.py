"""What goes from one PC to the other besides picture, sound and keys. Needs root, for the networks, and MINIFLARE (see tests/hub.mjs). What Windows does is only written down here, see two.py.
    python3 test_share.py [part ...]"""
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
    n = picture(f, 9_000_000); B.s.set(clip=dict(png=f)); k = len(pastes(A)); press(r, 'Control+v'); until(lambda: note(r), 3); A.s.get('/test/cut?why=lost'); time.sleep(2); c('the connection breaks meanwhile: nothing is pasted', len(pastes(A)) == k, pastes(A)[k:]); r.close(); fine(w, r); w.end()

def meanwhile(pw):
    """Something else is copied here while something large is still under way from there: what is newer stays."""
    w = Two(pw, home=False, ms=20, rate=12); A, B = w.A, w.B; w.pair(); r = B.connect('OFFICE-PC'); f = '/tmp/share-slow.png'; n = picture(f, 5_000_000); A.s.set(copy=dict(png=f)); press(r, 'Control+c'); time.sleep(1); B.s.set(clip=dict(text='newer')); time.sleep(8); c('what is copied here meanwhile stays', clip(B) == ['text', 'newer'], clip(B)); c('  … and nobody complains', not note(r), note(r)); r.close(); fine(w, r); w.end()

def door(pw):
    """Only our own windows get at the clipboard of this PC this way."""
    w = Two(pw); A, B = w.A, w.B; B.s.set(clip=dict(text='private'))
    def go(path, at='ck-phone', host='127.0.0.1', more=()): return subprocess.run(['ip', 'netns', 'exec', at, 'curl', '-s', '-m', '4', '-o', '/dev/null', '-w', '%{http_code}', *more, f'http://{host}:{B.port}{path}'], capture_output=True, text=True).stdout
    t = B.s.info['pc']; c('our own window gets it', go(f'/own/clip?t={t}') == '200'); c('without the word: no', go('/own/clip') == '403' and go('/own/clip?t=' + 'x' * len(t)) == '403'); c('from the network: no, not even with it', go(f'/own/clip?t={t}', 'ck-pc', '192.168.1.20') == '403', go(f'/own/clip?t={t}', 'ck-pc', '192.168.1.20'))
    c('a page from elsewhere: no', go(f'/own/clip?t={t}', more=['-H', 'Origin: https://example.com']) == '403'); c('nor can it put anything there', go('/own/clip?k=t&was=1', more=['-X', 'POST', '-d', 'evil']) == '403' and go(f'/own/clip?t={t}&k=t&was=1', 'ck-pc', '192.168.1.20', ['-X', 'POST', '-d', 'evil']) == '403' and clip(B) == ['text', 'private'], clip(B)); w.end()

PARTS = dict(clips=clips, secrets=secrets, slowly=slowly, meanwhile=meanwhile, door=door)
if __name__ == '__main__':
    for n in sys.argv[1:] or PARTS:
        print('---', n)
        with sync_playwright() as pw: PARTS[n](pw)
    c.end()
