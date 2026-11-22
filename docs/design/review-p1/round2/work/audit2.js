(() => {
function lum(c){const m=c.match(/[\d.]+/g).map(Number);const v=m.slice(0,3).map(x=>{x/=255;return x<=0.04045?x/12.92:Math.pow((x+0.055)/1.055,2.4)});return 0.2126*v[0]+0.7152*v[1]+0.0722*v[2]}
function bgOf(el){while(el){const c=getComputedStyle(el).backgroundColor;const m=c.match(/[\d.]+/g);if(m&&(m.length<4||+m[3]>0.99))return c;el=el.parentElement}return 'rgb(255,255,255)'}
function inScroller(el){let e=el.parentElement;while(e&&e!==document.body){const o=getComputedStyle(e).overflowX;if(o==='auto'||o==='scroll')return true;e=e.parentElement}return false}
 const vis=el=>{const r=el.getBoundingClientRect();const s=getComputedStyle(el);return r.width>0&&r.height>0&&s.visibility!=='hidden'&&s.display!=='none'&&!el.closest('.visually-hidden')};
 const taps=[...document.querySelectorAll('a,button,input,select,summary')].filter(vis).map(el=>{const r=el.getBoundingClientRect();return {t:(el.textContent||el.getAttribute('aria-label')||el.placeholder||el.tagName).trim().slice(0,40),w:Math.round(r.width),h:Math.round(r.height),x:Math.round(r.x),y:Math.round(r.y)}});
 const smallTaps=taps.filter(t=>t.w<48||t.h<48);
 const pairs={};let minMain=99,minSec=99,minFont=99;const clipped=[];const small=[];
 document.querySelectorAll('body *').forEach(el=>{
  if(!vis(el))return;
  const own=[...el.childNodes].some(n=>n.nodeType===3&&n.textContent.trim());
  if(own){const s=getComputedStyle(el);const fg=s.color,bg=bgOf(el);const a=lum(fg),b=lum(bg);const r=(Math.max(a,b)+0.05)/(Math.min(a,b)+0.05);
   const secT=!!el.closest('.sec');const k=fg+' on '+bg+(secT?' (secondary)':'');pairs[k]=Math.round(r*100)/100;
   if(secT)minSec=Math.min(minSec,r);else minMain=Math.min(minMain,r);const fs=parseFloat(s.fontSize);minFont=Math.min(minFont,fs);if(fs<15)small.push(el.textContent.trim().slice(0,40)+'@'+fs);
   if(el.clientWidth>0&&el.scrollWidth>el.clientWidth+1&&!el.closest('.phases'))clipped.push(el.textContent.trim().slice(0,40));
   const rr=el.getBoundingClientRect();if(rr.right>innerWidth+1&&!el.closest('.side')&&!inScroller(el))clipped.push('off-right:'+el.textContent.trim().slice(0,40));}
 });
 document.querySelectorAll('body .btn').forEach(b=>{if(vis(b)&&b.scrollWidth>b.clientWidth+1)clipped.push('btn-overflow:'+b.textContent.trim().slice(0,30))});
 const docW=document.documentElement.scrollWidth;
 const fonts=[...document.fonts].map(f=>f.family+' '+f.weight+' '+f.status);
 const side=document.querySelector('.side'); const sw=side?Math.round(side.getBoundingClientRect().width):null;
 const tiles=[...document.querySelectorAll('.tile')].filter(vis).map(t=>Math.round(t.getBoundingClientRect().width));
 const needs=[...document.querySelectorAll('.need')].filter(vis).map(t=>[Math.round(t.getBoundingClientRect().width),Math.round(t.getBoundingClientRect().height)]);
 const txt=document.body.innerText;
 const labels=[...document.querySelectorAll('label')].filter(vis).map(l=>{const f=l.control||l.querySelector('input,select,textarea');const lr=l.getBoundingClientRect();const fr=f?f.getBoundingClientRect():null;return {t:l.innerText.trim().slice(0,50),hasField:!!f,gap:fr?Math.round(fr.top-lr.top):null,fieldH:fr?Math.round(fr.height):null,fieldW:fr?Math.round(fr.width):null}});
 const fields=[...document.querySelectorAll('input,select,textarea')].filter(vis).map(f=>({name:f.name||f.type,lab:!!(f.labels&&f.labels.length)||!!f.getAttribute('aria-label'),ph:f.placeholder||'',h:Math.round(f.getBoundingClientRect().height),phColor:getComputedStyle(f,'::placeholder').color}));
 const imgs=[...document.querySelectorAll('.photo, .hero, .ba, .map canvas, svg image')].filter(vis).map(e=>e.getBoundingClientRect());
 const overPhoto=[];document.querySelectorAll('body *').forEach(el=>{if(!vis(el))return;const own=[...el.childNodes].some(n=>n.nodeType===3&&n.textContent.trim());if(!own)return;const r=el.getBoundingClientRect();for(const p of imgs){if(r.left<p.right-1&&r.right>p.left+1&&r.top<p.bottom-1&&r.bottom>p.top+1&&!el.closest('.photo,.hero svg')){const z=getComputedStyle(el);overPhoto.push(el.textContent.trim().slice(0,30));break}}});
 return {vw:innerWidth,pairs,minMain:+minMain.toFixed(2),minSec:+minSec.toFixed(2),minFont,small,taps:taps.length,smallTaps,clipped,hScroll:docW>innerWidth+1,docW,fonts,sideW:sw,labels,fields,overPhoto,tiles,needs,text:txt};
})()
