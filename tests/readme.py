"""Makes the pictures of the README from the program as it is now: python3 readme.py. Film, desktop and names in them are made up."""
import re
from common import *
from test_window import HOLD
from two import Two
from scenes import make
from PIL import Image, ImageDraw
OUT=os.path.join(ROOT,'docs'); T=tempfile.mkdtemp()
FILM=dict(src='c',list=[['c','Chrome']],app='Chrome',title='Beyond the Far Hills',by='Short film',album='',play=True,pos=3302000,dur=5419000,rate=1.0,seek=True,next=True,prev=True,rates=True,mix=None,loop=None,subs={'off':True},full=True,art='')
def round_(f,w,r=46):
    """The corners of a phone. Drawn large and made small, so that they are smooth."""
    i=Image.open(f).convert('RGB'); m=Image.new('L',i.size,0); k=i.size[0]/w; ImageDraw.Draw(m).rounded_rectangle((0,0,i.size[0]-1,i.size[1]-1),r*k,fill=255); i.putalpha(m); return i
def save(i,name,w): i=i.resize((w,round(i.height*w/i.width)),Image.LANCZOS); i.save(f'{OUT}/{name}.png'); print(name,i.size,os.path.getsize(f'{OUT}/{name}.png')//1024,'KB')
with sync_playwright() as pw:
    b=pw.chromium.launch(args=['--no-proxy-server','--disable-features=LocalNetworkAccessChecks,PrivateNetworkAccessChecks'])
    F,_,D=make(b,T); FILM['art']=F
    with Server(2820,env={'COOKIMOTE_DESK':D}) as s:
        s.set(vol=[45,False,'Living room TV'],now=FILM,wins=[[11,'Chrome','Beyond the Far Hills - Google Chrome','exe=chrome'],[12,'Notepad','Weekend trip - Notepad','']])
        def phone(size=MINI,safe=SAFE,scale=4): p=Phone(pw,s,size=size,safe=safe,scale=scale,browser=b).on(); p.ev("store.set('add',1);store.set('hints',9);0"); p.wait(2500); p.ev('closeSheet()'); p.wait(500); return p
        def shot(p,name,wait=900,w=560,r=46): p.wait(wait); p.g.screenshot(path=f'{T}/{name}.png'); i=round_(f'{T}/{name}.png',p.g.viewport_size['width'],r); save(i,name,w) if w else None; return i
        p=phone(); p.ev("go('pad')"); shot(p,'touchpad'); p.ev("go('play')"); shot(p,'player',1600); p.ev("go('pad');openMenu()"); shot(p,'menu'); p.ev('closeSheet();wMin=95;powerSheet()'); shot(p,'timer')
        l=[]; p.ev("closeSheet();go('play')")
        for n in ('milk','oven','pixel','plain'): s.wear(n); l.append(shot(p,'t-'+n,2600,0))
        gap=40; o=Image.new('RGBA',(sum(i.width for i in l)+gap*(len(l)-1)*4,l[0].height),(0,0,0,0)); x=0
        for i in l: o.paste(i,(x,0)); x+=i.width+gap*4
        save(o,'themes',1600); s.wear('milk'); p.close()
        p=phone(dict(width=812,height=375),SAFEL); p.ev("go('scr')"); shot(p,'screen',2600,1400,40); p.ev("go('pad');pads.open()"); shot(p,'gamepad',900,1400,40); p.close()
        p=phone(dict(width=1194,height=834),dict(top=24,bottom=20,left=0,right=0),2); p.ev("go('play')"); shot(p,'tablet',1600,1400,24); p.close()
        # a photo that knocks, for the picture about files
        p=phone(); p.g.route(re.compile(r'/thumb\?'),lambda r:r.fulfill(path=F)); photo=os.path.join(T,'IMG_2041.jpg'); open(photo,'wb').write(bytes(3_400_000)); s.get('/test/send?j='+urllib.parse.quote(json.dumps([photo]))); p.until("noteE.classList.contains('open')"); knock=shot(p,'knock',900,0); p.close(); s.stop()
    # the window on the PC: who is connected, the files, and the row of another PC
    with Server(2821) as s:
        g=b.new_page(viewport=dict(width=900,height=700),device_scale_factor=3); g.add_init_script(HOLD); g.goto(s.base+'/pc?t='+s.info['pc']); g.add_style_tag(content='#head{animation:none!important}'); g.wait_for_timeout(900)
        g.evaluate("""(()=>{ws.onmessage=null;const ago=h=>Date.now()-h*36e5,D=(id,name,o)=>({id,name,tablet:false,on:false,pc:false,seen:ago(3),...o});
            st.devices=[D('a','iPhone',{on:true}),D('b','iPad',{tablet:true,on:true}),D('c','Workshop',{pc:true,to:true}),D('d','Laptop',{pc:true,to:true,seen:ago(50)})];st.phones=[{id:'a',name:'iPhone',ms:4,live:false},{id:'b',name:'iPad',ms:6,live:true}];
            const f=(id,name,s,p)=>({id,at:Date.now()-60000*id,to:id===2?'iPad':'iPhone',on:true,n:1,name,s,p,size:4e6});st.number='482913605';st.off=false;st.row=true;st.tip='shift';st.sends=[f(1,'IMG_2041.jpg','wait',0),f(2,'Beyond the Far Hills.mkv','go',.42),f(4,'Tickets.pdf','there',1)];st.came=[{id:'x',name:'IMG_4127.jpg',from:'iPhone',at:Date.now()-240000}];render();devices.said('c','here');document.activeElement.blur()})()"""); g.wait_for_timeout(2300)
        g.screenshot(path=T+'/window.png'); save(round_(T+'/window.png',900,10),'window',1080); g.click('#t-files'); g.evaluate('document.activeElement.blur()'); g.wait_for_timeout(700); g.screenshot(path=T+'/sent.png')
        w,k=round_(T+'/sent.png',900,10),knock; h=1500; k=k.resize((round(k.width*h/k.height),h),Image.LANCZOS); w=w.resize((1400,round(w.height*1400/w.width)),Image.LANCZOS); o=Image.new('RGBA',(k.width+90+w.width,h),(0,0,0,0)); o.paste(k,(0,0)); o.paste(w,(k.width+90,(h-w.height)//2)); save(o,'files',1400); g.close()
    b.close()
    # one PC on the screen of another
    w=Two(pw,names=('Workshop','Office'),env={'COOKIMOTE_DESK':D}); w.pair(); w.A.s.set(anim=0); r=w.B.connect('Workshop',(1120,674),2); r.wait_for_timeout(1500); r.screenshot(path=T+'/far.png'); save(round_(T+'/far.png',1120,10),'far',1400); w.end()
