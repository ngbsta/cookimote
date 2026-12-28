"""On a real Windows: every button of every remote, whether the right key arrives in the right program. Part of pc.py.
A small window that writes down its keys (keys.cs) stands in for each program, under its name. Those that can be installed are tried themselves (real)."""
import glob, json, os, shutil, subprocess, time
from pc import check, until
here = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.dirname(os.path.dirname(here)); T = os.path.join(os.environ.get('RUNNER_TEMP', os.environ['TEMP']), 'remotes'); LOG = T + '\\keys.txt'
VK = dict(esc=27, tab=9, enter=13, back=8, space=32, left=37, up=38, right=39, down=40, home=36, end=35, pgup=33, pgdn=34, minus=109, plus=107, numlock=144, **{'del': 46, 'ins': 45, 'prtsc': 44}, **{f'f{i}': 111 + i for i in range(1, 13)})
PLACE = {'NumpadDivide': '135', 'NumpadMultiply': '37', 'NumpadSubtract': '4a', 'NumpadAdd': '4e', 'NumpadDecimal': '53', 'NumpadEnter': '11c', **{f'Numpad{i}': h for i, h in enumerate('52 4f 50 51 4b 4c 4d 47 48 49'.split())}}
def got(): return [l.split(',') for l in open(LOG).read().split()] if os.path.exists(LOG) else []
def same(step, l):
    if step[0] == '=': return len(l) == 1 and l[0][2] == PLACE[step[1:]]
    mods, key = step.split(',', 1); return len(l) == 1 and l[0][:2] == [''.join(c for c in 'cas' if c in mods), str(VK.get(key) or ord(key.upper()))]
def remotes(f):
    os.makedirs(T, exist_ok=True); r = subprocess.run([r'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe', '/nologo', '/target:winexe', '/out:' + T + '\\keys.exe', here + '\\keys.cs'], capture_output=True, text=True); check('the window that writes down its keys', r.returncode == 0, r.stdout[-300:])
    f.say({'t': 'boards', 'lang': 'en'}); n = 0
    for p in sorted(glob.glob(ROOT + '/remotes/*.json')):
        b = json.load(open(p, encoding='utf-8')); whom = [(x['name'], x) for x in b.get('programs', [])] + ([('whatever is in front', b)] if 'does' in b else [])
        for name, x in whom:
            does = x.get('does') or next(y for y in b['programs'] if y['name'] == x['like'])['does']; file = f"{T}\\{(x.get('exe') or ['chrome' if 'title' in x else 'anything'])[0]}.exe"; shutil.copy(T + '\\keys.exe', file)
            w = subprocess.Popen([file, (x.get('title') or [name])[0] + ' x', LOG]); time.sleep(1.5); f.say({'t': 'board', 'id': b['name']}); until(lambda: (f.last('board') or {}).get('id') == b['name'], 4); time.sleep(.6); bad = []
            for id, d in does.items():
                if isinstance(d, list) or d[0] in "@'" or 'w' in d.split(',')[0] or d in ('a,f4', ',prev', ',next', ',mute', ',prtsc', 'cs,esc'): continue      # those are for Windows itself or a player
                open(LOG, 'w').close(); f.say(f"B{b['name']},{id}"); until(lambda: got(), 1.5); time.sleep(.05); n += 1; l = got()
                if not same(d, l): bad.append((id, d, l))
            check(f"{b['name']}: {name}", not bad, bad); w.kill(); w.wait()
    f.say({'t': 'board', 'id': ''}); print('      buttons pressed:', n)
def real(f):
    """IrfanView itself: what it shows is in its title, and full screen has a window of its own."""
    import players; from PIL import Image; subprocess.run(['choco', 'install', 'irfanview', '-y', '--no-progress'], capture_output=True); exe = next(iter(glob.glob(r'C:\Program Files*\IrfanView\i_view*.exe')), None)
    if not exe: return print('      IrfanView could not be installed')
    for i, c in enumerate(('red', 'blue', 'green')): Image.new('RGB', (300, 100 + i), c).save(f'{T}\\pic{i}.png')
    w = subprocess.Popen([exe, T + '\\pic1.png']); title = lambda: next((x[3] for x in players.windows() if 'IrfanView' in x[3]), ''); check('IrfanView shows a picture', until(lambda: 'pic1' in title(), 15), title()); f.say({'t': 'board', 'id': 'photos'}); time.sleep(1); say = lambda k: (f.say('Bphotos,' + k), time.sleep(1))
    say('next'); check('  … the next one', 'pic2' in title(), title()); say('prev'); check('  … and back', 'pic1' in title(), title()); a = title(); say('zIn'); check('  … larger', title() != a, (a, title())); a = title(); say('zOut'); check('  … smaller', title() != a, (a, title())); w.kill()
