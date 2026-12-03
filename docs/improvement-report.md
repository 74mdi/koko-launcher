# Improvement report

Where the improvement pass ended up, written 2026-12-03. Everything below is
labeled by how it was verified:

- **tested**: run for real on this machine, output inspected
- **unit tested**: automated tests in the repo cover it
- **compile only**: builds and lints clean, not exercised end to end
- **not done**: deliberately deferred, with the reason

Scope note: this pass worked under two standing owner decisions that override
the original brief: no offline accounts (Microsoft device-code login only) and
English only (no i18n/RTL work). Brief items that conflicted were not done and
are listed under "deferred by owner decision".

## Releases shipped during the pass

v0.1.0, v0.1.1, v0.1.2. Each release's artifacts were downloaded and run:
checksums match SHA256SUMS, the CLI reports its version, `doctor` passes, the
deb installs and validates (`scripts/package-test.sh`), the AppImage boots to
the full UI. **tested**

## What changed, by brief phase

### Audit and compatibility

- docs/audit-2026-12-03.md exists with ranked findings. **tested**
- docs/compatibility.md documents which version/loader combos are tested vs
  untested; `scripts/compat.sh` is the matrix runner. The full
  versions x loaders x OS matrix on real machines is **not done** (needs real
  machines and game installs; this sandbox cannot boot Minecraft).
- `koko doctor` checks data dir, disk space, instances, corrupt mod jars,
  Java, network, and GPU/driver listing; matching in-app doctor page.
  **tested** (screenshots in the project log)

### Reliability and security

- Downloads verify manifest hashes and skip re-hashing unchanged files.
  **unit tested + tested**
- Crash bundles: `koko crash-report` zips logs/config with tokens, session
  ids, bearer strings and the home path redacted. **unit tested + tested**
- Secrets live in the OS keychain (accounts). **compile only** for the
  Microsoft login path itself (needs the owner's Azure client ID)
- cargo-fuzz targets for the parsers; SBOM and build-provenance attestation
  in every release; cargo audit and cargo deny in CI. **tested** (CI green)
- Updater trust chain: self-update verifies the tarball against the release
  SHA256SUMS before replacing anything. Sigstore signature verification is
  **not done** (no signing identity exists yet; builds are attested via
  GitHub provenance instead).

### Performance

- docs/performance.md has the budgets and real numbers from this machine
  (debug build): CLI starts in 1-5 ms and peaks at 6 MB RSS, UI idles around
  51 MB, window visible in ~12 ms. All inside budget. **tested**
- criterion benchmarks + CI regression gate: **not done**.

### UI/UX and QoL

- Mods tab: check/apply/undo updates with a snapshot first; logs tab; worlds
  tab with screenshot thumbnails; servers tab with live ping; per-instance
  Java picker; memory tuner suggestion. **tested** (screenshots in the log)
- CLI: mod bisector, disk cleaner, update checker, koko:// URI handler,
  crash-log analyzer (`koko analyze`) with fix hints for OOM, mixin failures,
  missing dependencies, Java mismatches, graphics and mod conflicts.
  **unit tested + tested**
- Loadouts (named enable/disable sets), instance lockfile with drift check,
  options.txt sync with backup, instance templates (`create --from`).
  **unit tested + tested**
- Activity log: every URL the launcher requests is recorded and viewable with
  `koko activity`, so "does not phone home" is checkable. **tested**
- Deck mode: fullscreen, 1.4x UI for TVs/handhelds. Fullscreen and scale both
  verified in real captures. Gamepad navigation is **not done** (no gamepad
  input layer in the UI toolkit path we use; this is the honest gap).
- UI scale setting is now honored (it was ignored before). **tested**

### Packaging and release

- Release notes generated from conventional commits with checksum verify
  steps and the attribution line (scripts/release-notes.sh). **tested**
  locally; first real use is the next tag.
- Site deployed to GitHub Pages at every push: koko's docs/download site is
  live at https://74mdi.github.io/koko-launcher/ and the owner's domain.
  **tested** (pages fetched after deploy)

## Deferred with reasons

- **Editable components** (change mc/loader version in place): changing a
  version means a full reinstall of that component; a read-only
  `koko components` view shipped instead. A safe in-place changer is future
  work. **not done**
- **WASM plugins**: the base build has no plugin system, and the brief's own
  rule is not to add features just to add them. The plugin-hardening item has
  nothing to harden. Decision recorded here so it is a choice, not an
  omission. **not done**
- **Mod config editor, downloads center UI**: valuable but large; smaller
  QoL items with clearer value shipped first. **not done**
- **Real-machine install matrix and clean-VM package tests**: the deb content
  test and AppImage boot are automated; clean VMs for every artifact need
  machines this environment does not have. **not done**
- **Windows/macOS measurements and signing**: needs the owner's credentials
  and machines. **not done**

## Blocked on the owner (already reported)

- Azure client ID for the Microsoft login live test (the login code is built;
  without a client ID it cannot be exercised against the real service).
- CurseForge API key for the CurseForge live path.
- Signing credentials for Windows/macOS builds.

## Deferred by owner decision (brief items not done on purpose)

- Offline/guest accounts and the "no account required" pillar: the owner
  decided Microsoft login only. The offline-accounts doc item does not apply.
- i18n, Arabic translation, RTL layout and pseudo-locale checks: the owner
  decided English only.

## Recommended next steps

1. Owner supplies the Azure client ID; run the Microsoft login live test.
2. criterion benches + CI regression gate for the hot paths that exist.
3. In-place component version changes via the reinstall flow.
4. Clean-VM package tests for rpm, Flatpak, NSIS and dmg.
5. Gamepad input for deck mode.
