"""The screens of a phone as an app would hold them: page.py FILE. They are the ones that the program gives to every phone, unchanged. In front of them stand the core and the four parts that a platform brings
(app.js), so nothing here has to come from the PC or from the little page. COOKIMOTE_EXE is the program."""
import gzip, json, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)); TESTS = os.path.dirname(os.path.dirname(HERE)); sys.path.insert(0, TESTS)
from common import OPEN, Server
CORE = ('seal', 'call', 'known', 'code', 'far')
def make(to):
    with Server(2705) as s: h = OPEN.open(s.base + '/').read(); h = (gzip.decompress(h) if h[:2] == b'\x1f\x8b' else h).decode()
    screens = re.findall(r'<script>(.*?)</script>', h, re.S); page = re.sub(r'<script>.*?</script>|<meta http-equiv="Content-Security-Policy"[^>]*>|<link [^>]*rel="(?:manifest|apple-touch-icon|icon)"[^>]*>', '', h, flags=re.S)
    # The two files that ask the browser for things come with the screens. What an app does itself takes the place of what stands in there.
    at = '/* ---- the way to the PC over the home network ----'; assert sum(c.count(at) for c in screens) == 1; screens = [c.replace(at, 'Object.assign(host, HOST); Object.assign(store, STORE);\n' + at) for c in screens]
    core = ''.join(open(os.path.join(TESTS, '..', 'web', 'core', n + '.js'), encoding='utf-8').read() for n in CORE); door = open(os.path.join(TESTS, '..', 'door', 'browser.js'), encoding='utf-8').read(); pcs = re.search(r'const store = \{.*?\n\};\n', door, re.S)[0]
    js = "(() => {\n'use strict';\n" + pcs + core + open(os.path.join(HERE, 'app.js'), encoding='utf-8').read().replace('SCREENS)', json.dumps(screens, ensure_ascii=False).replace('</', '<\\/') + ')') + '\nwindow.HOST = HOST; window.STORE = STORE;\n})();'
    os.makedirs(os.path.dirname(os.path.abspath(to)), exist_ok=True); open(to, 'w', encoding='utf-8').write(page.replace('</body>', '<script src="kept.js"></script><script>' + js + '</script></body>')); print('made', to, os.path.getsize(to) // 1024, 'KB')
if __name__ == '__main__': make(sys.argv[1])
