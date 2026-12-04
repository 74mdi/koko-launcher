#!/bin/sh
# Offline tests for scripts/install.sh: detection matrix (fake os-release and package managers),
# plus a full install, a tampered file, a missing hash and a dead download against a local mirror.
# Needs python3 (for the mirror). The real-network and real-package runs are done by hand, see docs/install.md.
set -u
cd "$(dirname "$0")/.."
INST=scripts/install.sh
T=$(mktemp -d); trap 'kill $SRV 2>/dev/null; rm -rf "$T"' EXIT
PASS=0; FAIL=0
ok() { PASS=$((PASS+1)); printf 'ok   %s\n' "$1"; }
bad() { FAIL=$((FAIL+1)); printf 'FAIL %s\n' "$1"; }
expect() { # expect NAME PATTERN OUTPUT
  if printf '%s' "$3" | grep -q -- "$2"; then ok "$1"; else bad "$1 (wanted /$2/ in: $(printf '%s' "$3" | head -3 | tr '\n' '|'))"; fi
}

# fake package managers so method selection can be checked on any host
mkdir -p "$T/fakebin"; for c in apt-get dnf zypper; do printf '#!/bin/sh\nexit 0\n' > "$T/fakebin/$c"; chmod +x "$T/fakebin/$c"; done

osr() { printf '%b\nPRETTY_NAME="%s"\n' "$2" "$1" > "$T/osr-$1"; }
osr ubuntu 'ID=ubuntu\nID_LIKE=debian'
osr debian 'ID=debian'
osr linuxmint 'ID=linuxmint\nID_LIKE="ubuntu debian"'
osr fedora 'ID=fedora'
osr rocky 'ID=rocky\nID_LIKE="rhel centos fedora"'
osr opensuse 'ID=opensuse-tumbleweed\nID_LIKE="suse opensuse"'
osr arch 'ID=arch'
osr manjaro 'ID=manjaro\nID_LIKE=arch'
osr nixos 'ID=nixos'

dry() { # dry DISTRO CPU
  KOKO_OS_RELEASE="$T/osr-$1" KOKO_UNAME_S=Linux KOKO_UNAME_M="$2" PATH="$T/fakebin:$PATH" sh "$INST" --dry-run --version 9.9.9 2>&1
}
for d in ubuntu debian linuxmint; do expect "$d x86_64 -> deb" 'method:   deb' "$(dry $d x86_64)"; done
expect "ubuntu aarch64 -> arm64 deb" 'koko-launcher_9.9.9_arm64.deb' "$(dry ubuntu aarch64)"
for d in fedora rocky opensuse; do expect "$d -> rpm" 'method:   rpm' "$(dry $d x86_64)"; done
expect "fedora aarch64 -> aarch64 rpm" '9.9.9-1.aarch64.rpm' "$(dry fedora aarch64)"
for d in arch manjaro; do expect "$d -> tarball" 'method:   tarball' "$(dry $d x86_64)"; done
osr void 'ID=void'
for d in nixos void; do expect "$d (unrecognized) -> AppImage + launcher entry" 'method:   appimage' "$(dry $d x86_64)"; done
expect "arch family detected" 'family=arch' "$(dry manjaro x86_64)"
out=$(KOKO_OS_RELEASE="$T/osr-fedora" KOKO_UNAME_S=Linux KOKO_UNAME_M=armv7l sh "$INST" --dry-run --version 9.9.9 2>&1)
expect "unsupported cpu is refused" 'unsupported CPU' "$out"
out=$(KOKO_UNAME_S=Darwin KOKO_UNAME_M=arm64 sh "$INST" --dry-run --version 9.9.9 2>&1)
expect "macOS arm64 -> dmg" 'macos-arm64.dmg' "$out"
out=$(KOKO_UNAME_S=Darwin KOKO_UNAME_M=x86_64 sh "$INST" --dry-run --version 9.9.9 2>&1)
expect "macOS Intel is refused" 'Apple Silicon only' "$out"
out=$(KOKO_UNAME_S=FreeBSD sh "$INST" --dry-run 2>&1)
expect "other OS is refused" 'unsupported OS' "$out"
out=$(KOKO_OS_RELEASE="$T/osr-fedora" KOKO_UNAME_S=Linux sh "$INST" --dry-run --version 9.9.9 --method flatpak 2>&1)
expect "flatpak method picks the bundle" 'koko-launcher-9.9.9.flatpak' "$out"
out=$(sh "$INST" --method nope --dry-run --version 1.0.0 2>&1)
expect "unknown method is refused" 'unknown method' "$out"

# local mirror with a tiny fake tarball
V=9.9.9; M="$T/mirror/v$V"; mkdir -p "$M" "$T/pkg"
printf '#!/bin/sh\necho "koko fake"\n' > "$T/pkg/koko"; printf '#!/bin/sh\necho gui\n' > "$T/pkg/koko-launcher"; chmod +x "$T/pkg/"*
ARCH=$(uname -m); case "$ARCH" in arm64) ARCH=aarch64 ;; esac
F="koko-launcher-$V-linux-$ARCH.tar.gz"
tar -czf "$M/$F" -C "$T/pkg" koko koko-launcher
( cd "$M" && sha256sum "$F" > SHA256SUMS ); echo "$V" > "$T/mirror/LATEST"
PORT=$(python3 -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
( cd "$T/mirror" && python3 -m http.server "$PORT" --bind 127.0.0.1 >"$T/srv.log" 2>&1 & echo $! > "$T/srv.pid" )
SRV=$(cat "$T/srv.pid"); sleep 1
export KOKO_BASE_URL="http://127.0.0.1:$PORT" KOKO_UNAME_S=Linux
run() { KOKO_OS_RELEASE="$T/osr-arch" sh "$INST" --method tarball --prefix "$T/prefix" "$@" 2>&1; }

out=$(run); rc=$?
[ $rc -eq 0 ] && ok "full install (latest, via mirror) exits 0" || bad "full install exit $rc: $out"
expect "install reports the version" "$V installed" "$out"
[ "$("$T/prefix/bin/koko")" = "koko fake" ] && ok "installed koko runs" || bad "installed koko does not run"
[ -L "$T/prefix/bin/koko-launcher" ] && ok "gui symlink created" || bad "gui symlink missing"

printf 'tampered' >> "$M/$F"
out=$(run --version $V); rc=$?
[ $rc -ne 0 ] && ok "tampered file exits non-zero" || bad "tampered file was installed"
expect "tampered file named as checksum mismatch" 'checksum mismatch' "$out"
( cd "$M" && tar -czf "$F" -C "$T/pkg" koko koko-launcher && sha256sum "$F" > SHA256SUMS )
grep -v "$F" "$M/SHA256SUMS" > "$M/S2"; mv "$M/S2" "$M/SHA256SUMS"
out=$(run --version $V); rc=$?
[ $rc -ne 0 ] && ok "missing hash exits non-zero" || bad "file with no hash was installed"
expect "missing hash named" 'not listed in SHA256SUMS' "$out"
out=$(run --version 1.2.3); rc=$?
[ $rc -ne 0 ] && ok "missing release exits non-zero" || bad "missing release installed"
expect "missing release reports download failure" 'download failed' "$out"

[ "$(cat "$(dirname "$0")/../scripts/install.sh" | cksum)" = "$(cat "$(dirname "$0")/../web/static/install.sh" | cksum)" ] && ok "web/static/install.sh matches scripts/install.sh" || bad "web/static/install.sh differs from scripts/install.sh (copy it)"

[ "$(cksum < scripts/install.ps1)" = "$(cksum < web/static/install.ps1)" ] && ok "web/static/install.ps1 matches scripts/install.ps1" || bad "web/static/install.ps1 differs (copy it)"
printf '\n%s passed, %s failed\n' "$PASS" "$FAIL"
[ "$FAIL" -eq 0 ]
