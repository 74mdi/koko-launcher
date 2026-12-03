#!/bin/sh
# Builds koko-launcher_VERSION_ARCH.deb (DEB_ARCH, default amd64; arm64 on ARM).
# usage: [DEB_ARCH=arm64] deb.sh GUI CLI VERSION OUT.deb
set -eu
gui=$1 cli=$2 version=$3 out=$4
here=$(cd "$(dirname "$0")" && pwd)
root=$(mktemp -d)
"$here/stage.sh" "$gui" "$cli" "$root" /usr "$version"
chmod 755 "$root"
size=$(du -sk "$root" | cut -f1)
install -dm755 "$root/DEBIAN"
cat > "$root/DEBIAN/control" <<CTL
Package: koko-launcher
Version: $version
Section: games
Priority: optional
Architecture: ${DEB_ARCH:-amd64}
Depends: libc6, libxkbcommon0
Recommends: libwayland-client0, libx11-6, libgl1, libvulkan1
Installed-Size: $size
Maintainer: 7amdi <https://7amdi.is-a.dev>
Homepage: https://github.com/74mdi/koko-launcher
Description: Minimal Minecraft launcher
 Koko Launcher by 7amdi, inspired by Prism Launcher. Instances, Fabric, Quilt,
 Forge and NeoForge, Modrinth mods, Microsoft sign-in only.
CTL
fakeroot dpkg-deb --build -Zxz "$root" "$out" >/dev/null
rm -rf "$root"
