import { createRequire } from "node:module";
import { resolve } from "node:path";
import { mkdir, writeFile } from "node:fs/promises";
import assert from "node:assert/strict";
const require = createRequire(resolve(process.env.QA_NODE_MODULES || "tests/node_modules", "package.json"));
const {chromium, firefox}=require("playwright");
const AxeBuilder=require("@axe-core/playwright").default;
const base=process.env.QA_URL || "http://127.0.0.1:24659";
const baseline=process.env.QA_BASELINE || "http://127.0.0.1:24658";
const dir=process.env.QA_DIR || "qa-local/matrix";
await mkdir(dir,{recursive:true});
const routes=["/","/about/","/work/","/contact/",...["predictive-maintenance","ratze-robotics","environmental-monitoring","sensor-health","personal-portfolio"].map(s=>"/work/"+s+"/")];
const normalize=s=>s.replace(/\s+/g," ").trim();
const b=await chromium.launch({args:["--no-proxy-server",...(process.env.QA_HOST_RULE ? ["--host-resolver-rules="+process.env.QA_HOST_RULE] : [])]});
const results=[],failures=[],parity=[],access=[];
const check=async(width,height,theme,locale)=>{
 const c=await b.newContext({viewport:{width,height},colorScheme:theme,reducedMotion:"reduce"});
 try {
 const p=await c.newPage();
 let errors=[],csp=[];
 p.on("pageerror",e=>errors.push(e.message));
 await p.addInitScript(()=>{window.__csp=[];document.addEventListener("securitypolicyviolation",e=>window.__csp.push(e.effectiveDirective))});
 for(const path of routes){
  const route=(locale==="id"?"/id":"")+path;
  errors=[];
  const r=await p.goto(base+route,{waitUntil:"domcontentloaded"});
  await p.waitForFunction(()=>document.documentElement.dataset.rustReady==="true",{},{timeout:15000});
  await p.evaluate(()=>document.fonts.ready);
  const x=await p.evaluate(()=>({lang:document.documentElement.lang,scheme:getComputedStyle(document.documentElement).colorScheme,overflow:document.documentElement.scrollWidth>innerWidth+1,h1:document.querySelectorAll("h1").length,link:document.querySelector(".locale-switch").getAttribute("href"),csp:window.__csp,body:document.querySelector("main").innerText,headline:document.querySelector("h1").getBoundingClientRect().toJSON(),main:document.querySelector("main").getBoundingClientRect().toJSON()}));
  const item={route,width,height,theme,locale,ok:true};
  try{
   assert.equal(r.status(),200);assert.equal(x.lang,locale);assert.equal(x.scheme,theme);assert.ok(!x.overflow);assert.equal(x.h1,1);assert.deepEqual(x.csp,[]);assert.deepEqual(errors,[]);assert.equal(x.link,(locale==="id"?"":"/id")+path);assert.ok(!x.body.includes("—"));
   if(path==="/about/"){const photo=p.locator(".about-portrait img");await photo.evaluate(e=>e.decode());assert.equal(await photo.getAttribute("src"),"/images/rangga-portrait-v3.webp");assert.ok(await photo.evaluate(e=>e.naturalWidth===720&&e.naturalHeight===780&&Math.abs(e.clientWidth/e.clientHeight-720/780)<0.015));}
   if(width===1440||width===390){
    const v=(await new AxeBuilder({page:p}).withTags(["wcag2a","wcag2aa","wcag21a","wcag21aa","wcag22aa"]).analyze()).violations;
    access.push({route,width,theme,violations:v.map(v=>({id:v.id,nodes:v.nodes.map(n=>n.target)}))});
    assert.equal(v.length,0,JSON.stringify(access.at(-1)));
    if(["/","/about/","/work/","/contact/","/work/predictive-maintenance/"].includes(path))await p.screenshot({path:dir+"/"+locale+"-"+theme+"-"+width+"-"+(path.split("/").filter(Boolean).join("-")||"home")+".jpg",type:"jpeg",quality:76,animations:"disabled"});
   }
   // The 18 routes are compared at desktop in both themes. Original website remains the independent oracle.
   if(width===1440 && process.env.QA_SKIP_PARITY!=="1"){
    const q=await c.newPage();
    try{
     await q.goto(baseline+route,{waitUntil:"domcontentloaded"});await q.locator(".theme-switch").waitFor({state:"visible"});await q.evaluate(()=>document.fonts.ready);
     const y=await q.evaluate(()=>({body:document.querySelector("main").innerText,headline:document.querySelector("h1").getBoundingClientRect().toJSON(),main:document.querySelector("main").getBoundingClientRect().toJSON()}));
     // Approved production promotion updates only the portfolio case's historical stack.
     const expectedBody=normalize(y.body)
       .replace("Next.js · React · TypeScript · CSS · Canvas · Nginx","Rust · WebAssembly · Askama · CSS · Canvas · Nginx")
       .replace("The site uses Next.js, responsive layouts, interactive Canvas graphics, keyboard navigation and reduced-motion support.","Originally built with Next.js, the site now uses Rust and WebAssembly, with responsive layouts, Canvas graphics, keyboard navigation and reduced-motion support.")
       .replace("Website ini menggunakan Next.js, tata letak responsif, grafis Canvas interaktif, navigasi keyboard, dan dukungan pengurangan animasi.","Awalnya menggunakan Next.js, website ini kini memakai Rust dan WebAssembly, dengan tata letak responsif, grafis Canvas, navigasi keyboard, dan dukungan pengurangan animasi.");
     const intentionalContentUpdate=expectedBody!==normalize(y.body);
     const identical=normalize(x.body)===expectedBody;
     const headlineDelta=Math.max(...["x","y","width","height"].map(k=>Math.abs(x.headline[k]-y.headline[k])));
     const mainDelta=Math.abs(x.main.height-y.main.height);
     parity.push({route,theme,identical,headlineDelta,mainDelta,intentionalContentUpdate});
     assert.ok(identical,"Main content differs");
     assert.ok(headlineDelta<=3,"Heading geometry differs "+headlineDelta);
     assert.ok(intentionalContentUpdate?mainDelta<=120:mainDelta<=8,"Main height differs "+mainDelta);
     if(path==="/"||path==="/about/")await q.screenshot({path:dir+"/baseline-"+locale+"-"+theme+"-"+width+"-"+(path==="/"?"home":"about")+".jpg",type:"jpeg",quality:76,animations:"disabled"});
    }finally{await q.close()}
   }
  }catch(e){item.ok=false;item.error=String(e);failures.push(item)}
  results.push(item);
 }
 }catch(e){failures.push({width,height,theme,locale,error:String(e)})}
 finally{await c.close()}
 console.log("Viewport",width,theme,locale,"finished",results.length,"failures",failures.length);
};
try{
 const jobs=[];
 for(const [w,h] of [[320,568],[390,844],[768,1024],[1440,780],[1920,1080]])for(const theme of ["dark","light"])for(const locale of ["en","id"])jobs.push([w,h,theme,locale]);
 for(let i=0;i<jobs.length;i+=2)await Promise.all(jobs.slice(i,i+2).map(x=>check(...x)));
}finally{await b.close();await writeFile(dir+"/report.json",JSON.stringify({results,parity,access,failures},null,2));}
console.log("Results",results.length,"parity",parity.length,"accessibility",access.length,"failures",failures.length);
if(failures.length||results.length!==180||parity.length!==(process.env.QA_SKIP_PARITY==="1"?0:36))process.exitCode=1;
