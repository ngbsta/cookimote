"""One PC controls another: the window with its screen, what the mouse and the keyboard do there, and everything that can come in between. Needs root, for the networks, and MINIFLARE (see tests/hub.mjs).
What Windows does is only written down here, see two.py. Its own part is tried by tests/windows/far.py.
    python3 test_session.py [part ...]"""
from two import *
from common import sync_playwright
c = Check()
def fine(w, *far): c('no errors in any window', not (l := w.errors() + [e for r in far for e in r.errors]), l[:3])
def text(p): return p.s.get()['text']
def says(r, k, *a): return r.evaluate("([k, a]) => t(k, ...a).replace(/\\u2060/g, '')", [k, list(a)])
def rowof(p, name): return next((r for r in p.rows() if r[0] == name), None)
def button(p, name): return row(p.g, name).locator('.lk:not(.sq)').inner_text()
def events(p): return [e['id'] for e in p.st['log']]

def begins(pw):
    """From the list to the first picture, and what both sides say about it."""
    w = Two(pw); A, B = w.A, w.B; w.pair(); t = time.time(); r = B.connect('OFFICE-PC', wait=False)
    ok = until(lambda: r.evaluate("live && mirror.drawn > 0"), 10); c('"Connect": the first picture is there within two seconds', ok and time.time() - t < 2, time.time() - t); print('      from the click', round(time.time() - t, 2), 's'); time.sleep(.3)
    far = [x for x in B.s.log() if isinstance(x, dict) and 'far' in x]; c('the window can be seen from the first picture on, not before', [x.get('do') for x in far if 'do' in x] == ['show'] and far[-1].get('do') == 'show', far); c('  … and knows how large that screen is', any(x.get('size') == [1920, 1080] for x in far), far)
    c('it has the name of the other PC', r.title() == 'OFFICE-PC' and r.inner_text('#name') == 'OFFICE-PC'); c('  … and says how fast that one answers', until(lambda: re.fullmatch(r'\d+ ms', r.inner_text('#lag')), 4), r.inner_text('#lag'))
    c('nothing stands over the picture', word(r) is None); c('one monitor: no choice', not r.is_visible('#mons'))
    c('the list says so', until(lambda: rowof(B, 'OFFICE-PC')[1].startswith('Remote session active') and button(B, 'OFFICE-PC') == 'Return to session', 5), (B.rows(), button(B, 'OFFICE-PC'))); row(B.g, 'OFFICE-PC').locator('[data-do=front]').click(); c('  … and leads back to the window', until(lambda: [x for x in B.s.log() if isinstance(x, dict) and 'far' in x][-1] == {'far': r.id, 'do': 'show'}, 3))
    c('the other PC says who controls it', until(lambda: rowof(A, 'DEPOT-PC')[1] == 'Controlling this computer' and 'DEPOT-PC' in A.g.inner_text('#sub'), 5), (A.rows(), A.g.inner_text('#sub'))); c('  … also where nobody can miss it', A.s.log('sign') == ['DEPOT-PC'], A.s.log('sign')); c('  … and stays awake', A.s.log('awake') == [True], A.s.log('awake'))
    A.g.evaluate("tell({ t: 'rename', id: st.devices.find(d => d.pc).id, v: 'Workshop' })"); c('  … by the name it has here, also when that changes', until(lambda: A.s.log('sign') == ['DEPOT-PC', 'Workshop'], 3), A.s.log('sign')); A.g.evaluate("tell({ t: 'lang', v: 'tr' })"); c('  … and in the language of this PC', until(lambda: A.s.log('sign') == ['DEPOT-PC', 'Workshop', 'Workshop'], 3), A.s.log('sign')); A.g.evaluate("tell({ t: 'lang', v: 'en' })"); A.g.evaluate("tell({ t: 'rename', id: st.devices.find(d => d.pc).id, v: 'DEPOT-PC' })"); until(lambda: rowof(A, 'DEPOT-PC'), 3)
    c('both have written it down', 'pc-on' in events(A) and 'far-on' in events(B), (events(A), events(B)))
    r.click('#bye'); c('the button closes the window', until(lambda: [x for x in B.s.log() if isinstance(x, dict) and 'far' in x][-1] == {'far': r.id, 'do': 'close'}, 3)); r.close()
    c('it is over on both sides', until(lambda: button(B, 'OFFICE-PC') == 'Connect' and button(A, 'DEPOT-PC') == 'Connect', 8), (B.rows(), A.rows())); c('  … nobody controls this PC any more', A.s.log('sign')[-1] is None and A.s.log('awake')[-1] is False, (A.s.log('sign'), A.s.log('awake'))); c('  … and that is written down', until(lambda: 'pc-off' in events(A) and 'far-off' in events(B), 3), (events(A), events(B)))
    # it has another address at home by now
    A.s.set(ip='192.168.1.77'); r = B.connect('OFFICE-PC'); c('where it is at home is written down anew', until(lambda: B.kept()[0]['pc']['home']['at'] == ['192.168.1.77:2770'], 4), B.kept()[0]['pc']['home']); r.close(); A.s.set(ip='192.168.1.10'); until(lambda: button(A, 'DEPOT-PC') == 'Connect', 8)
    # the other way round, at once
    r = A.connect('DEPOT-PC'); c('and the other way round', until(lambda: B.s.log('sign') == ['OFFICE-PC'], 4), B.s.log('sign')); r.close(); fine(w, r); w.end()

def picture(pw):
    """The picture fits, is as sharp as the window is large, and everything that was chosen is there the next time."""
    w = Two(pw); A, B = w.A, w.B; w.pair(); r = B.connect('OFFICE-PC'); size = lambda: r.evaluate("(()=>{const c=$$('canvas',$('plane'))[0];return[c.width,c.height]})()"); place = lambda: r.evaluate("(p=>[p.x,p.y,p.width,p.height].map(Math.round))($('plane').getBoundingClientRect())")
    c('it fills the window below the bar', place() == [0, 44, 1120, 630], place()); c('  … with one point for each', size() == [1120, 630], size())
    r.set_viewport_size(dict(width=1500, height=900)); c('a larger window: it becomes sharper as well', until(lambda: size() == [1500, 844], 5), size()); c('  … keeps its proportions and stands in the middle', place() == [0, 50, 1500, 844], place())
    r.set_viewport_size(dict(width=700, height=900)); c('a tall one: black above and below', until(lambda: size() == [700, 394] and place() == [0, 275, 700, 394], 5), (size(), place()))
    r.set_viewport_size(dict(width=2200, height=1400)); c('never more points than that screen has', until(lambda: size() == [1920, 1080], 5), size()); r.set_viewport_size(dict(width=1120, height=674))
    c('at first in the best quality', r.evaluate("stage.quality") == 2); q = lambda: r.evaluate("$$('[aria-checked=true]',$('quality')).map(e=>e.textContent)[0]"); r.click('#optb'); c('  … as the options say', q() == 'Sharp', q()); r.click('#quality button >> nth=0'); c('another one: chosen', q() == 'Smooth' and r.is_visible('#menu')); r.mouse.click(500, 400); c('a click beside the options closes them', not r.is_visible('#menu')); r.close()
    A.s.set(mons=[[0, 0, 1920, 1080, 'Samsung'], [1920, 0, 2560, 1440, 'Dell']]); until(lambda: button(B, 'OFFICE-PC') == 'Connect', 8); r = B.connect('OFFICE-PC'); c('the next time the quality is the same', r.evaluate("stage.quality") == 0)
    c('two monitors: one can choose', [b.inner_text() for b in r.query_selector_all('#mons button')] == ['1', '2'] and r.evaluate("$$('[aria-pressed=true]',$('mons')).map(e=>e.title)") == ['Monitor 1']); r.click('#mons button >> nth=1'); c('  … the second one', until(lambda: size() == [1120, 630] and r.evaluate("stage.number()") == 1, 4)); r.mouse.click(560, 359); c('  … and a click goes there', until(lambda: {'at': [1920 + 1281, 721]} in A.s.log() or {'at': [1920 + 1280, 720]} in A.s.log(), 2), A.s.log()[-4:]); r.close(); until(lambda: button(B, 'OFFICE-PC') == 'Connect', 8)
    r = B.connect('OFFICE-PC'); c('the next time it is that one again', r.evaluate("stage.number()") == 1 and r.evaluate("$$('[aria-pressed=true]',$('mons')).map(e=>e.title)") == ['Monitor 2'])
    A.s.set(mons=[[0, 0, 1280, 1024, 'Samsung']]); c('it is unplugged: the session goes on with the main one', until(lambda: not r.is_visible('#mons') and place() == [166, 44, 788, 630] and size() == [788, 630], 6), (place(), size())); A.s.set(mons=[[0, 0, 1280, 1024, 'Samsung'], [1280, 0, 3840, 2160, 'TV']]); c('  … and back again', until(lambda: r.is_visible('#mons') and r.evaluate("stage.number()") == 1 and size() == [1120, 630], 6), size()); r.close(); until(lambda: button(B, 'OFFICE-PC') == 'Connect', 8)
    r = B.connect('OFFICE-PC', size=(800, 494), dots=2); c('a screen with fine points gets all of them', until(lambda: size() == [1600, 900], 5), size())
    # nobody looks
    A.s.set(anim=1); n = lambda: r.evaluate("mirror.drawn"); a = n(); time.sleep(.5); c('pictures come', n() > a); r.evaluate("Object.defineProperty(document,'hidden',{get:()=>true,configurable:true}),document.dispatchEvent(new Event('visibilitychange'))"); time.sleep(.4); a = n(); time.sleep(1); c('made small: none any more', n() == a, (a, n())); c('  … but the session goes on', r.evaluate("live") and A.s.log('sign')[-1] == 'DEPOT-PC')
    time.sleep(4); c('  … also after a while', r.evaluate("live")); r.evaluate("Object.defineProperty(document,'hidden',{get:()=>false,configurable:true}),document.dispatchEvent(new Event('visibilitychange'))"); c('it is back: so are they', until(lambda: n() > a, 3)); A.s.set(anim=0); fine(w, r); w.end()

def mouse(pw):
    """Every click lands where it was meant, and nothing stays pressed."""
    w = Two(pw); A, B = w.A, w.B; w.pair(); r = B.connect('OFFICE-PC', size=(1920, 1124)); A.did()
    def acts(): time.sleep(.25); l = A.s.log()[A.seen:]; A.seen += len(l); return [tuple(x['at']) if 'at' in x else x.get('button', '') + '+-'[not x['down']] if 'button' in x else ('wheel', *x['wheel']) if 'wheel' in x else x for x in l if isinstance(x, dict) and set(x) & {'at', 'button', 'wheel'}]
    r.mouse.move(700, 500); c('it goes where the mouse is', acts() == [(700, 456)]); r.mouse.click(701, 501); a = acts(); c('a click: first the place, then the button', a[0] == (701, 457) and a[-1] == 'l-' and a.index('l+') > 0, a)
    for x, y in ((0, 44), (1919, 1123), (1, 45), (960, 584), (1337, 777)):
        r.mouse.click(x, y); a = [p for p in acts() if isinstance(p, tuple)]; c(f'  … exact at {x - 0}, {y - 44}', set(a) == {(x, y - 44)}, a)
    r.mouse.dblclick(400, 400); a = [x for x in acts() if isinstance(x, str)]; c('twice', a == ['l+', 'l-', 'l+', 'l-'], a)
    for b, k in (('right', 'r'), ('middle', 'm')): r.mouse.click(400, 400, button=b); a = [x for x in acts() if isinstance(x, str)]; c(b, a == [k + '+', k + '-'], a)
    cdp = r.context.new_cdp_session(r)
    for b, k, bits in (('back', 'x', 8), ('forward', 'y', 16)):
        for t in ('mousePressed', 'mouseReleased'): cdp.send('Input.dispatchMouseEvent', dict(type=t, x=400, y=400, button=b, buttons=bits if t == 'mousePressed' else 0, clickCount=1))
        a = [x for x in acts() if isinstance(x, str)]; c(f'{b}: the other PC gets it', a == [k + '+', k + '-'], a); c('  … and this page stays', r.evaluate("live") and '/far?' in r.url)
    r.mouse.move(500, 500); r.mouse.down(); r.mouse.move(900, 700, steps=4); r.mouse.move(2500, -50); a = acts(); c('dragging goes on beyond the window', 'l+' in a and 'l-' not in a and a[-1] == (1919, 0), a); r.mouse.up(); a = acts(); c('  … and ends there', 'l-' in a, a)
    r.mouse.move(500, 500); r.mouse.down(); r.mouse.down(button='right'); r.mouse.up(button='right'); r.mouse.up(); a = [x for x in acts() if isinstance(x, str)]; c('two buttons at once', a == ['l+', 'r+', 'r-', 'l-'], a)
    r.mouse.move(600, 600); acts(); r.mouse.wheel(0, 100); r.mouse.wheel(0, -200); r.mouse.wheel(100, 0); a = [x for x in acts() if x[0] == 'wheel']; c('the wheel, down and up and to the side', a == [('wheel', -120, 0), ('wheel', 120, 0), ('wheel', 0, 120)], a)
    # at most one place for each frame
    n = r.evaluate("""async () => { const b = $('stage'), old = way.send; let n = 0, f = 0, on = true; way.send = m => { if (m[0] === 'a') n++; old.call(way, m); }; (function step() { f++; if (on) requestAnimationFrame(step); })();
        for (let i = 0; i < 400; i++) { b.dispatchEvent(new PointerEvent('pointermove', { clientX: 300 + i, clientY: 400, pointerType: 'mouse', bubbles: true })); if (i % 8 === 7) await new Promise(r => setTimeout(r, 1)); } on = false; way.send = old; return [n, f]; }"""); c('no more places than frames', 0 < n[0] <= n[1] + 1, n); acts()
    # it leaves with a button held
    r.mouse.move(500, 500); r.mouse.down(); acts(); r.evaluate("dispatchEvent(new Event('blur'))"); c('another window comes in front: the button comes up', acts() == ['l-']); r.mouse.up(); acts()
    # a finger on the screen of this PC
    for t, p in (('touchStart', [dict(x=800, y=644)]), ('touchMove', [dict(x=900, y=744)]), ('touchEnd', [])): cdp.send('Input.dispatchTouchEvent', dict(type=t, touchPoints=p))
    a = acts(); c('a finger does what the left button does', a[0] == (800, 600) and 'l+' in a and (900, 700) in a and a[-1] == 'l-', a)
    # black besides the picture: nothing there
    r.set_viewport_size(dict(width=1920, height=1400)); time.sleep(.4); acts(); r.mouse.click(300, 60); c('beside the picture nothing happens', acts() == []); fine(w, r); w.end()

KEY = {n: i for i, n in enumerate(['Escape'] + [f'Digit{d}' for d in '1234567890'] + ['Minus', 'Equal', 'Backspace', 'Tab'] + [f'Key{k}' for k in 'QWERTYUIOP'] + ['BracketLeft', 'BracketRight', 'Enter', 'ControlLeft'] + [f'Key{k}' for k in 'ASDFGHJKL'] + ['Semicolon', 'Quote', 'Backquote', 'ShiftLeft', 'Backslash'] + [f'Key{k}' for k in 'ZXCVBNM'] + ['Comma', 'Period', 'Slash', 'ShiftRight', 'NumpadMultiply', 'AltLeft', 'Space'], 1)}
KEY.update(AltRight=0xe038, ArrowLeft=0xe04b, MetaLeft=0xe05b, F5=0x3f, F11=0x57, F4=0x3e, Numpad1=0x4f)
NAME = {v: k for k, v in KEY.items()}
class Keyboard:
    """Presses keys as a keyboard of a certain layout does: `char` is what Windows makes of one."""
    def __init__(s, r): s.r, s.cdp = r, r.context.new_cdp_session(r); s.mods = 0
    def key(s, code, key, vk, down=True, char='', repeat=False, mods=None):
        s.cdp.send('Input.dispatchKeyEvent', dict(type=('keyDown' if char else 'rawKeyDown') if down else 'keyUp', code=code, key=key, windowsVirtualKeyCode=vk, modifiers=s.mods if mods is None else mods, autoRepeat=repeat, **(dict(text=char) if char and down else {})))
    def tap(s, *a, **k): s.key(*a, **k); s.key(*a, down=False, **{**k, 'char': ''})
def keys(p):
    """What the keyboard did over there: "KeyA+" for down, "KeyA-" for up, and what came as text."""
    time.sleep(.25); return [NAME.get(x['press'], hex(x['press'])) + '+-'[not x['down']] + (f":{x['means']}" if x['means'] and x['down'] else '') if 'press' in x else x.get('text', x) for x in p.did() if 'locks' not in x]

def keyboard(pw):
    """The same letters over there, whatever the two keyboards look like, and nobody holds a key that nobody holds."""
    w = Two(pw); A, B = w.A, w.B; w.pair(); A.s.set(keyboard='041f'); B.s.set(keyboard='041f'); r = B.connect('OFFICE-PC'); k = Keyboard(r); time.sleep(.5); keys(A)
    k.tap('KeyA', 'a', 65, char='a'); a = keys(A); c('the same layout: the key itself, down and up', a == ['KeyA+', 'KeyA-'], a)
    k.key('KeyA', 'a', 65, char='a'); [k.key('KeyA', 'a', 65, char='a', repeat=True) for _ in range(3)]; k.key('KeyA', 'a', 65, down=False); a = keys(A); c('held: it repeats', a == ['KeyA+'] * 4 + ['KeyA-'], a)
    r.keyboard.down('Shift'); r.keyboard.press('b'); r.keyboard.up('Shift'); a = keys(A); c('with Shift', a == ['ShiftLeft+', 'KeyB+', 'KeyB-', 'ShiftLeft-'], a); r.keyboard.press('Control+c'); a = keys(A); c('a shortcut', a == ['ControlLeft+', 'KeyC+', 'KeyC-', 'ControlLeft-'], a)
    r.keyboard.down('Control'); a = keys(A); c('Ctrl alone, held', a == ['ControlLeft+'], a); r.mouse.click(400, 400); r.keyboard.up('Control'); l = [x for x in A.did() if 'button' in x or 'press' in x]; c('  … counts for a click as well', [x.get('button', 0) for x in l] == ['l', 'l', 0], l)
    # AltGr as Windows makes it: Ctrl and right behind it the right Alt
    def altgr(down):
        if down: k.key('ControlLeft', 'Control', 17, mods=2); k.key('AltRight', 'AltGraph', 18, mods=3)
        else: k.key('ControlLeft', 'Control', 17, down=False, mods=1); k.key('AltRight', 'AltGraph', 18, down=False, mods=0)
    r.evaluate("() => { const G = KeyboardEvent.prototype.getModifierState; KeyboardEvent.prototype.getModifierState = function (m) { return m === 'AltGraph' ? this.ctrlKey && this.altKey : G.call(this, m); }; }")      # Chrome only knows that on Windows
    altgr(1); k.tap('KeyQ', '@', 81, mods=3); altgr(0); a = keys(A); c('AltGr goes over as one key', a == ['AltRight+', 'KeyQ+', 'KeyQ-', 'AltRight-'], a)
    # what the browser would do itself
    for name, keyname, vk in (('F5', 'F5', 116), ('F11', 'F11', 122)): k.tap(name, keyname, vk); a = keys(A); c(f'{name}: only over there', a == [name + '+', name + '-'] and r.evaluate("live"), a)
    for m, code, key, vk in ((2, 'KeyW', 'w', 87), (2, 'KeyP', 'p', 80), (2, 'KeyF', 'f', 70), (1, 'F4', 'F4', 115)): k.tap(code, key, vk, mods=m); a = keys(A); c(f'{"Ctrl" if m == 2 else "Alt"} and {key}: only over there', a == [code + '+', code + '-'], a)
    k.key('AltLeft', 'Alt', 18, mods=1); k.key('Space', ' ', 32, down=False, mods=1); k.key('AltLeft', 'Alt', 18, down=False); a = keys(A); c('Alt and the space bar, of which only the end gets here: the same', a == ['AltLeft+', 'Space+', 'Space-', 'AltLeft-'], a)
    k.tap('AudioVolumeUp', 'AudioVolumeUp', 175); k.tap('MediaPlayPause', 'MediaPlayPause', 179); a = keys(A); c('volume and players stay here', a == [], a)
    k.key('MetaLeft', 'Meta', 91, mods=4); k.tap('KeyD', 'd', 68, mods=4); k.key('MetaLeft', 'Meta', 91, down=False, mods=0); a = keys(A); c('so does the Windows key, as long as it is a window', a == [], a)
    # Esc
    k.key('KeyA', 'a', 65); k.cdp.send('Input.insertText', dict(text='x')); k.key('KeyA', 'a', 65, down=False); a = keys(A); c('what a key writes here besides is nothing new', a == ['KeyA+', 'KeyA-'], a)
    r.keyboard.press('Escape'); a = keys(A); c('Esc, short', a == ['Escape+', 'Escape-'], a); r.keyboard.down('Escape'); time.sleep(.75); r.keyboard.up('Escape'); a = keys(A); c('Esc, held: up to the bar', a == [] and r.evaluate("$('bar').contains(document.activeElement)"), a); r.keyboard.press('ArrowRight'); r.keyboard.press('a'); a = keys(A); c('  … where the keys belong to it', a == [], a); r.keyboard.press('Escape'); r.keyboard.press('a'); a = keys(A); c('  … and Esc leads back', a == ['KeyA+', 'KeyA-'], a)
    r.click('#optb'); r.click('#alttab'); a = keys(A); c('"Send Alt+Tab"', a == ['AltLeft+', 'Tab+', 'Tab-', 'AltLeft-'], a); r.click('#optb'); r.click('#winkey'); a = keys(A); c('"Send Windows key"', a == ['MetaLeft+', 'MetaLeft-'], a); r.keyboard.press('a'); c('  … and the keyboard is back over there', keys(A) == ['KeyA+', 'KeyA-'])
    # the locks
    A.did(); r.evaluate("() => { window.L = { CapsLock: true, NumLock: false }; const g = KeyboardEvent.prototype.getModifierState; KeyboardEvent.prototype.getModifierState = function (m) { return m in L ? L[m] : g.call(this, m); }; }"); k.tap('KeyA', 'A', 65, char='A'); time.sleep(.2); l = A.did(); c('Caps Lock and Num Lock are the same on both', l[0] == {'locks': [True, False]} and [x['press'] for x in l[1:]] == [30, 30], l); k.tap('CapsLock', 'CapsLock', 20); a = keys(A); c('  … the key itself does not go over', a == [], a); r.evaluate("L.CapsLock=false"); k.tap('KeyA', 'a', 65, char='a'); time.sleep(.2); l = A.did(); c('  … but what it has done', l[0] == {'locks': [False, False]}, l)
    # another layout
    A.s.set(keyboard='0405'); time.sleep(.5); keys(A)
    k.tap('Semicolon', 'ş', 186, char='ş'); k.tap('KeyA', 'a', 65, char='a'); k.tap('Quote', 'İ', 222, char='İ'); a = keys(A); c('another layout: letters go as text', a == ['ş', 'a', 'İ'], a); altgr(1)
    for code, x, vk in (('KeyQ', '@', 81), ('KeyE', '€', 69)): k.key(code, x, vk, mods=3); k.cdp.send('Input.insertText', dict(text=x)); k.key(code, x, vk, down=False, mods=3)      # here Chrome takes it for a shortcut, on Windows it writes the letter by itself
    altgr(0); a = keys(A); c('  … also with AltGr, which stays here', a == ['@', '€'], a)
    k.key('BracketRight', 'Dead', 0xdd); k.key('BracketRight', 'Dead', 0xdd, down=False); k.tap('KeyE', 'e', 69, char='ê'); a = keys(A); c('  … an accent and its letter are one', a == ['ê'], a); k.tap('BracketRight', 'Dead', 0xdd); k.tap('Space', ' ', 32, char='^'); a = keys(A); c('  … or stand alone', a == ['^'], a)
    r.keyboard.press('Control+z'); a = keys(A); c('  … shortcuts go by their letter', a == ['ControlLeft+', 'KeyZ+:90', 'KeyZ-', 'ControlLeft-'], a); r.keyboard.press('ArrowLeft'); r.keyboard.press('Enter'); r.keyboard.press('Space'); a = keys(A); c('  … what is no letter stays a key', a == ['ArrowLeft+:37', 'ArrowLeft-', 'Enter+:13', 'Enter-', 'Space+:32', 'Space-'], a)
    k.tap('Numpad1', '1', 97, char='1'); a = keys(A); c('  … so do the numbers beside', a == ['Numpad1+:97', 'Numpad1-'], a)
    B.s.set(keyboard='0405'); time.sleep(.5); k.tap('KeyA', 'a', 65, char='a'); a = keys(A); c('it is changed here meanwhile: the key itself again', a == ['KeyA+', 'KeyA-'], a); A.s.set(keyboard=''); time.sleep(.5); keys(A); k.tap('KeyA', 'a', 65, char='a'); a = keys(A); c('nobody knows the other one: text', a == ['a'], a)
    # letters that are put together, and somebody who types without keys
    k.cdp.send('Input.imeSetComposition', dict(text='に', selectionStart=1, selectionEnd=1)); a = keys(A); c('what is still being put together stays here', a == [], a); k.cdp.send('Input.insertText', dict(text='日本')); a = keys(A); c('  … and goes over when it is done', a == ['日本'], a)
    for what, steps, end in (('Korean', ('ㅎ', '하', '한'), '한'), ('Chinese', ('n', 'ni', "ni'hao"), '你好')):
        for x in steps: k.cdp.send('Input.imeSetComposition', dict(text=x, selectionStart=len(x), selectionEnd=len(x)))
        a = keys(A); k.cdp.send('Input.insertText', dict(text=end)); b = keys(A); c(f'  … {what} too', a == [] and b == [end], (a, b))
    A.s.set(keyboard='0405'); time.sleep(.5); keys(A); k.cdp.send('Input.insertText', dict(text='from a phone')); a = keys(A); c('what a phone types into this PC goes over once, as text', a == ['from a phone'], a); fine(w, r); w.end()

def held(pw):
    """Keys and buttons are held while something comes in between, again and again. Nothing may stay pressed over there."""
    import random
    w = Two(pw); A, B = w.A, w.B; w.pair(); A.s.set(keyboard='0409'); B.s.set(keyboard='0409'); r = B.connect('OFFICE-PC'); time.sleep(.4); rnd = random.Random(3); codes = ['Shift', 'Control', 'Alt', 'a', 'x', 'ArrowDown', 'F2', 'Enter']; stuck = []; n = dict(focus=0, cut=0, closed=0)
    def down(): s = A.s.get(); return s['places'], s['held']
    def hold():
        l = rnd.sample(codes, rnd.randint(1, 4)); [r.keyboard.down(x) for x in l]
        if rnd.random() < .5: r.mouse.move(rnd.randint(200, 900), rnd.randint(200, 500)); r.mouse.down()
        return l
    def let(l): [r.keyboard.up(x) for x in l]; r.mouse.up()
    for i in range(200):
        l = hold(); until(lambda: down()[0], 1); r.evaluate("dispatchEvent(new Event('blur'))"); n['focus'] += 1
        if not until(lambda: down() == ([], ''), 2): stuck.append(('focus', l, down()))
        let(l)
    c('200 times another window came in front', not stuck, stuck[:3]); stuck.clear()
    for i in range(12):
        l = hold(); until(lambda: down()[0], 1); r.evaluate("way.close()" if i % 2 else "lost()"); n['cut'] += 1
        if not until(lambda: down() == ([], ''), 6): stuck.append(('cut', l, down()))
        let(l); r.evaluate("live || connect()"); assert until(lambda: r.evaluate("live && mirror.drawn > 0"), 10)
    c('12 times the connection broke', not stuck, stuck[:3]); stuck.clear()
    for i in range(6):
        l = hold(); until(lambda: down()[0], 1); r.close(); n['closed'] += 1
        if not until(lambda: down() == ([], ''), 6): stuck.append(('closed', l, down()))
        until(lambda: button(B, 'OFFICE-PC') == 'Connect', 8); r = B.connect('OFFICE-PC')
    c('6 times the window was closed', not stuck, stuck[:3]); l = hold(); until(lambda: down()[0], 1); w.net.go('none'); c('the network is gone: everything comes up by itself', until(lambda: down() == ([], ''), 8), down()); fine(w, r); w.end()

def states(pw):
    """Why there is no picture: one reason, at most one button, and it comes back by itself wherever that is possible."""
    w = Two(pw); A, B = w.A, w.B; w.pair(); r = B.connect('OFFICE-PC')
    for s, k in (('lock', 'lock'), ('ask', 'ask')):
        A.s.set(shut=s, anim=3); r.mouse.move(400 + len(s), 300); r.mouse.click(400, 300); c(f'"{s}": says what is there', until(lambda: word(r) == [says(r, k + 'T'), says(r, k + 'B'), ''], 4), word(r)); A.did(); r.keyboard.press('a'); r.mouse.click(500, 500); time.sleep(.3); c('  … and nothing goes over meanwhile', A.did() == []); c('  … the picture is paler', 'dim' in r.get_attribute('#far', 'class'))
        A.s.set(shut='', anim=1); c('  … it is over: the picture is back by itself', until(lambda: word(r) is None and r.evaluate("live"), 6), word(r)); A.s.set(anim=0)
    m = A.s.get()['mons'] if 'mons' in A.s.get() else None; A.s.set(mons=[]); c('no screen at all', until(lambda: word(r) == [says(r, 'noneT'), '', ''], 5), word(r)); A.s.set(mons=[[0, 0, 1920, 1080, 'Samsung TV']]); c('  … one is plugged in: the picture is there', until(lambda: word(r) is None, 6), word(r))
    A.s.set(anim=3); c('it cannot be captured, and nobody knows why', until(lambda: word(r) == [says(r, 'noT'), says(r, 'noB'), ''], 5), word(r)); A.s.set(anim=0); c('  … it can again', until(lambda: word(r) is None, 6), word(r))
    A.s.set(wins=[[7, 'regedit', 'Registry Editor', 'admin']]); r.mouse.click(400, 300); c('a window of an administrator: a word that leaves the picture alone', until(lambda: r.is_visible('#note') and r.inner_text('#note') == says(r, 'barred') and word(r) is None, 3), (word(r), r.inner_text('#note'))); A.s.set(wins=[])
    # it breaks
    r.evaluate("window.T0=performance.now()"); w.net.go('none'); c('the connection breaks: it looks for a new one', until(lambda: word(r) == [says(r, 'again'), '', ''], 12), word(r)); c('  … the last picture stays, only paler', 'dim' in r.get_attribute('#far', 'class') and r.evaluate("$$('canvas',$('plane'))[0].width") == 1120)
    t = time.time(); c('  … after a while the reason, and a button', until(lambda: word(r) and word(r)[2] == says(r, 'retry') and word(r)[0] == says(r, 'brokeT'), 25), word(r)); print('      after', round(time.time() - t, 1), 's:', word(r)); w.net.go('home'); c('  … the network is back: so is the picture, by itself', until(lambda: word(r) is None and r.evaluate("live"), 70), word(r)); print('      after', round(time.time() - t, 1), 's')
    c('  … and the other PC has it as before', until(lambda: A.s.log('sign')[-1] == 'DEPOT-PC', 4), A.s.log('sign'))
    # somebody over there ends it
    A.s.get('/test/cut'); c('ended with the sign over there: it says where', until(lambda: word(r) == [says(r, 'endT'), '', says(r, 'rejoin')], 5), word(r)); c('  … nothing of the picture is left, and it can be closed or begun anew', r.evaluate("(()=>{const x=document.createElement('canvas');x.width=x.height=8;const g=x.getContext('2d');g.drawImage(document.querySelector('#plane canvas'),0,0,8,8);return Math.max(...g.getImageData(0,0,8,8).data)})()") == 0 and r.inner_text('#wordn') == 'Close' and r.is_visible('#wordn') and r.is_visible('#worda')); time.sleep(3); c('  … and does not come back by itself', word(r) is not None and until(lambda: button(B, 'OFFICE-PC') == 'Connect', 5), button(B, 'OFFICE-PC')); c('  … nobody controls it any more', A.s.log('sign')[-1] is None); r.click('#worda'); c('  … only if somebody wants that', until(lambda: word(r) is None and r.evaluate("live"), 6), word(r))
    row(A.g, 'DEPOT-PC').locator('[data-do=cut]').click(); c('the same from the list over there', until(lambda: word(r) and word(r)[0] == says(r, 'endT'), 5), word(r)); row(B.g, 'OFFICE-PC').locator('[data-do=connect]').click(); c('"Connect" in the list brings back the window that is still there', until(lambda: word(r) is None and r.evaluate("live"), 6), word(r))
    # it is off for a while
    A.off(); c('Cookimote is closed over there: it looks for it', until(lambda: word(r) and word(r)[0] == says(r, 'again'), 12), word(r)); A.on_again(); c('  … and is back as soon as that one is', until(lambda: word(r) is None and r.evaluate("live"), 40), word(r))
    for do, k in (('sleep', 'sleepT'), ('restart', 'againT'), ('off', 'shutT')):
        A.s.set(tired=0); r.evaluate("d=>send(JSON.stringify({t:'power',do:d}))", do); c(f'{do}: it says so', until(lambda: word(r) == [says(r, k, 'OFFICE-PC'), says(r, 'comesB'), ''], 12), word(r)); c('  … and is back by itself', until(lambda: word(r) is None and r.evaluate("live"), 40), word(r))
    # no longer paired
    menu(A.g, 'DEPOT-PC', 'remove'); A.g.click('.dev .pop [data-do=remove].sure') if A.g.is_visible('.dev .pop [data-do=remove].sure') else None; c('the pairing is removed over there: it says so', until(lambda: word(r) == [says(r, 'goneT'), says(r, 'goneB', 'OFFICE-PC'), ''], 8), word(r)); c('  … and the row is gone here', until(lambda: not B.pcs(), 6), B.pcs()); fine(w, r); w.end()

def third(pw):
    """A second PC wants to go where one is already."""
    w = Two(pw); A, B = w.A, w.B; C = w.third(); w.pair(); w.pair(A, C); w.pair(B, C); r = B.connect('OFFICE-PC')
    row(C.g, 'OFFICE-PC').locator('[data-do=connect]').click(); until(lambda: C.s.log('far'), 4); d = next(d for d in C.pcs() if d['name'] == 'OFFICE-PC'); x = C.opens(d['id'], wait=False); c('somebody is there: the list says who', until(lambda: rowof(C, 'OFFICE-PC')[1] == 'Controlled by DEPOT-PC', 8), C.rows()); c('  … nobody has seen the window', not any(isinstance(l, dict) and l.get('do') == 'show' for l in C.s.log())); x.close(); c('  … and the session goes on', r.evaluate("live") and word(r) is None)
    y = C.connect('OFFICE-PC', take=True); c('taken over: the window of the first one says by whom', until(lambda: word(r) == [says(r, 'takenT', 'STUDIO-PC'), '', says(r, 'rejoin')], 6), word(r)); c('  … the sign as well', until(lambda: A.s.log('sign')[-1] == 'STUDIO-PC', 4), A.s.log('sign')); time.sleep(3); c('  … and it does not come back by itself', word(r) is not None and y.evaluate("live"))
    r.click('#worda'); c('"Reconnect": it says who is there', until(lambda: word(r) and word(r)[0] == says(r, 'dBusy', 'STUDIO-PC'), 8), word(r)); time.sleep(4); c('  … without trying again and again', word(r)[0] == says(r, 'dBusy', 'STUDIO-PC') and y.evaluate("live"))
    # who controls another one is not controlled
    row(B.g, 'STUDIO-PC').locator('[data-do=connect]').click(); d = next(d for d in B.pcs() if d['name'] == 'STUDIO-PC'); z = B.opens(d['id'], wait=False); c('one that controls another PC: the list says so', until(lambda: rowof(B, 'STUDIO-PC')[1] == 'Controlling another computer', 8), B.rows()); z.close()
    z = B.connect('STUDIO-PC', take=True); c('taken over: its own window says why it is over', until(lambda: word(y) and word(y)[0] == says(y, 'takenT', 'DEPOT-PC'), 6), word(y)); y.click('#worda'); c('  … and that it is controlled itself now', until(lambda: word(y) and says(y, 'fHere', 'DEPOT-PC') in word(y), 6), word(y)); fine(w, r, y, z); w.end()

PARTS = dict(begins=begins, picture=picture, mouse=mouse, keyboard=keyboard, held=held, states=states, third=third)
if __name__ == '__main__':
    for n in sys.argv[1:] or PARTS:
        print(n)
        with sync_playwright() as pw: PARTS[n](pw)
    c.end()
