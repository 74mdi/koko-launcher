#!/bin/sh
# Builds an AppImage. usage: appimage.sh GUI CLI VERSION OUT   (needs appimagetool on PATH)
set -eu
gui=$1 cli=$2 version=$3 out=$4
here=$(cd "$(dirname "$0")" && pwd)
app=$(mktemp -d)/KokoLauncher.AppDir
"$here/stage.sh" "$gui" "$cli" "$app" /usr "$version"
id=dev.koko.KokoLauncher
cp "$app/usr/share/applications/$id.desktop" "$app/"
cp "$app/usr/share/icons/hicolor/256x256/apps/$id.png" "$app/"
ln -s usr/bin/koko-launcher "$app/AppRun"
ARCH="${APPIMAGE_ARCH:-$(uname -m)}"
export ARCH
appimagetool --appimage-extract-and-run "$app" "$out" 2>/dev/null || appimagetool "$app" "$out"
