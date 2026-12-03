# Compatibility

What Koko Launcher is known to run, from real launches through `scripts/compat.sh`
(Xvfb, software GL, a fake account). "Pass" means the game got as far as loading
textures. It does not mean a world was joined, input worked or the game is playable.

Latest run: 2026-12-03, Linux x86_64, Xvfb with software GL. Every row is one run, not a repeat.

| version | loader | result |
| --- | --- | --- |
| 1.5.2 | vanilla | not counted: the process stays up 40+ s but 1.5.2 logs no texture marker. It tries to fetch resources from a dead Amazon S3 URL; local resources are mapped to `resources/` |
| 1.7.10 | vanilla | pass (Java 8, legacy arguments) |
| 1.8.9 | vanilla | pass |
| 1.12.2 | vanilla | pass |
| 1.14.4 | vanilla | running, but logs no texture marker with a 50 s limit. Not counted as a pass, cause not investigated |
| 1.16.5 | vanilla | pass |
| 1.18.2 | vanilla | pass |
| 1.19.4 | vanilla | pass |
| 1.20.1 | vanilla | pass |
| 1.20.4 | vanilla | pass |
| 1.21.1 | vanilla | pass |
| 1.21.4 | vanilla | pass |
| 1.21.4 | Fabric | pass (reached the texture marker with a 100 s limit) |

Loaders on recent versions: Fabric, Quilt, Forge and NeoForge installs are tested
against live metadata and launch as far as GLFW or ModLauncher in these runs. That
is earlier than the vanilla rows above, so treat modded launches as unproven.

## Platforms

| platform | what is checked | status |
| --- | --- | --- |
| Linux x86_64 | unit tests in CI, the launches above, release packages | tested |
| Linux arm64 | unit tests in CI on a native runner, `koko --version` and `koko doctor` from the arm64 deb on a native runner | tested. No game launch on arm64 yet |
| Windows x86_64 and arm64 | unit tests and clippy in CI | CI only. No game launch has been run on Windows |
| macOS arm64 and x86_64 | unit tests and clippy in CI | CI only. No game launch has been run on macOS |
| Bedrock, Linux x86_64 | headless mcpelauncher client is bundled and started | not run against a real APK by Koko's CI |
| Bedrock, arm64 | file type check of the bundled client only | not run |

Package smoke tests (rpm, AppImage, Flatpak, NSIS installer, zip, dmg) are in the release workflow. They have not run yet, so they are unproven until the next tagged release.

Not covered: joining a world, sound output, controllers, Wayland-only sessions, NVIDIA offload, Windows and macOS game launches.

To re-run: `scripts/compat.sh 1.7.10 1.12.2 1.16.5 1.20.1 1.21.4`
(needs `xvfb-run`, a Rust toolchain and network).
