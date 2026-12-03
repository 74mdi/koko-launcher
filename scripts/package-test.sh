#!/bin/sh
# Package install test: downloads a released .deb, extracts it into a clean
# root and checks the binaries run, the desktop file validates and the
# metainfo is well-formed XML.
# usage: scripts/package-test.sh v0.1.1 [amd64|arm64]
# The arm64 deb is only run when this machine is arm64; otherwise its files are checked without executing it.
set -eu
TAG="${1:?usage: scripts/package-test.sh <tag>}"
VER="${TAG#v}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

DEB_ARCH="${2:-amd64}"
DEB="koko-launcher_${VER}_${DEB_ARCH}.deb"
case "$(uname -m)" in x86_64) HOST=amd64 ;; aarch64|arm64) HOST=arm64 ;; *) HOST=other ;; esac
echo "downloading $DEB ($TAG)"
curl -fsSL -o "$WORK/p.deb" "https://github.com/74mdi/koko-launcher/releases/download/$TAG/$DEB"

dpkg-deb -x "$WORK/p.deb" "$WORK/root"

if [ "$HOST" = "$DEB_ARCH" ]; then
  "$WORK/root/usr/bin/koko" --version | grep -q "$VER"
  echo "ok: koko --version reports $VER"
  "$WORK/root/usr/bin/koko" doctor >/dev/null
  echo "ok: koko doctor runs"
else
  file "$WORK/root/usr/bin/koko" | grep -qi "$( [ "$DEB_ARCH" = arm64 ] && echo aarch64 || echo x86-64)"
  echo "ok: koko is a $DEB_ARCH binary (not run on this $HOST machine)"
fi

if command -v desktop-file-validate >/dev/null; then
  desktop-file-validate "$WORK/root/usr/share/applications/dev.koko.KokoLauncher.desktop"
  echo "ok: desktop file validates"
else
  echo "skip: desktop-file-validate not installed"
fi

python3 -c 'import xml.dom.minidom,sys; xml.dom.minidom.parse(sys.argv[1])' \
  "$WORK/root/usr/share/metainfo/dev.koko.KokoLauncher.metainfo.xml"
echo "ok: metainfo is well-formed XML"

for f in /usr/bin/koko /usr/bin/koko-launcher \
  /usr/share/licenses/koko-launcher/LICENSE \
  /usr/share/licenses/koko-launcher/THIRD-PARTY-NOTICES.md \
  /usr/lib/koko-launcher/mcpelauncher/usr/bin/mcpelauncher-client \
  /usr/lib/koko-launcher/mcpelauncher/usr/bin/mcpelauncher-extract \
  /usr/share/icons/hicolor/256x256/apps/dev.koko.KokoLauncher.png; do
  test -f "$WORK/root$f" || { echo "missing $f"; exit 1; }
done
echo "ok: all expected files present"
for gone in AppRun usr/bin/mcpelauncher-ui-qt usr/qml; do
  test ! -e "$WORK/root/usr/lib/koko-launcher/mcpelauncher/$gone" || { echo "GUI part still shipped: $gone"; exit 1; }
done
echo "ok: no Qt window shipped, headless client only"
