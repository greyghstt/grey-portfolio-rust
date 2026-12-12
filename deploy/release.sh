#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ ${1:-} == --apply && $# == 1 ]] || { echo 'usage: deploy/release.sh --apply' >&2; exit 2; }
test -z "$(git status --porcelain)"
test -s qa-local/manifest.build.sha256
mkdir -p qa-local/deployments
exec 9>qa-local/deployments/deploy.lock
flock -n 9 || { echo 'Another deployment is active' >&2; exit 1; }
run=$(mktemp -d "$PWD/qa-local/deployments/release.XXXXXX")
# Reject symlinks/special files and mismatched artifact content before privileged copying.
test -z "$(find dist ! -type f ! -type d -print -quit)"
(cd dist && find . -type f -print0 | sort -z | xargs -0 sha256sum) > "$run/manifest.sha256"
cmp qa-local/manifest.build.sha256 "$run/manifest.sha256"
digest=$(sha256sum "$run/manifest.sha256" | cut -d' ' -f1)
release="rust-${digest:0:16}"
root="/srv/grey-portfolio-rust/releases/$digest/site"
config=/etc/nginx/conf.d/grey-portfolio.conf
# First promotion uses the former Rust preview as the asset compatibility baseline.
mode=${PORTFOLIO_PROMOTION:-0}
git rev-parse HEAD > "$run/commit"
printf '%s\n' "$release" > "$run/release-id"
sudo -n test -f "$config"
sudo -n cat "$config" > "$run/previous.conf"
previous_root=$(sed -n 's/^    root \(.*\);$/\1/p' "$run/previous.conf")
if [[ $mode == 1 ]]; then
  [[ $previous_root =~ ^/srv/grey-portfolio/releases/[a-f0-9]{64}/site$ ]] || { echo "Unexpected Next.js origin" >&2; exit 1; }
  previous_root=$(sudo -n sed -n 's/^    root \(.*\);$/\1/p' /etc/nginx/conf.d/grey-portfolio-rust.conf)
fi
[[ $previous_root =~ ^/srv/grey-portfolio-rust/releases/[a-f0-9]{64}/site$ ]] || { echo "Unexpected previous document root" >&2; exit 1; }
python3 tests/stable-assets.py "$previous_root" dist
systemctl show nginx cloudflared-grey-portfolio -p Id -p MainPID -p ActiveState > "$run/services-before"
# Never overwrite an existing immutable release.
if sudo -n test -d "$root"; then
  (cd "$root" && sha256sum -c "$run/manifest.sha256") > "$run/origin-hashes.log"
else
  sudo -n install -d -m 0755 "$root"
  sudo -n cp -a dist/. "$root/"
  sudo -n chown -R root:root "$root"
  sudo -n find "$root" -type d -exec chmod 755 {} +
  sudo -n find "$root" -type f -exec chmod 644 {} +
  (cd "$root" && sha256sum -c "$run/manifest.sha256") > "$run/origin-hashes.log"
fi
# Seed historical versioned packages before changing the active document root.
source deploy/runtime-store.sh
runtime_root=/srv/grey-portfolio-rust/runtime-store
sudo -n install -d -m 0755 "$runtime_root"
for site in /srv/grey-portfolio-rust/releases/*/site; do
  publish_runtime "$site" "$runtime_root" sudo -n
done
sed -e "s|@PORT@|24654|g" -e "s|@HOST@|portfolio.greyghst.my.id|g" -e "s|@ROOT@|$root|g" -e "s|@RUNTIME_ROOT@|$runtime_root|g" -e "s|@RELEASE@|$release|g" deploy/nginx.conf.template > "$run/candidate.conf"
rollback() {
  rc=$?
  if [[ "$rc" != 0 ]]; then
    echo 'Activation failed; restoring previous origin configuration' >&2
    sudo -n install -m 0644 "$run/previous.conf" "$config"
    sudo -n nginx -t && sudo -n systemctl reload nginx
  fi
}
trap rollback EXIT
sudo -n install -m 0644 "$run/candidate.conf" "$config"
sudo -n nginx -t
sudo -n systemctl reload nginx
for i in $(seq 1 25); do
  if curl --noproxy '*' -fsS --max-time 4 -H 'Host: portfolio.greyghst.my.id' -D "$run/origin.headers" http://127.0.0.1:24654/ -o "$run/origin.html" && grep -qi "^x-release-id: $release" "$run/origin.headers"; then break; fi
  sleep 0.3
done
grep -qi "^x-release-id: $release" "$run/origin.headers"
cmp dist/index.html "$run/origin.html"
QA_RETAINED_SITE="$previous_root" QA_RELEASE_ID="$release" QA_MANIFEST="$run/manifest.sha256" QA_HTTP_REPORT="$run/public-http.json" python3 tests/verify-public.py
systemctl show nginx cloudflared-grey-portfolio -p Id -p MainPID -p ActiveState > "$run/services-after"
diff -u "$run/services-before" "$run/services-after"
cp "$run/manifest.sha256" qa-local/manifest.sha256
cp "$run/release-id" qa-local/release-id
cp "$run/public-http.json" qa-local/public-http.json
trap - EXIT
echo "Activated $release; evidence: $run"
