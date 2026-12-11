import { createRequire } from "node:module";
import { resolve } from "node:path";
import { mkdir, writeFile } from "node:fs/promises";
import assert from "node:assert/strict";
const require=createRequire(resolve(process.env.QA_NODE_MODULES||"tests/node_modules","package.json"));
const {chromium}=require("playwright");
const base=process.env.QA_URL||"http://127.0.0.1:24659";
const dir=process.env.QA_DIR||"qa-local/lifecycle";
await mkdir(dir,{recursive:true});
const b=await chromium.launch({args:["--no-proxy-server",...(process.env.QA_HOST_RULE?["--host-resolver-rules="+process.env.QA_HOST_RULE]:[])]});
const cases=[];
try{
 const p=await b.newPage({viewport:{width:1440,height:900},reducedMotion:"no-preference"});
 const errors=[];p.on("pageerror",e=>errors.push(e.message));
 await p.addInitScript(()=>{
  const listeners=new Map(), frames=new Set(), observers=new Set();
  let uid=0;const ids=new WeakMap();const id=o=>{if(!ids.has(o))ids.set(o,++uid);return ids.get(o)};
  const add=EventTarget.prototype.addEventListener, remove=EventTarget.prototype.removeEventListener;
  EventTarget.prototype.addEventListener=function(type,fn,opts){if(fn){const key=[id(this),type,id(fn),typeof opts==="boolean"?opts:!!opts?.capture].join(":");listeners.set(key,true)}return add.call(this,type,fn,opts)};
  EventTarget.prototype.removeEventListener=function(type,fn,opts){if(fn){const key=[id(this),type,id(fn),typeof opts==="boolean"?opts:!!opts?.capture].join(":");listeners.delete(key)}return remove.call(this,type,fn,opts)};
  const raf=window.requestAnimationFrame.bind(window),cancel=window.cancelAnimationFrame.bind(window);
  window.requestAnimationFrame=fn=>{const n=raf(t=>{frames.delete(n);fn(t)});frames.add(n);return n};window.cancelAnimationFrame=n=>{frames.delete(n);return cancel(n)};
  for(const key of ["IntersectionObserver","ResizeObserver","MutationObserver"]){const Original=window[key];window[key]=class extends Original{observe(...a){if(key!=="MutationObserver"||a[1]?.attributeFilter?.includes("data-motion-tier"))observers.add(this);return super.observe(...a)}disconnect(){observers.delete(this);return super.disconnect()}}}
  window.__resources=()=>({listeners:listeners.size,frames:frames.size,observers:observers.size});
 });
 for(const path of ["/","/work/","/id/work/"]){
  await p.goto(base+path);
  await p.waitForFunction(()=>document.documentElement.dataset.rustReady==="true");
  const result=await p.evaluate(async path=>{
   const mod=await import(new URL("grey_portfolio_rust.js",document.querySelector("script[type=module]").src).href), wasm=await mod.default();
   const sleep=ms=>new Promise(r=>setTimeout(r,ms));
   const check=(condition,message)=>{if(!condition)throw new Error(message)};
   const read=()=>window.__resources();
   mod.unmount();await sleep(50);const clean=read();
   check(clean.frames===0&&clean.observers===0,"unmount did not stop resources: "+JSON.stringify(clean));
   let warm=0;
   for(let i=0;i<30;i++){
    mod.mount();mod.mount();await sleep(35);
    if(path.includes("/work/")){
      const first=document.querySelector(".index-item a");first.focus();
      // Deliberately preserve focus while clicking programmatically: removal must not reenter a borrowed Rust state.
      document.querySelector('[data-filter="embedded"]').click();
      check(document.querySelectorAll("[data-work-card]").length===2,"typed filter mismatch");
    } else {
      const theme=document.querySelector(".theme-switch");theme.click();theme.click();
    }
    mod.unmount();await sleep(20);
    const current=read();
    check(current.listeners===clean.listeners&&current.frames===0&&current.observers===0,JSON.stringify({cycle:i,clean,current}));
    if(path.includes("/work/"))check(document.querySelectorAll("[data-work-card]").length===5,"fallback rows not restored");
    if(i===4)warm=wasm.memory.buffer.byteLength;
   }
   const final=wasm.memory.buffer.byteLength;
   check(final<=warm+1024*1024,"WASM linear memory grew by more than 1 MiB after warmup");
   mod.mount();await sleep(50);
   window.dispatchEvent(new PageTransitionEvent("pagehide",{persisted:true}));await sleep(50);
   check(read().frames===0,"pagehide did not suspend RAF");
   window.dispatchEvent(new PageTransitionEvent("pageshow",{persisted:true}));await sleep(100);
   check(document.documentElement.dataset.rustReady==="true","pageshow lost runtime");
   return {path,cycles:30,clean,warm,final,restored:read()};
  },path);
  cases.push(result);
 }
 assert.deepEqual(errors,[]);
}finally{await b.close()}
await writeFile(dir+"/report.json",JSON.stringify({cases},null,2));console.log(JSON.stringify(cases));
