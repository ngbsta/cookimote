"""The remotes that only this PC can fill: its programs, what is running, its monitors.  test_computer.py [programs] [tasks] [monitor] [looks]"""
import re, sys
from common import *
W = [[2 ** 53 + 1, 'Google Chrome', 'YouTube - Google Chrome', ''], [12, 'VLC', 'Die.Hard.mkv - VLC', ''], [13, 'Task Manager', 'Task Manager', 'admin windows'], [14, 'Notepad', '<b>list.txt - Notepad', 'min'], [15, 'Google Chrome', 'Mail - Google Chrome', ''], [16, 'Printer Tool', 'Printer Tool', 'hangs']]
def show(p, id): p.ev("id=>openBoard(id)", id); p.until(f"boards.said&&boards.said.id==='{id}'&&!!$('board').childElementCount"); p.wait(320)
items = lambda p: p.ev("$$('#board .b-item').filter(e=>!e.hidden).map(e=>e.querySelector('b').textContent)")
def said(p, id): return p.ev("id=>{const l=boards.said.rows.flatMap(r=>r.items||[]);return l.find(i=>i.text===id)}", id)
def open_(p, name): p.ev("n=>{const b=[...document.querySelectorAll('#board .b-item')].find(e=>e.querySelector('b').textContent===n);b.scrollIntoView({block:'center'});b.click()}", name); p.wait(250)
keys = lambda p: p.ev("$$('#board .b-more [data-b]').map(e=>e.dataset.b)")

def programs(p, s, c):
    names = ['Excel', 'Kodi', 'Çizim Aracı', 'chrome', 'VLC'] + [f'Tool {i:03}' for i in range(300)]
    s.set(programs=names); show(p, 'programs'); p.until("$$('#board .b-item').length===305"); l = items(p); c('all of them, by name', l[:3] == ['chrome', 'Çizim Aracı', 'Excel'] or l[:2] == ['chrome', 'Excel'], l[:4])
    n = len(s.log('icon')); c('pictures only of those that can be seen', 0 < n < 40, n); p.ev("$('board').scrollTop=4000"); p.wait(500); c('  … and more on the way down', len(s.log('icon')) > n); p.ev("$('board').scrollTop=0")
    p.ev("(()=>{const f=document.querySelector('#board [data-find]');f.value='cizim';f.oninput()})()"); c('found without the dots of its letters', items(p) == ['Çizim Aracı'], items(p)); p.ev("(()=>{const f=document.querySelector('#board [data-find]');f.value='nothing like that';f.oninput()})()"); c('nothing found: it says so', items(p) == [] and p.ev("getComputedStyle($$('.b-list')[0],'::after').content").startswith('"No program'))
    p.ev("(()=>{const f=document.querySelector('#board [data-find]');f.value='kodi';f.oninput()})()"); s.clear(); p.tap('#board .b-item:not([hidden])'); p.wait(300); c('a tap starts it, and only the PC knows how', s.log('open') == ['shell:AppsFolder\\Test.Kodi!App'] and 'AppsFolder' not in p.ev('JSON.stringify(boards.said)'), s.log())
    x, y = p.mid('#board .b-item:not([hidden])'); s.clear(); p.touch('touchStart', [(x, y)]); p.wait(700); p.touch('touchEnd', []); p.wait(500); c('held: it can become a favourite, and it is not started', p.g.inner_text('#ok') == 'Add to favourites' and s.log('open') == [], s.log()); p.tap('#ok'); p.wait(400); c('  … it is one', p.ev("info.favs.at(-1).url") == 'shell:AppsFolder\\Test.Kodi!App', p.ev('info.favs'))
    s.clear(); p.ev("act('Bprograms,open,../../cmd.exe');act('Bprograms,open,');act('Bprograms,open,shell:AppsFolder')"); p.wait(200); c('nothing starts that was not on the list', s.log('open') == [], s.log())

def tasks(p, s, c):
    s.set(wins=W); show(p, 'tasks'); c('one line for each program, with several windows too', items(p) == ['Google Chrome', 'VLC', 'Task Manager', 'Notepad', 'Printer Tool'], items(p)); c('what it takes', re.match(r'Processor 2%, memory 310 MB', said(p, 'Google Chrome')['small']) and 'GB' in said(p, 'Printer Tool')['small'] + said(p, 'Notepad')['small'], said(p, 'Notepad')); c('  … and all of them together', [m['v'] for m in p.ev("boards.said.rows[0].items")] == [18, 54])
    a = s.get()['loads']; time.sleep(3); n = s.get()['loads'] - a; c('asked once a second at most', 1 <= n <= 4, n); e = p.ev("(()=>{window.X=$('board').firstElementChild;return 1})()"); time.sleep(1.5); c('  … and the page is not made anew for that', p.ev("X.isConnected"))
    open_(p, 'Google Chrome'); c('two windows: each has its buttons', keys(p) == ['min', 'close', 'front', 'min', 'close'], keys(p)); s.clear(); p.ev("$$('#board .b-more [data-b=close]')[0].click()"); p.wait(400); c('a number that JavaScript cannot count arrives whole', s.log('win') == [[2 ** 53 + 1, 'close']], s.log()); c('  … the list follows', len(said(p, 'Google Chrome')['more']) == 1)
    open_(p, 'Task Manager'); c('a window of an administrator: only to the front', keys(p) == ['front'], keys(p)); open_(p, 'Notepad'); s.clear(); p.ev("$$('#board .b-more [data-b=close]')[0].click()"); p.wait(400); c('unsaved work: its program asks, and it stays', s.log('win') == [[14, 'close']] and 'Notepad' in items(p))
    s.set(mons=[[0, 0, 1920, 1080, 'TV'], [1920, 0, 2560, 1440, 'Desk']]); p.until("$$('#board .b-more [data-b=front]').length===1"); open_(p, 'VLC'); p.until("$$('#board .b-more [data-b=move]').length===1"); s.clear(); p.ev("$$('#board .b-more [data-b=move]')[0].click()"); p.wait(300); c('with a second monitor it can go there', s.log('win') == [[12, 'move']], s.log()); s.set(mons=[[0, 0, 1920, 1080, 'TV']])
    c('"End" only where nothing answers', [i['text'] for i in p.ev("boards.said.rows[1].items") if any(b['id'] == 'end' for w in i['more'] for b in w['buttons'])] == ['Printer Tool']); open_(p, 'Printer Tool'); s.clear(); p.tap('#board .b-more [data-b=end]'); p.wait(300); c('  … a short tap only says what would be lost', s.log('end') == [] and 'Unsaved work' in p.g.inner_text('#toast'), s.log()); p.tap('#board .b-more [data-b=end]', hold=1300); p.wait(400); c('  … held, it is ended', s.log('end') == ['Printer Tool'] and 'Printer Tool' not in items(p), s.log())
    s.clear(); p.ev("act('Btasks,end,12');act('Btasks,end,14');act('Btasks,end,13');act('Btasks,end,Notepad')"); p.wait(300); c('nothing else can be ended', s.log('end') == [], s.log()); s.set(wins=[[21, 'Explorer', 'Explorer', 'hangs windows']]); s.clear(); p.ev("act('Btasks,end,21')"); p.wait(300); c('  … a part of Windows least of all', s.log('end') == [] and not any(b['id'] == 'end' for b in (said(p, 'Explorer') or {'more': [{'buttons': []}]})['more'][0]['buttons']))
    p.ev('closeBoard()'); p.wait(900); a = s.get()['loads']; time.sleep(2); c('closed: nobody asks any more', s.get()['loads'] == a)

def monitor(p, s, c):
    L = lambda k: s.log(k); rows = lambda: p.ev("boards.said.rows.flatMap(r=>r.buttons||[]).map(b=>b.id)")
    s.set(light=[70], way='', modern=False); show(p, 'monitor'); c('one monitor: how bright it is, and off', rows() == ['dark'] and p.g.inner_text('.b-slide b') == '70%', rows()); x, y = p.mid('.b-slide .sl'); s.clear(); p.drag([(x, y, x - 60, y)], steps=30, ms=16); p.wait(400); l = L('light'); c('it follows the finger, not more often than a monitor can take', 2 <= len(l) <= 7 and l[-1][1] < 60, l); c('  … and ends where the finger did', f'{l[-1][1]}%' == p.g.inner_text('.b-slide b'), (l[-1], p.g.inner_text('.b-slide b')))
    s.clear(); p.ev("$$('#board [data-b=dark]')[0].click()"); p.tap('#board [data-b=dark]'); p.wait(200); c('off', 'dark' in s.log(), s.log())
    s.set(light=[70, 30], way='more', modern=True); p.wait(4600); c('two of them, on a PC that sleeps when they are dark: no such button', rows() == ['only', 'same', 'more', 'second'] and p.ev("boards.said.all") == ['Monitor 1', 'Monitor 2'], (rows(), p.ev('boards.said.all'))); p.ev("boards.choose('Monitor 2')"); p.until("boards.said.to==='Monitor 2'"); c('  … each has its own light', p.g.inner_text('.b-slide b') == '30%'); s.clear(); p.ev("act('Bmonitor,light,55')"); p.wait(200); c('  … that changes alone', L('light') == [[1, 55]], s.log())
    c('what is shown now is marked', p.ev("$$('#board [aria-pressed=true]').map(e=>e.dataset.b)") == ['more']); s.clear(); p.tap('#board [data-b=same]'); p.wait(400); c('duplicate', L('show') == ['same'] and 'stay' not in rows(), s.log())
    s.clear(); p.tap('#board [data-b=second]'); p.wait(500); c('only the second one: it wants to know whether that is good', L('show') == ['second'] and 'stay' in rows() and re.search(r'in 1\d seconds', p.g.inner_text('#board')), p.g.inner_text('#board')); p.ev('way.close();lost()') ; t = time.time(); ok = until(lambda: L('show') == ['second', 'same'], 17); c('  … nobody says so, the phone is gone even: back to what it was', ok and time.time() - t > 11, s.log())
    p.on(); show(p, 'monitor'); s.clear(); p.tap('#board [data-b=second]'); p.until("boards.said.rows.some(r=>(r.buttons||[]).some(b=>b.id==='stay'))"); p.wait(300); p.tap('#board [data-b=stay]'); time.sleep(16); c('  … somebody does: it stays', L('show') == ['second'] and 'stay' not in rows(), s.log())
    s.set(light=[], way='', modern=True); p.wait(4600); c('nothing of it can be done here: it says so', 'cannot be changed' in p.g.inner_text('#board'), p.g.inner_text('#board')); p.ev('closeBoard()')

def main():
    c = Check(); parts = [a for a in sys.argv[1:] if a in ('programs', 'tasks', 'monitor')] or ['programs', 'tasks', 'monitor']
    with sync_playwright() as pw:
        with Server(2738) as s:
            p = Phone(pw, s).on(); p.ev("closeSheet()")
            for k in parts: print('--', k, flush=True); globals()[k](p, s, c); p.wait(300)
            c('no errors in the page', not [e for e in p.errors if 'net::' not in e], p.errors[:3]); p.close()
    c.end()
if __name__ == '__main__': main()
