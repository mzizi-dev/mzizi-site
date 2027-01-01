
if(location.search.includes("open"))for(const d of document.querySelectorAll("details"))d.open=true;const out=[];const W=innerWidth;
if(document.documentElement.scrollWidth>W)out.push("PAGE WIDER: "+document.documentElement.scrollWidth);
for(const c of document.querySelectorAll(".c")){const room=c.clientWidth;const t=c.dataset.t;
 for(const e of c.querySelectorAll("*")){const b=getComputedStyle(e).display==='inline'&&e.parentElement?e.parentElement:e;const r=b.getBoundingClientRect();if(!r.width||e.closest('[data-slot=said],[data-slot$=scroll],thead,svg'))continue;
  if(r.right>c.getBoundingClientRect().right+1)out.push(t+": "+(e.dataset.slot||e.tagName)+" sticks out "+Math.round(r.right-c.getBoundingClientRect().right));
  const own=[...e.childNodes].some(n=>n.nodeType===3&&n.textContent.trim().length>24);
  if(own){const lines=r.height/parseFloat(getComputedStyle(e).lineHeight);if(r.width<(W<390?155:200)&&lines>1.5)out.push(t+": "+(e.dataset.slot||e.tagName)+" "+Math.round(r.width)+" of "+Math.round(room)+"px, "+Math.round(lines)+" lines");
   if(e.scrollWidth>e.clientWidth+1&&getComputedStyle(e).overflow!=="visible")out.push(t+": "+(e.dataset.slot||e.tagName)+" cut off");}}
 for(const e of c.querySelectorAll("a,button,input,textarea,summary,select")){const r=e.getBoundingClientRect();if(!r.width||e.dataset.slot==="card-link")continue;const a=getComputedStyle(e,"::after");const h=Math.max(r.height,parseFloat(a.height)||0),w=Math.max(r.width,parseFloat(a.width)||0);const fl=W<1024?45:24;if(h<fl-.5||w<fl-.5)out.push(t+": target "+(e.dataset.slot||e.tagName)+" "+Math.round(w)+"x"+Math.round(h));}}
document.querySelector("pre").hidden=!location.search.includes("check");document.querySelector("pre").textContent=W+"px: "+(out.length?[...new Set(out)].join("\n"):"nothing squashed, nothing sticks out, every target big enough");