# Packaging

Pushing a `v*` tag runs `.github/workflows/release.yml`. It builds Linux x86_64, Windows x86_64 and macOS arm64 and publishes:

- Linux: `.deb`, `.rpm`, `.AppImage`, `.flatpak`, `PKGBUILD`, `.tar.gz`
- Windows: NSIS `-setup.exe` and a `.zip`
- macOS: `.dmg` and an `.app` zip (ad-hoc signed, not notarized)
- `SHA256SUMS` for everything

All Linux formats share `packaging/linux/stage.sh`, so they ship the same files. Tags with a `-` in them (for example `v0.1.0-rc.1`) publish as prereleases.

Not done: code signing on Windows, notarization on macOS, a Flathub submission. Those need certificates or accounts only the owner can provide.
