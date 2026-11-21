#!/usr/bin/env python3
"""Render v1 (Roomy tiles + Paper) PNGs with Chrome headless from a fresh /tmp copy, plus in-page audit."""
import subprocess, shutil, time, json, os, re
ROOT=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
tmp=f'/tmp/rv1-{int(time.time()*1000)}'; shutil.copytree(ROOT,tmp,ignore=shutil.ignore_patterns('shots','_alt-not-chosen'))
out=os.path.join(ROOT,'shots'); os.makedirs(out,exist_ok=True)
def chrome(a): return subprocess.run(['google-chrome','--headless=new','--no-sandbox','--disable-gpu','--hide-scrollbars','--force-device-scale-factor=1','--virtual-time-budget=1500',*a],capture_output=True,text=True,timeout=90)
SIZES={'laptop':(1440,900),'phone':(390,844)}
VIEWS=[('home','home'),('item','project/2'),('quickcreate','new'),('comingup','coming'),('photos','photos'),('settings','settings')]
jobs=[]
for dev in SIZES:
    for n,h in VIEWS: jobs.append((dev,n,h,'default'))
    for s in ['empty','loading','error','success']: jobs.append((dev,f'home-{s}','home',s))
    for s in ['loading','error','success']: jobs.append((dev,f'item-{s}','project/2',s))
A=[]
for dev,n,h,s in jobs:
    w,hh=SIZES[dev]; url=f'file://{tmp}/index.html?state={s}&shot=1&bust={int(time.time())}#{h}'
    png=os.path.join(out,f'roomy-tiles--paper--{dev}-{n}.png')
    chrome([f'--window-size={w},{hh}',f'--screenshot={png}',url])
    r=chrome([f'--window-size={w},{hh}','--dump-dom',url.replace('shot=1','shot=1&audit=1')])
    m=re.search(r'<pre id="audit-out">(.*?)</pre>',r.stdout,re.S)
    a=json.loads(m.group(1).replace('&amp;','&').replace('&lt;','<').replace('&gt;','>')) if m else {'error':'no audit'}
    a['png']=os.path.relpath(png,ROOT); A.append(a)
    print(f"{a['png']:55} main {a.get('minMain')} sec {a.get('minSec')} font {a.get('minFont')} small {len(a.get('smallTaps',[]))} clip {len(a.get('clipped',[]))} hs {a.get('hScroll')}")
json.dump(A,open(os.path.join(out,'audit.json'),'w'),indent=1); shutil.rmtree(tmp)
