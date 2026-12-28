"""The menu and what is in it: favourites, the remotes, sending something to the PC. And the open windows, sleep, restart and shut down.  test_menu.py [parts…]"""
import glob, hashlib
from common import *
from client import Ws
def windows(p,s,c,L,T):
    """A window that Windows keeps the phone away from. What is done with the open windows is in test_computer.py."""
    W=[None,None,[13,'Task Manager','Task Manager','admin']]; W[0]=[11,'Google Chrome','YouTube - Google Chrome','']
    p.ev("closeSheet();go('pad')"); p.wait(500); s.set(wins=[W[0]]); p.tap('#clicks [data-b=l]'); p.wait(200); s.set(wins=[W[2],W[0]]); s.clear(); p.tap('#clicks [data-b=l]'); p.wait(600); c('a window of an administrator: the phone says why nothing happens',T('#toast').startswith('This window was opened as administrator') and p.ev("$('toast').classList.contains('go')"),T('#toast')); p.ev("$('toast').className=''"); p.tap('#clicks [data-b=l]'); p.wait(150); c('once is enough',p.ev("$('toast').className")==''); s.set(wins=[W[0],W[2]]); p.tap('#clicks [data-b=l]'); s.set(wins=[W[2],W[0]]); p.ev("act('kc,c')"); p.wait(200); c('again when it is in the way again, for keys too',p.ev("$('toast').classList.contains('go')")); p.ev("$('toast').querySelector('button').click()"); p.wait(400); c('and offers the others',p.until("boards.said&&boards.said.id==='tasks'&&$$('#board .b-item').length===2")); p.ev('closeBoard()'); s.set(wins=[]); p.wait(200)
OUT=lambda p:(lambda k=None:(p.wait(90),p.srv.log(k))[1],lambda q:p.ev(f"document.querySelector('{q}').textContent"),lambda q:(p.ev(f"document.querySelector('{q}').click()"),p.wait(120)))
def show(p,id): p.ev("id=>openBoard(id)",id); p.until(f"boards.said&&boards.said.id==='{id}'&&!!$('board').childElementCount"); p.wait(320)
def favourites(p,s,c):
    L,T,click=OUT(p); p.ev("openMenu()"); p.wait(350); F='#sheetb [data-fav]'; names=lambda:p.ev(f"$$('{F}').map(e=>e.textContent).join('|')"); kept=lambda:json.load(open(s.home+'/settings.json'))['favs']
    s.clear(); x,y=p.mid(F); p.touch('touchStart',[(x,y)]); p.wait(30); c('opens on release, not on touch',L('open')==[]); p.touch('touchEnd',[]); p.wait(150); c('favourite opens',L('open')==['https://www.youtube.com'],s.log()); c('says that it opened','YouTube' in T('#toast') and 'Opened' in T('#toast'),T('#toast'))
    click('#sheetb [data-m=add]'); p.wait(350); p.ev("$('fs').click()"); c('empty favourite is not saved',p.ev("document.activeElement.id")=='f1' and p.ev("app.classList.contains('sheet')")); p.ev("(()=>{$('f1').value='Film night';$('f2').value='mubi.com';$('f3').value='🍿';$('fs').click()})()"); p.wait(300); c('favourite is added, and the menu is there again',names()=='YouTube|Netflix|Steam|🍿Film night' and p.ev(f"$$('{F} use').map(e=>e.getAttribute('href')).join()")=='#i-tv,#i-film,#i-game',names()); c('kept on the PC',kept()[-1]=={'name':'Film night','icon':'🍿','url':'mubi.com'},kept()[-1])
    click('#sheetb [data-m=edit]'); click(f'{F}[data-fav="3"]'); p.wait(350); p.ev("$('fl').click()"); p.wait(200); p.ev("$('fl').click()"); p.wait(200); p.ev("$('fs').click()"); p.wait(300); c('place changes',[f['name'] for f in kept()]==['YouTube','Film night','Netflix','Steam'],kept()); click('#sheetb [data-m=edit]'); click(f'{F}[data-fav="1"]'); p.wait(350); p.ev("$('fd').click()"); p.wait(300); c('is deleted',len(p.ev("info.favs"))==3); c('… and the pencils are gone',p.ev("$$('#sheetb .pn').length")==0)
    w=Ws('127.0.0.1',s.port,s.key); w.send(json.dumps({'t':'favs','l':[{'name':f'Film {i}','url':f'film{i}.com'} for i in range(12)]})); p.wait(250); r=p.ev("(()=>{const e=document.querySelector('#sheetb .favs'),b=e.getBoundingClientRect();return[e.childElementCount,Math.round(b.height),e.scrollWidth>e.clientWidth*2,!!document.querySelector('#sheetb [data-m=add]')]})()"); c('twelve of them stay in one line, which is slid; and there is no way to a thirteenth',r[0]==12 and r[1]<80 and r[2:]==[True,False],r)
    s.clear(); x,y=p.mid(F+':nth-child(3)'); p.drag([(x,y,x-160,y)],steps=8); p.wait(400); c('nothing opens while it is slid',L('open')==[] and p.ev("document.querySelector('#sheetb .favs').scrollLeft")>60,p.ev("document.querySelector('#sheetb .favs').scrollLeft"))
    w.send('{"t":"favs","l":[{"name":"Broken","url":"broken.exe"},{"name":"","url":"x"},{"name":"'+'a'*60+'","url":"b"}]}'); p.wait(200); c('change from another phone arrives, broken ones are dropped',p.ev("info.favs.map(f=>f.name)")==['Broken','a'*24],p.ev("info.favs")); click(F); c('says when it cannot open','Could not open' in T('#toast') and p.ev("$('toast').classList.contains('bad')"),T('#toast')); w.send('{"t":"favs","l":[]}'); p.wait(200); c('without any only "Add" is there',p.ev("$$('#sheetb [data-fav]').length===0&&!!document.querySelector('#sheetb [data-m=add]')&&!document.querySelector('#sheetb [data-m=edit]')")); w.close(); p.ev('closeSheet()'); p.wait(250)
def text(p,s,c):
    L,T,click=OUT(p); show(p,'text')
    # text and links
    N="(v)=>{const n=document.querySelector('#board .words');n.value=v;n.dispatchEvent(new Event('input'))}"; s.set(clear=1,text=''); c('nothing is typed when empty',p.ev("[$$('#board .noteW')[0].disabled,$$('#board .noteE')[0].disabled]")==[True,True]); p.ev(N,"A long text\nsecond line éüß"); p.ev("$$('#board .noteW')[0].click()"); p.wait(120); c('long text is typed',s.get()['text']=='A long text\nsecond line éüß' and p.ev("$$('#board .words')[0].value")=='',repr(s.get()['text'])); s.set(text=''); p.ev(N,"search"); p.ev("$$('#board .noteE')[0].click()"); p.wait(120); c('Enter at the end',s.get()['text']=='search\n',repr(s.get()['text']))
    s.clear(); p.ev(N,"https://www.imdb.com/title/tt15398776/"); c('recognises a link',T('#board .noteW')=='Open'); p.ev("$$('#board .noteW')[0].click()"); c('link opens on the PC',L('open')==['https://www.imdb.com/title/tt15398776/']); s.clear(); p.ev(N,"example.org"); p.ev("$$('#board .noteW')[0].click()"); c('bare address opens too',L('open')==['https://example.org']); s.clear(); p.ev(N,"192.168.0.10:8123/films"); p.ev("$$('#board .noteW')[0].click()"); c('a server at home is opened without https',L('open')==['http://192.168.0.10:8123/films'],s.log('open')); c('numbers and sentences are not links',p.ev("['3.5','hello.','1.250,75','today. tomorrow','a b.com'].map(isLink)")==[False]*5)
    w=Ws('127.0.0.1',s.port,s.key); s.clear(); [w.send(json.dumps({'t':'link','u':u})) for u in ('file:///C:/Windows','C:\\Windows\\System32\\cmd.exe','javascript:alert(1)','ms-settings:','')]; p.wait(200); c('a program cannot be sent as a link',s.log('open')==[],s.log('open')); w.close()
def files(p,s,c):
    L,T,click=OUT(p); p.ev("openMenu()"); p.wait(350)
    # files
    a=os.urandom(3_300_000); big=[{'name':'IMG 0042.jpg','mimeType':'image/jpeg','buffer':a},{'name':'homework éü.pdf','mimeType':'application/pdf','buffer':b'%PDF small'}]
    with p.g.expect_file_chooser() as fc: p.g.locator('#sheetb [data-pick=photo]').click()
    acc=fc.value.element.get_attribute('accept'); c('photo picker does not ask for HEIC','image/jpeg' in acc and 'heic' not in acc and fc.value.is_multiple()); s.clear(); fc.value.set_files(big); p.until("ups.length===2&&ups.every(u=>u.s==='ok')"); d=s.home+'/Downloads/Cookimote'; c('files arrive unchanged',sorted(os.listdir(d))==['IMG 0042.jpg','homework éü.pdf'] and hashlib.md5(open(d+'/IMG 0042.jpg','rb').read()).digest()==hashlib.md5(a).digest(),os.listdir(d)); told=lambda:[x['says'] for x in s.log() if isinstance(x,dict) and x.get('notify')=='files']; c('PC tells about both of them at once',until(told,5) and told()==[f"2 files received from {p.ev('info.me.name')}"],s.log()); c('result on the phone',p.ev("[...document.querySelectorAll('.up small')].map(e=>e.textContent)")==["in Downloads"]*2)
    with p.g.expect_file_chooser() as fc: p.g.locator('#sheetb [data-pick=file]').click()
    fc.value.set_files(big[:1]); p.until("ups.length===1&&ups[0].s==='ok'"); c('same name is not overwritten','IMG 0042 (2).jpg' in os.listdir(d) and T('.up span')=='IMG 0042 (2).jpg',os.listdir(d)); c('no half file is left',not [f for f in os.listdir(d) if f.startswith('.')])
    import socket; dots=lambda: [f for f in os.listdir(d) if f.startswith('.')]
    # Cut off in the middle: at home a plain request, from afar the line itself.
    if p.ev('way.home'): x=socket.create_connection(('127.0.0.1',s.port)); x.sendall(f"POST /up?s={p.ev("way.src('/').then(u=>u.split('s=')[1])")}&n=half.bin HTTP/1.1\r\nHost: cookimote.local\r\nContent-Length: 1000\r\n\r\nabc".encode()); time.sleep(.2); half=dots(); x.close(); time.sleep(.4)
    else: p.ev("void way.put(new File([new Uint8Array(6e7)],'half.bin'),'half.bin',()=>{}).catch(()=>{})"); until(dots,5); half=dots(); p.ev('drop();0'); until(lambda: not dots(),25); p.ev('connect();0'); p.until("live",25000)
    c('broken transfer leaves no trace',len(half)==1 and not [f for f in os.listdir(d) if f.startswith('.') or 'half' in f],(half,os.listdir(d)))
# Where each of the 51 buttons of the old shortcuts is now, and what it does: the keys that go down, the player that hears of it, or the list that opens on the phone.
OLD=[('windows',{'desk':[91,68],'swap':'tasks','views':[91,9],'closeW':[18,115],'maxi':[91,38],'explorer':[91,69],'find':[91,83],'taskmgr':[17,16,27],'project':[91,80]}),
     ('edit',{'copy':[17,67],'paste':[17,86],'cut':[17,88],'undo':[17,90],'selectAll':[17,65],'findIn':[17,70]}),
     ('browser',{'back':[18,37],'fwd':[18,39],'reload':[116],'tabNew':[17,84],'tabEnd':[17,87],'go':'field','zIn':[17,107],'zOut':[17,109],'full':[122]}),
     ('windows',{'prev':'Prev','next':'Next','mute':[173],'outs':'outbox'}),
     ('windows',{**{f'f{i}':[111+i] for i in range(1,13)},'home':[36],'end':[35],'pgup':[33],'pgdn':[34],'del':[46],'ins':[45],'prtsc':[44],'space':[32]})]
def down(l): return [v for v in l if v>0]
def pressed(l): return down(l) and sorted(l)==sorted(down(l)+[-v for v in down(l)])      # everything that went down came up again
def finger(p,q):
    """A tap in the middle of it, wherever that is in the list."""
    p.ev("q=>{const e=document.querySelector(q),b=$('board');b.scrollTop+=e.getBoundingClientRect().top-b.getBoundingClientRect().top-b.clientHeight/2}",q); p.wait(60); p.tap(q); p.wait(40)
def old(p,s,c):
    n=0; bad=[]; p.ev("go('pad')"); s.set(shows=[dict(src='vlc',app='VLC',title='Film',play=False)],wins=[[21,'Google Chrome','News - Google Chrome','exe=chrome'],[22,'Notepad','list.txt','']]); p.wait(1000)
    for board,l in OLD:
        p.ev("openMenu()"); p.wait(330); p.tap(f'#sheetb [data-board={board}]'); p.until(f"S.view==='board'&&boards.said&&boards.said.id==='{board}'"); p.wait(330)
        for b,want in l.items():
            n+=1; s.clear(); q=f"#board [data-b='{b}']"
            if want=='field':
                p.ev("q=>document.querySelector(q).focus()",f"#board [data-f='{b}']"); p.g.keyboard.type('example.org'); p.g.keyboard.press('Enter'); p.wait(260); k=[down(x) for x in s.log('keys')]
                if k!=[[17,76],[46],[13]] or s.log('text')!=['example.org']: bad.append((b,s.log()))
                continue
            finger(p,q); k=s.log('keys')
            if want=='tasks':
                p.wait(250); ok=p.ev("S.board==='tasks'"); bad+=[] if ok and not k else [(b,k)]; p.ev("id=>openBoard(id)",'windows'); p.wait(400); continue
            if want=='outbox':      # a list opens on the phone, nothing happens on the PC
                p.wait(250); ok=p.ev("k=>app.classList.contains('sheet')&&!!$(k)",want)
                if k or not ok: bad.append((b,k,ok))
                p.ev('closeSheet()'); p.wait(330)
            elif isinstance(want,str):      # to the player, not to whoever Windows would choose
                p.wait(80); m=[(x['media'],x['to']) for x in s.log() if isinstance(x,dict) and 'media' in x]
                if k or m!=[(want,'vlc')]: bad.append((b,k,m))
            elif len(k)!=1 or not pressed(k[0]) or down(k[0])!=want: bad.append((b,k))
    # the other three stand in the row that is always there
    s.clear(); p.tap('#bplay'); p.wait(80); n+=1; m=[(x['media'],x['to']) for x in s.log() if isinstance(x,dict) and 'media' in x]; bad+=[] if m==[('Toggle','vlc')] else [('play',m)]
    for i,vk in ((0,174),(1,175)): s.clear(); p.tap(p.ev("i=>{const r=$$('#vol .end')[i].getBoundingClientRect();return[r.left+r.width/2,r.top+r.height/2]}",i)); p.wait(60); n+=1; k=s.log('keys'); bad+=[] if [down(x) for x in k]==[[vk]] else [('volume',k)]
    c(f'all {n} buttons of the old shortcuts are there, and do what they did',n==51 and not bad,(n,bad)); c('no button is there twice',(d:=[b for _,l in OLD for b in l]) and len(d)==len(set(d)),d); p.ev('closeBoard()'); s.set(wins=[]); p.wait(200)
def menu(p,s,c):
    """How it opens and goes away, and what stands in it."""
    seen=lambda: p.ev("app.classList.contains('sheet')&&sheetId==='menu'"); names=lambda q: p.ev(f"$$('#sheetb {q}').map(e=>e.textContent)"); open_=lambda:(p.tap('#tmenu'),p.wait(400))
    p.ev("go('pad')"); c('three tabs, and the menu behind them',p.ev("$$('#tabs>button').map(e=>e.textContent).join()")=='Touchpad,Player,Screen,Menu',p.ev("$$('#tabs>button').map(e=>e.textContent).join()")); open_(); c('it opens over what is open',seen() and p.ev('S.view')=='pad')
    c('from the top: favourites, remotes, sending',names('.mh h2')==['Favourites','Remotes','Computer','Transfer'],names('.mh h2')); p.tap((180,90)); p.wait(350); c('a tap beside it closes it',not seen()); open_(); x,y=p.mid('#grab'); p.drag([(x,y,x,y+140)],steps=8); p.wait(350); c('… and so does pulling it down',not seen()); open_(); p.g.keyboard.press('Escape'); p.wait(300); c('… Esc on a keyboard',not seen()); open_(); p.ev('backOut()'); p.wait(300); c('… and the Back of Android',not seen())
    open_(); p.tap('#sheetb [data-board=edit]'); p.wait(500); key=lambda: p.ev("[$('tmenu').textContent,$('tmenu').querySelector('use').getAttribute('href'),$('tmenu').classList.contains('on')]"); c('a remote opens in the place of the tab, and the menu is gone',p.ev('S.view')=='board' and not p.ev("app.classList.contains('sheet')")); c('… the button bears its name',key()==['Editing','#i-keys',True],key())
    c('… the keys of the touchpad are gone, the row that is always there is not',p.ev("[getComputedStyle($('keys')).display,getComputedStyle($('clicks')).display,$('besc').offsetHeight>40,$('vol').offsetHeight>40,$('bplay').offsetHeight>40]")==['none','none',True,True,True]); p.tap('#tabs [data-v=play]'); p.wait(300); c('in another tab it stays open, with its own picture on the button',p.ev('S.view')=='play' and key()==['Editing','#i-pen',False],key()); p.tap('#tmenu'); p.wait(300); c('… which leads back to it',p.ev('S.view')=='board' and not seen()); open_(); c('from the remote itself it opens the menu, where it is marked',seen() and p.ev("$$('#sheetb .tile.on').map(e=>e.textContent)")==['Editing']); p.tap('#sheetb [data-board=windows]'); p.wait(450); c('… and another one takes its place',key()[0]=='Windows')
    p.tap('#bx'); p.wait(250); c('the cross closes it, back to where it was opened from',p.ev('S.view')=='play' and key()==['Menu','#i-keys',False],(p.ev('S.view'),key())); p.ev("go('pad');openBoard('browser')"); p.wait(300); open_(); p.ev('backOut()'); p.wait(300); a=(seen(),p.ev('S.view')); p.ev('backOut()'); p.wait(200); c('Back: first the menu, then the remote',a==(False,'board') and p.ev('S.view')=='pad' and not p.ev('S.board'),a)
    p.ev("openBoard('edit')"); p.wait(300); s.clear(); p.ev('drop();connect()'); p.until('live'); p.until("boards.said&&boards.said.id==='edit'"); p.g.reload(); p.on(); p.until("boards.said&&boards.said.id==='edit'"); c('after a break and after a sleep the remote is where it was',p.ev("S.view==='board'&&$$('#board .b-key').length")==9 and key()[0]=='Editing',key()); p.ev('closeBoard()')
    # over the live screen
    p.ev("go('scr')"); p.wait(500); p.tap('#xmore'); p.wait(400); c('the live screen has the menu too',seen() and p.ev('S.view')=='scr'); p.tap('#sheetb [data-board=edit]'); p.wait(450); p.tap('#bx'); p.wait(400); c('… and a remote that was opened from there leads back',p.ev('S.view')=='scr'); p.ev("go('pad')"); p.wait(200)
def every(p,s,c):
    """Every button of every remote, for each of its programs: it is there if the program can do it, and something arrives."""
    p.ev('closeSheet()'); bad=[]; n=0
    for f in sorted(glob.glob(ROOT+'/remotes/*.json')):
        b=json.load(open(f,encoding='utf-8')); rows=[x for r in b['shows'] if r.get('when')!='on' and r['row']!='field' for x in r.get('buttons',[])]
        for pr in b.get('programs',[])+([dict(name='-',exe=['notepad'],does=b['does'])] if 'does' in b else []):
            d=pr.get('does') or next(q for q in b['programs'] if q['name']==pr['like'])['does']; s.set(wins=[[31,pr['name'],(pr.get('title') or ['x'])[0],'exe='+(pr.get('exe') or ['chrome'])[0]]]); p.ev("i=>{closeBoard();openBoard(i)}",b['name']); p.wait(700)
            on=p.ev("$$('#board [data-b]').map(x=>x.dataset.b)"); want=[x for x in rows if x['id'] in d]; bad+=[] if on==[x['id'] for x in want] else [(b['name'],pr['name'],on)]
            for x in want:
                i=x['id']; q=f"#board [data-b='{i}']"
                if str(d[i])[0]=='@' or d[i] in (',prev',',next'): continue      # opens something on the phone, or goes to the player
                s.clear(); finger(p,q); n+=1
                if x.get('sure'): bad+=[(i,'did not ask')] if s.log() else []; p.tap(q); p.wait(50)
                if not s.log(): bad.append((b['name'],pr['name'],i))
    c('every button of every remote is where its program can do it, and does something',n>200 and not bad,(n,bad)); p.ev('closeBoard()')
def goes(p,s,c):
    """Where the buttons go: to the right program and to no other."""
    W=lambda *l: s.set(wins=[list(x) for x in l]); C,E,N=[31,'Google Chrome','A - Google Chrome','exe=chrome'],[32,'Microsoft Edge','B - Edge','exe=msedge'],[33,'Notepad','list.txt','']; to=lambda: p.ev("$('bto').textContent"); front=lambda: [x['front'] for x in s.log() if isinstance(x,dict) and 'front' in x]
    W(N,E,C); show(p,'browser'); c('two browsers are open: the one used last',to()=='Edge',to()); s.clear(); finger(p,'#board [data-b=reload]'); p.wait(120); c('it was behind another window: it comes to the front, then the key',front()==[32] and [down(k) for k in s.log('keys')]==[[116]],s.log()); s.clear(); finger(p,'#board [data-b=reload]'); p.wait(100); c('… and the next time it is there already',front()==[] and len(s.log('keys'))==1,s.log())
    p.tap('#bto'); p.wait(400); c('its name leads to the others',p.ev("$$('#sheetb .pick').map(e=>e.textContent)")==['Edge','Chrome']); p.tap('#sheetb .pick:nth-of-type(2)'); p.until("$('bto').textContent==='Chrome'"); p.wait(350); s.clear(); finger(p,'#board [data-b=tabNew]'); p.wait(120); c('… which is the one from then on',front()==[31],s.log()); W(N,E); p.until("$('bto').textContent==='Edge'"); c('until it is closed',True)
    W(N,[32,'Microsoft Edge','B - Edge','exe=msedge stuck']); p.wait(500); s.clear(); finger(p,'#board [data-b=back]'); p.wait(150); c('it does not come to the front: nothing is pressed, and the phone says so',s.log('keys')==[] and 'could not be brought' in p.ev("$('toast').textContent"),(s.log(),p.ev("$('toast').textContent"))); W(N); p.until("!document.querySelector('#board .b-key')"); c('none is open: no buttons that go nowhere',True)
    show(p,'edit'); c('what works everywhere goes to the program in front',to()=='Notepad',to()); W(C,N); p.until("$('bto').textContent==='Google Chrome'"); c('… whichever that is',True); s.clear(); finger(p,'#board [data-b=copy]'); c('… and nothing has to come to the front for it',front()==[] and [down(k) for k in s.log('keys')]==[[17,67]],s.log()); p.ev('closeBoard()')
    # what fits
    W(N); p.ev("openMenu()"); p.wait(700); a=p.ev("!!$('fits')"); y=p.ev("document.querySelector('#sheetb [data-pick=photo]').getBoundingClientRect().top"); W(C,N); p.until("!!$('fits')"); p.wait(60); c('the remote for the program in front stands on top, and nothing below it has moved',not a and p.ev("$('fits').textContent")=='BrowserChrome is open now' and abs(p.ev("document.querySelector('#sheetb [data-pick=photo]').getBoundingClientRect().top")-y)<1,(a,p.ev("$('fits').textContent"))); p.tap('#fits'); p.wait(450); c('… a tap opens it',p.ev('S.board')=='browser'); p.ev('openMenu()'); p.wait(700); c('open already: nobody has to be told',not p.ev("!!$('fits')")); p.ev('closeSheet();closeBoard()'); p.wait(300)
    s.clear(); w=Ws('127.0.0.1',s.port,s.key); [w.send(x) for x in ('Bnothing,back','Bbrowser,nothing','Bbrowser','B','Bbrowser,back','{"t":"board","id":"../x"}','{"t":"board","id":7}','{"t":"boards","lang":"xx"}')]; w.send('p5'); time.sleep(.3); c('a page that says nonsense: only what makes sense is done',[down(k) for k in s.log('keys')]==[[18,37]],s.log()); w.close(); s.set(wins=[]); p.wait(100)
def power(p,s,c):
    L,T,click=OUT(p)
    # sleep and shut down
    p.ev("go('pad')"); p.ev("$('bpw').click()"); p.wait(400); s.clear(); p.tap('.eat[data-do=off]'); p.wait(150); c('touching is not enough',p.ev('W')==None and L()==[]); x,y=p.mid('.eat[data-do=off]'); p.touch('touchStart',[(x,y)]); p.wait(700); f=p.ev("document.querySelector('.eat[data-do=off] use').getAttribute('href')"); p.touch('touchEnd',[]); p.wait(500); c('nothing when let go early',f=='#ch2' and p.ev('W')==None and p.ev("document.querySelector('.eat[data-do=off] use').getAttribute('href')")=='#ch0',f)
    p.touch('touchStart',[(x,y)]); p.wait(1250); p.touch('touchEnd',[]); p.wait(650); c('countdown starts when the cookie is gone',p.ev("W.do")=='off' and not p.ev("W.timer") and 'Shutting down' in T('#pwleft'),p.ev('W')); p.ev("$('pwno').click()"); p.wait(300); c('is cancelled',p.ev('W')==None and 'off' not in L()); p.wait(8300); c('really does not shut down after cancelling','off' not in L(),s.log())
    x,y=p.mid('.eat[data-do=restart]'); p.touch('touchStart',[(x,y)]); p.wait(1250); p.touch('touchEnd',[]); p.wait(650); c('restart waits as well',p.ev("W.do")=='restart' and T('#pwleft').startswith('Restarting in') and s.state['power']['do']=='restart',(p.ev('W'),T('#pwleft'))); p.ev("$('pwno').click()"); p.wait(8300); c('and can be taken back',p.ev('W')==None and L('restart')==[],s.log())
    R=".eat[data-do=restart] small"; s.set(boot='ask'); s.win.send('{"t":"auto","v":true}'); p.wait(150); a=T(R); s.set(boot='hand'); s.win.send('{"t":"auto","v":false}'); p.wait(150); b=T(R); s.set(boot=''); s.win.send('{"t":"auto","v":true}'); p.wait(150); c('says beforehand what keeps the phone out afterwards',a.startswith('If Windows asks for a password') and b.startswith('Cookimote does not start with Windows') and T(R).startswith('Hold'),(a,b,T(R)))
    x,y=p.mid('.eat[data-do=sleep]'); p.touch('touchStart',[(x,y)]); p.wait(1250); p.touch('touchEnd',[]); p.wait(8600); c('puts to sleep','sleep' in L(),s.log()); s.p.send_signal(19); p.g.wait_for_selector('#app.off',timeout=6000); c('phone says the PC sleeps',p.ev("$('lostt').textContent")=='LIVING-ROOM-PC is offline' and p.ev("$('lostb').textContent").startswith('The computer is asleep.'),p.ev("$('lostt').textContent+' | '+$('lostb').textContent")); p.wait(1500); s.p.send_signal(18); p.g.wait_for_selector('#app.on',timeout=9000); c('connects by itself after waking',True)
    # the timer: a ring, one round is an hour
    V=lambda: (p.ev("wMin"),p.ev("+$('pwring').getAttribute('aria-valuenow')"),+p.ev("store.get('min',0)")); at=lambda m: T('#pwend') in ['Shut down at '+p.ev("m=>new Date(Date.now()+m*6e4).toTimeString().slice(0,5)",m-k/60) for k in (0,1)]; eq=lambda m: V()==(m,)*3 and at(m)      # the clock may just have moved on
    N=lambda t: t.replace('\xa0',' ')
    p.ev("why='';store.set('min',60);powerSheet()"); p.wait(400); x,y=p.mid('#pwring'); c('starts at the last choice',p.ev('wMin')==60 and at(60),(V(),T('#pwend')))
    import math; P=lambda m,r=74: (x+r*math.sin(m*math.pi/30),y-r*math.cos(m*math.pi/30))
    def go(a,b,steps=None,r=74):
        n=steps or max(6,int(abs(b-a)/2)); p.touch('touchStart',[P(a,r)])
        for i in range(1,n+1): p.touch('touchMove',[P(a+(b-a)*i/n,r)]); p.wait(8)
        p.touch('touchEnd',[]); p.wait(60)
    go(0,7); c('any minute can be chosen, not only quarters',eq(67),(V(),T('#pwend'))); go(7,67); c('one round is one hour',eq(127),V()); go(7,-20); c('back over the top takes an hour away',eq(100),V())
    go(40,40.4,2); c('a trembling finger changes nothing',eq(100),V()); p.tap(P(12)); p.wait(60); c('a tap on the ring goes there, in the same hour',eq(72),V()); p.tap((x,y)); p.wait(60); c('the middle does nothing',eq(72),V())
    go(12,-130); c('never less than one minute',eq(1),V()); p.touch('touchStart',[P(1)]); [(p.touch('touchMove',[P(m)]),p.wait(8)) for m in (-4,-9,-14,-9,-4,1,6)]; p.touch('touchEnd',[]); p.wait(60); c('after the end the cookie is under the finger again',eq(6),V())
    c('no hour to take away',p.ev("$('pwless').disabled")); p.tap('#pwplus'); p.wait(80); p.tap('#pwplus'); p.wait(80); c('a whole hour more',eq(126) and not p.ev("$('pwless').disabled"),V()); p.tap('#pwless'); p.wait(80); c('a whole hour less',eq(66),V())
    p.ev("wMin=1379;closeSheet();powerSheet()"); p.wait(400); p.tap('#pwplus'); p.wait(80); go(59,75); c('never more than 23 h 59 min',eq(1439) and p.ev("$('pwplus').disabled") and N(T('#pwdur')).replace(' ','')=='23h59min',(V(),T('#pwdur')))
    p.ev("$('pwring').focus()"); p.g.keyboard.press('ArrowDown'); a=V(); p.g.keyboard.press('PageDown'); c('arrow keys',(a[0],V()[0])==(1438,1428),(a,V()))
    p.ev("wMin=85;store.set('min',85);closeSheet()"); p.wait(300); p.ev("powerSheet()"); p.wait(350); c('is remembered',V()==(85,85,85),V()); x,y=p.mid('.eat[data-do=timer]'); p.touch('touchStart',[(x,y)]); p.wait(1230); f=p.ev("document.querySelector('.eat[data-do=timer] use').getAttribute('href')"); p.touch('touchEnd',[]); p.wait(900)
    c('only crumbs are left at the end',f=='#ch4',f); c('shut down in 1 h 25 min',p.ev('W.timer')==True and 5090000<p.ev('W.left')<=5100000 and N(T('#pwc b'))=='1 h 25 min' and N(T('#pwleft'))=='Shutting down in 1 h 25 min',(p.ev('W'),T('#pwc b'),T('#pwleft')))
    p.ev("ask({t:'power',do:'cancel'});closeSheet()"); p.wait(400); p.ev("powerSheet()"); p.wait(400); hold=lambda k:(p.ev("k=>document.querySelector(`.eat[data-do=${k}]`).scrollIntoView({block:'center'})",k),p.wait(250),p.tap(f'.eat[data-do={k}]',hold=1300),p.wait(500))
    c('the lock says before that no phone opens it','cannot be opened from the phone' in T('.eat[data-do=lock]'),T('.eat[data-do=lock]')); s.clear(); hold('lock'); c('  … locked at once','lock' in s.log() and p.ev('W')==None,s.log()); hold('signout'); c('signing out waits, like shutting down',p.ev('W.do')=='signout' and T('#pwleft').startswith('Signing out in'),p.ev('W')); p.ev("$('pwno').click()"); p.wait(400); hold('hibernate'); c('so does hibernating',p.ev('W.do')=='hibernate' and s.state['power']['do']=='hibernate'); p.ev("$('pwno').click()"); p.wait(300); s.clear(); s.set(modern=True); p.ev("ask({t:'power',do:'hibernate'})"); p.wait(300); c('  … where Windows cannot do it nothing happens',p.ev('W')==None); s.set(modern=False)
    p.ev("wMin=85;ask({t:'power',do:'timer',min:85})"); p.wait(400)
    w=Ws('127.0.0.1',s.port,s.key); c('other phone sees it too',w.info['power']['timer']==True); p.ev('closeSheet()'); p.wait(200); w.send('{"t":"power","do":"cancel"}'); p.wait(300); c('cancelled from another phone',p.ev('W')==None and p.ev("$('pwc').hidden")); c('closed sheet does not come back',not p.ev("app.classList.contains('sheet')"))
    w.send('{"t":"power","do":"timer","min":60}'); time.sleep(.2); s.win.send('{"t":"cancel"}'); p.wait(300); c('can be cancelled with the PC window open, program does not freeze',p.ev('W')==None and s.state.get('power')==None and Ws('127.0.0.1',s.port,s.key).info['t']=='ok',s.state.get('power')); w.send('p7,33'); time.sleep(.1); s.win.send('{"t":"ms"}'); time.sleep(.2); c('ms in the window is live',s.last.get('t')=='ms' and 33 in s.last['l'],s.last); w.close()
    c('no page errors',all('net::' in e or 'WebSocket' in e for e in p.errors),p.errors)
PARTS=dict(menu=menu,old=old,every=every,goes=goes,favourites=favourites,text=text,files=files,windows=lambda p,s,c: windows(p,s,c,*OUT(p)[:2]),power=power)
def run(p,s,c):
    """All that does not need a PC of its own, for a phone that comes another way."""
    for n in ('menu','old','goes','favourites','text','files','windows'): PARTS[n](p,s,c)
if __name__=='__main__':
    c=Check()
    with sync_playwright() as pw:
        for i,n in enumerate(sys.argv[1:] or PARTS):
            print('--',n)
            with Server(2720+i) as s:
                p=Phone(pw,s).on(); PARTS[n](p,s,c); bad=[e for e in p.errors if 'net::' not in e and 'WebSocket' not in e]; c('no page errors',not bad,bad); p.close()
        if not sys.argv[1:] or 'files' in sys.argv:
            with Server(2739,env={'COOKIMOTE_FREE':'1000'}) as s:
                p=Phone(pw,s).on(); p.ev("openMenu()"); p.wait(350)
                with p.g.expect_file_chooser() as fc: p.g.locator('#sheetb [data-pick=file]').click()
                fc.value.set_files([{'name':'a.txt','mimeType':'text/plain','buffer':b'x'}]); p.until("ups[0].s==='bad'"); c('says when there is no room',"disk is full" in p.ev("document.querySelector('.up small').textContent")); p.close()
    c.end()
