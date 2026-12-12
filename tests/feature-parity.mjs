// Functional oracle: exercise the same behaviors against the original live site
// and candidate, not merely compare the initial DOM.
import { chromium } from "playwright";
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
const base=process.env.QA_URL||"http://127.0.0.1:24659";
const differential=process.env.QA_SKIP_PARITY!=="1";
const original=process.env.QA_BASELINE||"https://portfolio.greyghst.my.id";
const dir=process.env.QA_DIR||"qa-local/feature-parity/results";
await mkdir(dir,{recursive:true});
const browser=await chromium.launch({args:["--no-proxy-server",...(process.env.QA_HOST_RULE?["--host-resolver-rules="+process.env.QA_HOST_RULE]:[])]});
const report=[];
const failures=[];
const run=async(name,fn)=>{
 try{await fn();report.push({name,ok:true});console.log("PASS",name);}
 catch(e){failures.push({name,error:e.stack||String(e)});console.error("FAIL",name,e.stack||String(e));}
};
const selector=".lab-canvas";
async function pair(locale,body,options={}){
 const endpoints=differential?[original,base]:[base];
 const contexts=await Promise.all(endpoints.map(()=>browser.newContext({viewport:{width:1440,height:900},colorScheme:"dark",reducedMotion:"no-preference",...options})));
 const pages=await Promise.all(contexts.map(c=>c.newPage()));
 try{
  await Promise.all(pages.map(async(p,i)=>{
   const errors=[];p.on("pageerror",e=>errors.push(e.message));p.__errors=errors;
   await p.addInitScript(()=>{
    window.__fx=[];window.__arcs=[];window.__requests=[];
    const animate=Element.prototype.animate;
    Element.prototype.animate=function(frames,opts){window.__fx.push({cls:this.className,frames,opts});return animate.call(this,frames,opts);};
    const arc=CanvasRenderingContext2D.prototype.arc;
    CanvasRenderingContext2D.prototype.arc=function(x,y,r,...rest){if(r>10)window.__arcs.push(r);return arc.call(this,x,y,r,...rest);};
   });
  }));
  const visit=async(path)=>Promise.all(pages.map(async(p,i)=>{
   const url=endpoints[i]+(locale==="id"?"/id":"")+path;
   const response=await p.goto(url,{waitUntil:"domcontentloaded"});
   assert.equal(response.status(),200);
   await p.locator(".theme-switch").waitFor({state:"visible"});
   if(endpoints[i]===base)await p.waitForFunction(()=>document.documentElement.dataset.rustReady==="true");
   await p.evaluate(()=>document.fonts.ready);
  }));
  await body(pages,visit);
  for(const p of pages)assert.deepEqual(p.__errors,[]);
 }finally{await Promise.all(contexts.map(c=>c.close()));}
}
const all=async(pages,fn)=>Promise.all(pages.map(fn));
const same=async(pages,fn)=>{const [a,b]=await all(pages,fn);if(pages.length===2)assert.deepEqual(b,a);return a;};
const wait=async(p,fn,arg)=>{try{return await p.waitForFunction(fn,arg,{timeout:5000});}catch(e){throw new Error(p.url()+" WAIT: "+fn.toString(),{cause:e});}};
const hash=p=>p.locator(selector).evaluate(c=>c.toDataURL());
const preview=p=>p.locator(".work-preview").evaluate(el=>({title:el.querySelector("strong").textContent,label:el.querySelector(".preview-caption span").textContent,src:el.querySelector("img").getAttribute("src")}));
const point=(p,sel)=>p.locator(sel).first().evaluate(el=>{const r=el.getBoundingClientRect();return {x:r.left+r.width*.32,y:r.top+r.height*.4};});
try{
for(const locale of ["en","id"]){
 await run(locale+" theme, menu, locale, motion, canvas pulse",()=>pair(locale,async(pages,visit)=>{
  await visit("/");
  await all(pages,p=>p.locator(selector).waitFor({state:"visible"}));
  assert.deepEqual(await same(pages,p=>p.locator("html").evaluate(e=>({lang:e.lang,scheme:getComputedStyle(e).colorScheme}))),{lang:locale,scheme:"dark"});
  await all(pages,p=>p.locator(".theme-switch").click());
  assert.equal(await same(pages,p=>p.locator("html").getAttribute("data-theme")),"light");
  await all(pages,p=>p.keyboard.press("Control+k"));
  await all(pages,p=>p.locator(".quick-dialog").waitFor({state:"visible"}));
  await same(pages,p=>p.locator(".quick-dialog nav a").evaluateAll(es=>es.map(e=>[e.textContent.trim(),e.getAttribute("href")])));
  await all(pages,p=>p.locator(".motion-preference").click());
  await all(pages,p=>p.keyboard.press("Escape"));
  await all(pages,p=>p.waitForTimeout(180));
  for(const p of pages){assert.equal(await p.locator("html").getAttribute("data-ambient-paused"),"true");const h=await hash(p);await p.waitForTimeout(200);assert.equal(await hash(p),h);assert.ok(await p.locator(".quick-trigger").evaluate(e=>e===document.activeElement));}
  await all(pages,p=>p.locator(".locale-switch").click());
  await all(pages,p=>p.locator(".theme-switch").waitFor({state:"visible"}));
  assert.equal(await same(pages,p=>p.locator("html").getAttribute("data-theme")),"light");
  assert.equal(await same(pages,p=>p.locator("html").getAttribute("data-ambient-paused")),"true");
  assert.equal(await same(pages,p=>p.locator("html").getAttribute("lang")),locale==="en"?"id":"en");
  await all(pages,p=>p.locator(".quick-trigger").click());
  await all(pages,p=>p.locator(".motion-preference").click());
  await all(pages,p=>p.locator(".quick-top button").click());
  await all(pages,async p=>{
    await p.waitForTimeout(150);
    const h=await hash(p);await wait(p,old=>document.querySelector(".lab-canvas").toDataURL()!==old,h);
    // Find an actual pointer target within the hero, excluding copy and links.
    const pt=await p.locator("[data-signal]").evaluate(el=>{
     const r=el.getBoundingClientRect();
     for(const f of [.8,.9,.7,.6])for(const g of [.4,.55,.3,.65]){
      const x=r.left+r.width*f,y=r.top+r.height*g,t=document.elementFromPoint(x,y);
      if(t?.closest("[data-signal]")&&!t.closest("a,button,.hero-copy"))return{x,y};
     }
     return null;
    });
    assert.ok(pt,"clickable hero background");
    await p.evaluate(()=>window.__arcs=[]);
    await p.mouse.click(pt.x,pt.y);
    await wait(p,()=>window.__arcs.length>0);
  });
 }));
 await run(locale+" magnetic cursor, spotlight, tilt, section rail and progress",()=>pair(locale,async(pages,visit)=>{
  await visit("/");
  await all(pages,async p=>{
   const pt=await point(p,".hero-actions [data-magnetic]");await p.mouse.move(pt.x,pt.y);
   await wait(p,()=>document.querySelector(".cursor").classList.contains("is-visible")&&!!document.querySelector(".hero-actions [data-magnetic]").style.getPropertyValue("--mag-x"));
  });
  await same(pages,p=>p.locator(".cursor-label").textContent());
  await all(pages,async p=>{
   // Scroll while the pointer is still over the magnetic element.
   await p.evaluate(()=>window.scrollTo({top:100,behavior:"instant"}));
   await wait(p,()=>!document.querySelector(".hero-actions [data-magnetic]").style.getPropertyValue("--mag-x"));
   const row=p.locator("[data-work-card]").first();
   await row.evaluate(e=>window.scrollTo({top:scrollY+e.getBoundingClientRect().top-200,behavior:"instant"}));
   await p.waitForTimeout(800);
   const rp=await point(p,"[data-work-card]");
   const hit=await p.evaluate(({x,y})=>({tier:document.documentElement.dataset.motionTier,hit:document.elementFromPoint(x,y)?.closest("[data-spotlight]")?.outerHTML.slice(0,180)}),rp);
   assert.equal(hit.tier,"normal",p.url()+" motion tier");
   assert.ok(hit.hit?.includes("project-row"),JSON.stringify(hit));
   await p.mouse.move(rp.x,rp.y);
   await wait(p,()=>document.querySelector("[data-work-card]").classList.contains("spot-active"));
   const effects=await row.evaluate(e=>["--spot-x","--spot-y","--tilt-x","--tilt-y"].map(k=>e.style.getPropertyValue(k)));
   assert.ok(effects.every(Boolean));
   await p.mouse.move(5,5);await wait(p,()=>!document.querySelector("[data-work-card]").classList.contains("spot-active"));
   const rail=p.locator('.chapter-rail a[href="#connect"]');await rail.click();
   await wait(p,()=>document.querySelector('.chapter-rail a[href="#connect"]').getAttribute("aria-current")==="location");
   await p.evaluate(()=>window.scrollTo({top:document.documentElement.scrollHeight,behavior:"instant"}));
   await wait(p,()=>document.querySelector("[data-site-progress]").style.transform==="scaleX(1)");
  });
  await same(pages,p=>p.locator(".chapter-rail a[aria-current]").getAttribute("href"));
 }));
 await run(locale+" every filter, preview image, keyboard, animation parity",()=>pair(locale,async(pages,visit)=>{
  await visit("/work/");
  const expected=[5,1,2,2];
  for(let i=0;i<4;i++){
   await all(pages,p=>p.locator(".index-filters button").nth(i).click());
   await all(pages,p=>wait(p,n=>document.querySelectorAll("[data-work-card]").length===n,expected[i]));
   const slugs=await same(pages,p=>p.locator("[data-work-card]").evaluateAll(es=>es.map(e=>e.dataset.slug)));
   assert.equal(slugs.length,expected[i]);
   await same(pages,preview);
   await all(pages,async p=>{
    const row=p.locator(".index-item").last();
    await row.hover();
    await wait(p,title=>document.querySelector(".preview-caption strong").textContent===title,await row.locator(".project-title").textContent());
    assert.equal((await preview(p)).src,await row.locator("img").getAttribute("src"));
    await row.locator("a").focus();
    await p.keyboard.press("Escape");await wait(p,()=>document.querySelector(".preview-caption strong").textContent===document.querySelector(".project-title").textContent);
    await p.locator(".theme-switch").focus();
    await row.locator("a").focus();await wait(p,()=>document.querySelector(".preview-caption strong").textContent===document.activeElement.querySelector(".project-title")?.textContent);
    await p.locator(".theme-switch").focus();await wait(p,()=>document.querySelector(".preview-caption strong").textContent===document.querySelector(".project-title").textContent);
   });
  }
  await all(pages,p=>p.evaluate(()=>{window.__fx=[];document.querySelectorAll(".index-filters button")[0].click();}));
  await all(pages,p=>wait(p,()=>window.__fx.some(e=>e.opts?.duration===210)));
  await same(pages,p=>p.evaluate(()=>window.__fx.filter(e=>e.opts?.duration===210).map(e=>({frames:e.frames,opts:e.opts}))));
  await all(pages,p=>p.emulateMedia({reducedMotion:"reduce"}));
  await all(pages,p=>wait(p,()=>[...document.querySelectorAll(".index-item")].every(e=>e.getAnimations().length===0)));
  await all(pages,p=>p.evaluate(()=>{window.__fx=[];document.querySelectorAll(".index-filters button")[1].click();}));
  await all(pages,p=>p.waitForTimeout(80));assert.deepEqual(await same(pages,p=>p.evaluate(()=>window.__fx)),[]);
 }));
 await run(locale+" detail progress, next project, contact and navigation",()=>pair(locale,async(pages,visit)=>{
  await visit("/work/predictive-maintenance/");
  await same(pages,p=>p.locator("main a").evaluateAll(es=>es.map(e=>[e.textContent.trim(),e.getAttribute("href")])));
  await all(pages,p=>p.evaluate(()=>window.scrollTo({top:document.documentElement.scrollHeight,behavior:"instant"})));
  await all(pages,p=>wait(p,()=>document.querySelector("[data-reading-progress]").style.transform==="scaleX(1)"));
  await visit("/contact/");
  await same(pages,p=>p.locator("main a").evaluateAll(es=>es.map(e=>[e.textContent.trim(),e.getAttribute("href")])));
  await visit("/about/");
  await same(pages,p=>p.locator("main a").evaluateAll(es=>es.map(e=>[e.textContent.trim(),e.getAttribute("href")])));
 }));
}
await run("motion tier low and reduced-motion dynamic behavior",()=>pair("en",async(pages,visit)=>{
 await visit("/");
 await all(pages,async p=>{
  await p.evaluate(()=>document.documentElement.dataset.motionTier="low");
  await p.waitForTimeout(200);const before=await hash(p);await p.waitForTimeout(250);assert.equal(await hash(p),before);
  await p.mouse.move(900,400);assert.equal(await p.locator(".cursor").isVisible(),false);
  await p.evaluate(()=>document.documentElement.dataset.motionTier="normal");
  await wait(p,h=>document.querySelector(".lab-canvas").toDataURL()!==h,before);
  await p.emulateMedia({reducedMotion:"reduce"});await p.waitForTimeout(200);const h=await hash(p);await p.waitForTimeout(200);assert.equal(await hash(p),h);
 });
}));
await run("canvas orbit-wave-mesh cycle and offscreen suspension",()=>pair("en",async(pages,visit)=>{
 await visit("/");
 await all(pages,async p=>{
  const form=()=>p.locator(selector).getAttribute("data-form");
  assert.equal(await form(),"orbit");
  for(const mode of ["wave","mesh"])await p.waitForFunction(m=>document.querySelector(".lab-canvas").dataset.form===m,mode,{timeout:20000});
  await p.evaluate(()=>window.scrollTo({top:document.documentElement.scrollHeight,behavior:"instant"}));
  await p.waitForTimeout(300);const h=await hash(p);await p.waitForTimeout(350);assert.equal(await hash(p),h);
  await p.evaluate(()=>window.scrollTo({top:0,behavior:"instant"}));
  await wait(p,h=>document.querySelector(".lab-canvas").toDataURL()!==h,h);
 });
},{viewport:{width:800,height:900}}));
await run("adaptive motion degradation with slow active frames",()=>pair("en",async(pages,visit)=>{
 await all(pages,p=>p.addInitScript(()=>{
  const native=window.requestAnimationFrame.bind(window),cancel=window.cancelAnimationFrame.bind(window);
  let id=0;const pending=new Map();
  window.requestAnimationFrame=fn=>{if(!window.__slow)return native(fn);const n=--id;pending.set(n,setTimeout(()=>{pending.delete(n);fn(performance.now())},45));return n;};
  window.cancelAnimationFrame=n=>{if(n>=0)return cancel(n);clearTimeout(pending.get(n));pending.delete(n);};
 }));
 await visit("/");
 await all(pages,async p=>{
  await p.waitForTimeout(2700);
  await p.evaluate(()=>window.__slow=true);
  await p.mouse.move(700,200);
  for(let i=0;i<24;i++){await p.mouse.move(i%2?900:650,300);await p.waitForTimeout(48);}
  await wait(p,()=>document.documentElement.dataset.motionTier==="low");
  assert.equal(await p.locator(".cursor").isVisible(),false);
  await p.waitForTimeout(150);const h=await hash(p);await p.waitForTimeout(220);assert.equal(await hash(p),h);
 });
}));
await run("below-fold reveal stagger and reduced-motion cancellation",()=>pair("en",async(pages,visit)=>{
 await visit("/");
 await all(pages,async p=>{
  const group=p.locator(".home-experience");
  await group.waitFor({state:"attached"});
  await p.waitForTimeout(250);
  const top=await group.evaluate(e=>e.getBoundingClientRect().top);
  assert.ok(top>900,"test requires initially below-fold group");
  await p.evaluate(()=>window.__fx=[]);
  await group.evaluate(e=>window.scrollTo({top:scrollY+e.getBoundingClientRect().top-300,behavior:"instant"}));
  await wait(p,()=>window.__fx.some(e=>e.opts?.duration===520&&e.opts.delay===65));
  const effects=await p.evaluate(()=>window.__fx.filter(e=>e.opts?.duration===520));
  assert.ok(effects.every(e=>e.frames[0].opacity===.42&&e.frames[0].transform==="translateY(22px)"&&e.opts.easing==="cubic-bezier(.16,1,.3,1)"));
  await p.emulateMedia({reducedMotion:"reduce"});
  await wait(p,()=>document.getAnimations().every(a=>a.effect?.getTiming().duration!==520));
 });
}));
await run("touch layout and mobile menu",()=>pair("id",async(pages,visit)=>{
 await visit("/");await all(pages,p=>p.locator(".quick-trigger").tap());
 await all(pages,p=>p.locator(".quick-dialog").waitFor({state:"visible"}));
 await same(pages,p=>p.locator(".quick-dialog nav a").evaluateAll(es=>es.map(e=>e.getAttribute("href"))));
 await all(pages,p=>p.locator(".quick-top button").tap());
 await all(pages,p=>p.locator(".quick-dialog").waitFor({state:"hidden"}));
 assert.equal(await same(pages,p=>p.locator(".cursor").isVisible()),false);
},{viewport:{width:390,height:844},hasTouch:true,isMobile:true}));
await run("versioned runtime ignores stale legacy JavaScript and CSS and all four assets load",async()=>{
 const p=await browser.newPage();const requests=[];const failed=[];const errors=[];
 p.on("request",r=>requests.push(new URL(r.url()).pathname));p.on("requestfailed",r=>failed.push(r.url()));p.on("pageerror",e=>errors.push(e.message));
 // Force legacy cached URLs to be invalid. They must never be requested.
 await p.route("**/wasm/grey_portfolio_rust.js",r=>r.fulfill({contentType:"application/javascript",body:"throw new Error('stale cached glue')"}));
 await p.route("**/style.css",r=>new URL(r.request().url()).pathname==="/style.css"?r.fulfill({contentType:"text/css",body:"body {display:none!important}"}):r.continue());
 await p.route("**/boot.js",r=>new URL(r.request().url()).pathname==="/boot.js"?r.fulfill({contentType:"application/javascript",body:"throw new Error('stale boot')"}):r.continue());
 try{
  await p.goto(base+"/");await wait(p,()=>document.documentElement.dataset.rustReady==="true");
  const boot=new URL(await p.locator("script[type=module]").getAttribute("src"),base).pathname;
  assert.match(boot,/^\/wasm\/[a-f0-9]{64}\/boot\.js$/);
  for(const file of ["boot.js","grey_portfolio_rust.js","grey_portfolio_rust_bg.wasm","style.css"])assert.ok(requests.includes(boot.replace("boot.js",file)),file);
  assert.ok(!requests.includes("/boot.js")&&!requests.includes("/wasm/grey_portfolio_rust.js")&&!requests.includes("/style.css"));
  assert.deepEqual(failed,[]);assert.deepEqual(errors,[]);
  await p.locator(".theme-switch").click();await p.locator(".quick-trigger").click();assert.ok(await p.locator(".quick-dialog").isVisible());
 }finally{await p.close();}
});
await run("WASM network failure preserves accessible static fallback",async()=>{
 const p=await browser.newPage({viewport:{width:390,height:844}});
 try{
  await p.route("**/*_bg.wasm",r=>r.abort());
  for(const route of ["/","/id/","/work/","/id/work/"]){
   await p.goto(base+route,{waitUntil:"networkidle"});
   assert.ok(await p.locator("h1").isVisible());
   assert.equal(await p.locator(".theme-switch").isVisible(),false);
   assert.notEqual(await p.locator("html").getAttribute("data-rust-ready"),"true");
   if(route.includes("work"))assert.equal(await p.locator("[data-work-card]").count(),5);
   else assert.ok(await p.locator(".lab-fallback").isVisible());
  }
 }finally{await p.close();}
});
}finally{await browser.close();await writeFile(dir+"/report.json",JSON.stringify({report,failures},null,2));}
console.log("Feature parity:",report.length,"passed;",failures.length,"failed");
if(failures.length)process.exitCode=1;
