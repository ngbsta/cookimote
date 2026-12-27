"""The pictures of the themes in the window on the PC: what the phone looks like in each of them. Needs a program that has been built, and Playwright.
    python3 design/make_previews.py            writes web/themes/*/preview.webp, 372 pixels wide"""
import io, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'tests'))
from common import *
from PIL import Image
with sync_playwright() as pw:
    b = pw.chromium.launch(args=['--no-proxy-server', '--disable-features=LocalNetworkAccessChecks,PrivateNetworkAccessChecks'])
    with Server(2990) as s:
        for t in THEMES:
            s.wear(t)
            p = Phone(pw, s, size=dict(width=375, height=808), safe=dict(top=24, left=0, bottom=20, right=0), lang='en-US', scale=2, browser=b).on()
            p.until(f"SKIN === '{t}'")
            p.wait(1500)
            p.ev('closeSheet()')
            p.wait(700)
            i = Image.open(io.BytesIO(p.g.screenshot())).convert('RGB').resize((372, 802), Image.LANCZOS)
            i.save(os.path.join(ROOT, 'web', 'themes', t, 'preview.webp'), quality=72, method=6)
            print(t, os.path.getsize(os.path.join(ROOT, 'web', 'themes', t, 'preview.webp')))
            p.close()
    b.close()
