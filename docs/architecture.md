# Architecture

Koko Launcher is a Cargo workspace. Each crate has one job.

| crate | job |
| --- | --- |
| koko-meta | Mojang manifest and version JSON: rules, natives, loader-profile merge |
| koko-download | parallel, resumable, hash-checked downloads with mirrors and cancel |
| koko-launch | builds the Java command line, extracts natives, runs the game, reads crash logs |
| koko-core | instances, installs, Java, Forge/NeoForge/Fabric/Quilt, Modrinth, mods, mrpack and Prism import, accounts, settings, `service` (whole operations) |
| koko-platform | data folder, OS keychain, open folder and URL |
| koko-cli | the `koko` command |
| koko-ui | the iced window (tiny-skia renderer) |
| koko-client | the `koko-launcher` binary, only calls `koko_ui::run` |

`koko-core::service` holds the operations both the CLI and the window use, so neither one carries its own copy.

## Design system

`design/tokens.json` is the single source. `python3 design/tools/gen.py` writes `design/generated/` (CSS for the site, an SVG sprite, `tokens_iced.rs`). `gen.py --check` fails when a generated file is stale or a colour pair drops below 4.5:1 contrast; CI runs it.

## Accounts

Two kinds of account, side by side in `accounts.json`. Offline profiles need no sign-in and no network and use Minecraft's own offline UUID (`md5("OfflinePlayer:<name>")`, version 3). Microsoft accounts use the device-code flow and keep refresh tokens in the OS keychain, never in a file. Offline profiles never touch the keychain. CLI: `koko account list|add-offline|use|rename|remove`, all with `--json`. See decisions.md, 001.

## Loaders

Fabric and Quilt come from their meta servers. Forge and NeoForge run their own installer jar against the data folder (`--installClient`), then the profile it wrote is merged over vanilla.
