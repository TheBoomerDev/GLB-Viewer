#!/usr/bin/env sh
set -eu
VERSION="2.0.0-dev.3.10"
ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
TARGET="$ROOT/gltf-validator"
mkdir -p "$TARGET"
for asset in module.mjs gltf_validator.dart.js LICENSE NOTICES; do
  downloaded=0
  for cdn in "https://cdn.jsdelivr.net/npm" "https://unpkg.com"; do
    if curl --fail --location --silent --show-error --max-time 30 "$cdn/gltf-validator@$VERSION/$asset" -o "$TARGET/$asset"; then
      if [ "$(wc -c < "$TARGET/$asset")" -ge 80 ]; then downloaded=1; break; fi
    fi
    rm -f "$TARGET/$asset"
  done
  if [ "$downloaded" -ne 1 ]; then
    echo "Unable to install Khronos Validator asset: $asset" >&2
    exit 1
  fi
done
grep -q 'gltf_validator\.dart\.js' "$TARGET/module.mjs"
[ "$(wc -c < "$TARGET/gltf_validator.dart.js")" -ge 200000 ]
printf '%s\n' '{"type":"commonjs"}' > "$TARGET/package.json"
printf 'Khronos glTF Validator %s installed to %s\n' "$VERSION" "$TARGET"
