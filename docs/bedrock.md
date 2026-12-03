# Bedrock on Linux

Koko runs Bedrock only through the headless `mcpelauncher-client` (no Qt window). Koko never downloads the game: you import your own APK.

## Game builds (several versions side by side)
- `koko bedrock-import a.apk [b.apk] --label "release 1.21.0"` extracts into `bedrock/games/<id>/game`.
- `koko bedrock-games [--json]`, `koko bedrock-remove <id>`.
- `koko bedrock-use <instance> <id> [--isolated on|off]` picks the build for an instance.
- Without `--label`, the old single `bedrock/game` folder is used and shows up as build `default`.
- New Bedrock instances keep worlds and settings in `<instance>/minecraft` (client flag `-dd`). Older instances keep sharing the mcpelauncher folder until you turn isolation on.

## Instances behave like Java ones
Create (`koko create NAME --bedrock`), duplicate, rename, group, notes, icon, playtime, desktop shortcut and `koko launch` all use the same instance commands.

## Launch settings
`koko instance set <id>`: `--width/--height` (`-ww/-wh`), `--bedrock-no-audio on` (`-df`), `--bedrock-gles on` (`-fes`), `--bedrock-gpu offload|nvidia` (PRIME / NVIDIA offload env), `--env KEY=VALUE`, `--wrapper "gamemoderun"`.
Fullscreen, UI scale and frame rate are not client flags, so Koko does not claim to set them: change them in the game's own settings.

## Verified
Unit tested: build listing, slug, launch arguments, env, wrapper order, missing-build message. Duplicate, rename, group, notes and shortcut were run for real on a Bedrock instance. Not tested: importing a real APK or starting the game, because no APK is available to Koko's build machine.

## Worlds
`koko bedrock-world list|backup|export|import|duplicate|rename|delete <instance> ...` (`list --json`). An isolated instance's worlds live in `<instance>/minecraft/games/com.mojang/minecraftWorlds`; a shared one uses mcpelauncher's folder. Size and last played come from the files on disk. `.mcworld` files are zips with the world at the top; imports refuse paths that escape the world folder and files without `level.dat`. Rename changes `levelname.txt` only. Scheduled Bedrock backups are NOT done yet (Java worlds have `backup-auto`). Tested with a hand-made world and archive on a real instance folder; not tested with a world the real game wrote.

## Packs
`koko bedrock-pack list|install|enable|disable|check <instance>`. `install` takes .mcpack, .mcaddon (folders or nested .mcpack) and .zip, sorts each pack into resource, behavior or skin by its manifest, and replaces a pack with the same id. `enable`/`disable <instance> <world> <pack id or name>` edit the world's `world_resource_packs.json` / `world_behavior_packs.json`. `check` lists duplicate pack ids, missing dependencies and worlds that use packs that are not installed (exit code 1 when it finds any). Unit tested and run through the CLI with a hand-made pack. Not tested: a pack the real game loads. Pack ordering inside a world is not managed.

## Controllers
`koko bedrock-controllers [--json]` reads `/proc/bus/input/devices`, lists pads, says whether `/dev/input/js*` is readable, and prints a fix for each problem (joydev, input group) plus known trouble (PlayStation and Steam Input, Xbox Bluetooth, Nintendo layout). The "mapping check" only proves the game can open the device; button mapping inside the game is not checked. Parsing is unit tested with a sample; no physical pad was available.

## Doctor
`koko doctor` adds Bedrock checks on Linux when the client is set up or a Bedrock instance exists: CPU features, OpenGL / OpenGL ES version (needs `glxinfo` or `eglinfo`), glibc, libraries the client links to (`ldd`, run with the client's own lib folder), and a PulseAudio or PipeWire socket. Every warning or failure prints a fix. NOT checked: the APK build against the client version, because the extracted game has no readable version. Parsers are unit tested; the checks ran for real on the sandbox (no GPU or sound server there, so those two warned).

## Logs and crash analysis
The client's output goes to `<instance>/minecraft/logs/latest.log` (the old one is kept as `<time>.log`), so `koko logs`, `koko logs-share`, the GUI log viewer and `koko analyze <instance>` work for Bedrock exactly as for Java. The analyzer has Bedrock rules for native crashes (SIGSEGV, SIGILL), a missing `libminecraftpe.so`, FMOD audio errors and EGL context errors. Unit tested with synthetic text, and capture was tested with a stand-in program. The rule strings are from what mcpelauncher is known to print and were NOT checked against logs from a real crashed game.

## Client updates, channel and pin
`koko bedrock-update [--check] [--channel stable|beta] [--pin VERSION|none]`. The channel and pin are saved in settings (`mcpe_channel`, `mcpe_pin`) and also steer the automatic update (`auto_update_mcpelauncher`). `stable` follows full releases, `beta` includes pre-releases; a pin stays on one exact version and also allows going back to it. The update keeps the old copy if the new one fails to unpack or run. Checked against the real upstream release feed (version lookups and pin errors); the actual swap was tested earlier, and a downgrade install was not run.

## arm64
Upstream publishes an arm64 client and Koko picks it on aarch64 Linux. CI has an ignored test (`real_client_installs_and_runs_on_this_cpu`) that downloads the official client for the runner's CPU and runs `--version`; it runs on `ubuntu-latest` (x86_64, passed locally too) and `ubuntu-24.04-arm`. It proves the client starts and reports its version, NOT that a game runs: there is no APK, no GPU and no display on CI. First real arm64 CI run (ubuntu-24.04-arm): the downloaded arm64 client binary loaded and reached dynamic linking but stopped at `libEGL.so.1` missing on the bare runner, so the test was too lenient and passed by accident. It now demands the real version line and CI installs libegl1 first; see the next arm64 CI result before trusting arm64.

## Per-instance options

Every option is in the GUI (instance, options tab) and the CLI (`koko instance set`, `koko bedrock-options`, both with `--json`). Preview the exact command with `koko launch INSTANCE --print-command --json`.

Client flags and environment (real, from `mcpelauncher-client --help`):

| Option | Effect |
| --- | --- |
| `--width`, `--height` | `-ww`, `-wh` window size |
| `--bedrock-no-audio true` | `-df` disable FMOD |
| `--bedrock-gles true` | `-fes` force GLES |
| `--bedrock-texture-patch true` | `-tp` |
| `--bedrock-free-only true` | `-f` |
| `--bedrock-v8-flags=...` | `-v8f` (use the `=` form when the value starts with `-`) |
| `--bedrock-mods a,b` | `-m` extra mod folders |
| `--bedrock-extra-args` | appended as given |
| `--bedrock-gpu offload\|nvidia` | PRIME / Mesa offload variables |
| `--bedrock-software-gl true` | `LIBGL_ALWAYS_SOFTWARE=1` |
| `--bedrock-mesa-gl 4.6` | `MESA_GL_VERSION_OVERRIDE` and matching GLSL version |
| `--bedrock-driver-vsync on\|off` | `vblank_mode`, `__GL_SYNC_TO_VBLANK` |
| `--env K=V`, `--wrapper`, gamemode/mangohud/prime tools, force X11 | as for Java |

Game options (`koko bedrock-options INSTANCE --set KEY=VALUE`, `--known` lists keys): fullscreen, vsync, FPS cap, render distance, FOV, gamma, UI scale offset, MSAA, volumes and more. The client has no flag for fullscreen, UI scale or FPS cap, so Koko writes these keys into the game's `options.txt` just before start. Keys come from the Minecraft wiki. The game may clamp or rewrite them. Not verified against a running game.

## Windows and macOS: the official game

`koko bedrock-official [--json]` lists official Bedrock installs it finds on Windows (Microsoft Store and GDK folders) with the `com.mojang`, worlds, resource pack and behavior pack folders. `koko bedrock-official --launch` starts the official game through its `minecraft:` link. Koko does not run the game on Windows or macOS and downloads nothing. There is no official Bedrock Edition for macOS, so nothing is detected there.

Tested: unit test of folder detection with fixture folders, and the Linux refusal path. Not tested: a real Windows machine with the game installed, the `minecraft:` launch, GDK folder layout on current builds (taken from public documentation of the folder names, not verified). The GUI does not show this yet, and Koko's world and pack tools are not pointed at these folders yet.

## Bedrock players on a Java server: Geyser template

`koko local-server geyser <name>` adds Geyser and Floodgate to a server made with `koko local-server setup` (Paper). It downloads the latest Geyser-Spigot.jar and floodgate-spigot.jar from download.geysermc.org into `plugins/`, each checked against the sha256 the API publishes, then prints the setup notes: Bedrock players connect on UDP 19132 (Java players keep TCP 25565), Floodgate lets Bedrock players join without a Java account, and online-mode should stay on.

Tested for real on Linux x64: both jars downloaded from the live API (Geyser 2.12.1 build 1317, Floodgate 2.2.5 build 141 at the time) and the downloaded bytes match the published sha256. Unit tested: API JSON parsing, platform pick, error on a missing platform. Not tested: starting the server with the plugins loaded, or a Bedrock client actually joining (no Bedrock game available to the build machine). Paper only by design: Floodgate has no Fabric build. Vanilla servers have no plugin folder, so the command needs a Paper server.

A Bedrock-dedicated server (Mojang BDS, PocketMine-MP, Nukkit) is NOT done. BDS's download page could not be read from the build machine (JavaScript-rendered, no stable link). PocketMine-MP is verified to publish a phar on GitHub releases, but it needs a PHP runtime Koko does not ship. Nukkit has no stable artifact URL (CI answered 502, GitHub releases carry no jars). Koko downloads nothing from unverified sources.
