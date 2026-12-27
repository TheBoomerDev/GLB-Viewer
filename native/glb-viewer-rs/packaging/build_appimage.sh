#!/usr/bin/env bash
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJ="$(cd "$HERE/.." && pwd)"
cd "$PROJ"

VERSION="${VERSION:-0.1.0}"
ARCH="${ARCH:-x86_64}"

# Immutable upstream releases; verify both executables before using them.
APPIMAGETOOL_VERSION="1.9.1"
APPIMAGETOOL_SHA256="ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0"
RUNTIME_VERSION="20251108"
RUNTIME_SHA256="2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d"

if [[ "$ARCH" != "x86_64" ]]; then
  echo "Unsupported AppImage architecture: $ARCH (only x86_64 is currently pinned)." >&2
  exit 2
fi

cargo build --release --locked
BIN="$PROJ/target/release/glb-viewer"
DIST="$PROJ/dist"
TOOLS="$DIST/tools"
APPDIR="$DIST/AppDir"
mkdir -p "$TOOLS"

fetch_verified() {
  local url="$1"
  local destination="$2"
  local expected_sha256="$3"
  local temporary="${destination}.part"

  if [[ -f "$destination" ]] && echo "$expected_sha256  $destination" | sha256sum --check --status; then
    chmod 0755 "$destination"
    return
  fi

  rm -f "$destination" "$temporary"
  echo "Downloading $(basename "$destination") from pinned upstream release..."
  curl --fail --location --silent --show-error \
    --retry 5 --retry-all-errors --retry-delay 2 --retry-max-time 180 \
    --connect-timeout 20 --max-time 300 \
    --output "$temporary" "$url"

  if ! echo "$expected_sha256  $temporary" | sha256sum --check --status; then
    rm -f "$temporary"
    echo "SHA-256 verification failed for $(basename "$destination")." >&2
    return 1
  fi

  chmod 0755 "$temporary"
  mv "$temporary" "$destination"
}

TOOL="$TOOLS/appimagetool-$APPIMAGETOOL_VERSION-$ARCH.AppImage"
RUNTIME="$TOOLS/type2-runtime-$RUNTIME_VERSION-$ARCH"
fetch_verified \
  "https://github.com/AppImage/appimagetool/releases/download/$APPIMAGETOOL_VERSION/appimagetool-$ARCH.AppImage" \
  "$TOOL" "$APPIMAGETOOL_SHA256"
fetch_verified \
  "https://github.com/AppImage/type2-runtime/releases/download/$RUNTIME_VERSION/runtime-$ARCH" \
  "$RUNTIME" "$RUNTIME_SHA256"

rm -rf "$APPDIR" "$TOOLS/squashfs-root"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor/256x256/apps"
install -m 0755 "$BIN" "$APPDIR/usr/bin/glb-viewer"
install -m 0644 "$HERE/glb-viewer.desktop" "$APPDIR/glb-viewer.desktop"
install -m 0644 "$HERE/glb-viewer.desktop" "$APPDIR/usr/share/applications/glb-viewer.desktop"
install -m 0644 "$HERE/glb-viewer.png" "$APPDIR/glb-viewer.png"
install -m 0644 "$HERE/glb-viewer.png" "$APPDIR/usr/share/icons/hicolor/256x256/apps/glb-viewer.png"

cat > "$APPDIR/AppRun" <<'APPRUN'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/glb-viewer" "$@"
APPRUN
chmod 0755 "$APPDIR/AppRun"

# Extract appimagetool rather than relying on FUSE on CI hosts.
(
  cd "$TOOLS"
  "$TOOL" --appimage-extract >/dev/null
)

OUTPUT="$DIST/glb-viewer-$VERSION-$ARCH.AppImage"
ARCH="$ARCH" "$TOOLS/squashfs-root/AppRun" \
  --runtime-file "$RUNTIME" "$APPDIR" "$OUTPUT"
chmod 0755 "$OUTPUT"
test -s "$OUTPUT"
echo "built $OUTPUT"
