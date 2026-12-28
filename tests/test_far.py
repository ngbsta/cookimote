"""The window with the screen of another PC: every state in all languages (or those given: de fr), in every size it can have. COOKIMOTE_SKIN chooses the theme; a folder as argument gets the pictures.
There is no other PC here, everything is made up in the page. Two PCs that really are connected are in test_session.py."""
from common import *
from test_contrast import pale
import re, sys
FONT = f"html.plain body{{font-family:'{os.environ['COOKIMOTE_FONT']}'!important}}" if 'COOKIMOTE_FONT' in os.environ else ''      # see test_window.py
AUDIT = open(os.path.join(HERE, 'audit.js')).read()
ALL = sorted(f[:-5] for f in os.listdir(os.path.join(ROOT, 'web', 'lang'))); LANGS = [a for a in sys.argv[1:] if a in [*ALL, 'long']] or LAID
OUT = next((a for a in sys.argv[1:] if os.path.isdir(a)), None); ONLY = next((a for a in sys.argv[1:] if a not in ALL and not os.path.isdir(a)), '')
SIZES = [(1120, 674), (700, 440), (484, 310)]; WHOLE = (1920, 1080)
LONG, SHORT, FILE = 'DESKTOP-7K2QF9L-Werkstatt Nord', 'Dizüstü', 'Projektunterlagen_final_v7_wirklich_final_(2)_überarbeitet.docx'      # a name has 30 letters at most
BASE = '''(o => {
  const M = (w, h, name) => ({ w, h, name, main: false });
  if (!window.first_) { window.first_ = true; send = () => {}; tryAgain = connect = () => {}; const c = $$('canvas', $('plane'))[0]; c.style.background = 'linear-gradient(160deg,#7fb6c4,#2f6f86 45%,#d7c19a 46%,#8f7a55)'; }
  seen = true; offer.take = false;
  info = { mons: Array.from({ length: o.mons || 1 }, (_, i) => M(1920, 1080, 'M' + i)), favs: [], addr: [] };
  HEARS.name({ name: o.name || '%SHORT%' });
  HEARS.rim({ v: o.whole ? 0 : 5 });
  live = !o.off; heard = performance.now() + 1e9;
  $('note').hidden = $('menu').hidden = true;
  $('far').className = o.whole ? 'full' + (o.peeks ? ' peeks' : '') : '';
  $('tip').hidden = !o.tip;
  $('dropz').hidden = !o.drop;
  says.shut(''); says.blind('');
  says.state('on');
  if (o.off) { const p = performance.now; if (o.late) performance.now = () => p.call(performance) - 20000; says.state('wait', ''); performance.now = p; says.state(...o.off); }
  bar.delay(o.off ? 0 : 6);
  if (o.shut) says.shut(o.shut);
  if (o.blind) says.blind(o.blind);
  if (o.note) says.note(...(o.note === true || o.note === 1 ? ['barred'] : o.note));
  stage.fit();
  on.sound(o.mute ? { no: 'pack' } : {});
  if (o.menu) $('optb').click();
  if (o.ask) { says.ask(); $('worda').disabled = $('wordn').disabled = false; } else $('wordn').click();
  bar.render();
  return true;
})'''.replace('%SHORT%', SHORT)
def off(why, late=False, **k): return dict(off=['off', why, k], late=late)
STATES = {
    'connected': dict(), 'a long name and four monitors': dict(name=LONG, mons=4), 'options': dict(menu=True, mons=2), 'options, and no sound': dict(menu=True, mute=True), 'a window of an administrator': dict(note=True),
    'the clipboard goes over': dict(note=['clipGoes']), 'files on it': dict(note=['clipFiles']), 'too much on it': dict(note=['clipBig', ['20.4 MB']]), 'it did not get there': dict(note=['clipNo']), 'it did not get here': dict(note=['clipNoIn']),
    'files are held over it': dict(drop=True), 'a file goes': dict(note=['fGo', [FILE]]), 'a file is there': dict(note=['fThere', [FILE]]), 'a file did not go': dict(note=['fBad', [FILE]]),
    'a secret from there': dict(note=['secIn', [], dict(k='secInY')]), 'a secret from here': dict(ask=True),
    'it looks for it': dict(off=['wait', '']), 'locked': dict(shut='lock'), 'Windows asks': dict(shut='ask'), 'no screen': dict(blind='none'), 'no picture': dict(blind='other'),
    **{f'gone for {k}': off(k) for k in ('sleep', 'shut', 'again')}, 'ended over there': off('ended'), 'taken': off('taken', who=LONG), 'no longer paired': off('gone'), 'somebody is there': off('busy', who=LONG), 'it controls one itself': off('managing'),
    **{f'not there {k}': off(k, True, **({'who': LONG} if k in ('here', 'same') else {})) for k in ('away', 'net', 'hub', 'busy', 'direct', 'oldPc', 'oldPhone', 'here', 'same')}, 'a long name, asleep': dict(off('sleep'), name=LONG),
}
IN_WHOLE = {'whole, the first time': dict(whole=1, tip=1), 'whole': dict(whole=1), 'whole, with the bar': dict(whole=1, peeks=1, mons=2, name=LONG), 'whole, with options': dict(whole=1, peeks=1, mons=2, menu=1, mute=True), 'whole, it looks for it': dict(whole=1, off=['wait', '']), 'whole, an administrator': dict(whole=1, note=1), 'whole, a secret': dict(whole=1, ask=True)}
# However long the name of a PC is and however many monitors it has, the button that closes the window stays in it.
GONE = "(b => b.width && (b.right > innerWidth + 1 || b.left < 0) ? ['the button that closes it is outside'] : [])($('bye').getBoundingClientRect())"
TINY = """[...document.querySelectorAll('#far *')].filter(e => e.checkVisibility() && [...e.childNodes].some(n => n.nodeType === 3 && n.data.trim()) && parseFloat(getComputedStyle(e).fontSize) < 11.9)
  .map(e => 'letters too small: ' + (e.id || e.className || e.tagName) + ' ' + getComputedStyle(e).fontSize)"""
def main():
    c = Check(); seen = {}
    with sync_playwright() as pw:
        b = pw.chromium.launch(args=['--no-proxy-server'])
        with Server(2790 + THEMES.index(os.environ.get('COOKIMOTE_SKIN', 'milk'))) as s:
            for (w, h), states in [*[(z, STATES) for z in SIZES], (WHOLE, IN_WHOLE)]:
                g = b.new_page(viewport=dict(width=w, height=h), device_scale_factor=1); er = []; g.on('pageerror', lambda e: er.append(str(e)))
                g.goto(s.base + '/far?t=' + s.info['pc'] + '&far=nobody'); g.wait_for_timeout(500); g.evaluate(AUDIT)
                g.add_style_tag(content='*,*::before,*::after{animation-duration:.01s!important;animation-delay:0s!important;transition:none!important}#tip{animation:none!important}' + FONT)
                if 'long' in LANGS: g.evaluate(longest('remote'))
                for lang in LANGS:
                    g.evaluate("async l => { await bringWords(l); LANG = l; document.documentElement.lang = l; paint(); }", 'en' if lang == 'long' else lang)
                    for name, o in states.items():
                        if ONLY not in name: continue
                        try: g.evaluate(BASE, o)
                        except Exception as x: c(f'{w}×{h} {lang} {name}', False, str(x)[:300]); continue
                        g.wait_for_timeout(50); r = [x for x in g.evaluate('audit(null)') if not re.match(r'too small: button "\d" (30|26)×27', x)] + g.evaluate(TINY) + g.evaluate(GONE) + (pale(g, 1) if w in (1120, 1920) and lang == LANGS[0] else []); c.ok += not r; c.bad += bool(r)
                        for x in r: seen.setdefault(x, []).append(f'{w}×{h} {lang} {name}')
                        if OUT: g.screenshot(path=f'{OUT}/{w}-{lang}-{name.replace(",", "").replace(" ", "-")}.png')
                c(f'{w}×{h}: no errors in the page', not er, er[:3]); g.close()
        b.close()
    for x, l in sorted(seen.items(), key=lambda i: -len(i[1])): print(f'{len(l):3} {x}   ({"; ".join(l[:3])}{" …" if len(l) > 3 else ""})')
    c.end()
if __name__ == '__main__': main()
