// Turns the GitHub releases API into the rows the download page shows.
export const REPO = '74mdi/koko-launcher';
export const API = `https://api.github.com/repos/${REPO}/releases/latest`;

// Order matters: first match wins.
const KINDS = [
  [/setup\.exe$/i, { os: 'windows', arch: 'x64', name: 'Windows installer (.exe)', icon: 'windows', main: true }],
  [/windows.*\.zip$/i, { os: 'windows', arch: 'x64', name: 'Windows portable (.zip)', icon: 'archive' }],
  [/macos.*\.dmg$/i, { os: 'macos', arch: 'arm64', name: 'macOS, Apple Silicon (.dmg)', icon: 'apple', main: true }],
  [/macos.*\.zip$/i, { os: 'macos', arch: 'arm64', name: 'macOS, Apple Silicon (.app zip)', icon: 'archive' }],
  [/aarch64\.AppImage$/i, { os: 'linux', arch: 'arm64', name: 'Linux ARM64 (AppImage)', icon: 'appimage', main: true }],
  [/x86_64\.AppImage$/i, { os: 'linux', arch: 'x64', name: 'Linux x86_64 (AppImage)', icon: 'appimage', main: true }],
  [/arm64\.deb$/i, { os: 'linux', arch: 'arm64', name: 'Debian / Ubuntu ARM64 (.deb)', icon: 'package' }],
  [/amd64\.deb$/i, { os: 'linux', arch: 'x64', name: 'Debian / Ubuntu x86_64 (.deb)', icon: 'package' }],
  [/aarch64\.rpm$/i, { os: 'linux', arch: 'arm64', name: 'Fedora / openSUSE ARM64 (.rpm)', icon: 'package' }],
  [/x86_64\.rpm$/i, { os: 'linux', arch: 'x64', name: 'Fedora / openSUSE x86_64 (.rpm)', icon: 'package' }],
  [/aarch64\.tar\.gz$/i, { os: 'linux', arch: 'arm64', name: 'Linux ARM64 (.tar.gz)', icon: 'archive' }],
  [/x86_64\.tar\.gz$/i, { os: 'linux', arch: 'x64', name: 'Linux x86_64 (.tar.gz)', icon: 'archive' }],
  [/\.flatpak$/i, { os: 'linux', arch: 'x64', name: 'Flatpak bundle', icon: 'package' }],
  [/^PKGBUILD$/, { os: 'linux', arch: 'any', name: 'Arch Linux (PKGBUILD)', icon: 'file' }],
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

// Best match for this visitor, or null when nothing fits (phones, BSD, ...).
export function recommend(assets, ua = '', platform = '') {
  const s = `${ua} ${platform}`;
  let os = null;
  if (/android|iphone|ipad|ipod/i.test(s)) return null;
  if (/win/i.test(platform) || /windows/i.test(ua)) os = 'windows';
  else if (/mac/i.test(platform) || /mac os/i.test(ua)) os = 'macos';
  else if (/linux|x11/i.test(s)) os = 'linux';
  if (!os) return null;
  const arch = os === 'linux' && /aarch64|arm64/i.test(s) ? 'arm64' : 'x64';
  const pool = assets.filter((a) => a.os === os && a.main);
  if (os === 'macos') return pool[0] ?? null;
  return pool.find((a) => a.arch === arch) ?? pool[0] ?? null;
}

export const OS_LABEL = { windows: 'Windows', macos: 'macOS', linux: 'Linux', other: 'Verify and extras' };
