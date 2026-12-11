import { createRequire } from "node:module";
import { resolve } from "node:path";
import { writeFile,mkdir } from "node:fs/promises";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
const require=createRequire(resolve(process.env.QA_NODE_MODULES||"tests/node_modules","package.json"));
const {chromium,firefox}=require("playwright");
const base=process.env.QA_URL||"http://127.0.0.1:24659";
const dir=process.env.QA_DIR||"qa-local/interactions";
await mkdir(dir,{recursive:true});
const checks=[];
const browser=await chromium.launch({args:["--no-proxy-server",...(process.env.QA_HOST_RULE ? ["--host-resolver-rules="+process.env.QA_HOST_RULE] : [])]});
const errors=[];
const ready=async(p,path)=>{const r=await p.goto(base+path,{waitUntil:"domcontentloaded"});assert.equal(r.status(),200);await p.waitForFunction(()=>document.documentElement.dataset.rustReady==="true");await p.evaluate(()=>document.fonts.ready);};
try{
const c=await browser.newContext({viewport:{width:1440,height:900},colorScheme:"dark",reducedMotion:"no-preference"});
const p=await c.newPage();p.on("pageerror",e=>errors.push(e.message));
await p.addInitScript(()=>{window.__csp=[];window.__reveals=[];document.addEventListener("securitypolicyviolation",e=>window.__csp.push(e.effectiveDirective));const orig=Element.prototype.animate;Element.prototype.animate=function(...a){window.__reveals.push({tag:this.tagName,cls:this.className,delay:a[1]?.delay||0});return orig.apply(this,a);};});
await ready(p,"/");
const hash=()=>p.locator(".lab-canvas").evaluate(c=>c.toDataURL()).then(s=>createHash("sha256").update(s).digest("hex"));
let h=await hash();await p.waitForTimeout(350);assert.notEqual(await hash(),h);checks.push("Canvas runs");
await p.keyboard.press("Control+k");await p.locator(".motion-preference").click();await p.keyboard.press("Escape");await p.waitForTimeout(150);h=await hash();await p.waitForTimeout(350);assert.equal(await hash(),h);checks.push("Pause and Escape");
await ready(p,"/id/");assert.equal(await p.locator("html").getAttribute("data-ambient-paused"),"true");checks.push("Motion persisted across locale");
await p.keyboard.press("Control+k");await p.locator(".motion-preference").click();await p.keyboard.press("Escape");h=await hash();await p.waitForTimeout(350);assert.notEqual(await hash(),h);checks.push("Resume");
await p.mouse.move(1000,450);await p.waitForTimeout(100);assert.ok(await p.locator(".cursor").evaluate(e=>e.classList.contains("is-visible")));checks.push("Custom cursor");
await p.locator(".hero").evaluate(el=>window.scrollTo({top:scrollY+el.getBoundingClientRect().bottom+20,behavior:"instant"}));await p.waitForTimeout(250);h=await hash();await p.waitForTimeout(350);assert.equal(await hash(),h);checks.push("Offscreen canvas idle");
await p.waitForFunction(()=>document.querySelector('.chapter-rail a[href="#overview"]').getAttribute("aria-current")==="location");checks.push("Section rail");
await p.locator(".home-experience").evaluate(el=>window.scrollTo(0,el.getBoundingClientRect().top+scrollY-innerHeight*.42));await p.waitForTimeout(750);assert.ok(await p.evaluate(()=>window.__reveals.length>0));checks.push("Scroll reveal");
await p.locator(".theme-switch").click();assert.equal(await p.locator("html").getAttribute("data-theme"),"light");await ready(p,"/work/");assert.equal(await p.locator("html").getAttribute("data-theme"),"light");checks.push("Theme persisted");
await p.getByRole("button",{name:"Embedded 2",exact:true}).click();assert.equal(await p.locator("[data-work-card]").count(),2);await p.locator(".index-item").last().hover();assert.equal(await p.locator(".preview-caption strong").innerText(),await p.locator(".project-title").last().innerText());checks.push("Filter and pointer preview");
await p.locator(".index-item a").first().focus();assert.equal(await p.locator(".preview-caption strong").innerText(),await p.locator(".project-title").first().innerText());checks.push("Keyboard preview");
await p.emulateMedia({reducedMotion:"reduce"});await p.getByRole("button",{name:"All 5",exact:true}).click();assert.equal(await p.locator("[data-work-card]").count(),5);await p.waitForTimeout(300);assert.equal(await p.locator(".index-item").evaluateAll(es=>es.flatMap(e=>e.getAnimations()).length),0);checks.push("Reduced motion filter");
await ready(p,"/");h=await hash();await p.waitForTimeout(350);assert.equal(await hash(),h);checks.push("Reduced motion canvas idle");
assert.deepEqual(await p.evaluate(()=>window.__csp),[]);assert.deepEqual(errors,[]);checks.push("No page errors or CSP violations");
await c.close();
const nojs=await browser.newContext({javaScriptEnabled:false,viewport:{width:390,height:844}});
const n=await nojs.newPage();for(const path of ["/","/id/about/","/work/","/contact/"]){await n.goto(base+path);assert.ok(await n.locator("h1").isVisible());assert.ok(await n.locator("main").innerText());assert.equal(await n.locator(".theme-switch").isVisible(),false);}
checks.push("Four no-JS routes and native navigation");await nojs.close();
}finally{await browser.close()}
const fp=process.env.FIREFOX_EXECUTABLE;
const f=await firefox.launch({...(fp?{executablePath:fp}:{}),...(process.env.QA_DOH ? {firefoxUserPrefs:{"network.trr.mode":3,"network.trr.uri":process.env.QA_DOH,"network.trr.bootstrapAddress":"1.1.1.1"}} : {})});
try{const p=await f.newPage({reducedMotion:"reduce",viewport:{width:390,height:844}});
for(const path of ["/","/id/about/","/work/","/id/contact/","/work/predictive-maintenance/"]){await ready(p,path);assert.ok(await p.locator("h1").isVisible());assert.ok(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));}checks.push("Firefox five routes");}
finally{await f.close()}
await writeFile(dir+"/report.json",JSON.stringify({checks,errors},null,2));console.log(checks);
