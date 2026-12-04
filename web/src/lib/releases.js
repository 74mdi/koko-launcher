// Turns the GitHub releases API into the rows the download page shows.
export const REPO = '74mdi/koko-launcher';
export const API = `https://api.github.com/repos/${REPO}/releases/latest`;

// Order matters: first match wins.
const KINDS = [
  [/setup\.exe$/i, { os: 'windows', arch: 'x64', name: 'Windows installer (.exe)', icon: 'windows', main: true, kind: 'setup' }],
  [/windows.*\.zip$/i, { os: 'windows', arch: 'x64', name: 'Windows portable (.zip)', icon: 'archive' }],
  [/macos.*\.dmg$/i, { os: 'macos', arch: 'arm64', name: 'macOS, Apple Silicon (.dmg)', icon: 'apple', main: true, kind: 'dmg' }],
  [/macos.*\.zip$/i, { os: 'macos', arch: 'arm64', name: 'macOS, Apple Silicon (.app zip)', icon: 'archive' }],
  [/aarch64\.AppImage$/i, { os: 'linux', arch: 'arm64', name: 'Linux ARM64 (AppImage)', icon: 'appimage', main: true, kind: 'appimage' }],
  [/x86_64\.AppImage$/i, { os: 'linux', arch: 'x64', name: 'Linux x86_64 (AppImage)', icon: 'appimage', main: true, kind: 'appimage' }],
  [/arm64\.deb$/i, { os: 'linux', arch: 'arm64', name: 'Debian / Ubuntu ARM64 (.deb)', icon: 'package', kind: 'deb' }],
  [/amd64\.deb$/i, { os: 'linux', arch: 'x64', name: 'Debian / Ubuntu x86_64 (.deb)', icon: 'package', kind: 'deb' }],
  [/aarch64\.rpm$/i, { os: 'linux', arch: 'arm64', name: 'Fedora / openSUSE ARM64 (.rpm)', icon: 'package', kind: 'rpm' }],
  [/x86_64\.rpm$/i, { os: 'linux', arch: 'x64', name: 'Fedora / openSUSE x86_64 (.rpm)', icon: 'package', kind: 'rpm' }],
  [/aarch64\.tar\.gz$/i, { os: 'linux', arch: 'arm64', name: 'Linux ARM64 (.tar.gz)', icon: 'archive', kind: 'tarball' }],
  [/x86_64\.tar\.gz$/i, { os: 'linux', arch: 'x64', name: 'Linux x86_64 (.tar.gz)', icon: 'archive', kind: 'tarball' }],
  [/\.flatpak$/i, { os: 'linux', arch: 'x64', name: 'Flatpak bundle', icon: 'package', kind: 'flatpak' }],
  [/^PKGBUILD$/, { os: 'linux', arch: 'any', name: 'Arch Linux (PKGBUILD)', icon: 'file', kind: 'arch' }],
  [/sbom.*\.json$/i, { os: 'other', arch: 'any', name: 'SBOM (SPDX)', icon: 'file' }],
  [/^SHA256SUMS$/, { os: 'other', arch: 'any', name: 'SHA256SUMS', icon: 'shield', sums: true }]
];

export function describe(asset) {
  for (const [re, k] of KINDS) if (re.test(asset.name)) return { ...k };
  return { os: 'other', arch: 'any', name: asset.name, icon: 'file' };
}

export function formatSize(bytes) {
  if (bytes >= 1e9) return (bytes / 1e9).toFixed(2) + ' GB';
  if (bytes >= 1e6) return (bytes / 1e6).toFixed(1) + ' MB';
  return Math.max(1, Math.round(bytes / 1e3)) + ' KB';
}

export function shape(release) {
  const assets = release.assets.map((a) => ({
    ...describe(a),
    file: a.name,
    url: a.browser_download_url,
    size: a.size,
    sha256: a.digest?.startsWith('sha256:') ? a.digest.slice(7) : null
  }));
  return {
    tag: release.tag_name,
    url: release.html_url,
    date: release.published_at,
    sums: assets.find((a) => a.sums)?.url ?? null,
    assets
  };
}

// Which Linux family the browser says it runs, or null. Browsers rarely name the distro:
// Firefox on Ubuntu or Fedora does, Chrome on Debian usually does not, so null is common.
export function detectDistro(ua = '') {
  if (/ubuntu|debian|linux ?mint|pop!?_?os|elementary|raspbian|kali|devuan|zorin/i.test(ua)) return 'debian';
  if (/fedora|red ?hat|rhel|centos|rocky|alma|suse|nobara/i.test(ua)) return 'fedora';
  if (/\barch\b|manjaro|endeavour|garuda/i.test(ua)) return 'arch';
  return null;
}

export const DISTRO_CHOICES = [['debian', 'Debian / Ubuntu'], ['fedora', 'Fedora / openSUSE'], ['arch', 'Arch'], ['other', 'Other']];
export const DISTRO_LABEL = { debian: 'Debian / Ubuntu', fedora: 'Fedora / openSUSE', arch: 'Arch Linux' };
const NATIVE_KIND = { debian: 'deb', fedora: 'rpm', arch: 'arch' };

function isArm(s) {
  return /aarch64|arm64/i.test(s);
}

// Best match for this visitor, or null when nothing fits (phones, BSD, ...).
export function recommend(assets, ua = '', platform = '', pickedDistro = null) {
  const s = `${ua} ${platform}`;
  let os = null;
  if (/android|iphone|ipad|ipod/i.test(s)) return null;
  if (/win/i.test(platform) || /windows/i.test(ua)) os = 'windows';
  else if (/mac/i.test(platform) || /mac os/i.test(ua)) os = 'macos';
  else if (/linux|x11/i.test(s)) os = 'linux';
  if (!os) return null;
  const arch = os === 'linux' && isArm(s) ? 'arm64' : 'x64';
  if (os === 'linux') {
    // pickedDistro is the visitor's own choice ('other' means no native package); it beats the guess.
    const distro = pickedDistro ? (pickedDistro === 'other' ? null : pickedDistro) : detectDistro(ua);
    const native = distro && assets.find((a) => a.kind === NATIVE_KIND[distro] && (a.arch === arch || a.arch === 'any'));
    if (native) return native;
  }
  const pool = assets.filter((a) => a.os === os && a.main);
  if (os === 'macos') return pool[0] ?? null;
  return pool.find((a) => a.arch === arch) ?? pool[0] ?? null;
}

// Other Linux ways to install, for the line under the main button. Flatpak is x86_64 only.
export function linuxAlternatives(assets, pick, ua = '', platform = '') {
  const s = `${ua} ${platform}`;
  if (!pick || pick.os !== 'linux') return [];
  const arch = isArm(s) ? 'arm64' : 'x64';
  const order = ['flatpak', 'appimage', 'deb', 'rpm', 'arch'];
  return order
    .map((k) => assets.find((a) => a.kind === k && (a.arch === arch || a.arch === 'any') && a.file !== pick.file))
    .filter(Boolean);
}

export const SHORT = { flatpak: 'Flatpak', appimage: 'AppImage', deb: '.deb', rpm: '.rpm', arch: 'Arch PKGBUILD' };

export const OS_LABEL = { windows: 'Windows', macos: 'macOS', linux: 'Linux', other: 'Verify and extras' };

export const INSTALL_SH = 'curl -fsSL https://74mdi.github.io/koko-launcher/install.sh | sh';
export const INSTALL_PS = 'irm https://74mdi.github.io/koko-launcher/install.ps1 | iex';

// What the one-line installer will fetch for this OS (and, on Linux, distro family + CPU).
// The script reads the real distro itself; `distro` here is the page's guess or the visitor's pick.
export function installPlan(assets, os, distro = null, arm = false) {
  const arch = arm ? 'arm64' : 'x64';
  const find = (kind) => assets.find((a) => a.kind === kind && (a.arch === arch || a.arch === 'any')) ?? null;
  if (os === 'windows') return { cmd: INSTALL_PS, asset: assets.find((a) => a.kind === 'setup') ?? null, how: 'runs the installer silently for your user, no admin needed' };
  if (os === 'macos') return { cmd: INSTALL_SH, asset: assets.find((a) => a.kind === 'dmg') ?? null, how: 'copies the app to ~/Applications' };
  if (distro === 'debian') return { cmd: INSTALL_SH, asset: find('deb'), how: 'installs with apt (uses sudo)' };
  if (distro === 'fedora') return { cmd: INSTALL_SH, asset: find('rpm'), how: 'installs with dnf or zypper (uses sudo)' };
  if (distro === 'arch') return { cmd: INSTALL_SH, asset: find('tarball'), how: 'unpacks to ~/.local, no root needed' };
  return { cmd: INSTALL_SH, asset: find('appimage'), how: 'saves it to ~/.local/bin and adds Koko Launcher to your app launcher with its icon (no root). If the script finds apt, dnf or zypper it uses the .deb or .rpm instead' };
}
