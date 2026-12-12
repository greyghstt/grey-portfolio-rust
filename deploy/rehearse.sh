#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $# = 2 ]] || { echo 'usage: rehearse.sh previous-site candidate-site' >&2; exit 2; }
old=$(realpath "$1"); new=$(realpath "$2")
test -f "$old/index.html"; test -f "$new/index.html"
run=$(mktemp -d "$PWD/qa-local/rehearse.XXXXXX")
port=$(python3 -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1]);s.close()')
nginx=$(command -v nginx || printf /usr/sbin/nginx)
config="$run/nginx.conf"
source deploy/runtime-store.sh
store="$run/runtime-store"
publish_runtime "$old" "$store"
publish_runtime "$new" "$store"
render() {
  sed -e "s|127.0.0.1:24660|127.0.0.1:$port|" -e "s|@ROOT@|$1|g" -e "s|@RUNTIME_ROOT@|$store|g" -e "s|@RELEASE@|$2|g" deploy/nginx.conf.template > "$run/site.conf"
}
cleanup() {
  if [[ -f "$run/nginx.pid" ]]; then "$nginx" -p "$run/" -c "$config" -s quit >/dev/null 2>&1 || true; fi
}
trap cleanup EXIT
cat > "$config" <<CONF
pid $run/nginx.pid;
error_log $run/error.log;
worker_processes 1;
events { worker_connections 64; }
http {
    include /etc/nginx/mime.types;
    access_log off;
    client_body_temp_path $run/body;
    proxy_temp_path $run/proxy;
    fastcgi_temp_path $run/fastcgi;
    uwsgi_temp_path $run/uwsgi;
    scgi_temp_path $run/scgi;
    include $run/site.conf;
}
CONF
render "$old" old
"$nginx" -p "$run/" -c "$config" -t
"$nginx" -p "$run/" -c "$config"
verify() {
  local expected=$1 release=$2
  for i in $(seq 1 20); do
    if curl --noproxy '*' -fsS --max-time 3 -H 'Host: rust-portfolio.greyghst.my.id' -D "$run/headers" "http://127.0.0.1:$port/" -o "$run/home" && grep -qi "^x-release-id: $release" "$run/headers"; then break; fi
    sleep 0.2
  done
  grep -qi "^x-release-id: $release" "$run/headers"
  cmp "$expected/index.html" "$run/home"
  local wasm
  wasm=$(find "$expected/wasm" -name '*_bg.wasm' -type f)
  wasm=${wasm#"$expected/"}
  curl --noproxy '*' -fsS --max-time 3 -H 'Host: rust-portfolio.greyghst.my.id' -D "$run/wasm-headers" "http://127.0.0.1:$port/$wasm" -o "$run/wasm"
  grep -qi '^content-type: application/wasm' "$run/wasm-headers"
  cmp "$expected/$wasm" "$run/wasm"
  echo "$release: exact HTML/WASM match"
}
verify "$old" old
render "$new" candidate
"$nginx" -p "$run/" -c "$config" -t
"$nginx" -p "$run/" -c "$config" -s reload
verify "$new" candidate
verify_retained() {
  local site=$1 file rel
  while IFS= read -r file; do
    rel=${file#"$site/"}
    if [[ $rel =~ ^wasm/[a-f0-9]{64}/(boot\.js|grey_portfolio_rust\.js|grey_portfolio_rust_bg\.wasm|style\.css)$ ]]; then
      curl --noproxy '*' -fsS --max-time 3 -H 'Host: rust-portfolio.greyghst.my.id' "http://127.0.0.1:$port/$rel" -o "$run/retained"
      cmp "$file" "$run/retained"
    fi
  done < <(find "$site/wasm" -type f)
}
verify_retained "$old"
echo 'Previous versioned runtime retained after activation'
render "$old" old
"$nginx" -p "$run/" -c "$config" -t
"$nginx" -p "$run/" -c "$config" -s reload
verify "$old" old
verify_retained "$new"
echo "Candidate versioned runtime retained after rollback"
echo 'Release and rollback rehearsal passed'
