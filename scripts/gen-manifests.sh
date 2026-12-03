#!/usr/bin/env bash
# Fill the package-manager manifests for a release from its SHA256SUMS.
# usage: scripts/gen-manifests.sh v0.1.9 [outdir]   (needs curl; reads the public release)
# Output: winget/, scoop/, homebrew/. The Nix flake and PKGBUILD build from source and need no hashes.
set -euo pipefail
TAG="${1:?tag like v0.1.9}"
OUT="${2:-packaging/generated}"
VER="${TAG#v}"
REPO=74mdi/koko-launcher
BASE="https://github.com/$REPO/releases/download/$TAG"
SUMS="$(curl -fsSL "$BASE/SHA256SUMS")"
sum() { grep -F " $1" <<<"$SUMS" | awk -v f="$1" '$2==f || $2=="*"f {print toupper($1); exit}'; }
low() { sum "$1" | tr 'A-F' 'a-f'; }
need() { [ -n "$2" ] || { echo "no checksum for $1 in SHA256SUMS" >&2; exit 1; }; }

EXE="koko-launcher-$VER-setup.exe"; ZIP="koko-launcher-$VER-windows-x86_64.zip"; DMG="koko-launcher-$VER-macos-arm64.dmg"
EXE_SUM="$(sum "$EXE")"; ZIP_LOW="$(low "$ZIP")"; DMG_LOW="$(low "$DMG")"
need "$EXE" "$EXE_SUM"; need "$ZIP" "$ZIP_LOW"; need "$DMG" "$DMG_LOW"

W="$OUT/winget/manifests/7/7amdi/KokoLauncher/$VER"
mkdir -p "$W" "$OUT/scoop" "$OUT/homebrew"
DATE="$(date -u +%F)"
cat >"$W/7amdi.KokoLauncher.yaml" <<Y
PackageIdentifier: 7amdi.KokoLauncher
PackageVersion: $VER
DefaultLocale: en-US
ManifestType: version
ManifestVersion: 1.6.0
Y
cat >"$W/7amdi.KokoLauncher.locale.en-US.yaml" <<Y
PackageIdentifier: 7amdi.KokoLauncher
PackageVersion: $VER
PackageLocale: en-US
Publisher: 7amdi
PublisherUrl: https://7amdi.is-a.dev
PackageName: Koko Launcher
PackageUrl: https://github.com/$REPO
License: MIT
LicenseUrl: https://github.com/$REPO/blob/main/LICENSE
ShortDescription: A fast, minimal Minecraft launcher inspired by Prism Launcher.
Tags: [minecraft, launcher, java, bedrock]
ManifestType: defaultLocale
ManifestVersion: 1.6.0
Y
cat >"$W/7amdi.KokoLauncher.installer.yaml" <<Y
PackageIdentifier: 7amdi.KokoLauncher
PackageVersion: $VER
InstallerType: nullsoft
Scope: user
ReleaseDate: $DATE
Installers:
  - Architecture: x64
    InstallerUrl: $BASE/$EXE
    InstallerSha256: $EXE_SUM
ManifestType: installer
ManifestVersion: 1.6.0
Y

cat >"$OUT/scoop/koko-launcher.json" <<Y
{
  "version": "$VER",
  "description": "A fast, minimal Minecraft launcher inspired by Prism Launcher.",
  "homepage": "https://7amdi.is-a.dev/koko-launcher/",
  "license": "MIT",
  "architecture": {
    "64bit": { "url": "$BASE/$ZIP", "hash": "$ZIP_LOW" }
  },
  "bin": ["koko.exe"],
  "shortcuts": [["koko-launcher.exe", "Koko Launcher"]],
  "checkver": { "github": "https://github.com/$REPO" },
  "autoupdate": {
    "architecture": {
      "64bit": { "url": "https://github.com/$REPO/releases/download/v\$version/koko-launcher-\$version-windows-x86_64.zip" }
    }
  }
}
Y

cat >"$OUT/homebrew/koko-launcher.rb" <<Y
cask "koko-launcher" do
  version "$VER"
  sha256 "$DMG_LOW"

  url "$BASE/koko-launcher-#{version}-macos-arm64.dmg"
  name "Koko Launcher"
  desc "Fast, minimal Minecraft launcher inspired by Prism Launcher"
  homepage "https://7amdi.is-a.dev/koko-launcher/"

  depends_on arch: :arm64

  app "Koko Launcher.app"
  binary "#{appdir}/Koko Launcher.app/Contents/MacOS/koko", target: "koko" if false

  zap trash: "~/Library/Application Support/koko-launcher"
end
Y
sed -i '/if false$/d' "$OUT/homebrew/koko-launcher.rb"
echo "wrote manifests for $TAG into $OUT"
