/* Reclamation look v1 (locked 2026-11-21: Roomy tiles + Paper). Mockup logic; data-dir rail/datefirst branches are unused r1 leftovers. Plain vanilla JS, no framework.
   URL: ?palette=paper|desert &state=default|empty|loading|error|success &shot=1 &audit=1  #home | #project/2 | #coming | #photos | #settings | #new */
(function(){
const Q=new URLSearchParams(location.search);
const DIR=document.body.dataset.dir;           // roomy | rail | datefirst
const PHASES=['Planning','Getting approvals','Building','Running','Early cleanup','Closing earthwork','Final reseeding','Watching regrowth','Bond release'];
const PROJECTS=[
 {id:1,name:'Project name 1',site:'Site 1',phase:1,status:'soon',next:'Approval needed by',when:'Due date',left:'Time until due',scene:0},
 {id:2,name:'Project name 2',site:'Site 2',phase:4,status:'late',next:'Weed and erosion check',when:'Check date',left:'Days overdue',scene:1},
 {id:3,name:'Project name 3',site:'Site 3',phase:7,status:'ok',next:'Next monitoring visit',when:'Visit date',left:'Time until visit',scene:2},
 {id:4,name:'Project name 4',site:'Site 4',phase:0,status:'ok',next:'Next study due',when:'Due date',left:'Time until due',scene:3},
];
const NEEDS=[
 {p:2,status:'late',what:'Weed and erosion check',when:'Check date'},
 {p:1,status:'soon',what:'Approval needed by',when:'Due date'},
 {p:1,status:'soon',what:'Cleanup bond posted by',when:'Due date'},
 {p:3,status:'info',what:'Monitoring visit',when:'Visit date'},
 {p:4,status:'info',what:'Next study due',when:'Due date'},
];
const ST={late:['Overdue','alert'],soon:['Due soon','clock'],ok:['On track','check'],info:['This week','cal'],done:['Done','check']};
const I={
 home:'<path d="M3 11 12 4l9 7"/><path d="M5 10v10h14V10"/>',
 cal:'<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M3 10h18M8 3v4M16 3v4"/>',
 photo:'<rect x="3" y="5" width="18" height="14" rx="2"/><circle cx="9" cy="10" r="2"/><path d="m21 17-5-5-9 7"/>',
 gear:'<circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9 7 7M17 17l2.1 2.1M4.9 19.1 7 17M17 7l2.1-2.1"/>',
 search:'<circle cx="11" cy="11" r="7"/><path d="m20 20-4-4"/>',
 plus:'<path d="M12 5v14M5 12h14"/>',
 clock:'<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
 alert:'<path d="M12 3 2 20h20L12 3z"/><path d="M12 10v4M12 17v.5"/>',
 check:'<circle cx="12" cy="12" r="9"/><path d="m8 12 3 3 5-6"/>',
 menu:'<path d="M4 7h16M4 12h16M4 17h16"/>',
 fold:'<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16M15 10l-2 2 2 2"/>',
 unfold:'<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16M13 10l2 2-2 2"/>',
 pin:'<path d="M12 21s-7-6-7-12a7 7 0 0 1 14 0c0 6-7 12-7 12z"/><circle cx="12" cy="9" r="2.5"/>',
 camera:'<path d="M4 8h3l2-3h6l2 3h3v11H4z"/><circle cx="12" cy="13" r="3.5"/>',
 note:'<path d="M5 4h10l4 4v12H5z"/><path d="M9 12h6M9 16h4"/>',
 sync:'<path d="M20 12a8 8 0 0 1-14 5M4 12a8 8 0 0 1 14-5"/><path d="M18 3v4h-4M6 21v-4h4"/>',
 x:'<path d="M6 6l12 12M18 6 6 18"/>',
 chev:'<path d="m9 6 6 6-6 6"/>',
 back:'<path d="m15 6-6 6 6 6"/>',
 route:'<path d="M5 19 19 5M19 5h-6M19 5v6"/>',
 done:'<path d="m5 12 4 4 10-10"/>',
 load:'<path d="M12 3a9 9 0 1 0 9 9"/>',
 folder:'<path d="M3 6h6l2 2h10v11H3z"/>',
 info:'<circle cx="12" cy="12" r="9"/><path d="M12 11v6M12 7.5v.5"/>',
};
const ic=(n,cls='')=>`<svg class="i ${cls}" viewBox="0 0 24 24" aria-hidden="true">${I[n]}</svg>`;
const status=(k,word)=>`<span class="status ${k}">${ic(ST[k][1])}<span>${word||ST[k][0]}</span></span>`;
// placeholder landscape scenes (no text on images)
function scene(n,green){
 const g=green?'var(--green)':'var(--ground)';
 const hills=[
  'M0 120 C80 70 160 90 240 60 C300 40 360 80 400 70 V225 H0Z',
  'M0 100 C60 80 140 60 220 85 C300 110 340 70 400 80 V225 H0Z',
  'M0 90 C100 60 180 110 260 70 C320 45 370 60 400 55 V225 H0Z',
  'M0 110 C90 95 150 50 230 70 C310 90 350 60 400 90 V225 H0Z'][n%4];
 const pad=green?'':(n%2? '<rect x="150" y="150" width="120" height="34" rx="4" fill="var(--pad)"/>':'<path d="M120 170 h170 l-20 22 h-130z" fill="var(--pad)"/>');
 const tufts=green?'<g fill="var(--green2)"><circle cx="60" cy="175" r="9"/><circle cx="120" cy="190" r="7"/><circle cx="210" cy="172" r="10"/><circle cx="300" cy="188" r="8"/><circle cx="350" cy="170" r="7"/><circle cx="170" cy="200" r="6"/></g>':'';
 return `<svg viewBox="0 0 400 225" preserveAspectRatio="xMidYMid slice" role="img" aria-label="Site photo placeholder"><rect width="400" height="225" fill="var(--sky)"/><path d="${hills}" fill="var(--hill1)"/><path d="M0 150 C120 120 260 140 400 125 V225 H0Z" fill="var(--hill2)" opacity=".55"/><path d="M0 160 C140 150 260 165 400 150 V225 H0Z" fill="${g}"/>${pad}${tufts}</svg>`;
}
const photo=(n,green,cls='')=>`<span class="photo ${cls}">${scene(n,green)}</span>`;
const bar=(p)=>`<div class="bar" role="img" aria-label="Phase ${p+1} of 9"><i style="width:${Math.round((p+1)/9*100)}%"></i></div>`;
const phaseLine=(p)=>`<div class="pl"><b>${PHASES[p]}</b> <span class="sec">· Phase ${p+1} of 9</span></div>`;

let view='home',pid=2,sheet=false,toast=null,menuOpen=false;
let palette='paper'; // locked v1: Paper only
let state=Q.get('state')||'default';
let folded=(DIR==='rail');
if(Q.get('folded')==='0')folded=false;
if(Q.has('shot'))document.body.classList.add('shot');
document.documentElement.dataset.palette=palette;

function parseHash(){const h=location.hash.replace('#','')||'home';const [v,id]=h.split('/');
 if(v==='new'){sheet=true;view='home';}else{view=v;sheet=false;} if(id)pid=+id;}
parseHash();
if(state==='success'&&!toast)toast=view==='project'?'Marked done':'Project created';

/* ---------- sidebar ---------- */
function sidebar(){
 const nav=[['home','Home','home'],['coming','Coming up','cal'],['photos','Photos','photo'],['settings','Settings','gear']];
 const projs=(state==='empty'?[]:PROJECTS).map(p=>`<a class="proj ${view==='project'&&pid===p.id?'on':''}" href="#project/${p.id}" title="${p.name}">${photo(p.scene,p.phase>=4,'thumb')}<span class="lbl">${p.name}</span></a>`).join('');
 const syncLine=state==='error'
  ? `<div class="sync">${status('late','Offline')}<span class="lbl sec">Changes are saved on this device</span></div>`
  : `<div class="sync">${status('ok','Synced')}<span class="lbl sec">Last synced time</span></div>`;
 return `<aside class="side ${folded?'folded':''} ${menuOpen?'open':''}" aria-label="Sidebar">
  <div class="side-top"><span class="brand lbl">Reclamation</span>
   <button class="btn quiet iconbtn foldbtn" data-act="fold" aria-label="${folded?'Open sidebar':'Fold sidebar'}" title="${folded?'Open sidebar':'Fold sidebar'}">${ic(folded?'unfold':'fold')}</button>
   <button class="btn quiet iconbtn closebtn" data-act="menu" aria-label="Close menu">${ic('x')}</button></div>
  <label class="search">${ic('search')}<input type="search" placeholder="Search projects" aria-label="Search projects"></label>
  <button class="btn quiet nav-search" data-act="fold" aria-label="Search" title="Search">${ic('search')}<span class="lbl">Search</span></button>
  <nav class="nav">${nav.map(([v,l,i])=>`<a href="#${v}" class="${view===v?'on':''}" title="${l}">${ic(i)}<span class="lbl">${l}</span></a>`).join('')}</nav>
  <div class="side-h lbl">Projects</div>
  <div class="projs">${projs}<a class="proj add" href="#new" title="New project">${ic('plus')}<span class="lbl">New project</span></a></div>
  ${syncLine}
 </aside>`;
}
/* ---------- top bar (phone + breadcrumbs) ---------- */
function topbar(title,crumb){
 return `<header class="top"><button class="btn quiet iconbtn menubtn" data-act="menu" aria-label="Open menu">${ic('menu')}</button>
  <div class="crumbs">${crumb?`<a class="btn quiet crumb" href="#home">${ic('back')}<span>Home</span></a><span class="sep sec" aria-hidden="true">›</span>`:''}<h1>${title}</h1></div>
  <div class="top-act">${view==='home'&&state!=='empty'?`<a class="btn main" href="#new" aria-label="New project">${ic('plus')}<span>New project</span></a>`:''}</div></header>`;
}
/* ---------- tiles, three styles ---------- */
function tile(p){
 const st=status(p.status);
 if(DIR==='datefirst') return `<a class="tile" href="#project/${p.id}">
   <div class="t-due"><div class="t-what sec">${p.next}</div><div class="t-date">${p.when}</div><div class="t-row">${st}<span class="sec">${p.left}</span></div></div>
   <div class="t-side">${photo(p.scene,p.phase>=4)}<div class="t-name strip"><b>${p.name}</b><span class="sec">${p.site}</span></div></div>
   <div class="t-phase">${phaseLine(p.phase)}${bar(p.phase)}</div></a>`;
 if(DIR==='rail') return `<a class="tile" href="#project/${p.id}">${photo(p.scene,p.phase>=4)}
   <div class="t-body"><div class="t-head"><b class="t-title">${p.name}</b>${st}</div>
   <div class="sec">${p.site}</div><div class="t-phase">${phaseLine(p.phase)}${bar(p.phase)}</div>
   <div class="t-next"><span class="sec">${p.next}</span><b>${p.when}</b></div></div></a>`;
 return `<a class="tile" href="#project/${p.id}">${photo(p.scene,p.phase>=4)}
   <div class="t-name strip"><b class="t-title">${p.name}</b><span class="sec">${p.site}</span></div>
   <div class="t-body"><div class="t-phase">${phaseLine(p.phase)}${bar(p.phase)}</div>
   <div class="t-next"><div><div class="sec">${p.next}</div><b class="t-when">${p.when}</b></div>${st}</div>
   <div class="sec t-upd">Updated: Last updated date</div></div></a>`;
}
function needs(){
 const items=NEEDS.map(n=>{const p=PROJECTS.find(x=>x.id===n.p);return `<a class="need" href="#project/${p.id}">${status(n.status)}<span class="n-what"><b>${n.what}</b><span class="sec">${p.name} · ${n.when}</span></span>${ic('chev','chev')}</a>`}).join('');
 return `<section class="needs" aria-labelledby="needs-h"><div class="needs-h"><h2 id="needs-h">Needs you</h2><a class="btn quiet seeall" href="#coming"><span>See all</span>${ic('chev')}</a></div><div class="needs-list">${items}</div></section>`;
}
function newTile(big){return `<a class="tile newtile ${big?'big':''}" href="#new">${ic('plus','plusbig')}<b>${big?'Add your first project':'New project'}</b><span class="sec">${big?'A name and a photo is all you need. Fill in the rest later.':'Add a name and a photo. Fill in the rest later.'}</span></a>`}
function home(){
 if(state==='loading') return `${topbar('Home')}<main class="page-main"><div class="loading-line">${ic('load','spin')}<b>Loading your projects</b></div>
   <div class="needs skel-needs"><div class="skel sk-h"></div><div class="skel sk-row"></div><div class="skel sk-row"></div></div>
   <div class="tiles">${[1,2,3,4].map(()=>`<div class="tile sk-tile"><div class="skel sk-photo"></div><div class="t-body"><div class="skel sk-line"></div><div class="skel sk-line short"></div></div></div>`).join('')}</div></main>`;
 if(state==='error') return `${topbar('Home')}<main class="page-main"><div class="notice" role="alert">${status('late','Could not open your projects')}</div>
   <div class="notice-body"><p>The project list on this device did not open. Nothing was lost. Your changes are kept on this device and will sync when the connection is back.</p>
   <div class="row-btns"><button class="btn main" data-act="retry">${ic('sync')}<span>Try again</span></button><a class="btn" href="#settings">${ic('gear')}<span>Open settings</span></a></div></div></main>`;
 if(state==='empty') return `${topbar('Home')}<main class="page-main"><p class="lead sec">Your projects will show here as big tiles, with what needs you at the top.</p><div class="tiles empty">${newTile(true)}</div></main>`;
 const t=`<div class="tiles">${PROJECTS.map(tile).join('')}${newTile(false)}</div>`;
 if(DIR==='rail') return `${topbar('Home')}<main class="page-main"><div class="home-split"><div>${t}</div>${needs()}</div></main>`;
 return `${topbar('Home')}<main class="page-main">${needs()}${t}</main>`;
}
/* ---------- project page ---------- */
function phaseStrip(p){
 return `<ol class="phases">${PHASES.map((n,i)=>`<li class="${i<p?'past':i===p?'now':'future'}">${i<p?ic('done'):i===p?ic('pin'):`<span class="dot" aria-hidden="true"></span>`}<span>${n}</span>${i===p?'<span class="visually-hidden">current phase</span>':''}</li>`).join('')}</ol>`;
}
function timeline(p){
 const groups=[[p.phase,'This phase'],[Math.max(p.phase-1,0),'Earlier']];
 return `<section class="card timeline"><div class="card-h"><h2>Photo timeline</h2><button class="btn" data-act="toast" data-msg="Photo added">${ic('camera')}<span>Add photo</span></button></div>
  ${groups.map(([ph,l],gi)=>`<h3 class="grp-h">${PHASES[ph]} <span class="sec">· ${l}</span></h3><div class="thumbs">${[0,1,2].map(k=>`<figure>${photo(p.scene+k+gi,ph>=4)}<figcaption class="strip"><b>Photo date</b><button class="btn quiet cap" data-act="toast" data-msg="Caption saved">${ic('note')}<span>Add caption</span></button></figcaption></figure>`).join('')}</div>`).join('')}
  <h3 class="grp-h">Before and after</h3>
  <div class="ba" style="--cut:50%"><div class="layer">${scene(p.scene,false)}</div><div class="layer after">${scene(p.scene,true)}</div><div class="handle"></div></div>
  <div class="ba-labels strip"><b>Before · Photo date</b><b>After · Photo date</b></div>
  <label class="visually-hidden" for="ba-r">Drag to compare before and after</label><input id="ba-r" type="range" min="0" max="100" value="50" data-act="ba">
 </section>`;
}
function mapCard(){
 return `<section class="card mapc"><div class="card-h"><h2>Map</h2><a class="btn" href="#project/${pid}" data-act="toast" data-msg="Directions open in your map app">${ic('route')}<span>Directions</span></a></div>
  <div class="map" role="img" aria-label="Map with one pin at the site"><svg viewBox="0 0 400 200" preserveAspectRatio="xMidYMid slice"><rect width="400" height="200" fill="var(--card)"/><g fill="none" stroke="var(--hair)" stroke-width="2"><path d="M-10 40 C80 20 160 70 260 40 S380 30 420 50"/><path d="M-10 90 C70 70 170 120 270 90 S370 80 420 100"/><path d="M-10 140 C90 120 180 170 280 140 S380 130 420 150"/></g><path d="M0 170 C120 150 220 185 400 160" stroke="var(--line)" stroke-width="5" fill="none"/><g transform="translate(200 98)"><path d="M0 0 C-14 -20 -18 -28 -18 -36 A18 18 0 0 1 18 -36 C18 -28 14 -20 0 0Z" fill="var(--late)"/><circle cy="-36" r="6" fill="var(--card)"/></g></svg></div>
  <div class="map-cap"><span>${ic('pin')}<b>Site location</b></span><span class="sec">From the first photo, or tap to set it by hand</span></div></section>`;
}
function details(){
 const sec=[['Approvals','Approval name','Who issues it',status('soon'),'Date needed'],['Cleanup bond','Who holds the bond','Bond type',status('info','Waiting'),'Date posted'],['People and equipment','Role','Name','',''],['Notes','Note title','Note date','','']];
 return `<section class="card det"><h2>Details</h2>${sec.map(([h,a,b,s,d],i)=>`<details ${i===0?'open':''}><summary class="btn quiet sum"><b>${h}</b>${ic('chev','chev')}</summary>
  <div class="det-body">${i<2?`<div class="det-row"><b>${a}</b><span class="sec">${b}</span>${s}<span class="sec">${d}</span></div>`:`<div class="det-row"><b>${a}</b><span class="sec">${b}</span></div>`}
  <button class="btn prompt" data-act="toast" data-msg="Saved">${ic('plus')}<span>${['Add the permit date','Add the bond details','Add a person or machine','Add a note'][i]}</span></button></div></details>`).join('')}</section>`;
}
function whatsNext(p){
 const late=p.status==='late';
 return `<section class="card next ${late?'is-late':''}"><div class="card-h"><h2>What's next</h2>${status(p.status)}</div>
  <div class="next-main"><div><div class="sec">${p.next}</div><div class="big-date">${p.when}</div><div class="sec">${p.left}</div></div>
  <button class="btn main next-done" data-act="toast" data-msg="Marked done">${ic('done')}<span>Mark done</span></button></div>
  <ul class="fill"><li><b>Fill in when you're ready</b></li><li><a class="btn prompt" href="#project/${p.id}" data-act="toast" data-msg="Saved">${ic('plus')}<span>Add the land manager</span></a></li><li><a class="btn prompt" href="#project/${p.id}" data-act="toast" data-msg="Saved">${ic('plus')}<span>Add key dates</span></a></li></ul></section>`;
}
function project(){
 const p=PROJECTS.find(x=>x.id===pid)||PROJECTS[1];
 if(state==='loading')return `${topbar(p.name,true)}<main class="page-main"><div class="loading-line">${ic('load','spin')}<b>Loading this project</b></div><div class="skel sk-hero"></div></main>`;
 if(state==='error')return `${topbar(p.name,true)}<main class="page-main"><div class="notice" role="alert">${status('late','Could not open this project')}</div><div class="notice-body"><p>Nothing was lost. Try again, or go back to Home.</p><div class="row-btns"><button class="btn main" data-act="retry">${ic('sync')}<span>Try again</span></button><a class="btn" href="#home">${ic('home')}<span>Back to Home</span></a></div></div></main>`;
 const hero=`<section class="hero">${photo(p.scene,p.phase>=4,'hero-photo')}<div class="hero-strip strip"><div><h2 class="pname">${p.name}</h2><span class="sec">${p.site} · Updated: Last updated date</span></div><div class="hero-ph"><b>${PHASES[p.phase]}</b><span class="sec">Phase ${p.phase+1} of 9</span></div></div></section>`;
 const bottom=`<nav class="bottombar" aria-label="Quick updates"><button class="btn" data-act="toast" data-msg="Photo added">${ic('camera')}<span>Add photo</span></button><button class="btn main" data-act="toast" data-msg="Marked done">${ic('done')}<span>Mark done</span></button><button class="btn" data-act="toast" data-msg="Note saved">${ic('note')}<span>Add note</span></button></nav>`;
 let body;
 if(DIR==='rail') body=`${hero}${phaseStrip(p.phase)}<div class="proj-split"><div class="col">${whatsNext(p)}${details()}</div><div class="col">${timeline(p)}${mapCard()}</div></div>`;
 else if(DIR==='datefirst') body=`${whatsNext(p)}${phaseStrip(p.phase)}<div class="proj-split"><div class="col">${hero}${timeline(p)}</div><div class="col">${mapCard()}${details()}</div></div>`;
 else body=`${hero}${phaseStrip(p.phase)}<div class="proj-split"><div class="col">${whatsNext(p)}</div><div class="col">${mapCard()}</div></div>${timeline(p)}${details()}`;
 return `${topbar(p.name,true)}<main class="page-main project">${body}</main>${bottom}`;
}
function coming(){
 const grp=[['Overdue','late',[NEEDS[0]]],['This week','soon',[NEEDS[1],NEEDS[2]]],['Later','info',[NEEDS[3],NEEDS[4]]]];
 if(state==='empty')return `${topbar('Coming up')}<main class="page-main"><div class="notice okay">${status('ok','Nothing coming up')}</div></main>`;
 return `${topbar('Coming up')}<main class="page-main">${grp.map(([h,k,its])=>`<section class="card cu"><h2>${status(k,h)}</h2>${its.map(n=>{const p=PROJECTS.find(x=>x.id===n.p);return `<a class="need" href="#project/${p.id}"><span class="n-what"><b>${n.what}</b><span class="sec">${p.name} · ${n.when}</span></span>${ic('chev','chev')}</a>`}).join('')}</section>`).join('')}</main>`;
}
function photos(){
 return `${topbar('Photos')}<main class="page-main"><div class="thumbs all">${PROJECTS.map(p=>`<figure>${photo(p.scene,p.phase>=4)}<figcaption class="strip"><b>${p.name}</b><span class="sec">Photo date</span></figcaption></figure>`).join('')}</div></main>`;
}
function settings(){
 return `${topbar('Settings')}<main class="page-main set">
  <section class="card"><h2>Sync</h2><div class="set-row">${status('ok','Synced')}<span class="sec">Last synced time</span></div><div class="set-row"><b>Sync folder</b><span class="sec">Folder name on your storage box</span><button class="btn">${ic('folder')}<span>Change</span></button></div></section>
  <section class="card"><h2>Storage on this device</h2><div class="set-row"><b>Photos and projects</b><span class="sec">Amount used</span></div></section>
  <section class="card"><h2>About</h2><div class="set-row"><b>Reclamation</b><span class="sec">Version number</span></div></section></main>`;
}
function sheetHtml(){
 return `<div class="scrim" data-act="close-sheet-bg"><div class="sheet" role="dialog" aria-modal="true" aria-labelledby="qc-h">
  <div class="card-h"><h2 id="qc-h">New project</h2><button class="btn quiet iconbtn" data-act="close-sheet" aria-label="Close">${ic('x')}</button></div>
  <label class="field"><b>Project name</b><input type="text" placeholder="Type a name"></label>
  <div class="field"><b>Photo</b><div class="row"><button class="btn" data-act="noop">${ic('camera')}<span>Take photo</span></button><button class="btn" data-act="noop">${ic('photo')}<span>Choose photo</span></button></div>
  <span class="sec">The location is read from the photo if it has one.</span></div>
  <div class="end"><button class="btn" data-act="close-sheet">Cancel</button><button class="btn main" data-act="create">${ic('plus')}<span>Create</span></button></div></div></div>`;
}
function dock(){
 return `<div class="dock" aria-label="Mockup controls"><button class="btn quiet" data-act="dock">Mockup</button><div class="grp">
  <select data-act="state" aria-label="Screen state">${['default','empty','loading','error','success'].map(s=>`<option value="${s}" ${s===state?'selected':''}>${s[0].toUpperCase()+s.slice(1)}</option>`).join('')}</select></div></div>`;
}
function render(){
 const v={home,project,coming,photos,settings}[view]||home;
 document.getElementById('app').innerHTML=`<div class="app view-${view}">${sidebar()}<div class="content">${v()}</div>${menuOpen?'<div class="menu-scrim" data-act="menu"></div>':''}</div>${sheet?sheetHtml():''}${toast?`<div class="toast" role="status">${status('done',toast)}<button class="btn quiet" data-act="undo">Undo</button></div>`:''}${dock()}`;
 const ph=document.querySelector('.phases'),now=ph&&ph.querySelector('.now');if(ph&&now&&ph.scrollWidth>ph.clientWidth)ph.scrollLeft=now.offsetLeft-ph.offsetLeft-60;
 if(Q.has('audit'))setTimeout(audit,50);
}
document.addEventListener('click',e=>{
 const el=e.target.closest('[data-act]');if(!el)return;const a=el.dataset.act;
 if(a==='close-sheet-bg'&&e.target!==el)return;
 if(['toast','noop','fold','menu','retry','undo','create','close-sheet','close-sheet-bg','pal','dock'].includes(a))e.preventDefault();
 if(a==='toast'){toast=el.dataset.msg;render();clearTimeout(window._t);window._t=setTimeout(()=>{toast=null;render()},4000);}
 if(a==='fold'){folded=!folded;render();}
 if(a==='menu'){menuOpen=!menuOpen;render();}
 if(a==='retry'){state='loading';render();setTimeout(()=>{state='default';render()},900);}
 if(a==='undo'){toast=null;render();}
 if(a==='create'){sheet=false;state='default';toast='Project created';history.replaceState(null,'','#home');render();}
 if(a==='close-sheet'||a==='close-sheet-bg'){sheet=false;history.replaceState(null,'','#home');render();}
 if(a==='pal'){palette=el.dataset.v;document.documentElement.dataset.palette=palette;render();}
 if(a==='dock'){el.parentElement.classList.toggle('closed');}
});
document.addEventListener('change',e=>{if(e.target.dataset.act==='state'){state=e.target.value;toast=state==='success'?(view==='project'?'Marked done':'Project created'):null;render();}});
document.addEventListener('input',e=>{if(e.target.dataset.act==='ba'){document.querySelector('.ba').style.setProperty('--cut',e.target.value+'%')}});
window.addEventListener('hashchange',()=>{parseHash();menuOpen=false;render();window.scrollTo(0,0)});
/* ---------- audit: measure what is actually on screen ---------- */
function lum(c){const m=c.match(/[\d.]+/g).map(Number);const v=m.slice(0,3).map(x=>{x/=255;return x<=0.04045?x/12.92:Math.pow((x+0.055)/1.055,2.4)});return 0.2126*v[0]+0.7152*v[1]+0.0722*v[2]}
function bgOf(el){while(el){const c=getComputedStyle(el).backgroundColor;const m=c.match(/[\d.]+/g);if(m&&(m.length<4||+m[3]>0.99))return c;el=el.parentElement}return 'rgb(255,255,255)'}
function inScroller(el){let e=el.parentElement;while(e&&e!==document.body){const o=getComputedStyle(e).overflowX;if(o==='auto'||o==='scroll')return true;e=e.parentElement}return false}
function audit(){
 const vis=el=>{const r=el.getBoundingClientRect();const s=getComputedStyle(el);return r.width>0&&r.height>0&&s.visibility!=='hidden'&&s.display!=='none'&&!el.closest('.dock')&&!el.closest('.visually-hidden')};
 const taps=[...document.querySelectorAll('a,button,input,select,summary')].filter(vis).map(el=>{const r=el.getBoundingClientRect();return {t:(el.textContent||el.getAttribute('aria-label')||el.placeholder||el.tagName).trim().slice(0,40),w:Math.round(r.width),h:Math.round(r.height)}});
 const smallTaps=taps.filter(t=>t.w<48||t.h<48);
 const pairs={};let minMain=99,minSec=99,minFont=99;const clipped=[];
 document.querySelectorAll('#app *').forEach(el=>{
  if(!vis(el))return;
  const own=[...el.childNodes].some(n=>n.nodeType===3&&n.textContent.trim());
  if(own){const s=getComputedStyle(el);const fg=s.color,bg=bgOf(el);const a=lum(fg),b=lum(bg);const r=(Math.max(a,b)+0.05)/(Math.min(a,b)+0.05);
   const secT=!!el.closest('.sec');const k=fg+' on '+bg+(secT?' (secondary)':'');pairs[k]=Math.round(r*100)/100;
   if(secT)minSec=Math.min(minSec,r);else minMain=Math.min(minMain,r);minFont=Math.min(minFont,parseFloat(s.fontSize));
   if(el.clientWidth>0&&el.scrollWidth>el.clientWidth+1&&!el.closest('.phases')||(el.closest('.phases')&&el.clientWidth>0&&el.scrollWidth>el.clientWidth+1&&!el.matches('.phases')))clipped.push(el.textContent.trim().slice(0,40));
   const rr=el.getBoundingClientRect();if(rr.right>innerWidth+1&&!el.closest('.side')&&!inScroller(el))clipped.push('off-right:'+el.textContent.trim().slice(0,40));}
 });
 document.querySelectorAll('#app .btn').forEach(b=>{if(vis(b)&&b.scrollWidth>b.clientWidth+1)clipped.push('btn-overflow:'+b.textContent.trim().slice(0,30))});
 const docW=document.documentElement.scrollWidth;const wide=[...document.querySelectorAll('#app *')].filter(e=>!e.closest('.side')&&!e.closest('.phases')&&e.getBoundingClientRect().right>innerWidth+1).slice(0,5).map(e=>e.className&&e.className.baseVal!==undefined?e.tagName:(e.tagName+'.'+e.className));
 const out={dir:DIR,palette,state,view,vw:innerWidth,pairs,minMain:+minMain.toFixed(2),minSec:+minSec.toFixed(2),minFont,taps:taps.length,smallTaps,clipped,hScroll:docW>innerWidth+1,wide};
 const pre=document.createElement('pre');pre.id='audit-out';pre.textContent=JSON.stringify(out);document.body.appendChild(pre);
}
render();
})();
