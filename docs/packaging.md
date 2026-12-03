# Packaging

Pushing a `v*` tag runs `.github/workflows/release.yml`. It builds Linux x86_64, Windows x86_64 and macOS arm64 and publishes:

- Linux: `.deb`, `.rpm`, `.AppImage`, `.flatpak`, `PKGBUILD`, `.tar.gz`
- Windows: NSIS `-setup.exe` and a `.zip`
- macOS: `.dmg` and an `.app` zip (ad-hoc signed, not notarized)
- `SHA256SUMS` for everything

All Linux formats share `packaging/linux/stage.sh`, so they ship the same files. Tags with a `-` in them (for example `v0.1.0-rc.1`) publish as prereleases.

Not done: code signing on Windows, notarization on macOS, a Flathub submission. Those need certificates or accounts only the owner can provide.

## First rc findings (v0.1.0-rc.1)

The whole matrix built on the first tag run. Downloading the artifacts showed the Linux binary needed a newer glibc than Ubuntu 22.04 has, because the job ran on `ubuntu-latest`. The Linux job now runs on `ubuntu-22.04` so the deb, rpm, AppImage and tarball load on older distros.

## SBOM and provenance (since v0.1.1-rc.1)

Each release carries `koko-launcher-sbom.spdx.json` (SPDX, generated from the repo with syft) and a GitHub build provenance attestation for every file, which is Sigstore-backed. Verify a download with:

```
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify koko-launcher_0.1.1_amd64.deb --repo 74mdi/koko-launcher
```

Checked on v0.1.1-rc.1: the SBOM is attached and the attestation API returns an entry for the first file in SHA256SUMS. I have not run `gh attestation verify` itself. This is not code signing: Windows and macOS builds still trigger OS warnings.

## Package managers (first pass, nothing submitted)

`scripts/gen-manifests.sh vX.Y.Z` reads a release's `SHA256SUMS` and writes manifests with the real hashes into `packaging/generated/`:

- **winget**: `7amdi.KokoLauncher` (version, locale and installer files, NSIS installer, per-user).
- **Scoop**: `koko-launcher.json` from the Windows zip, with `checkver` and `autoupdate`.
- **Homebrew cask**: `koko-launcher.rb` from the macOS arm64 dmg.
- **Nix**: `flake.nix` at the repo root builds from source with the locked `Cargo.lock` (`nix run github:74mdi/koko-launcher`).
- **AUR**: `packaging/arch/PKGBUILD`, already shipped with each release.

What is verified: the script was run against v0.1.9 and the zip hash it wrote equals the sha256 of the downloaded zip. What is NOT verified: no manifest has been linted or installed with winget, Scoop or brew, and `flake.nix` has never been built because there is no Nix on the build machine. Nothing has been submitted to winget-pkgs, a Scoop bucket, a Homebrew tap, nixpkgs or Flathub: each needs an account or a pull request in the owner's name. Windows and macOS installers are unsigned, so SmartScreen and Gatekeeper warn.
