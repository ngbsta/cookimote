"""The letters of the small sign that Windows draws and no browser (src/win/sign.rs): make_letters.py FOLDER
Windows cannot read those of the pages: they are packed for the web, and hold every weight at once. So this takes the fonts as their makers publish them (github.com/google/fonts: ofl/gabarito, ofl/jost,
ofl/jersey10) out of FOLDER, leaves one weight and the Latin letters, and gives each a name of its own, so that none of them is mixed up with one that is installed. Needs fonttools."""
import os, sys
from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
WEB = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'web', 'themes')
LATIN = [*range(0x20, 0x7f), *range(0xa0, 0x180), *range(0x218, 0x21c), 0x1e9e, *range(0x2013, 0x201f), 0x2026, 0x20ac]
# The pixels of Jersey 10 are 150 units wide. With 1500 units to a size, a size of 20 makes them exactly 2 wide.
FONTS = dict(milk=('Gabarito[wght].ttf', 560, None), oven=('Jost[wght].ttf', 600, None), pixel=('Jersey10-Regular.ttf', None, 1500))

for theme, (file, weight, units) in FONTS.items():
    f = TTFont(os.path.join(sys.argv[1], file))
    if weight: f = instantiateVariableFont(f, {'wght': weight})
    o = subset.Options(); o.layout_features = []; o.hinting = False; o.glyph_names = False; o.notdef_outline = True; o.name_IDs = [0, 13, 14]; o.drop_tables += ['STAT', 'gasp', 'DSIG', 'meta', 'MVAR', 'avar']
    s = subset.Subsetter(o); s.populate(unicodes=LATIN); s.subset(f)
    if units: f['head'].unitsPerEm = units
    name = 'Cookimote ' + theme
    for i, t in ((1, name), (2, 'Regular'), (3, name + ' for the sign'), (4, name), (6, name.replace(' ', '-'))): f['name'].setName(t, i, 3, 1, 0x409)
    # A line is as high as in a browser, and nothing makes the letters bolder than they are.
    w = f['OS/2']; w.usWinAscent, w.usWinDescent = f['hhea'].ascent, -f['hhea'].descent; w.usWeightClass = 400; w.fsSelection = 0x40; f['head'].macStyle = 0
    out = os.path.join(WEB, theme, 'fonts', 'sign.ttf'); os.makedirs(os.path.dirname(out), exist_ok=True); f.save(out)
    have = set(f.getBestCmap()); print(theme, os.path.getsize(out), 'bytes, not in it:', ''.join(chr(c) for c in LATIN if c not in have))
