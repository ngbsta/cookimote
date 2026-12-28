"""The main window: every state in all languages (or those given: de fr), in every size it can have. A TV at 200% leaves less room than it wants. COOKIMOTE_SKIN chooses the theme; a folder as argument gets the pictures.
What the PC would tell the window is made up here. Two PCs that really pair and connect are in test_pairing.py."""
from common import *
from test_contrast import pale
import re, sys
AUDIT = open(os.path.join(HERE, 'audit.js')).read()
ALL = sorted(f[:-5] for f in os.listdir(os.path.join(ROOT, 'web', 'lang')))
LANGS = [a for a in sys.argv[1:] if a in [*ALL, 'long']] or LAID
OUT = next((a for a in sys.argv[1:] if os.path.isdir(a)), None)
ONLY = next((a for a in sys.argv[1:] if a not in ALL and not os.path.isdir(a)), '')
SIZES = [(900, 700), (900, 600), (720, 585), (720, 470), (660, 440)]
# The page keeps its socket to itself. The tests want to cut it off, so that nothing the PC says gets in the way of what they show.
HOLD = "(W=>{window.WebSocket=function(...a){return window.ws=new W(...a)}})(WebSocket)"
# Plain writes in whatever letters a PC has. COOKIMOTE_FONT puts others in their place, "DejaVu Sans" for example is wider than those of Windows.
FONT = f"html.plain body{{font-family:'{os.environ['COOKIMOTE_FONT']}'!important}}" if 'COOKIMOTE_FONT' in os.environ else ''
# Names as people give them, some of them too long for any place.
SOFA, LIVING, GRAN, DEPOT = 'Wohnzimmer-iPad der Kinder', '居間のタブレットとキーボード', 'Büyükannemin telefonu 👵🏻', 'DESKTOP-7K2QF9L-Werkstatt'
FILE = 'Projektunterlagen_final_v7_wirklich_final_(2)_überarbeitet.docx'
BASE = '''(o => {
  ws.onmessage = null;
  const ago = h => Date.now() - h * 36e5, D = (id, name, more) => ({ id, name, tablet: false, on: false, pc: false, seen: ago(1), ...more });
  const all = { ph: D('ph', 'iPhone'), pc: D('pc', 'Dizüstü', { pc: true, seen: ago(5) }), dp: D('dp', '%DEPOT%', { pc: true, seen: ago(30) }), tb: D('tb', '%SOFA%', { tablet: true, seen: ago(80) }), gr: D('gr', '%GRAN%', { seen: ago(400) }), jp: D('jp', '%LIVING%', { tablet: true, seen: ago(9000) }) };
  Object.assign(st, { devices: (o.devices || []).map(k => all[k]), phones: (o.here || []).map(k => ({ id: k, name: all[k].name, ms: 4, live: false, pc: all[k].pc })), desk: o.desk || {}, late: !!o.late, local: !!o.local, power: null, wall: 'ok', net: 'ok', row: true, tip: 'shift', auto: true,
    remote: { up: true, soon: false, old: false, ask: null }, sends: [], came: [], ask: null, code: { d: '482913', left: 170 } }, o.more || {});
  st.devices.forEach(d => { d.on = st.phones.some(p => p.id === d.id); });
  busy_ = !!o.said; asks_ = o.mine ? { head: t('pairT', o.mine), sub: t('pairB', o.mine), n: '4829', yes: t('agree'), no: t('refuse'), go() {} } : null;
  document.activeElement.blur();
  sure.of = '';
  devices.closeMenu(); deep.close();
  tab = o.tab || 'devs';
  adding.cancel(); adding.done();
  render();
  if (o.add) $('addb').click();
  for (const [k, v] of Object.entries(o.seen || {})) devices.said(k, v);
  for (const [id, why, who] of o.fails || []) devices.failed({ id, why, who });
  if (o.added) adding.mated(o.added);
  $('kod').value = o.typed || '';
  if (o.said) $('addw').textContent = t(...o.said);
  $('addw').className = o.said && !o.calm ? 'bad' : '';
  fitted = '';
  fit();
  for (const s of o.click || []) document.querySelector(s).click();
  $('dropz').hidden = !o.drop;
  return true;
})'''
HOOKS = '''(() => {
  window.busy_ = false; window.asks_ = null;
  const b = adding.busy, q = adding.question;
  adding.busy = () => busy_ || b(); adding.question = () => asks_ || q();
  return true;
})()'''
for k, v in (('SOFA', SOFA), ('LIVING', LIVING), ('GRAN', GRAN), ('DEPOT', DEPOT)): BASE = BASE.replace(f'%{k}%', v)
NUM = dict(number='482913605', off=False)
MANY = ['ph', 'pc', 'dp', 'tb']
def ask(**k): return dict(remote=dict(up=True, soon=False, old=False, ask=dict(name=GRAN, tablet=False, n='4829', **k)))
def send(i, s, p=0, on=True, n=1): return dict(id=f's{i}', at=1.7982e12 - i * 6e5, to=SOFA if i % 2 else 'iPhone', tablet=True, on=on, n=n, name=FILE, size=4e6, s=s, p=p)
# Nobody can read letters that are smaller than this from where one sits.
TINY = """[...document.querySelectorAll('#pc *')].filter(e => e.checkVisibility() && [...e.childNodes].some(n => n.nodeType === 3 && n.data.trim()) && parseFloat(getComputedStyle(e).fontSize) < 11.9)
  .map(e => 'letters too small: ' + (e.id || e.className || e.tagName) + ' ' + getComputedStyle(e).fontSize)"""
def dot(i): return f'.dev:nth-of-type({i}) [data-do=menu]'
STATES = {
    'shared folders': dict(tab='files', more=dict(shares=[{'id': 'videos', 'on': True}, {'id': 'music', 'on': True}, {'id': 'pictures', 'on': False}, {'id': 'downloads', 'on': False}, {'id': 'a1', 'on': True, 'name': 'Holidays and other things from the year 2026', 'path': 'D:\\Archive\\Pictures of the family\\Holidays and other things from the year 2026'}, {'id': 'b2', 'on': False, 'name': 'E:', 'path': 'E:\\'}]), click=['#shareb']),
    # what stands above
    'nobody yet': dict(),
    'nobody here': dict(devices=MANY),
    'before the code': dict(more=dict(qr=None, code=None)),
    'connected': dict(devices=MANY, here=['ph'], seen=dict(pc='here')),
    'five connected': dict(devices=MANY + ['gr', 'jp'], here=['ph', 'tb', 'gr', 'jp', 'dp'], desk=dict(dp=dict(on='by'))),
    'a PC controls this one': dict(devices=MANY, here=['dp'], desk=dict(dp=dict(on='by'))),
    'adding, somebody is here': dict(devices=MANY, here=['ph'], add=1),
    'no code while nobody touches it': dict(devices=MANY, more=dict(code=None)),
    'no internet': dict(local=1),
    'the code is tried': dict(devices=MANY, typed='482 913', said=['pairing'], calm=1),
    'the other one has to say yes': dict(devices=MANY, typed='482 913', said=['pAsk'], calm=1),
    **{f'it says {k}': dict(devices=MANY, said=[k, 30]) for k in ('pWrong', 'pEmpty', 'pWait', 'pNo', 'pLate', 'pOwn', 'pNet', 'pHub', 'pDirect', 'pBroke', 'oldPc', 'newPc', 'many')},
    'two PCs, the one that typed': dict(devices=MANY, mine=DEPOT),
    'two PCs, the one with the code': dict(devices=MANY, more=ask(pc=True)),
    'device added': dict(devices=MANY, added='dp'),
    'a phone asks': dict(devices=MANY, more=ask()),
    'a removed phone asks': dict(devices=MANY, here=['ph'], more=ask(back=True)),
    'a new network': dict(devices=MANY, more=dict(net='ask')),
    'firewall': dict(devices=MANY, more=dict(wall='blocked')),
    'network not trusted': dict(devices=MANY, more=dict(net='no')),
    'network not trusted, connected': dict(devices=MANY, here=['ph'], more=dict(net='no')),
    'no longer safe': dict(devices=MANY, more=dict(remote=dict(up=True, soon=False, old=True, ask=None))),
    'no longer safe, connected': dict(devices=MANY, here=['ph', 'tb'], more=dict(remote=dict(up=True, soon=False, old=True, ask=None))),
    'shutting down': dict(devices=MANY, more=dict(power=dict(do='timer', left=5100000))),
    'shutting down, connected': dict(devices=MANY, here=['ph'], more=dict(power=dict(do='timer', left=5100000))),
    'going to sleep, while it asks': dict(devices=MANY, here=['ph'], more=dict(power=dict(do='sleep', left=9000), **ask())),
    'which device?': dict(devices=MANY, here=['ph', 'tb'], more=dict(ask=dict(n=12, name=FILE, to=[dict(id='ph', name='iPhone', on=True), dict(id='tb', name=SOFA, tablet=True, on=True), dict(id='gr', name=GRAN, on=False)]))),
    'which device, PCs as well?': dict(devices=MANY, here=['ph'], more=dict(ask=dict(n=1, name=FILE, to=[dict(id='ph', name='iPhone', on=True), dict(id='pc', name=DEPOT, pc=True, on=False, seen=1.798201e12), dict(id='p2', name='OFFICE-PC', pc=True, on=True)]))),
    'no device to send to': dict(more=dict(ask=dict(n=1, name=FILE, to=[]))),
    'files are held over it': dict(devices=MANY, here=['ph'], drop=1),
    # the rows of the devices
    'menu': dict(devices=MANY, here=['ph'], click=[dot(1)]),
    'menu of a PC': dict(devices=MANY, here=['ph'], click=[dot(3)]),
    'remove it?': dict(devices=MANY, here=['ph'], more=dict(late=True, **NUM), click=[dot(2), '.pop [data-do=remove]']),
    'a new name': dict(devices=MANY, here=['ph'], click=[dot(2), '.pop [data-do=rename]']),
    'connecting': dict(devices=MANY, here=['ph'], seen=dict(pc='here'), desk=dict(pc=dict(on='calls'))),
    'in session': dict(devices=MANY, here=['ph'], desk=dict(pc=dict(on='of', ms=6))),
    'taken': dict(devices=MANY, fails=[['pc', 'busy', DEPOT], ['dp', 'managing']]),
    'take it?': dict(devices=MANY, fails=[['pc', 'busy', DEPOT]], click=['[data-do=take]']),
    **{f'not connected: {k}': dict(devices=MANY, here=['ph'], fails=[['pc', k, DEPOT], ['dp', k, 'Ofis']]) for k in ('away', 'net', 'hub', 'busy', 'direct', 'oldPc', 'oldPhone', 'here', 'same')},
    'remove them all?': dict(devices=MANY, more=dict(late=True), click=['[data-do=forget]']),
    # the files
    'no files yet': dict(devices=MANY, here=['ph'], tab='files'),
    'files': dict(devices=MANY, here=['ph'], tab='files', more=dict(sends=[send(0, 'go', .423), send(1, 'wait'), send(2, 'wait', on=False), send(3, 'come'), send(4, 'there', 1)], came=[dict(id='c', name='IMG_4127.jpg', at=1.798201e12, **{'from': GRAN})])),
    'files that did not go': dict(devices=MANY, here=['ph'], tab='files', more=dict(sends=[send(i, s, n=1 + 11 * (i % 2)) for i, s in enumerate(('left', 'refused', 'gone', 'changed', 'cloud'))])),
    'files for another PC': dict(devices=MANY, here=['ph'], tab='files', more=dict(sends=[dict(send(0, 'go', .423), pc=True, to=DEPOT), dict(send(1, 'wait'), pc=True, to=DEPOT), dict(send(2, 'wait', on=False), pc=True, to=DEPOT), dict(send(3, 'full'), pc=True, to=DEPOT)])),
    # the settings
    'settings': dict(devices=MANY, here=['ph'], tab='set', more=dict(log=[dict(id=i, a=a, t=1.7982e12, n=1) for i, a in (('phone-on', ['iPhone']), ('pc-new', [DEPOT]), ('far-strict', [GRAN]), ('open-failed', ['spotify']), ('started', ['3.3.0']))])),
    'themes': dict(devices=MANY, here=['ph'], tab='set', click=['#worn']),
    'the number': dict(devices=MANY, here=['ph'], add=1, more=NUM),
    'the number, nobody here': dict(more=NUM),
    'no password': dict(devices=MANY, add=1, more=dict(number='482913605', off=True)),
    **{f'the number, it says {k}': dict(devices=MANY, more=NUM, said=[k, 30]) for k in ('numShort', 'numOwn', 'numWord', 'numBadS', 'pHub', 'pDirect', 'many')},
    'the password': dict(devices=MANY, here=['ph'], tab='set', more=NUM, click=['#passb']),
    'the password is off': dict(devices=MANY, here=['ph'], tab='set', more=dict(number='482913605', off=True), click=['#passb']),
    'languages': dict(devices=MANY, here=['ph'], tab='set', click=['#lang']),
}
def code(g, s, c):
    """The QR code can be read, says where to go and carries a ticket behind the #, which no server gets to see. The digits stand below it."""
    import cv2
    p = tempfile.mktemp('.png')
    g.locator('#mine .qrc').screenshot(path=p)
    d = next((d for d in (q().detectAndDecode(cv2.imread(p))[0] for q in (cv2.QRCodeDetector, cv2.QRCodeDetectorAruco)) if d), '')
    os.unlink(p)
    c('the QR code can be read', d == s.info['link'], (d, s.info['link']))
    c('  … with a ticket behind the #', re.search(r'#t=\w+', d or ''), d)
    c('six digits beside it', until(lambda: re.search(r'\d{3} \d{3}$', g.inner_text('#dig6'))), g.inner_text('#dig6'))
def clicks(g, c):
    """themes.ps1 clicks on these places on a real Windows, with a real mouse."""
    s = open(os.path.join(HERE, 'windows', 'themes.ps1'), encoding='utf-8').read()
    set_, worn, card, back = [(int(x) if x.isdigit() else 0, int(y) if y else 700 - int(low)) for x, y, low in re.findall(r'Point\(\$h, (\d+|\$at\[\$n\]), (?:(\d+)|\(\$y - (\d+)\)), \$true\)', s)][:4]
    at = {k: int(v) for k, v in re.findall(r'(\w+) = (\d+)', re.search(r'\$at = @\{([^}]*)', s)[1])}
    hit = lambda x, y, sel: g.evaluate('([x, y, s]) => { const e = document.elementFromPoint(x, y); return !!(e && e.closest(s)); }', [x, y, sel])
    c('the places that themes.ps1 clicks on: the settings', hit(*set_, '#t-set')); g.click('#t-set'); g.wait_for_timeout(200)
    c('  … the row with the theme', hit(*worn, '#worn')); g.click('#worn'); g.wait_for_timeout(500)
    c('  … every theme', all(hit(x, card[1], f'[data-look={k}]') for k, x in at.items()), at); c('  … and the way back', hit(*back, '#deepx')); g.click('#deepx'); g.click('#t-devs')
def main():
    c = Check()
    seen = {}
    with sync_playwright() as pw:
        b = pw.chromium.launch(args=['--no-proxy-server'])
        for w, h in SIZES:
            with Server(2780 + THEMES.index(os.environ.get('COOKIMOTE_SKIN', 'milk'))) as s:
                g = b.new_page(viewport=dict(width=w, height=h), device_scale_factor=2)
                er = []
                g.on('pageerror', lambda e: er.append(str(e)))
                g.add_init_script(HOLD)
                g.goto(s.base + '/pc?t=' + s.info['pc'])
                g.wait_for_timeout(700)
                if h == 700: code(g, s, c); clicks(g, c)
                g.evaluate(HOOKS); g.evaluate(AUDIT)
                g.add_style_tag(content='*,*::before,*::after{animation-duration:.01s!important;animation-delay:0s!important;transition:none!important;caret-color:transparent!important}' + FONT)
                g.evaluate("window.first_=JSON.stringify(st);0")
                if 'long' in LANGS: g.evaluate(longest('window'))
                for lang in LANGS:
                    for name, o in STATES.items():
                        if ONLY not in name: continue
                        g.evaluate("l=>{ws.onmessage=null;st=JSON.parse(first_);st.lang=l;0}", 'en' if lang == 'long' else lang)
                        try: g.evaluate(BASE, o)
                        except Exception as x: c(f'{w}×{h} {lang} {name}', False, str(x)[:300]); continue
                        g.wait_for_timeout(60)
                        r = g.evaluate('audit(null)') + g.evaluate(TINY) + (pale(g, 2) if h == 700 and lang == LANGS[0] else [])
                        c.ok += not r; c.bad += bool(r)
                        for x in r: seen.setdefault(x, []).append(f'{w}×{h} {lang} {name}')
                        if OUT: g.screenshot(path=f'{OUT}/{h}-{lang}-{name.replace(":", "").replace("?", "").replace(" ", "-")}.png')
                c(f'{w}×{h}: no errors in the page', not er, er[:3])
                g.close()
        b.close()
    for x, l in sorted(seen.items(), key=lambda i: -len(i[1])): print(f'{len(l):3} {x}   ({"; ".join(l[:3])}{" …" if len(l) > 3 else ""})')
    c.end()
if __name__ == '__main__': main()
