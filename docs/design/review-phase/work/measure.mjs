import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path';
import { createRequire } from 'node:module';
const require = createRequire('/tmp/face-audit/package.json'); const puppeteer = require('puppeteer-core');
const ui='/tmp/face-phase/ui'; const out='/tmp/face-phase/out';
const audit=fs.readFileSync('/tmp/face-audit/audit2.js','utf8');
const mime=f=>f.endsWith('.html')?'text/html':f.endsWith('.css')?'text/css':f.endsWith('.js')?'text/javascript':f.endsWith('.woff2')?'font/woff2':'application/octet-stream';
const server=http.createServer((q,r)=>{const u=decodeURIComponent(q.url.split('?')[0]);const f=path.join(ui,path.normalize(u==='/'?'/index.html':u));if(!f.startsWith(ui)||!fs.existsSync(f)||fs.statSync(f).isDirectory()){r.writeHead(404);r.end();return}r.writeHead(200,{'content-type':mime(f)});fs.createReadStream(f).pipe(r)});
await new Promise(r=>server.listen(0,'127.0.0.1',r)); const port=server.address().port;
const browser=await puppeteer.launch({executablePath:'/usr/bin/google-chrome',headless:'new',args:['--no-sandbox','--disable-dev-shm-usage','--font-render-hinting=none']});
const P=['Planning','Getting approvals','Building','Running','Early cleanup','Closing earthwork','Final reseeding','Watching regrowth','Bond release'];
function proj(o){return Object.assign({eid:'cedar',name:'Cedar draw',site:'',phase:0,phase_name:'Planning',status:'ok',next:'Next study due',when:'',left:'',updated:'Updated: Sat, Nov 21',hero_sha:null,scene:0,green:false,lat:null,lon:null,land_manager:'',bond:{holder:'',type:'',amount:'',posted:''},fill:['Add the location','Add the land manager'],mark_done:false,next_todo:null,approvals:[],people:[],notes:[],groups:[],before:null,after:null},o)}
const scr=l=>({state:'default',toast:null,screen:{version:'0.1.0',sync:{kind:'info',word:'Not set up yet',detail:'Sync will be set up later'},storage:'Under 1 KB',projects:l,needs:[],coming:{overdue:[],week:[],later:[]},photo_cards:[]}});
const results={};
const extra=`(()=>{const v=el=>{const r=el.getBoundingClientRect();return r.width>0&&r.height>0};
 const m=sel=>[...document.querySelectorAll(sel)].filter(v).map(el=>{const r=el.getBoundingClientRect();return{t:(el.getAttribute('aria-label')||el.innerText).trim().replace(/\\s+/g,' ').slice(0,50),w:Math.round(r.width),h:Math.round(r.height),x:Math.round(r.x),y:Math.round(r.y)}});
 return {phases:m('[data-act="phase"]'),sheetBtns:m('.sheet .btn'),sheetH:m('.sheet h2'),toast:m('.toast, .toast .btn'),focus:document.activeElement&&(document.activeElement.innerText||'').trim()}})()`;
async function open(w,h,hash,fx){const p=await browser.newPage();await p.setViewport({width:w,height:h});await p.evaluateOnNewDocument(f=>{window.__reclamationFixture=f},fx);await p.goto(`http://127.0.0.1:${port}/index.html${hash}`,{waitUntil:'networkidle0'});await p.evaluate(()=>document.fonts.ready);return p}
async function grab(p,name){await p.screenshot({path:`${out}/${name}.png`});results[name]={audit:await p.evaluate(audit),extra:await p.evaluate(extra)};}
for(const [w,h,s] of [[1440,900,''],[1280,800,'-w1280']]){
 // forward via click
 let p=await open(w,h,'#project/cedar',scr([proj({})]));
 await grab(p,'m-strip'+s);
 await p.click('[data-phase="2"]'); await p.waitForSelector('.sheet'); await grab(p,'m-confirm-fwd'+s);
 await p.click('[data-act="confirm-phase"]'); await p.waitForSelector('.toast'); await grab(p,'m-toast'+s); await p.close();
 // keyboard: focus step 4, press Enter
 p=await open(w,h,'#project/cedar',scr([proj({})]));
 await p.focus('[data-phase="3"]'); await p.keyboard.press('Enter'); await p.waitForSelector('.sheet'); await grab(p,'m-key-enter'+s); await p.close();
 // long back move: Bond release -> Planning, long name
 p=await open(w,h,'#project/bond',scr([proj({eid:'bond',name:'North Fork Pipeline Reclamation Unit 7',phase:8,phase_name:'Bond release',next:'Agency visit'})]));
 await p.click('[data-phase="0"]'); await p.waitForSelector('.sheet'); await grab(p,'m-back-long'+s); await p.close();
 // R3-2 dated todo -> Mark done shows
 p=await open(w,h,'#project/cedar',scr([proj({when:'Mon, Dec 14',left:'23 days left',status:'ok',mark_done:true,next_todo:'t1'})]));
 await grab(p,'m-markdone'+s); await p.close();
 // R3-1 errors: date form
 p=await open(w,h,'#project/cedar',scr([proj({})]));
 await p.click('[data-prompt]'); await p.waitForSelector('.sheet');
 const save=await p.$('[data-act="save"]'); if(save){await save.click(); await new Promise(r=>setTimeout(r,300));} await grab(p,'m-form-err'+s); await p.close();
}
fs.writeFileSync(out+'/measure.json',JSON.stringify(results,null,1));
for(const [k,v] of Object.entries(results)){const a=v.audit;console.log(k,'main',a.minMain,'sec',a.minSec,'font',a.minFont,'small',JSON.stringify(a.smallTaps),'clip',JSON.stringify(a.clipped),'hs',a.hScroll);
 const e=v.extra;console.log('  phases',e.phases.map(x=>x.w+'x'+x.h).join(' '),'| sheet',JSON.stringify(e.sheetBtns),JSON.stringify(e.sheetH),'| toast',JSON.stringify(e.toast),'| focus',e.focus);}
await browser.close(); server.close();
