#!/bin/sh
# Lays out an installed Koko Launcher under DEST/PREFIX. Every Linux package format uses this, so they ship the same files.
# usage: stage.sh GUI_BINARY CLI_BINARY DEST PREFIX VERSION
set -eu
gui=$1 cli=$2 dest=$3 prefix=$4 version=$5
here=$(cd "$(dirname "$0")" && pwd)
icons=$here/../icons
id=dev.koko.KokoLauncher
install -Dm755 "$gui" "$dest$prefix/bin/koko-launcher"
install -Dm755 "$cli" "$dest$prefix/bin/koko"
install -Dm644 "$here/$id.desktop" "$dest$prefix/share/applications/$id.desktop"
for s in 16 24 32 48 64 128 256 512; do
  install -Dm644 "$icons/koko-launcher-$s.png" "$dest$prefix/share/icons/hicolor/${s}x$s/apps/$id.png"
done
install -dm755 "$dest$prefix/share/metainfo"
sed -e "s/@VERSION@/$version/" -e "s/@DATE@/$(date -u +%Y-%m-%d)/" "$here/$id.metainfo.xml" > "$dest$prefix/share/metainfo/$id.metainfo.xml"
chmod 644 "$dest$prefix/share/metainfo/$id.metainfo.xml"
install -Dm644 "$here/../../LICENSE" "$dest$prefix/share/licenses/koko-launcher/LICENSE"
install -Dm644 "$here/../../NOTICE.md" "$dest$prefix/share/licenses/koko-launcher/NOTICE.md"
install -Dm644 "$here/../../THIRD-PARTY-NOTICES.md" "$dest$prefix/share/licenses/koko-launcher/THIRD-PARTY-NOTICES.md"
# The official mcpelauncher build (separate GPLv3 program, see THIRD-PARTY-NOTICES.md).
if [ -n "${MCPE_DIR:-}" ]; then
  mkdir -p "$dest$prefix/lib/koko-launcher"
  rm -rf "$dest$prefix/lib/koko-launcher/mcpelauncher"
  cp -a "$MCPE_DIR" "$dest$prefix/lib/koko-launcher/mcpelauncher"
fi
