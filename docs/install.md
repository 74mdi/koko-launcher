# One-line installer

```
curl -fsSL https://74mdi.github.io/koko-launcher/install.sh | sh
```

Windows (PowerShell): `irm https://74mdi.github.io/koko-launcher/install.ps1 | iex`

`scripts/install.sh` (copied to `web/static/install.sh` for the site; `scripts/test-install.sh` checks the two match) is plain POSIX `sh`. It needs `curl` and `sha256sum` or `shasum`.

What it does, in order: detect OS, CPU and distro (`/etc/os-release`), find the latest release (or `--version`), download one file with a single redrawing progress line, check the file against the release `SHA256SUMS` (a mismatch or missing hash stops the install), then install.

| System | Method |
|---|---|
| Debian, Ubuntu, Mint, Pop!_OS and relatives, with apt and root or sudo | `.deb` through `apt-get install` |
| Fedora, RHEL family, openSUSE, with dnf/yum/zypper and root or sudo | `.rpm` through dnf, yum or zypper |
| Everything else (Arch, NixOS, no sudo, unknown distros) | per-user tarball in `~/.local/opt/koko-launcher`, linked into `~/.local/bin` |
| macOS (Apple Silicon) | `.dmg`, app copied to `~/Applications` |
| Windows (PowerShell, `scripts/install.ps1`) | `setup.exe /S`, per-user, no admin |
| Alpine and other musl systems | refused, the Linux builds need glibc |

Flags: `--version X.Y.Z`, `--method auto|deb|rpm|tarball|appimage|flatpak|dmg`, `--prefix DIR`, `--dry-run`. When piped: `curl ... | sh -s -- --dry-run`.

The `.rpm` and `.deb` are installed without checking a package signature; the SHA256SUMS check is the integrity check (the release packages are not signed).

## What is tested

`scripts/test-install.sh` (28 checks, run under dash and bash): the detection matrix with fake `os-release` files and fake package managers, macOS and CPU refusals, and a full install, a tampered file, a missing hash and a missing release against a local mirror.

Real runs, by hand: see `qa/results/install.jsonl` for the systems the installer was actually run on. Anything not listed there has not been run: in particular the Fedora/openSUSE `.rpm` path, the Flatpak method and macOS are detection or dry-run only unless a row says otherwise.

Windows: `install.ps1` was run under PowerShell 7.7 on Linux for the dry run, the real download with progress line and SHA-256 check (`KOKO_NOINSTALL=1`), and a tampered file and missing hash against a local mirror. The step that runs `setup.exe /S` and the Windows PowerShell 5.1 host have NOT been run: there is no Windows machine in the test setup.
