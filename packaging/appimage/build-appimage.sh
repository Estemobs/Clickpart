#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# Clickpart — build a standalone AppImage with linuxdeploy
#            and the linuxdeploy-plugin-gtk plugin (GTK 3 / WebKitGTK).
#
# Usage:
#   ./packaging/appimage/build-appimage.sh              # build + AppImage
#   ./packaging/appimage/build-appimage.sh --rebuild    # force cargo build
#   ./packaging/appimage/build-appimage.sh --no-download
#   CLICKPART_BUNDLE_GTK=0 ./packaging/appimage/build-appimage.sh
#       -> does not bundle GTK (uses the system's GTK)
#
# Output: dist/Clickpart-<version>-x86_64.AppImage
# ---------------------------------------------------------------------------
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APP_ID="org.clickpart.Clickpart"
APP_NAME="Clickpart"
ARCH="$(uname -m)"
WORK="$ROOT/packaging/appimage"
TOOLS="$WORK/.tools"
APPDIR="$WORK/AppDir"
DIST="$ROOT/dist"
BIN="$ROOT/src-tauri/target/release/clickpart"

VERSION="$(sed -n 's/^[[:space:]]*"version":[[:space:]]*"\([^"]*\)".*/\1/p' "$ROOT/package.json" | head -n1)"
VERSION="${VERSION:-0.6.4}"

REBUILD=0
DOWNLOAD=1
for arg in "$@"; do
  case "$arg" in
    --rebuild) REBUILD=1 ;;
    --no-download) DOWNLOAD=0 ;;
    -h|--help) sed -n '2,20p' "$0"; exit 0 ;;
    *) echo "Unknown option: $arg" >&2; exit 2 ;;
  esac
done

log()  { printf '\033[1;34m[clickpart]\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33m[clickpart]\033[0m %s\n' "$*"; }
die()  { printf '\033[1;31m[clickpart]\033[0m %s\n' "$*" >&2; exit 1; }

need() { command -v "$1" >/dev/null 2>&1 || die "Required command not found: $1"; }

need curl
need file
need tar

# ---------------------------------------------------------------------------
# 1. Build the Tauri binary
# ---------------------------------------------------------------------------
if [[ $REBUILD -eq 1 || ! -x "$BIN" ]]; then
  log "Building the Tauri binary (release)…"
  need cargo
  ( cd "$ROOT" && cargo build --release --manifest-path src-tauri/Cargo.toml )
else
  log "Reusing the existing binary: $BIN"
fi

[[ -x "$BIN" ]] || die "Binaire introuvable : $BIN"

# ---------------------------------------------------------------------------
# 2. Outils linuxdeploy
# ---------------------------------------------------------------------------
mkdir -p "$TOOLS" "$DIST"

LD="$TOOLS/linuxdeploy-$ARCH.AppImage"
GTK_PLUGIN="$TOOLS/linuxdeploy-plugin-gtk.sh"

if [[ $DOWNLOAD -eq 1 ]]; then
  if [[ ! -x "$LD" ]]; then
    log "Downloading linuxdeploy…"
    curl -fsSL -o "$LD" \
      "https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-$ARCH.AppImage"
    chmod +x "$LD"
  fi

  if [[ ! -x "$GTK_PLUGIN" ]]; then
    log "Downloading linuxdeploy-plugin-gtk…"
    curl -fsSL -o "$GTK_PLUGIN" \
      "https://raw.githubusercontent.com/linuxdeploy/linuxdeploy-plugin-gtk/master/linuxdeploy-plugin-gtk.sh"
    chmod +x "$GTK_PLUGIN"
  fi
fi

[[ -x "$LD" ]] || die "linuxdeploy missing (run again without --no-download)"
[[ -x "$GTK_PLUGIN" ]] || die "linuxdeploy-plugin-gtk missing (run again without --no-download)"

# The GTK plugin searches /usr/lib recursively for the libraries. On some
# machines, stray copies (e.g. /usr/lib/vmware/lib) break the deployment.
# Limit the search to two levels (enough for Arch and for multiarch
# distributions).
if grep -q 'find "$directory" \\( -type l -o -type f \\)' "$GTK_PLUGIN"; then
  sed -i 's|find "$directory" \\( -type l -o -type f \\) -name "$library"|find "$directory" -maxdepth 2 \\( -type l -o -type f \\) -name "$library"|' "$GTK_PLUGIN"
  log "GTK plugin adjusted (search limited to 2 levels)."
fi

# The plugin runs linuxdeploy again for its own libraries: without our
# exclusions, this inner call bundles WebKit again (a dependency of the
# executable already in the AppDir). So pass the exclusions on to it.
if grep -qF 'env LINUXDEPLOY_PLUGIN_MODE=1 "$LINUXDEPLOY"' "$GTK_PLUGIN"; then
  sed -i 's|env LINUXDEPLOY_PLUGIN_MODE=1 "$LINUXDEPLOY" --appdir="$APPDIR" "${LIBRARIES\[@\]}"|env LINUXDEPLOY_PLUGIN_MODE=1 "$LINUXDEPLOY" --appdir="$APPDIR" --exclude-library "*libwebkit2gtk*" --exclude-library "*libjavascriptcoregtk*" "${LIBRARIES[@]}"|' "$GTK_PLUGIN"
  log "GTK plugin: WebKit exclusions passed to the inner call."
fi

# linuxdeploy is itself an AppImage: extract it to avoid FUSE.
export APPIMAGE_EXTRACT_AND_RUN=1
export PATH="$TOOLS:$PATH"

# ---------------------------------------------------------------------------
# 3. AppDir
# ---------------------------------------------------------------------------
log "Preparing the AppDir…"
rm -rf "$APPDIR"
mkdir -p \
  "$APPDIR/usr/bin" \
  "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/256x256/apps" \
  "$APPDIR/usr/share/metainfo"

install -m 0755 "$BIN" "$APPDIR/usr/bin/clickpart"
install -m 0644 "$WORK/$APP_ID.desktop" "$APPDIR/usr/share/applications/$APP_ID.desktop"
install -m 0644 "$ROOT/src-tauri/icons/clickpart-128x128@2x.png" \
  "$APPDIR/usr/share/icons/hicolor/256x256/apps/$APP_ID.png"
if [[ -f "$ROOT/data/clickpart.metainfo.xml" ]]; then
  install -m 0644 "$ROOT/data/clickpart.metainfo.xml" \
    "$APPDIR/usr/share/metainfo/$APP_ID.metainfo.xml"
fi

# ---------------------------------------------------------------------------
# 4. linuxdeploy + plugin GTK
# ---------------------------------------------------------------------------
# WebKitGTK cannot be bundled correctly: the library contains the absolute
# path of its helper processes (WebKitNetworkProcess,
# WebKitWebProcess, injected-bundle) as it was at build time. An
# AppImage built on Ubuntu therefore looks for them in
# /usr/lib/x86_64-linux-gnu/webkit2gtk-4.1/, missing on Arch/CachyOS.
# Exclude WebKit to use the system's one, whose paths match the user's
# distribution.
LD_ARGS=(
  --appdir "$APPDIR"
  --desktop-file "$APPDIR/usr/share/applications/$APP_ID.desktop"
  --icon-file "$APPDIR/usr/share/icons/hicolor/256x256/apps/$APP_ID.png"
  --exclude-library "*libwebkit2gtk-*.so*"
  --exclude-library "*libjavascriptcoregtk-*.so*"
  --output appimage
)

if [[ "${CLICKPART_BUNDLE_GTK:-1}" != "0" ]]; then
  log "Deploying GTK 3 with linuxdeploy-plugin-gtk…"
  export DEPLOY_GTK_VERSION=3
  export LINUXDEPLOY_PLUGIN_GTK="$GTK_PLUGIN"
  LD_ARGS+=(--plugin gtk)
else
  warn "GTK plugin disabled (CLICKPART_BUNDLE_GTK=0): using the system's GTK."
fi

log "Running linuxdeploy…"
( cd "$WORK" && "$LD" "${LD_ARGS[@]}" )

# ---------------------------------------------------------------------------
# 5. Check: WebKitGTK must not end up in the AppImage
# ---------------------------------------------------------------------------
shopt -s nullglob
BUNDLED_WEBKIT=(
  "$APPDIR"/usr/lib/libwebkit2gtk-*.so*
  "$APPDIR"/usr/lib/libjavascriptcoregtk-*.so*
)
shopt -u nullglob
if [[ ${#BUNDLED_WEBKIT[@]} -gt 0 ]]; then
  die "WebKitGTK was bundled despite the exclusion: ${BUNDLED_WEBKIT[*]}"
fi
log "WebKitGTK not bundled: the AppImage will use the system's one."

# ---------------------------------------------------------------------------
# 6. Collect the result
# ---------------------------------------------------------------------------
BUILT="$(ls -1t "$WORK"/Clickpart*.AppImage "$WORK"/*.AppImage 2>/dev/null | head -n1 || true)"
[[ -n "${BUILT:-}" && -f "$BUILT" ]] || die "linuxdeploy produced no AppImage."

OUT="$DIST/Clickpart-$VERSION-$ARCH.AppImage"
mv -f "$BUILT" "$OUT"
chmod +x "$OUT"

log "AppImage ready: $OUT"
log "Size: $(du -h "$OUT" | cut -f1)"
echo
echo "Quick test:"
echo "  \"$OUT\" --appimage-extract-and-run"
echo "Local installation:"
echo "  mkdir -p ~/.local/bin && cp \"$OUT\" ~/.local/bin/clickpart.AppImage"
