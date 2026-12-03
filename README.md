# Koko Launcher

A small, fast Minecraft launcher in Rust. Compact window, a CLI that does the same things, with offline profiles that need no sign-in and Microsoft sign-in when you want online servers.

Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher. Prism Launcher is a project of the Prism Launcher Contributors; Koko Launcher is not affiliated with it, Mojang or Microsoft. MIT licensed.

![play tab](docs/img/ui-play.png)

## What works

Tested against the live services: creating instances, installing vanilla, Fabric, Quilt, Forge and NeoForge, Modrinth search and install, mrpack export and import, Prism import, Java detection and download, launching (the game reaches window creation with a fake token).

Built but not tested against the real service: Microsoft sign-in (needs an Azure client ID, see `docs/microsoft-login.md`) and CurseForge (needs an API key, set `KOKO_CURSEFORGE_KEY`).

Not run on a real machine: rpm, AppImage, Flatpak, NSIS, dmg. Builds are not code-signed. The honest, current list is in [PROGRESS.md](PROGRESS.md).

Minecraft versions known to launch are in [docs/compatibility.md](docs/compatibility.md): vanilla 1.7.10 through 1.21.4 reach texture loading in scripted runs.

## Bedrock Edition (Linux)

Bedrock instances run through the [mcpelauncher](https://github.com/minecraft-linux/mcpelauncher-manifest) project's headless `mcpelauncher-client`, started straight into the game with no mcpelauncher window. Koko's Linux packages ship the project's official build inside, with the Qt window and web engine removed (a separate GPLv3 program, see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)), so there is nothing to install and no flatpak needed. A bare `cargo build` downloads the same official build into Koko's data folder on first play. **Game files:** Koko cannot sign in to Google Play (that lives in mcpelauncher's Qt UI, which Koko does not ship) and never downloads the game. You import the Minecraft: Bedrock APK from your own purchase once, with `koko bedrock-import PATH.apk` or the import field on the Bedrock play view, and Koko extracts it with `mcpelauncher-extract`. Xbox Live sign-in also needs the Qt UI, so Xbox online features are not available from Koko. x86_64 only is tested; upstream publishes an arm64 build that Koko has not run. `koko doctor` checks the setup and the CPU features it needs.

## ARM and updates

- Linux aarch64 packages (tar.gz, deb, rpm, AppImage) are built and checked on a native arm64 runner in CI. Bedrock on ARM is untested.
- Koko checks for a newer release shortly after start and installs it only after the SHA-256 matches and the new binary reports the new version. The old binary is kept and restored if anything fails. Turn it off in Settings, or run `koko update` yourself.
- The bundled mcpelauncher client can update itself the same way (`koko bedrock-update`). Upstream publishes no checksums, so Koko checks the exact size, a clean unpack and that the new client starts.
- Nothing updates while a game is running.
- Settings also has "when a game starts": keep the launcher open, minimize it, or close it.

## Use it

```
cargo run -p koko-client            # the window
cargo run -p koko-cli -- --help     # the CLI (binary name: koko)

koko create demo --mc 1.21.4 --loader fabric
koko mods search sodium --mc 1.21.4 --loader fabric
koko mods add demo sodium
koko launch demo
koko worlds demo
koko backup demo "My World"

koko mods bisect start demo   # find which mod breaks a launch
koko update                   # is there a newer Koko Launcher?
```

Linux packages register `koko://` links with the desktop: `koko://modrinth/<instance>/<project>` installs a mod from the file manager or browser.

Sign in with a Microsoft account that owns Minecraft, using the device code flow.

## Build

Rust stable. On Linux you need the usual X11/Wayland dev packages for iced. `cargo build --release -p koko-client -p koko-cli`.

The UI colours, sizes and icons come from `design/tokens.json`. After editing it run `python3 design/tools/gen.py`, and CI runs `gen.py --check`.

## Layout

`koko-core` (instances, installs, mods, accounts), `koko-meta`, `koko-launch`, `koko-download`, `koko-platform`, `koko-ui` and `koko-client` (window), `koko-cli`, `design/`, `packaging/`, `scripts/`, `web/` (static site), `docs/`.

Performance numbers are in [docs/performance.md](docs/performance.md): about 20 ms to a mapped window and 22 MB idle on a release build under Xvfb, with caveats.
