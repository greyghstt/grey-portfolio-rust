"""Verify the public release via HTTPS, including every file and security headers."""
import concurrent.futures
import hashlib
import json
import os
from pathlib import Path
import subprocess
from urllib.parse import quote, urlsplit

base=os.environ.get("QA_URL","https://portfolio.greyghst.my.id").rstrip("/")
host=urlsplit(base).hostname
if not __debug__ or urlsplit(base).scheme!="https" or not host:
    raise SystemExit("HTTPS and enabled integrity assertions required")
release=os.environ.get("QA_RELEASE_ID") or Path("qa-local/release-id").read_text().strip()
ip=os.environ.get("QA_EDGE_IP")
def request(path, method="GET"):
    args=["curl","--proto","=https","--noproxy","*","--silent","--show-error","--max-time","20","--dump-header","-","--request",method]
    if ip:
        args.extend(["--resolve",f"{host}:443:{ip}"])
    raw=subprocess.check_output(args+[base+path])
    headers,body=raw.split(b"\r\n\r\n",1)
    lines=headers.decode("iso-8859-1").splitlines()
    return int(lines[0].split()[1]),{k.lower():v.strip() for k,v in (line.split(":",1) for line in lines[1:] if ":" in line)},body
def check(line):
    expected,path=line.split(None,1)
    path=path.removeprefix("./")
    url="/missing-release-test/" if path=="404.html" else "/"+quote(path.removesuffix("index.html") if path.endswith("index.html") else path)
    code,h,body=request(url)
    assert code==(404 if path=="404.html" else 200),(path,code)
    assert h.get("x-release-id")==release,(path,h.get("x-release-id"))
    assert hashlib.sha256(body).hexdigest()==expected,(path,"hash mismatch")
    return path
with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
    files=list(pool.map(check,Path(os.environ.get("QA_MANIFEST","qa-local/manifest.sha256")).read_text().splitlines()))
checks=[]
def verify(name,condition):
    assert condition,name
    checks.append(name)
code,h,_=request("/")
verify("HTTPS homepage",code==200)
verify("CSP WASM only","'wasm-unsafe-eval'" in h["content-security-policy"] and "'unsafe-eval'" not in h["content-security-policy"])
verify("nosniff",h.get("x-content-type-options")=="nosniff")
verify("frame denial",h.get("x-frame-options")=="DENY")
verify("HSTS","max-age=" in h["strict-transport-security"])
verify("Production indexing permitted","noindex" not in h.get("x-robots-tag","").lower())
wasm_paths=[f for f in files if f.endswith("_bg.wasm")]
verify("WASM MIME",len(wasm_paths)==1 and request("/"+wasm_paths[0])[1]["content-type"].startswith("application/wasm"))
import re
_,_,home=request("/")
verify("Primary canonical",f'rel="canonical" href="{base}/"'.encode() in home)
verify("HTML indexing permitted",b'name="robots" content="index, follow"' in home)
verify("Sitemap advertised",f"Sitemap: {base}/sitemap.xml".encode() in request("/robots.txt")[2])
verify("404 noindex",b'name="robots" content="noindex, nofollow"' in request("/missing-release-test/")[2])
verify("Legacy Next.js path not served",request("/_next/static/missing.js")[0]==404)
boot=re.search(rb'src="(/wasm/[0-9a-f]{64}/boot.js)"',home)
verify("Versioned runtime",boot is not None and boot[1].decode().removeprefix("/") in files and wasm_paths[0].startswith(boot[1].decode().rsplit("/",1)[0].removeprefix("/")+"/"))
runtime_path=boot[1].decode().rsplit("/",1)[0]
runtime_files=["boot.js","grey_portfolio_rust.js","grey_portfolio_rust_bg.wasm","style.css"]
verify("Versioned stylesheet", f'href="{runtime_path}/style.css"'.encode() in home and runtime_path.lstrip("/")+"/style.css" in files)
runtime_manifest="".join(f"{hashlib.sha256(request(runtime_path+'/'+name)[2]).hexdigest()}  {name}\n" for name in runtime_files)
verify("Runtime content digest",hashlib.sha256(runtime_manifest.encode()).hexdigest()==runtime_path.rsplit("/",1)[1])
retained=os.environ.get("QA_RETAINED_SITE")
if retained:
    previous=Path(retained)
    retained_count=0
    for old in previous.glob("wasm/*/*"):
        rel=old.relative_to(previous).as_posix()
        if old.is_file() and re.fullmatch(r"wasm/[a-f0-9]{64}/(?:boot\.js|grey_portfolio_rust\.js|grey_portfolio_rust_bg\.wasm|style\.css)",rel):
            status,_,data=request("/"+rel)
            assert status==200 and data==old.read_bytes(),("Retained runtime mismatch",rel)
            retained_count+=1
    verify("Previous versioned runtime retained",retained_count>=3)
verify("Runtime directory not listed",request(runtime_path+"/")[0] in (403,404))
verify("Runtime private file blocked",request(runtime_path+"/Cargo.toml")[0]==404)
for path in ["/.git/config","/.env","/Cargo.toml","/src/browser.rs","/qa-local/manifest.sha256","/docs/ARCHITECTURE.md"]:
    verify(path+" blocked",request(path)[0]==404)
verify("POST rejected",request("/","POST")[0] in (403,405))
report={"release":release,"files":len(files),"checks":checks,"tls_verified":True}
Path(os.environ.get("QA_HTTP_REPORT","qa-local/public-http.json")).write_text(json.dumps(report,indent=2)+"\n")
print(json.dumps(report))
