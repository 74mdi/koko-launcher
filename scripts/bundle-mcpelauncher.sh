#!/bin/sh
# Downloads the official mcpelauncher build (pinned version, size and sha1),
# verifies it and unpacks it into OUTDIR ready to ship inside Koko's packages.
# Only the headless client side is kept (no Qt window); the tree lands as
# OUTDIR/usr/bin/mcpelauncher-client etc., so it runs without FUSE. mcpelauncher is a separate GPLv3 project; see
# THIRD-PARTY-NOTICES.md. usage: bundle-mcpelauncher.sh OUTDIR [x86_64|arm64]
set -eu
OUT="${1:?usage: bundle-mcpelauncher.sh OUTDIR [x86_64|arm64]}"
ARCH="${2:-$(uname -m)}"
VER="1.1.1.802"
BASE="https://github.com/minecraft-linux/appimage-builder/releases/download/v1.1.1-802"
case "$ARCH" in
  x86_64|amd64)
    NAME="Minecraft_Bedrock_Launcher-x86_64-v$VER.AppImage"
    SIZE=118121664
    SHA1=fd4e1e9dabc8ccbc41b5ab3ffba76b3d4877fe09 ;;
  arm64|aarch64)
    NAME="Minecraft_Bedrock_Launcher-arm64-v$VER.AppImage"
    SIZE=116236672
    SHA1=eea7660c375ba78ebc7e2fc79b1a018d5324253d ;;
  *) echo "no official mcpelauncher build for $ARCH" >&2; exit 1 ;;
esac

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
echo "downloading $NAME"
curl -fsSL -o "$WORK/$NAME" "$BASE/$NAME"

echo "$SHA1  $WORK/$NAME" | sha1sum -c -
BYTES=$(wc -c < "$WORK/$NAME")
[ "$BYTES" = "$SIZE" ] || { echo "size mismatch: $BYTES != $SIZE" >&2; exit 1; }
echo "checksum and size match the pinned official build"

chmod +x "$WORK/$NAME"
( cd "$WORK" && "./$NAME" --appimage-extract >/dev/null )
R="$WORK/squashfs-root"
[ -f "$R/usr/bin/mcpelauncher-client" ] || { echo "no mcpelauncher-client in the build" >&2; exit 1; }

# Koko only runs the headless client: drop the Qt window, its web engine and
# the AppImage plumbing (same list as DROPPED_FROM_BUILD in koko-core).
for f in AppRun usr/bin/mcpelauncher-ui-qt usr/bin/msa-ui-qt usr/bin/mcpelauncher-webview \
  usr/bin/appimageupdatetool usr/bin/qt.conf usr/qml usr/plugins usr/translations \
  usr/resources usr/libexec usr/include usr/share apprun-hooks \
  mcpelauncher-ui-qt.desktop mcpelauncher-ui-qt.svg .DirIcon; do
  rm -rf "$R/$f"
done
rm -f "$R"/usr/lib/libQt5* "$R"/usr/lib/libappimageupdate* \
  "$R"/usr/lib32/libQt5* "$R"/usr/lib32/libappimageupdate*

rm -rf "$OUT"
mv "$WORK/squashfs-root" "$OUT"
echo "mcpelauncher v$VER unpacked to $OUT"
