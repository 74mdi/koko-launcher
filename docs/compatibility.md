# Compatibility

What Koko Launcher is known to run, from real launches through `scripts/compat.sh`
(Xvfb, software GL, a fake account). "Pass" means the game got as far as loading
textures. It does not mean a world was joined, input worked or the game is playable.

Latest run: 2026-12-03, Linux x86_64.

| version | loader | result |
| --- | --- | --- |
| 1.5.2 | vanilla | not counted: the process stays up 40+ s but 1.5.2 logs no texture marker. It tries to fetch resources from a dead Amazon S3 URL; local resources are mapped to `resources/` |
| 1.7.10 | vanilla | pass (Java 8, legacy arguments) |
| 1.12.2 | vanilla | pass |
| 1.16.5 | vanilla | pass |
| 1.20.1 | vanilla | pass |
| 1.21.4 | vanilla | pass |

Loaders on recent versions: Fabric, Quilt, Forge and NeoForge installs are tested
against live metadata and launch as far as GLFW or ModLauncher in these runs. That
is earlier than the vanilla rows above, so treat modded launches as unproven.

Not covered: Windows, macOS, ARM, joining a world, sound output, controllers.

To re-run: `scripts/compat.sh 1.7.10 1.12.2 1.16.5 1.20.1 1.21.4`
(needs `xvfb-run`, a Rust toolchain and network).
