// Diagnostic lab comparison: same Chromium, viewport, fresh context and alternating order.
// Not a field-data or Lighthouse score. Run separately from other browser QA.
import {chromium} from "playwright";
import {writeFile,mkdir} from "node:fs/promises";
const urls={next:process.env.QA_BASELINE||"https://portfolio.greyghst.my.id",rust:process.env.QA_URL||"https://rust-portfolio.greyghst.my.id"};
const dir=process.env.QA_DIR||"qa-local/performance";
await mkdir(dir,{recursive:true});
const b=await chromium.launch({args:["--no-proxy-server"]});
const rows=[];
try{
 for(let i=0;i<5;i++){
  for(const name of i%2?["rust","next"]:["next","rust"]){
   const c=await b.newContext({viewport:{width:390,height:844},deviceScaleFactor:1,isMobile:true,hasTouch:true,colorScheme:"dark",reducedMotion:"no-preference"});
   const p=await c.newPage();
   await p.addInitScript(()=>{
    window.__lcp=0;
    new PerformanceObserver(list=>{for(const e of list.getEntries())window.__lcp=e.startTime}).observe({type:"largest-contentful-paint",buffered:true});
    window.__ready=0;
    const observe=()=>{const button=document.querySelector(".theme-switch");if(button&&!button.hidden){window.__ready=performance.now();return true}return false};
    const m=new MutationObserver(()=>{if(observe())m.disconnect()});m.observe(document,{subtree:true,childList:true,attributes:true,attributeFilter:["hidden"]});
   });
   try{
    for(const mode of ["cold","warm"]){
     if(mode==="cold")await p.goto(urls[name]+"/",{waitUntil:"load"});else await p.reload({waitUntil:"load"});
     await p.locator(".theme-switch").waitFor({state:"visible"});
     if(name==="rust")await p.waitForFunction(()=>document.documentElement.dataset.rustReady==="true");
     await p.evaluate(()=>document.fonts.ready);
     await p.waitForTimeout(500);
     const metrics=await p.evaluate(()=>{
      const nav=performance.getEntriesByType("navigation")[0],res=performance.getEntriesByType("resource");
      const sums={script:0,wasm:0,css:0};
      for(const r of res){
       const path=new URL(r.name).pathname;
       const k=path.endsWith(".wasm")?"wasm":path.endsWith(".js")?"script":path.endsWith(".css")?"css":null;
       if(k)sums[k]+=r.encodedBodySize;
      }
      return {ttfb:nav.responseStart,load:nav.loadEventEnd,fcp:performance.getEntriesByName("first-contentful-paint")[0]?.startTime??null,lcp:window.__lcp||null,ready:window.__ready||null,requests:res.length+1,transfer:nav.transferSize+res.reduce((n,r)=>n+r.transferSize,0),encoded:nav.encodedBodySize+res.reduce((n,r)=>n+r.encodedBodySize,0),...sums};
     });
     rows.push({site:name,mode,run:i+1,...metrics});console.log(JSON.stringify(rows.at(-1)));
    }
   }finally{await c.close();}
  }
 }
}finally{await b.close();}
const median=a=>{const x=a.filter(v=>Number.isFinite(v)).sort((a,b)=>a-b);return x.length?x[Math.floor(x.length/2)]:null};
const summary={};
for(const site of Object.keys(urls))for(const mode of ["cold","warm"]){
 const group=rows.filter(r=>r.site===site&&r.mode===mode);
 summary[site+"_"+mode]=Object.fromEntries(["ttfb","load","fcp","lcp","ready","requests","transfer","encoded","script","wasm","css"].map(k=>[k,median(group.map(r=>r[k]))]));
}
await writeFile(dir+"/report.json",JSON.stringify({method:"5 alternating paired trials, Chromium mobile viewport 390x844, no artificial throttling, fresh context then reload, public HTTPS, 500ms post-load settling; timings ms, sizes bytes; ready is visible theme control, not field INP",urls,rows,summary},null,2)+"\n");
console.log(JSON.stringify(summary));
