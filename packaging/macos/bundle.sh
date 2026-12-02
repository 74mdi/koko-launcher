#!/bin/sh
# Builds KokoLauncher.app and a dmg on macOS. usage: bundle.sh GUI CLI VERSION OUTDIR
# The app is ad-hoc signed, not notarized: macOS asks the user to confirm the first launch.
set -eu
gui=$1 cli=$2 version=$3 out=$4
here=$(cd "$(dirname "$0")" && pwd)
app="$out/Koko Launcher.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$gui" "$app/Contents/MacOS/koko-launcher"
cp "$cli" "$app/Contents/MacOS/koko"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Koko Launcher</string>
<key>CFBundleIdentifier</key><string>dev.koko.KokoLauncher</string>
<key>CFBundleExecutable</key><string>koko-launcher</string>
<key>CFBundleIconFile</key><string>koko-launcher</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>LSMinimumSystemVersion</key><string>12.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
iconset=$(mktemp -d)/koko-launcher.iconset
mkdir -p "$iconset"
icons=$here/../icons
for s in 16 32 64 128 256 512; do cp "$icons/koko-launcher-$s.png" "$iconset/icon_${s}x${s}.png"; done
cp "$icons/koko-launcher-32.png" "$iconset/icon_16x16@2x.png"
cp "$icons/koko-launcher-64.png" "$iconset/icon_32x32@2x.png"
cp "$icons/koko-launcher-256.png" "$iconset/icon_128x128@2x.png"
cp "$icons/koko-launcher-512.png" "$iconset/icon_256x256@2x.png"
cp "$icons/koko-launcher-1024.png" "$iconset/icon_512x512@2x.png"
iconutil -c icns "$iconset" -o "$app/Contents/Resources/koko-launcher.icns"
cp "$here/../../LICENSE" "$here/../../NOTICE.md" "$app/Contents/Resources/"
codesign --force --deep -s - "$app"
stage=$(mktemp -d)
cp -R "$app" "$stage/"
ln -s /Applications "$stage/Applications"
hdiutil create -volname "Koko Launcher" -srcfolder "$stage" -ov -format UDZO "$out/koko-launcher-$version-macos-arm64.dmg"
