#!/bin/sh
# Koko Launcher installer.
#   curl -fsSL https://74mdi.github.io/koko-launcher/install.sh | sh
#
# Detects the OS, CPU and Linux distro, downloads the matching file from the latest
# GitHub release, checks it against the release SHA256SUMS, and installs it.
# Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.
#
# Options (pass after `sh -s --` when piping):
#   --version X.Y.Z   install that release instead of the latest
#   --method M        auto (default), deb, rpm, tarball, appimage, flatpak, dmg
#   --prefix DIR      where tarball/appimage installs go (default ~/.local)
#   --force           reinstall even when this version is already installed
#   --dry-run         print what would happen, change nothing
#   -h, --help
#
# Test hooks (used by scripts/test-install.sh): KOKO_OS_RELEASE, KOKO_UNAME_S, KOKO_UNAME_M,
# KOKO_BASE_URL (release download base, for a local mirror).

set -eu

REPO="74mdi/koko-launcher"
VERSION=""
METHOD="auto"
PREFIX="${HOME:-/tmp}/.local"
DRY=0
FORCE=0
EXPLICIT=0

while [ $# -gt 0 ]; do
  case "$1" in
    --version) VERSION="${2#v}"; EXPLICIT=1; shift 2 ;;
    --force) FORCE=1; shift ;;
    --method) METHOD="$2"; shift 2 ;;
    --prefix) PREFIX="$2"; shift 2 ;;
    --dry-run) DRY=1; shift ;;
    -h|--help) sed -n '2,18p' "$0" 2>/dev/null | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) printf 'koko-install: unknown option %s\n' "$1" >&2; exit 2 ;;
  esac
done

# ---------- output: one status line that redraws ----------
if [ -t 2 ]; then TTY=1; else TTY=0; fi
case "${LC_ALL:-${LC_CTYPE:-${LANG:-}}}" in *UTF-8*|*utf8*|*UTF8*) FULL='#'; EMPTY='-' ; [ "$TTY" = 1 ] && { FULL='█'; EMPTY='░'; } ;; *) FULL='#'; EMPTY='-' ;; esac
if [ "$TTY" = 1 ] && [ -z "${NO_COLOR:-}" ]; then DIM=$(printf '\033[2m'); OK=$(printf '\033[32m'); ERR=$(printf '\033[31m'); RST=$(printf '\033[0m'); else DIM=''; OK=''; ERR=''; RST=''; fi
CLR=$(printf '\033[K')
LASTLINE=""

status() { # redraw the single status line (plain lines when not a terminal)
  if [ "$TTY" = 1 ]; then printf '\r%s%s' "$1" "$CLR" >&2; else
    if [ "$1" != "$LASTLINE" ]; then printf '%s\n' "$1" >&2; fi
  fi
  LASTLINE="$1"
}
done_line() { if [ "$TTY" = 1 ]; then printf '\r%s%s\n' "$1" "$CLR" >&2; else printf '%s\n' "$1" >&2; fi; }
die() {
  if [ "$TTY" = 1 ]; then printf '\r%s' "$CLR" >&2; fi
  printf '%skoko-install: %s%s\n' "$ERR" "$1" "$RST" >&2
  [ -n "${2:-}" ] && printf '%s\n' "$2" >&2
  exit 1
}
have() { command -v "$1" >/dev/null 2>&1; }

bar() { # bar PERCENT -> [#####-----]
  w=24; n=$(( $1 * w / 100 )); i=0; s=""
  while [ $i -lt $w ]; do if [ $i -lt $n ]; then s="$s$FULL"; else s="$s$EMPTY"; fi; i=$((i+1)); done
  printf '%s' "$s"
}
mb() { awk -v b="$1" 'BEGIN{printf "%.1f", b/1048576}'; }

# ---------- detect ----------
OS="${KOKO_UNAME_S:-$(uname -s)}"
M="${KOKO_UNAME_M:-$(uname -m)}"
if [ "${KOKO_UNAME_S:-$(uname -s)}" = Linux ] && have ldd && ldd --version 2>&1 | grep -qi musl; then
  die "this Linux uses musl libc (Alpine and similar)" "The Koko Linux builds need glibc. Use a glibc distro, or the Flatpak."
fi
case "$M" in
  x86_64|amd64) ARCH=x86_64; DEBARCH=amd64 ;;
  aarch64|arm64) ARCH=aarch64; DEBARCH=arm64 ;;
  *) die "unsupported CPU: $M" "Koko Launcher is built for x86_64 and aarch64 (arm64)." ;;
esac

FAMILY=""; DISTRO_NAME=""
if [ "$OS" = Linux ]; then
  OSR="${KOKO_OS_RELEASE:-/etc/os-release}"
  ID=""; ID_LIKE=""; PRETTY_NAME=""
  if [ -r "$OSR" ]; then
    # shellcheck disable=SC1090
    eval "$(grep -E '^(ID|ID_LIKE|PRETTY_NAME)=' "$OSR" | sed 's/^/KOKO_/')"
    ID="${KOKO_ID:-}"; ID_LIKE="${KOKO_ID_LIKE:-}"; PRETTY_NAME="${KOKO_PRETTY_NAME:-}"
  fi
  DISTRO_NAME="${PRETTY_NAME:-${ID:-Linux}}"
  for t in $ID $ID_LIKE; do
    case "$t" in
      debian|ubuntu|linuxmint|pop|raspbian|kali|elementary|zorin|devuan) FAMILY=debian; break ;;
      fedora|rhel|centos|rocky|almalinux|ol|nobara|amzn) FAMILY=fedora; break ;;
      suse|opensuse*|sles|sled) FAMILY=suse; break ;;
      arch|manjaro|endeavouros|garuda|cachyos) FAMILY=arch; break ;;
    esac
  done
elif [ "$OS" = Darwin ]; then
  DISTRO_NAME="macOS"
else
  die "unsupported OS: $OS" "On Windows download the installer from https://github.com/$REPO/releases/latest"
fi

# ---------- is Koko already installed? ----------
vercmp() { # vercmp A B -> prints -1, 0 or 1 (numeric X.Y.Z, extra suffixes ignored)
  awk -v a="$1" -v b="$2" 'BEGIN{na=split(a,x,/[^0-9]+/);nb=split(b,y,/[^0-9]+/);n=(na>nb?na:nb);for(i=1;i<=n;i++){p=x[i]+0;q=y[i]+0;if(p<q){print -1;exit}if(p>q){print 1;exit}}print 0}'
}
OLD=""; OWNER=""
for b in "$PREFIX/bin/koko" "$(command -v koko 2>/dev/null || true)"; do
  if [ -n "$b" ] && [ -x "$b" ]; then
    v=$("$b" --version 2>/dev/null | sed -n '1s/^koko \([0-9][0-9.]*\).*/\1/p' || true)
    if [ -n "$v" ]; then OLD="$v"; break; fi
  fi
done
if [ -n "$OLD" ] && [ "$OS" = Linux ]; then
  if have dpkg && dpkg -s koko-launcher >/dev/null 2>&1; then OWNER=deb
  elif have rpm && rpm -q koko-launcher >/dev/null 2>&1; then OWNER=rpm
  elif [ -d "$PREFIX/opt/koko-launcher" ]; then OWNER=tarball; fi
fi

# ---------- pick the method ----------
can_root() { [ "$(id -u)" = 0 ] || have sudo; }
if [ "$METHOD" = auto ] && [ -n "$OWNER" ]; then METHOD="$OWNER"   # update the way it was installed
elif [ "$METHOD" = auto ]; then
  if [ "$OS" = Darwin ]; then METHOD=dmg
  elif [ "$FAMILY" = debian ] && have apt-get && can_root; then METHOD=deb
  elif [ "$FAMILY" = fedora ] && { have dnf || have yum; } && can_root; then METHOD=rpm
  elif [ "$FAMILY" = suse ] && have zypper && can_root; then METHOD=rpm
  elif [ -z "$FAMILY" ] && [ "$OS" = Linux ] && [ "$ARCH" = x86_64 -o "$ARCH" = aarch64 ]; then METHOD=appimage   # distro not recognized: AppImage runs anywhere
  else METHOD=tarball
  fi
fi

# ---------- resolve version and file names ----------
BASE="${KOKO_BASE_URL:-https://github.com/$REPO/releases}"
if [ -z "$VERSION" ]; then
  status "koko  ${DIM}finding the latest release...${RST}"
  have curl || die "curl is required" "Install curl and run this again."
  have awk || die "awk is required" "Install awk (package: gawk) and run this again."
  if [ -n "${KOKO_BASE_URL:-}" ]; then
    VERSION=$(curl -fsSL "$BASE/LATEST" 2>/dev/null | tr -d ' \r\n') || VERSION=""
  else
    final=$(curl -fsSL -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest" 2>/dev/null) || final=""
    VERSION="${final##*/v}"
  fi
  case "$VERSION" in [0-9]*) ;; *) die "could not find the latest release" "Check your network, or pass --version X.Y.Z." ;; esac
fi
TAG="v$VERSION"
CHANGE=""
if [ -n "$OLD" ]; then
  c=$(vercmp "$OLD" "$VERSION")
  if [ "$c" = 0 ] && [ "$FORCE" = 0 ] && [ "$DRY" = 0 ]; then
    done_line "${OK}ok${RST} Koko Launcher $OLD is already up to date. Use --force to reinstall."; exit 0
  fi
  if [ "$c" = 1 ] && [ "$EXPLICIT" = 0 ] && [ "$FORCE" = 0 ] && [ "$DRY" = 0 ]; then
    done_line "${OK}ok${RST} Koko Launcher $OLD is newer than the latest release ($VERSION). Nothing to do."; exit 0
  fi
  CHANGE="$OLD -> $VERSION"
fi
if [ -n "${KOKO_BASE_URL:-}" ]; then DL="$BASE/$TAG"; else DL="$BASE/download/$TAG"; fi

case "$METHOD" in
  deb)      FILE="koko-launcher_${VERSION}_${DEBARCH}.deb" ;;
  rpm)      FILE="koko-launcher-${VERSION}-1.${ARCH}.rpm" ;;
  tarball)  FILE="koko-launcher-${VERSION}-linux-${ARCH}.tar.gz" ;;
  appimage) FILE="Koko_Launcher-${VERSION}-${ARCH}.AppImage" ;;
  flatpak)  FILE="koko-launcher-${VERSION}.flatpak" ;;
  dmg)      FILE="koko-launcher-${VERSION}-macos-arm64.dmg" ;;
  *) die "unknown method: $METHOD" "Use one of: auto, deb, rpm, tarball, appimage, flatpak, dmg." ;;
esac
[ "$OS" = Darwin ] && [ "$METHOD" != dmg ] && die "on macOS only the dmg method is available"
[ "$OS" = Linux ] && [ "$METHOD" = dmg ] && die "the dmg is for macOS"
[ "$METHOD" = dmg ] && [ "$ARCH" != aarch64 ] && die "the macOS build is Apple Silicon only" "Intel Macs are not supported yet."
[ "$METHOD" = flatpak ] && [ "$ARCH" != x86_64 ] && die "the Flatpak bundle is x86_64 only" "Use --method tarball."

if [ "$DRY" = 1 ]; then
  printf 'system:   %s (%s), family=%s, cpu=%s\n' "$OS" "$DISTRO_NAME" "${FAMILY:-none}" "$ARCH"
  if [ -n "$OLD" ]; then printf 'existing: %s%s (will change to %s)\n' "$OLD" "${OWNER:+, installed as $OWNER}" "$VERSION"; else printf 'existing: none\n'; fi
  printf 'method:   %s\n' "$METHOD"
  printf 'download: %s/%s\n' "$DL" "$FILE"
  printf 'verify:   sha256 from %s/SHA256SUMS\n' "$DL"
  case "$METHOD" in
    deb) printf 'install:  apt-get install ./%s (as root)\n' "$FILE" ;;
    rpm) printf 'install:  dnf/zypper install ./%s (as root)\n' "$FILE" ;;
    tarball) printf 'install:  unpack to %s/opt/koko-launcher, link koko and koko-launcher into %s/bin\n' "$PREFIX" "$PREFIX" ;;
    appimage) printf 'install:  %s/bin/koko-launcher (AppImage, needs FUSE 2 or it runs extracted), plus an app-launcher entry and icon in ~/.local/share\n' "$PREFIX" ;;
    flatpak) printf 'install:  flatpak install --user (adds the Flathub remote for the runtime)\n' ;;
    dmg) printf 'install:  copy Koko Launcher.app to ~/Applications\n' ;;
  esac
  exit 0
fi

# ---------- download with one redrawing progress line ----------
have curl || die "curl is required" "Install curl and run this again."
if have sha256sum; then SHA() { sha256sum "$1" | cut -d' ' -f1; }
elif have shasum; then SHA() { shasum -a 256 "$1" | cut -d' ' -f1; }
else die "need sha256sum or shasum to verify the download"; fi

TMP=$(mktemp -d 2>/dev/null || mktemp -d -t koko)
cleanup() { [ -n "${CURL_PID:-}" ] && kill "$CURL_PID" 2>/dev/null || true; rm -rf "$TMP"; }
trap cleanup EXIT INT TERM

size=$(curl -fsSIL "$DL/$FILE" 2>/dev/null | awk 'tolower($1)=="content-length:"{v=$2} END{gsub(/\r/,"",v); print v}') || size=""
case "$size" in ''|*[!0-9]*) size=0 ;; esac

curl -fsSL --retry 2 -o "$TMP/$FILE" "$DL/$FILE" 2>"$TMP/curl.err" &
CURL_PID=$!
nowns() { t=$(date +%s%N 2>/dev/null || true); case "$t" in ''|*[!0-9]*) t="$(date +%s)000000000" ;; esac; printf '%s' "$t"; }
start=$(nowns)
while kill -0 "$CURL_PID" 2>/dev/null; do
  cur=0; if [ -f "$TMP/$FILE" ]; then cur=$(wc -c < "$TMP/$FILE" | tr -d ' '); fi
  now=$(nowns)
  rate=$(awk -v b="$cur" -v n="$now" -v s="$start" 'BEGIN{e=(n-s)/1e9; if(e<0.5)e=0.5; printf "%.1f", b/e/1048576}')
  if [ "$size" -gt 0 ]; then
    pct=$((cur * 100 / size)); [ "$pct" -gt 100 ] && pct=100
    status "koko ${CHANGE:-$VERSION}  $(bar $pct) $(printf '%3d' $pct)%  $(mb "$cur")/$(mb "$size") MB  ${rate} MB/s"
  else
    status "koko ${CHANGE:-$VERSION}  downloading $(mb "$cur") MB  ${rate} MB/s"
  fi
  sleep 0.2
done
if wait "$CURL_PID"; then CURL_PID=""; else
  CURL_PID=""; die "download failed: $DL/$FILE" "$(cat "$TMP/curl.err" 2>/dev/null)"
fi
status "koko ${CHANGE:-$VERSION}  $(bar 100) 100%  $(mb "$(wc -c < "$TMP/$FILE" | tr -d ' ')") MB"

# ---------- verify ----------
status "koko ${CHANGE:-$VERSION}  ${DIM}verifying sha256...${RST}"
curl -fsSL -o "$TMP/SHA256SUMS" "$DL/SHA256SUMS" 2>/dev/null || die "could not fetch SHA256SUMS" "Refusing to install an unverified file."
want=$(awk -v f="$FILE" '$2==f || $2=="*"f {print $1; exit}' "$TMP/SHA256SUMS")
[ -n "$want" ] || die "$FILE is not listed in SHA256SUMS" "Refusing to install an unverified file."
got=$(SHA "$TMP/$FILE")
[ "$got" = "$want" ] || die "checksum mismatch for $FILE" "expected $want
got      $got
Nothing was installed."

# ---------- install ----------
SUDO=""
as_root() {
  if [ "$(id -u)" = 0 ]; then "$@"; else
    have sudo || die "root is needed to install a system package" "Run as root, or use --method tarball for a per-user install."
    if ! sudo -n true 2>/dev/null; then
      if [ "$TTY" = 1 ]; then printf '\r%s' "$CLR" >&2; fi
      printf 'koko-install: sudo password needed to install the package\n' >&2
      sudo -v </dev/tty 2>/dev/null || sudo -v || die "sudo failed"
    fi
    sudo "$@"
  fi
}
run_logged() { # run_logged DESC cmd... ; keeps the one line, shows the log only on failure
  d="$1"; shift
  status "koko ${CHANGE:-$VERSION}  ${DIM}$d...${RST}"
  if ! "$@" >"$TMP/install.log" 2>&1; then
    if [ "$TTY" = 1 ]; then printf '\r%s' "$CLR" >&2; fi
    tail -n 20 "$TMP/install.log" >&2
    die "$d failed"
  fi
}

# Per-user app-launcher entry (menu icon) for installs that no package manager owns.
add_launcher() {
  [ "${KOKO_NO_DESKTOP:-0}" = 1 ] && return 0
  dd="${XDG_DATA_HOME:-$HOME/.local/share}"
  mkdir -p "$dd/applications" "$dd/icons/hicolor/256x256/apps" 2>/dev/null || return 0
  icon=koko-launcher
  if [ -f "$TMP/icon.png" ]; then cp "$TMP/icon.png" "$dd/icons/hicolor/256x256/apps/dev.koko.KokoLauncher.png"; icon=dev.koko.KokoLauncher; fi
  {
    printf '[Desktop Entry]\nType=Application\nName=Koko Launcher\nGenericName=Minecraft Launcher\n'
    printf 'Comment=Minimal Minecraft launcher\nExec=%s %%u\nIcon=%s\nTerminal=false\n' "$1" "$icon"
    printf 'Categories=Game;\nKeywords=minecraft;launcher;mods;fabric;forge;\nMimeType=x-scheme-handler/koko;\n'
  } > "$dd/applications/dev.koko.KokoLauncher.desktop"
  have update-desktop-database && update-desktop-database "$dd/applications" >/dev/null 2>&1 || true
  have gtk-update-icon-cache && gtk-update-icon-cache -q -t "$dd/icons/hicolor" >/dev/null 2>&1 || true
  LAUNCHER="$dd/applications/dev.koko.KokoLauncher.desktop"
}
case "$METHOD" in
  deb)
    cp "$TMP/$FILE" "$TMP/pkg.deb" ; chmod 644 "$TMP/pkg.deb"
    run_logged "installing with apt" as_root env DEBIAN_FRONTEND=noninteractive apt-get install -y "$TMP/pkg.deb"
    WHERE="/usr/bin" ;;
  rpm)
    chmod 644 "$TMP/$FILE"
    if [ "$FAMILY" = suse ]; then run_logged "installing with zypper" as_root zypper --non-interactive --no-gpg-checks install -y "$TMP/$FILE"
    elif have dnf; then run_logged "installing with dnf" as_root dnf install -y --nogpgcheck "$TMP/$FILE"
    else run_logged "installing with yum" as_root yum install -y --nogpgcheck "$TMP/$FILE"; fi
    WHERE="/usr/bin" ;;
  tarball)
    dest="$PREFIX/opt/koko-launcher"; mkdir -p "$PREFIX/bin" "$dest"
    status "koko ${CHANGE:-$VERSION}  ${DIM}unpacking to $dest...${RST}"
    rm -rf "$dest.new"; mkdir -p "$dest.new"
    tar -xzf "$TMP/$FILE" -C "$dest.new" || die "could not unpack the tarball"
    [ -x "$dest.new/koko" ] || die "the tarball has no koko binary"
    rm -rf "$dest"; mv "$dest.new" "$dest"
    ln -sf "$dest/koko" "$PREFIX/bin/koko"; ln -sf "$dest/koko-launcher" "$PREFIX/bin/koko-launcher"
    curl -fsSL "https://raw.githubusercontent.com/$REPO/$TAG/packaging/icons/koko-launcher-256.png" -o "$TMP/icon.png" 2>/dev/null || rm -f "$TMP/icon.png"
    add_launcher "$PREFIX/bin/koko-launcher"
    WHERE="$PREFIX/bin" ;;
  appimage)
    mkdir -p "$PREFIX/bin"; install -m 755 "$TMP/$FILE" "$PREFIX/bin/koko-launcher"
    # the icon comes out of the AppImage itself (extracting needs no FUSE)
    ( cd "$TMP" && "$PREFIX/bin/koko-launcher" --appimage-extract dev.koko.KokoLauncher.png >/dev/null 2>&1 ) || true
    [ -f "$TMP/squashfs-root/dev.koko.KokoLauncher.png" ] && cp "$TMP/squashfs-root/dev.koko.KokoLauncher.png" "$TMP/icon.png"
    EXECPFX=""
    if ! { have ldconfig && ldconfig -p 2>/dev/null | grep -q 'libfuse\.so\.2'; }; then EXECPFX="env APPIMAGE_EXTRACT_AND_RUN=1 "; fi
    add_launcher "$EXECPFX$PREFIX/bin/koko-launcher"
    WHERE="$PREFIX/bin" ;;
  flatpak)
    have flatpak || die "flatpak is not installed" "Install flatpak first, or use --method tarball."
    run_logged "adding the Flathub remote" flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
    run_logged "installing the Flatpak" flatpak install --user -y "$TMP/$FILE"
    WHERE="flatpak run dev.koko.KokoLauncher" ;;
  dmg)
    mnt="$TMP/mnt"; mkdir -p "$mnt" "$HOME/Applications"
    run_logged "mounting the dmg" hdiutil attach -nobrowse -readonly -mountpoint "$mnt" "$TMP/$FILE"
    app=$(ls -d "$mnt"/*.app 2>/dev/null | head -n1)
    [ -n "$app" ] || { hdiutil detach "$mnt" >/dev/null 2>&1 || true; die "no .app in the dmg"; }
    rm -rf "$HOME/Applications/$(basename "$app")"; cp -R "$app" "$HOME/Applications/"
    hdiutil detach "$mnt" >/dev/null 2>&1 || true
    xattr -dr com.apple.quarantine "$HOME/Applications/$(basename "$app")" 2>/dev/null || true
    WHERE="$HOME/Applications" ;;
esac

if [ -n "$OLD" ]; then VERB="updated $OLD -> $VERSION"; else VERB="$VERSION installed"; fi
done_line "${OK}ok${RST} Koko Launcher $VERB ($METHOD, $DISTRO_NAME $ARCH) in $WHERE"
case "$METHOD" in
  tarball|appimage)
    case ":$PATH:" in *":$PREFIX/bin:"*) ;; *) printf 'Add %s/bin to your PATH to run it by name.\n' "$PREFIX" >&2 ;; esac ;;
esac
case "$METHOD" in
  dmg) printf 'Open Koko Launcher from ~/Applications. The build is not notarized, so macOS may ask you to allow it.\n' >&2 ;;
  flatpak) printf 'Run: flatpak run dev.koko.KokoLauncher\n' >&2 ;;
  *) printf 'Run: koko-launcher (window) or koko --help (CLI)\n' >&2
     [ -n "${LAUNCHER:-}" ] && printf 'Added "Koko Launcher" to your app launcher (%s).\n' "$LAUNCHER" >&2 ;;
esac
exit 0
