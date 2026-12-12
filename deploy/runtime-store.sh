#!/usr/bin/env bash
# Source from release/rehearsal. Publish exact, content-addressed files only.
# No stable URL, directory listing, or non-runtime file is exposed.
publish_runtime() {
  local site=$1 store=$2
  shift 2
  local -a privileged=("$@") names
  local bundle key computed name dest
  for bundle in "$site"/wasm/*/; do
    [[ -d "$bundle" ]] || continue
    key=$(basename "$bundle")
    [[ $key =~ ^[a-f0-9]{64}$ ]] || continue
    names=(boot.js grey_portfolio_rust.js grey_portfolio_rust_bg.wasm)
    if [[ -f "$bundle/style.css" ]]; then names+=(style.css); fi
    for name in "${names[@]}"; do
      [[ -f "$bundle/$name" && ! -L "$bundle/$name" ]] || return 1
    done
    computed=$(cd "$bundle" && sha256sum "${names[@]}" | sha256sum | cut -d' ' -f1)
    [[ $computed == "$key" ]] || { echo "Runtime digest mismatch: $key" >&2; return 1; }
    dest="$store/wasm/$key"
    "${privileged[@]}" install -d -m 0755 "$dest"
    for name in "${names[@]}"; do
      if [[ -e "$dest/$name" ]]; then
        cmp "$bundle/$name" "$dest/$name" || return 1
      else
        "${privileged[@]}" install -m 0644 "$bundle/$name" "$dest/$name"
      fi
      cmp "$bundle/$name" "$dest/$name" || return 1
    done
  done
}
