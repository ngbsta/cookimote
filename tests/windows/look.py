"""Looks into the pages of a program's windows, by the door that Chromium has for that (see Pc.start in far.py). A tool like Playwright is no help here: it holds every new page back until it has had
its turn, and makes every page believe that it always has the keyboard."""
import json, os, re, sys, time, urllib.request
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from client import Ws
class Page:
    def __init__(s, port, id): s.w = Ws('127.0.0.1', port, path='/devtools/page/' + id, auth=False); s.w.s.settimeout(15); s.id, s.n, s.errors = id, 0, []; s.ask('Runtime.enable')
    def ask(s, what, **k):
        s.n += 1; s.w.send(json.dumps(dict(id=s.n, method=what, params=k)))
        while True:
            v = s.w.json()
            if v.get('method') == 'Runtime.exceptionThrown': d = v['params']['exceptionDetails']; s.errors.append((d.get('exception') or {}).get('description') or d['text']); print('      in the page:', s.errors[-1][:300])
            if v.get('id') == s.n: return v
    def evaluate(s, js, arg=None):
        """What an expression gives, or a function that is called with `arg`."""
        if re.match(r'\s*(async\s+)?(\([\w\s,]*\)|\w+)\s*=>', js): js = f'({js})({json.dumps(arg)})'
        v = s.ask('Runtime.evaluate', expression=js, returnByValue=True, awaitPromise=True); r = v.get('result', {})
        if 'exceptionDetails' in r or 'error' in v: raise Exception(((r.get('exceptionDetails') or {}).get('exception') or {}).get('description') or str(v)[:300])
        return r['result'].get('value')
    def inner_text(s, sel): return s.evaluate('s => document.querySelector(s).innerText', sel)
    def click(s, sel): return s.evaluate('s => document.querySelector(s).click()', sel)
    def is_visible(s, sel): return s.evaluate("s => { const e = document.querySelector(s), b = e && e.getBoundingClientRect(); return !!e && b.width > 0 && b.height > 0 && getComputedStyle(e).visibility !== 'hidden'; }", sel)
def pages(port):
    """Address and number of every page that is open."""
    try: return [(t['url'], t['id']) for t in json.load(urllib.request.urlopen(f'http://127.0.0.1:{port}/json/list', timeout=3)) if t['type'] == 'page']
    except OSError: return []
