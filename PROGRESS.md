# Progress

Honest status. Items are marked **tested**, **compile-only** or **untested**.

## Scope note

Koko Launcher signs in with a Microsoft account (device code flow, optional) or an offline profile (no account, no network), see decision 001.

## Phase 0: repo, CI, licence

- [x] Public repo, MIT licence, `NOTICE.md` with the Prism Launcher attribution.
- [ ] CI.

## Phase 1: metadata, downloads, launch

- [x] `koko-meta`: Mojang manifest, version JSON (modern arguments and legacy `minecraftArguments`), rules, natives, loader-profile merge. 11 unit tests (**tested**, against hand-written fixtures, not yet against live Mojang JSON).
- [x] `koko-download`: parallel queue, `.part` resume with Range, retries with backoff, SHA1/SHA256/SHA512 check, mirror fallback, cancel token, progress callback. 7 tests against a local HTTP server (**tested**, no live CDN run yet).
- [x] `koko-launch`: command line builder (modern and legacy arguments, memory, resolution, quick-join, log4j config, token redaction), natives extraction with exclude list and zip-slip guard, process runner with streamed output, SIGTERM then kill after a grace period, crash hints (out of memory, wrong Java with the needed version, mod dependencies, duplicate mods, graphics driver, shader, JVM crash). 15 tests (**tested**, the process tests use `sh`, so they run on unix only). The game itself has never been started by this code.
- [x] `koko-core`: data layout, instances (`instance.cfg` as TOML, create, load, list, duplicate, rename, delete, play time). 7 tests (**tested**).
- [x] `koko-core::install`: version resolve (vanilla, Fabric, Quilt profile merged over vanilla, offline fallback to the cached JSON), download of client jar, libraries, native jars, assets (including legacy `virtual` and `map_to_resources`) and the log4j config. 2 tests against a local server (**tested**) plus a live test (`cargo test -p koko-core --test live -- --ignored`) that parsed real Mojang JSON for 26.3, 1.21.4, 1.16.5, 1.12.2, 1.8.9, 1.7.10 and b1.7.3, and real Fabric (255 loaders) and Quilt (310) meta for 1.21.4 (**tested**, 2026-12-02). No full game install has been run yet. Forge and NeoForge are not implemented yet.
- [x] `koko-core::java`: `java -version` parsing, detection on Linux, macOS and Windows paths, picking the right major version, Temurin JRE download with SHA256 check and unpack. 6 tests (**tested**). Detection on macOS and Windows and the Temurin download itself are **untested** on those systems.
- [x] `koko-core::auth`: Microsoft device code, token refresh, Xbox Live, XSTS (with plain messages for no Xbox account, child account and country errors), Minecraft login, ownership check, profile. 7 tests against a local mock server (**tested**). **Never run against the real Microsoft servers**: it needs an approved Azure client id, see `docs/microsoft-login.md`.
- [x] `koko-core::launcher`: prepare (install, Java pick or managed download, natives, command line, wrapper command, env) and JVM flag presets. 2 unit tests.
- [x] **Real launch, headless** (`cargo run -p koko-core --example smoke -- 1.21.4`, 2026-12-02): the pipeline downloaded 1.21.4, fetched Temurin 21, built the command and started the real game with a fake account. It got through argument parsing, library loading and logging setup and stopped at "Failed to initialize GLFW" because the build host has no display (**tested** up to window creation only). 1.8.9 (Java 8, legacy arguments) was started the same way and also ran until the display step. No window, rendering, input or sound has ever been seen.
- [x] `koko-core::modrinth`: search, versions, dependency planning (required deps, recursive), update check by file hash. 2 unit tests plus a live test against api.modrinth.com (search "sodium", plan for Iris pulling in Sodium, update check) (**tested** live, 2026-12-02). Nothing is downloaded or installed into an instance by it yet beyond producing the plan. CurseForge: **not started** (needs an API key).
- [x] `koko-core::mods`: list `.jar` and `.jar.disabled`, enable or disable by renaming, metadata from `fabric.mod.json`, `quilt.mod.json`, `mods.toml` and `neoforge.mods.toml`, duplicate mod ids. 2 tests (**tested**).
- [x] `koko-core::servers`: status ping with MOTD, version, players, modded flag. 4 tests and a live ping of mc.hypixel.net (**tested** live). SRV records are not looked up.
- [x] `koko-core::mrpack`: import (index, overrides, client-overrides, downloads with hash check, path safety) and export. 3 tests (**tested**, not against a real downloaded pack yet).
- [x] `koko-core::prism`: import of Prism and MultiMC instances (`instance.cfg`, `mmc-pack.json`, groups). 3 tests against a hand-made instance (**tested**, not against a real Prism install).
- [x] `koko-core::settings`: settings file with the offline master switch and per-purpose network switches. 3 tests (**tested**).

## Accounts, platform, CLI (2026-12-02)

- koko-core accounts store (SecretStore trait, memory store): tested (2 unit tests).
- koko-platform (data dir, OS keychain via keyring, open folder/url): compile-only, keychain never run against a real keyring.
- koko-cli (`koko`): create, list, versions, mods add/search/list, import/export mrpack, ping run live and work. `login` and `launch` need a Microsoft account and have never run live. Real Fabric 1.21.4 launch via the core smoke example reaches GLFW init, then stops for lack of a display.

## Window (2026-12-02)

- koko-ui and koko-client (`koko-launcher` binary): instance list, create instance, play with a live console and download progress, mod list with enable/disable, Modrinth search and install, per-instance memory and JVM args, account page (Microsoft device code), settings (client id), dark/light.
- Run for real under a virtual X display with tiny-skia, screenshots taken from that window: play, mods and new-instance screens render. Sign-in and Play from the window have never run (no Azure client id). Mod search/install from the window is untested; the same core calls ran live from the CLI.
- design/tokens.json drives the theme through the generated tokens_iced.rs; `gen.py --check` runs in CI.

## Forge and NeoForge (2026-12-02)

- koko-core::forge: version lists (Forge promotions, NeoForge maven metadata), installer download, `--installClient` against our data folder, profile merged over vanilla. Parsers have 4 unit tests.
- Real launches through the loaders with a fake token and no display (smoke example, SMOKE_LOADER): NeoForge 1.21.4 (stops at glfwInit), Forge 1.20.1 (ModLauncher up, early window provider loading), Forge 1.12.2 (FML 14.23.5.2859 on Java 8, tweakers load). None joined a server or opened a window.

## Packaging and release workflow (2026-12-02)

- packaging/: Linux stage script, deb, rpm spec, AppImage, PKGBUILD, flatpak manifest; NSIS installer for Windows; macOS .app + dmg bundler; generated icons (design: sharp blue K, amber dot).
- .github/workflows/release.yml builds all of them on `v*` tags (Linux x86_64, Windows x86_64, macOS arm64) and publishes with SHA256SUMS.
- Checked locally: the deb layout (built from a dummy binary, contents and control listed), workflow YAML parses. Never run: the release workflow itself, rpm, AppImage, flatpak, NSIS, dmg. They run for the first time on the first tag, expect fixes.
- scripts/test-e2e.sh ran for real (create Fabric instance, install Iris + Sodium, export, import, ping). scripts/bench.sh: debug CLI starts in 2 ms; the window budget is not measured yet.
- Flatpak app id and macOS bundle id are `dev.koko.KokoLauncher`, an identifier only, not a domain I own.

## CurseForge

- Client, parsers, dependency planning and pack import are in `koko-core::curseforge`. CLI: `koko mods cf-search`, `koko mods cf-add`, and `koko import` accepts CurseForge pack zips.
- Key comes from `KOKO_CURSEFORGE_KEY` or the settings file.
- Tested: 5 parser/selection unit tests.
- **Pending the owner's CurseForge API key:** the live test `curseforge_search_and_plan` in `koko-core/tests/live.rs` (ignored). No real CurseForge request has been made. No UI toggle yet.

## Worlds and screenshots

- `koko worlds|backup|screenshots` and a "worlds" tab in the window. Tested: unit test, CLI run on a fake world, window run under Xvfb (screenshot captured). Screenshots are listed by file name, no thumbnails yet. The backup button's result note is not verified visually.

## Site

- `web/` is a SvelteKit static site (home, download, docs). Tested: `npm run build` and a headless Chrome screenshot of the home page. Not deployed anywhere yet. Tokens are copied from design/generated with `npm run sync-design`.

## Release candidates

- rc.1: full matrix built. Artifacts showed the Linux binary needed a newer glibc than 22.04.
- rc.2: Linux job moved to ubuntu-22.04. Flatpak build failed (appstream-compose missing in that runner's sandbox).
- rc.3: all jobs and publish green. Verified by downloading: SHA256SUMS match for tar.gz, deb, rpm, AppImage; the tarball CLI and the AppImage run on Ubuntu 22.04 (glibc 2.35); the AppImage window ran 6 s under Xvfb without crashing.
- Still never installed or run on real systems: rpm, flatpak, NSIS installer, Windows zip, macOS dmg and app. The deb was inspected (control file) but not installed.

## Improvement pass (started 2026-12-03)

- Audit: docs/audit-2026-12-03.md (living document).
- `koko doctor`: data folder, instances, Java, network. Tested: 2 unit tests and a real run. The same checks run from Settings in the window (real Xvfb screenshot checked). Settings also has a CurseForge key field (masked). Not done: disk space, corrupt-file scan, GPU driver check, one-click fixes.
- Security: pack unpacking capped, SECURITY.md added, `cargo audit` in CI (no vulnerabilities, 8 warnings recorded in the audit).

## Safe mod updates

- `koko mods update <instance>` (dry run), `--apply` (snapshots the mods folder first), `koko mods undo <instance>`. Modrinth only. Tested: unit test for snapshot/restore, and a real run against live Modrinth (Sodium 0.5.9 to 0.5.13 on Fabric 1.20.1, apply, undo). Not done: window UI for it, CurseForge updates, dependency-aware updates.

## Crash helper rules

- Added Mixin failure and wrong-Minecraft-version detection. Tested with short synthetic log lines written from memory of how these errors look, not captured real crash logs. Still no one-click fixes, mod bisector or redacted report export.

## 2026-12-03 ~01:45 UTC - mod updates in the UI (tested live)
- Mods tab now has check/apply/undo for mod updates: "check for updates" lists pending updates (jar -> jar), "update all" applies them (snapshot taken first), "undo last update" restores the snapshot.
- Tested live in the UI under Xvfb with a demo Fabric 1.20.1 instance: Sodium 0.5.9 -> 0.5.13 found via Modrinth, applied (jar swapped on disk), undone (0.5.9 restored). Real screenshots captured.
- Status: tested.

## 2026-12-03 ~01:49 UTC - logs tab (tested)
- New "logs" tab per instance: lists plain .log files under logs/ (newest first, size shown), shows the tail (last 256 KB / 500 lines) in a monospace scrollable panel, refresh button, per-file selection.
- Core: koko_core::logs (list_logs, read_log_tail) with a unit test. Workspace tests pass (59), clippy clean.
- Tested in the UI under Xvfb with two synthetic log files: latest.log tail shown, selecting the older log switches content. Real screenshots captured.
- Status: tested.

## 2026-12-03 ~01:52 UTC - screenshot thumbnails (tested)
- Worlds tab now shows real thumbnails (up to 12, 192px wide, filename beside) instead of a plain filename list. Handles are created once when the worlds list reloads. Remaining screenshots show an "and N more" line.
- Adds iced "image" feature to koko-ui.
- Tested in the UI under Xvfb with two synthetic PNG screenshots. Real screenshot captured.
- Status: tested.

## 2026-12-03 ~01:57 UTC - doctor extras (tested)
- Two new doctor checks: disk space (free GiB on the data-folder filesystem via df -kP; warn under 4 GiB, fail under 512 MiB) and mod files (flags mod jars that do not open as valid zips, with a fix hint). Both show in the CLI and the settings page doctor.
- Unit tests for both. Workspace tests pass (61), clippy clean.
- Tested live: `koko doctor` reports 475.0 GiB free and warns on a planted broken.jar; UI doctor lists both new checks. Real screenshot captured.
- Status: tested.

## 2026-12-03 ~02:04 UTC - java picker in options (tested)
- The options tab now has a java pick list: "automatic" plus every detected install (version, path, system/managed), loaded once when the tab first opens. Saving writes java_path to instance.cfg.
- Tested in the UI under Xvfb: detected 11.0.30 /usr/bin/java (system), selected it, saved, confirmed `java_path = "/usr/bin/java"` in instance.cfg. Real screenshots captured.
- Status: tested.

## 2026-12-03 ~02:07 UTC - servers tab (tested live)
- New "servers" tab: type an address, ping it, see MOTD, version + protocol, players online/max, ping ms, modded flag and a player sample when the server sends one.
- Tested in the UI under Xvfb against play.hypixel.net: MOTD, protocol 767, 20172/200000 online, 156 ms. Real screenshots captured.
- Status: tested.

## 2026-12-03 ~02:10 UTC - update checker (tested live)
- koko_core::update checks the latest GitHub release of the launcher itself and compares versions. New CLI command `koko update` and a "check for updates" button in settings.
- Tested live: CLI and UI both report "up to date (0.1.1)" against the real latest release. Real screenshot captured.
- Status: tested.

## 2026-12-03 ~02:13 UTC - memory tuner (tested)
- koko_core::tune::suggest_mem_mb suggests max heap from total RAM (/proc/meminfo) and mod count: 2 GiB base + 24 MB per mod, clamped to [1 GiB, min(half of RAM, 16 GiB)]. The options tab shows the suggestion and an "apply" button.
- 4 unit tests. Tested in the UI under Xvfb: suggestion line showed "1024 MB (1993 MB RAM, 1 mods)", apply set the field. Real screenshots captured.
- Status: tested.

## 2026-12-03 ~02:20 UTC - mod bisector (tested)
- koko_core::bisect: interactive bisection of the mods folder. `koko mods bisect start|good|bad|stop <instance>` disables half the jars per round (rename to .jar.kokooff) and narrows to the culprit; stop re-enables everything including leftovers from a crashed run. State lives in bisect.json in the instance dir.
- 2 unit tests (finds a planted culprit among 8 jars; stop re-enables). Tested live in the CLI: three rounds on a 7-jar instance, stop restored all jars. 
- Status: tested. No UI yet.

## 2026-12-03 ~02:28 UTC - fuzz targets + package install test (tested)
- fuzz/ (cargo-fuzz, nightly): three parsers fuzzed 30 s each with zero crashes - parse_version_output (3.33M execs), servers::parse_status (942K execs), instance.cfg TOML (311K execs). Run with `cargo +nightly fuzz run <target>`.
- scripts/package-test.sh <tag>: downloads the released .deb, extracts to a clean root, checks koko --version/doctor run, desktop-file-validate passes, metainfo is well-formed XML, and all expected files exist. Ran green against v0.1.1.
- Status: tested (deb content + run, not a real dpkg install on a clean system).

## 2026-12-03 ~02:31 UTC - disk cleaner (tested)
- koko_core::clean finds version folders no instance uses (loader profile folders are kept) and mod-update snapshots older than the newest per instance. `koko clean` lists with reasons, `--apply` deletes. Nothing an instance references is ever listed.
- Unit test covers both kinds plus the keep cases. Tested live: listed and removed an orphan 1.16.5 version folder in the demo data dir.
- Status: tested. CLI only.

## 2026-12-03 ~02:32 UTC - doctor gpu check (tested)
- koko doctor now lists graphics cards from /sys/class/drm with their driver, and warns (with an "expected on a VM" hint) when none is visible.
- Tested live: sandbox correctly reports "no graphics card visible" as a warning.
- Status: tested.

## 2026-12-03 late night batch 3

- Crash bundles: `koko crash-report <instance> out.zip` zips config, newest logs and crash reports with tokens, session ids, bearer strings and the home path redacted. Unit tested, including the empty-value loop case. Verified on demo instance.
- Site deploy: GitHub Pages workflow (`.github/workflows/site.yml`), base-path aware links via `$app/paths`. Live at https://74mdi.github.io/koko-launcher/ and http://7amdi.is-a.dev/koko-launcher/ (user-site custom domain). Both fetched and verified.
- Mod loadouts: `koko mods loadouts <instance> save|apply|list|delete`, stored per instance in loadouts.json, enable/disable via Prism-style `.disabled` renames. Unit tested roundtrip; verified on demo instance.

- In-app self-update: `koko update --apply` downloads the newest Linux tarball, verifies it against the release SHA256SUMS, and atomically replaces the running koko binary (and koko-launcher next to it). Tested end to end for real: a debug binary pretending to be 0.0.1 (KOKO_UPDATE_CURRENT test hook) downloaded v0.1.2, checksum-verified, replaced itself, and now reports `koko 0.1.2` as the release build. Windows/macOS get the release URL instead.

- Components view: `koko components <instance>` shows what an instance is made of (Minecraft, loader, Java, memory, JVM args, hooks). Read-only for now; changing the Minecraft or loader version means a reinstall, which is a bigger piece.

- Deck mode: `deck_mode` setting or KOKO_DECK=1 starts the app fullscreen with the UI at 1.4x scale, for TVs and handhelds like the Steam Deck. Verified with a real capture under Xvfb: window goes fullscreen (1280x800) and the larger UI renders. The scale_factor hook also makes the existing `ui_scale_percent` setting actually apply (it was ignored before); verified at 160%. Gamepad navigation is NOT implemented. Settings now deserialize with field defaults, so older settings.toml files keep working when new fields are added.

## 2026-12-03 late night batch 4

- Fixed a red CI: cargo fmt drift in loadouts.rs/update.rs (gate is clippy+fmt before commit from here on).
- Crash analyzer: `koko analyze <instance>` scans the newest log and crash report for known patterns (OOM, mixin failure, missing dependency, Java too old/new, graphics, incompatible mods) and prints a plain-language fix with the evidence line. Unit tested per rule; verified live on the demo instance with a planted OOM line.
- Note on the Improvement Pass brief's plugin-hardening line: there is no plugin system in the base build, and the brief says not to add features just to add them, so there is nothing to harden; decision recorded, WASM plugins deferred by design.

- Release notes: scripts/release-notes.sh groups conventional commits (added/fixed/faster/also) with hashes, appends the checksum verify one-liner and the attribution line; release.yml now uses --notes-file and fetches full tag history. Sample output for v0.1.1..v0.1.2 verified locally.
- Instance lockfile: `koko lock <instance>` pins mc version, loader, and every mod (file, sha1, size, id, version) to koko.lock.json; `koko lock --verify` reports drift (removed/changed/toggled/added). Unit tested; verified live (clean match, then planted jar detected). Restoring from the lock via Modrinth hash lookup is documented as a next step.

- docs/performance.md: budgets plus REAL numbers measured on this machine (debug build): CLI ~1-5 ms start, 6.0 MB peak RSS; UI idle ~51 MB RSS; window visible ~12 ms. All well inside budget; game-start and Windows/macOS numbers listed as not measured.
- Activity log: every URL the downloader requests is appended to activity.log in the data dir (UTC timestamp, rotated at 1 MiB), from both the CLI and the app; `koko activity` prints the tail. Verified live: `koko update`'s GitHub call shows up. This is the "prove the launcher is not phoning home" item.

- Options sync: `koko sync-options <from> <to> [keys...]` copies selected options.txt keys (default: keybinds via key_key.*, resource packs and order, fov, guiScale, renderDistance), preserving everything else and writing options.txt.bak first. Unit tested merge rules; verified live between two instances.

- Instance templates: `koko create NAME --from <instance>` clones an instance's setup (loader, Java, memory, JVM args, hooks) without worlds or mods; --mc/--loader/--loader-version override the template. Verified live. --mc is now optional only with --from.

- docs/improvement-report.md: the final report. Everything labeled tested / unit tested / compile only / not done; deferrals with reasons (components editing, WASM plugins, mod config editor, VM matrix, signing); owner-decision overrides recorded (no offline accounts, English only); blockers and next steps.

## 2026-12-03 v0.1.3

- Tagged and released v0.1.3 (12 feature commits since v0.1.2). Verified: tarball+AppImage checksums OK, koko --version = 0.1.3, doctor passes, package-test.sh v0.1.3 green, AppImage boots to full UI under Xvfb.
- First use of generated release notes exposed a real bug: the publish job's checkout was shallow (--depth=1, no tags), so the notes were empty. Fixed by adding fetch-depth: 0 to the publish job checkout, and patched the v0.1.3 release body with the correctly generated notes (verified on the release page).

## 2026-12-03 - browse icons, details pages, instance icons (user request)

- Mod browse results show each project's real Modrinth icon (downloaded async, cached per session). TESTED live (Sodium search, icons rendered).
- Details page: clicking "details" on any hit opens a Prism-style project page: icon, author, download count, description, install button and the full readme. The markdown body is cleaned into readable plain text (HTML/comments/images stripped, links inlined) - NOT a rich renderer; labeled as such. Unit tests for the cleaner; TESTED live on Sodium's readme.
- Browse now covers mods, modpacks AND shaders (kind picker above the search box). Install flows: mod -> mods dir (existing), shader -> shaderpacks dir, modpack -> downloads the .mrpack and imports it as a NEW instance. All three TESTED live: Complementary Reimagined shader zip landed in shaderpacks/; Complementary SMP Modpack installed as a new instance (360 MB of files downloaded, appears in sidebar).
- Instance icons in the sidebar: uses instance.cfg icon or an icon.png dropped into the instance folder (Prism convention); options tab has a path field + set/clear buttons that copy the image in. TESTED live (generated png shown on the instance card).
- Fix: mods list reloads after a modpack install swaps the instances list (was showing the previous instance's mods).
- CurseForge icons/details work through the same rendering path once the user supplies a CurseForge API key; live CF testing still blocked on that key (user-only).

## 2026-12-03 - Bedrock Edition via mcpelauncher (user request)

- New instance edition: Bedrock, via the external mcpelauncher project (GPLv3). Koko never bundles, builds or downloads mcpelauncher code, and never downloads the game: mcpelauncher itself handles Google Play sign-in (game purchase required), the APK download and Xbox Live. That keeps the no-cracked-accounts boundary intact.
- koko-core/src/bedrock.rs: backend detection (mcpelauncher-ui-qt on PATH, else flatpak io.mrarm.mcpelauncher), command builder, CPU feature check (ssse3/sse4_1/sse4_2/popcnt from /proc/cpuinfo), REQUIREMENTS + INSTALL_HINT text. Unit tested.
- Doctor: "bedrock" check - ok with the backend found, warn with the flatpak install hint when missing, fail when the CPU lacks the features. TESTED live (warn shown correctly on a machine without mcpelauncher).
- UI: java/bedrock toggle in the new-instance form (bedrock hides version+loader, shows the requirements text); sidebar cards and the header say "Bedrock Edition"; play view shows backend status + requirements; play spawns mcpelauncher or shows the install hint; other tabs show "applies to Java Edition". TESTED live: created "bedrock ui" in the window, pressed play, got the honest not-found note. Launching mcpelauncher itself is untested (not installed in the sandbox).
- CLI: koko create NAME --bedrock. TESTED live.
- NOT done yet: per-instance Bedrock data dirs (mcpelauncher-client -dg), version pinning for Bedrock, auto-installing mcpelauncher.

Bedrock follow-ups (same day): koko launch handles bedrock instances (spawns mcpelauncher, waits, honest error with the install hint when missing - TESTED against a fake mcpelauncher binary and the not-found path); koko list shows "bedrock / Bedrock" instead of empty/Vanilla (TESTED); koko components prints edition + backend for bedrock instances (TESTED); the window selects the instance that was just created (compile-tested).

## 2026-12-03 - bundled mcpelauncher (v0.1.6)

User steering: mcpelauncher must come with Koko, no flatpak, no install
steps at all. Plan approved by parent: ship the project's own official
build inside Koko's Linux packages instead of building from source in CI
(same license posture, strictly more reliable).

- koko-core/bedrock.rs: Backend::Bundled (extracted official build next
  to Koko's binaries) and Backend::Managed (Koko's own download in the
  data dir) ahead of native PATH and flatpak. install() downloads the
  pinned official AppImage (v1.1.1-802, size + sha1 verified) and
  unpacks it with --appimage-extract, so no FUSE is ever needed. 7 unit
  tests pass.
- UI: play on a Bedrock instance with nothing set up downloads the
  official build with a progress bar and starts it; the view says what
  is happening and names mcpelauncher's license + source.
- CLI: `koko launch` on a bedrock instance does the same download on
  first run; components/doctor report the real backend.
- Packaging: scripts/bundle-mcpelauncher.sh (pinned download + sha1 +
  size + unpack); stage.sh ships the tree at lib/koko-launcher/
  mcpelauncher for deb/rpm/AppImage; tarball carries mcpelauncher/
  beside the binaries; THIRD-PARTY-NOTICES.md (GPLv3, exact build,
  source offer) ships in every package; package-test.sh asserts it.
- Verified for real in the sandbox: bundle script checksum pass; staged
  /usr layout detected as "mcpelauncher v1.1.1.802 (comes with Koko)";
  full UI flow: create bedrock instance -> play -> progress bar ->
  unpack -> the REAL mcpelauncher window opens (screenshots). Not
  tested: Google Play sign-in / game download (needs the user's
  account), arm64 build (asset pinned, not downloaded).

## 2026-12-03 - content tabs, playtime, offline account, Discord status (unreleased, main)

New steering bundle (12:27pm): bedrock worlds/resource/behavior packs,
playtime, Discord RPC, dev offline account (his rule: only with a
Microsoft account signed in first).

- bedrock_content.rs reads mcpelauncher's com.mojang folder (native or
  flatpak path): worlds (names from levelname.txt), resource and
  behavior packs; java_packs for resourcepacks/shaderpacks. 3 tests.
- UI: bedrock instances get real worlds + new packs tabs (with the
  honest "shared by every Bedrock instance" note); Java gets the packs
  tab; cards + play view show playtime as 3h 12m (recording already
  existed). Tested live in the window with a fake com.mojang folder.
- Offline account: gated in core (no Microsoft account -> error),
  Minecraft's own OfflinePlayer UUID scheme, account list with use
  buttons, sidebar shows "(offline)", CLI `koko offline NAME` parity,
  both gated paths tested for real. Launch path returns token "0".
- Discord Rich Presence: worker-thread IPC, silent failures, settings
  toggle + application id field. BLOCKED on the user creating a free
  Discord app id (like the Azure client id); everything else done.

## 2026-12-03 - headless Bedrock (user: no mcpelauncher GUI)

User correction at 12:38pm: never open the mcpelauncher Qt window, use only
the client. Done on main: the bundle/managed tree is trimmed to
mcpelauncher-client(+32), -extract and msa-daemon (Qt libs, web engine,
ui-qt, msa-ui-qt, AppRun dropped, 147 MB left, still large because of
bundled system libs); play runs `mcpelauncher-client -dg <game dir>`
directly with LD_LIBRARY_PATH; flatpak backend removed.
Honest gaps: Google Play sign-in and Xbox Live live in the Qt UI, so Koko
cannot do them. The owner imports his own Bedrock APK once
(`koko bedrock-import`, or the UI field), extracted by mcpelauncher-extract.
Tested for real: download+trim+detect, import through CLI and UI with a
SYNTHETIC apk (extraction mechanics only), headless client spawned
directly (log shows it reaching "Loading Minecraft library", then failing
on the fake lib, as expected). NOT tested: a real game run (needs his APK
and a GPU/display).
Not yet re-released: package-test.sh now also asserts the Qt parts are
absent; CI for this is untested until the next release.

## v0.1.7 round: ARM, updaters
- ARM: release.yml linux-arm job (ubuntu-22.04-arm) builds tar/deb/rpm/AppImage for aarch64; ci runs on ubuntu-24.04-arm too. Dev dispatch run showed the arm64 deb package test failing only because dev builds report 0.0.0-dev while the binary says the Cargo version; a tag build matches. Real proof comes from the v0.1.7 tag run. arm64 Bedrock: untested.
- Koko self-update: tested for real on this machine (staged 0.1.2 -> 0.1.7 from a local test release): tampered SHA256SUMS rejected, install untouched; good release downloaded, verified, swapped, relaunch reported 0.1.7; second run up to date; read-only dir gives a clear message. Not tested against a real GitHub release yet (first real one is v0.1.7 -> next). No signature beyond SHA256SUMS.
- mcpelauncher update: tested for real against a local feed: truncated download left the old copy intact, good update swapped and version.txt changed. Upstream publishes no checksums, so size + clean unpack + runs --version. 
- UI: boot check after 4s when updates are allowed, two opt-out toggles in Settings, skipped while any game runs. Compile + clippy + unit tests only, UI path not exercised on screen.
- Known flaky test: koko-launch process streams_both_outputs_and_the_exit_code, seen under load; not yet root-caused.

## 2026-12-03 - offline profiles are first-class (unreleased, main)

His override: offline profiles must not depend on Microsoft (the earlier gate is cancelled). Ely.by, authlib-injector and skin servers stay out.
- core: the Microsoft gate is gone. add/rename/find/remove for offline profiles, duplicate names rejected (any case), rename moves the uuid with the name (as the game does), removing an offline profile never touches the keychain. 6 new unit tests plus the known vanilla UUID for Notch (**unit tested**).
- CLI: `koko account list|add-offline|use|rename|remove`, each with `--json`; old `offline` and `accounts` kept as hidden aliases. Run on a clean data dir (**tested**). Found and fixed a panic: removing an account called the keychain from inside the async runtime.
- UI: Account page has add, use, rename and remove rows and a plain note about online servers and Realms. **Compile + clippy only until a window run is captured.**
- `koko launch` now builds the offline session itself (it used to demand a Microsoft token): real vanilla 1.21.4 launched as "Alex" with no Microsoft account and reached the Minecraft title screen under Xvfb (**tested**, screenshot). UI Account page run in a real window (**tested**, first add). Not tested: a launch with the network unplugged, joining an offline-mode server.

## Keychain fallback (Phase 1 item 2, part 1)
- Tokens go to the OS keychain first. If it is missing or fails, they go to `secrets.enc` (ChaCha20-Poly1305), key = HKDF(machine-id, random 0600 `secrets.key`).
- Keyring calls now run on their own thread, so they cannot panic inside tokio.
- Unit tested: round trip, tamper detection, missing key message, file modes. Not tested: a real Secret Service/Keychain/Credential Manager.
- Honest limit: the fallback only protects a copied data folder. Another process running as the same user can read both files.
- Still to do: mocked device-code and refresh tests (no Azure client ID yet).
- Mocked refresh tests added (3). Real Microsoft still untested (no Azure client ID). Next: item 3, package smoke tests in CI.
- Item 3: release.yml now installs/extracts and runs rpm, AppImage, Flatpak, NSIS (silent install+uninstall), zip, dmg. NOT yet exercised: first real run is the next release tag; may need fixes.

## Download engine (Phase 1 item 4)
- Already there and unit tested against a local server: parallel jobs, resume from .part, sha1/256/512 verify, retry with backoff, mirror fallback (a 404 skips to the next mirror), cancel.
- New: shared content-addressed store (`cache/store/<kind>/<hh>/<hash>`). A verified file is hard-linked in (copied when linking fails). Store entries are re-hashed before use, so a damaged one is dropped and re-downloaded. A manifest hash that is not plain hex is ignored.
- Unit tested: second instance makes zero requests and shares an inode, damaged entry is not used, hostile hash cannot escape the store.
- Not tested: against real Mojang/Modrinth servers at scale, Windows hard links (falls back to copy), per-chunk parallel ranges for one big file (not built).
- The koko-launch process flake is FIXED (see Process fix below).

## Launch robustness (Phase 1 item 5, part 1)
- New `koko-core/src/wrappers.rs`: per-instance `tools` (gamemode, mangohud, prime) and `force_x11` (runs the game under `env -u WAYLAND_DISPLAY` on Linux). A missing helper is skipped with a note, never a failed launch. `koko launch-options [INSTANCE] [--tools a,b] [--force-x11 on|off] [--available] [--json]`.
- Unit tested: compose order, missing tool, prime env only on Linux, X11 prefix, unknown id. CLI tested by hand: set and read back across runs, bad tool name rejected, --available --json.
- NOT tested: an actual launch under gamemoderun, mangohud, or on a Wayland session or NVIDIA GPU (none on this machine).
- Already present before this: Java auto-pick by required major with managed Adoptium download, memory suggestion (UI), JVM presets (performance, modded), free-form wrapper string.
- Memory auto-tune now applies at launch when the instance has no max memory (compile and gate only; the formula is unit tested, the launch path is not exercised).
- Not done: UI controls for tools and X11, system-GLFW Wayland path.

## Crash analyzer (Phase 1 item 6)
- koko-launch analyzer gained 8 kinds: Wayland window failure (points to `koko launch-options --force-x11 on`), missing native library, disk full, corrupt jar/zip, permission denied, port in use, OpenGL too old, loader too old.
- `koko analyze <instance> [--json]` now shows both analyzers' findings. Unit tested: each new kind on a sample log line, and the Wayland advice text. CLI run by hand on a fake log.
- Not tested: against real crash logs from those failure modes (the patterns are from known Java/GLFW/JVM message text, not captured from this machine).
- The koko-launch flaky test now prints the received events when it fails, to find the cause next time.

## Fuzz and CI matrix (Phase 1 item 7, part 1)
- 5 new fuzz targets (crash_analyze, offline_name, uri_parse, adoptium_json, safe_relative; 8 total). Each ran 12-15 s locally on nightly with no crash (170k to 1.8M runs). The one crash found was my own wrong assertion in the harness (the offline uuid is 32 hex without dashes), not a product bug.
- CI: `fuzz` job runs every target 20 s. Test matrix widened to Linux x64/arm64, Windows x64/arm64, macOS arm64/x64. NOT YET RUN on the new runners; Windows and macOS test failures may appear and will be fixed from the CI logs.
- Mocked-server integration tests already exist (koko-core/tests: auth chain, install, refresh) and use a local HTTP server.
- Item 8: docs/compatibility.md widened (1.8.9, 1.14.4 unresolved, 1.18.2, 1.19.4, 1.20.4, 1.21.1, Fabric 1.21.4, platform table). All from real runs today on this machine.

## Log viewer (Phase 1 item 9, part 1)
- `koko logs <instance> [--list] [--file N] [--tail N] [--level info|warn|error] [--grep TEXT] [--json]`. Errors keep their stack trace lines. The in-app Logs tab already existed (file list, tail, refresh); it has no level or text filter yet.
- Unit tested: level filter keeps the trace, case-insensitive search, level names. CLI run by hand on a small fake log.
- Not done: UI filter box and level toggle, a pass over every error string for an action the user can take.

## Phase 2: instances (CLI, part 1)
- `koko instance list|show|duplicate|rename|delete|set|shortcut`, with --json on list, show and set. `set` covers group, notes, icon, java, min/max memory, window size, JVM args, wrapper, pre/post hooks and env. `delete` needs --yes. `shortcut` writes a .desktop file that runs `koko launch <id>` (Linux; the Exec line is quoted so a hostile instance name cannot add keys).
- Unit tested: desktop entry quoting and one-key-per-line. CLI run by hand: set/show round trip, search, group filter, duplicate, rename, delete guard, env add and remove.
- Fix from the new Windows CI job: two test assertions that assumed Unix paths and a refused (not timed-out) connection. Those were test bugs, not product bugs.
- Already existed before this item: groups, notes, icons, playtime, last played in the UI and config, import from Prism/MultiMC/mrpack/CurseForge, export to mrpack.
- Not done in this part: drag and drop, import from ATLauncher/official launcher/TLauncher, export to CurseForge zip, search box in the UI, per-instance overrides view in the UI, Windows and macOS shortcuts.

## Phase 2: mods (CLI, part 1)
- `koko mods list --json`, `enable|disable <instance> <file or id>` (an id that matches several jars is refused), `verify` (sha1 of every jar against Modrinth's version_files, reports published or unknown), `export-list` (plain text or --json).
- Tested: `identify` against a local mock (known, unknown and error cases, no request for an empty list). By hand: enable/disable round trip, id matching, bad name error. `verify` against live Modrinth with two fake jars correctly said unknown; a real published jar was not tried here.
- Already existed: dependency-aware install, update with snapshot and undo, loadouts, bisect, duplicate detection, CurseForge add.
- Not done: GUI bisect, dependency graph view, changelog display for updates, modpack update diffs, client/server side flag.

## Process fix: the flaky test was a real bug
- Root cause: `spawn` stopped the game when its handle (`GameProcess`) was dropped, because a closed stop channel was treated as a stop request. A caller that dropped the handle got SIGTERM at once; the test dropped it and lost output at random.
- Fix: only an actual stop message stops the game. Regression test `dropping_the_handle_does_not_kill_the_process` fails without the fix (checked) and passes with it. The old flaky test has passed in every run since.

## CI status checkpoint (3:35 UTC)
- Run 47139270323: Linux x64/arm64, macOS arm64, fuzz, audit, deny, site, design are green. Windows x64 failed on two koko-launch command tests that hard-coded the `:` classpath separator (Windows uses `;`). Test-only; fixed locally (committed, NOT pushed yet, to let windows-11-arm and macos-15-intel finish).
- Next: accounts and skins. Microsoft skin and cape manager (profile read, skin upload with a hand-built multipart body, cape select or hide, PNG size check) with mock-server tests and `koko skin ...` with --json. No Ely.by, authlib-injector or skin servers. Real upload needs a signed-in Microsoft account, so it stays unverified against the live service.

## Phase 2: accounts and skins (first pass)
- `koko-core::skins` and `koko skin show|set|cape` (--json on show). Mock tested (7 tests). The real upload is NOT verified: it needs a signed-in Microsoft account.
- Offline profiles have no skin to manage and say so plainly. No Ely.by, authlib-injector or skin servers.

## Phase 2: worlds, backups (first pass)
- `koko worlds --json`, `backup-list`, `restore`, `backup-prune --keep N`. Restore stages the zip, rejects unsafe paths, moves an existing world aside (never deletes). Unit tested; CLI run by hand against a real data dir (backup, edit, restore, prune).
- NOT done yet: scheduled backups, servers.dat editor, quick-join, local server, GUI world browser.

## Phase 2: servers.dat editor
- `koko-core::nbt` (generic, bounds-checked, depth-limited NBT tree) and `koko server-list <inst> [add|remove|move] [--json]`. Unknown fields in servers.dat are kept; the game's file is copied once to servers.dat_old before the first change.
- Unit tested (round trip of every tag type, garbage input, field preservation). CLI run by hand on a real instance dir. Not tested: opening the edited list in the real game.
- NOT done: quick-join, local server, scheduled backups, GUI world browser. The NBT parser has no fuzz target yet.

## Phase 2: quick-join and local server
- `koko launch <inst> --server <addr|name|position>`: a saved name or position from `server-list` resolves to its address (the --server flag itself already existed and is command-line unit tested). Not tested: joining in the real game.
- `koko local-server setup|run|list`: resolves and downloads the official server jar (vanilla via Mojang manifest, sha1 checked; Paper via fill.papermc.io, sha256 checked; Fabric via meta.fabricmc.net). Picks or downloads the right Java. The EULA is never accepted for the user: `--accept-eula` after reading it.
- TESTED FOR REAL on Linux x64: vanilla 1.21.4 setup, run (managed Java 21 downloaded), "Done" in 12 s, `koko ping localhost` returned 1.21.4 0/20. Paper and Fabric 1.21.4 jars downloaded; only vanilla was started. Unit tests only cover kind parsing and EULA handling (no mocked resolver yet).
- NOT done: scheduled backups, GUI for local servers, Geyser template.

## Phase 2: automatic backups, NBT fuzz
- `koko backup-auto <inst> --every-hours 6 --keep 5`: backs up each world that changed and has no newer backup than the interval, then prunes. Run it from cron or a systemd user timer. Unit tested. There is no built-in daemon and no GUI toggle yet.
- New fuzz target `nbt_parse` (9 total): 475k runs in 16 s, no crash, and parse->write->parse is stable.

## Phase 2: UX, completions and portable mode
- `koko completions bash|zsh|fish|elvish|powershell` (clap_complete, reason in Cargo.toml). Run for real: bash, zsh and fish scripts generated. Not tested: sourcing them in each shell.
- Portable mode: a file named `koko-portable` next to the program keeps all data in `koko-data` beside it, and secrets go to the encrypted file store, never the OS keychain (the keychain is machine-bound). `KOKO_DATA_DIR` still wins. Unit tested, and run for real on Linux (copied binary, doctor reports the portable folder). Windows/macOS portable runs are untested. Tokens in that file are tied to the machine id, so on a new PC you sign in again; offline profiles carry over.
- Not done: expanded doctor, notifications, tray, Ctrl+K palette, keyboard navigation.

## Phase 2: expanded doctor (first pass)
- New checks: `display` (Linux: Wayland/XWayland/X11/none, unit tested with injected env) and `account` (none, offline or Microsoft, unreadable file). Run for real on Linux. Not done: keychain probe, GPU driver hints, clock skew.

## Offline launch (tested for real) and a launch-argument fix
- TESTED FOR REAL: installed vanilla 1.21.4 online, then `koko launch` inside an empty network namespace (`unshare -rn`, no network at all) with an offline profile. The game started and reached "Setting user: Alex" (Xvfb, software GL, no audio). Launch needs no network once an instance has been installed once. Fabric/Forge profiles already keep their JSON on disk (unit/CI covered), but a no-network launch of those was NOT run.
- Bug found by that run: 1.21.x passed the literal text `--quickPlayPath ${quickPlayPath}` to the game. Fixed: the feature is off, and joining a server still uses `--quickPlayMultiplayer` (command test asserts both).
- Still untested: joining an offline-mode server, and a launch where only the Mojang manifest host is blocked.

## Phase 2: Ctrl+K command palette and keyboard shortcuts
- Ctrl+K opens a palette: fuzzy search over launch/stop, new instance, open instance, tabs, pages, theme, folder, doctor, update check. Up/Down move, Enter runs, Esc closes. Ctrl+1/2/3 switch page, Ctrl+N new instance, Ctrl+Enter launch. Ranking is unit tested (koko-ui/src/palette.rs).
- TESTED FOR REAL in Xvfb with xdotool: palette opens, filters "set" with "Go to Settings" first, Down moves the selection, Esc closes, Ctrl+3 opens Settings. Screenshots: /downloads/palette-down.png, key-ctrl3.png. (Xvfb software rendering shows each frame one event late, so screenshots were taken after a mouse move.)
- NOT done: palette items for mods/world actions, accessibility audit (screen reader labels), Tab-order check, tray, notifications, a CLI twin (the palette runs actions that all already exist as CLI commands).

## Phase 2: distribution manifests (first pass)
- `scripts/gen-manifests.sh` (winget, Scoop, Homebrew cask) with real hashes from a release, plus `flake.nix`. Hash output checked against a real download of the v0.1.9 zip. NOT linted or installed with winget/scoop/brew, flake NOT built (no Nix here), nothing submitted anywhere. See docs/packaging.md. AppImage update info and a Flathub submission are not done.

## Phase 2 extras: opt-in log sharing
- `koko logs-share <inst> [--file N] [--tail N] [--yes]`. Without `--yes` nothing is sent: it prints how many private items it removed and the first lines of the redacted text. Redaction (unit tested): home folder, user name in paths, --accessToken and similar values, JWTs, e-mail addresses, public IPv4 addresses.
- TESTED FOR REAL against https://mclo.gs with a synthetic two-line log (the raw copy came back with the path and e-mail replaced). Real game logs were never uploaded. No GUI button yet. Nothing is ever shared automatically.
- Redaction is best effort: server names, world names and player names in a log are not removed. The command says that anyone with the link can read the log.

## Phase 2 UX: notifications (opt-in)
- Setting `notifications` (off by default; toggle in Settings) shows a desktop notification when a game crashes or is stopped. Uses notify-send (Linux), osascript (macOS), a PowerShell balloon tip (Windows). No new dependency. `koko notify-test` checks the machine. Quoting is unit tested on all three command builders.
- NOT verified: that a notification is actually displayed. The sandbox has notify-send but no notification daemon, so only "the notifier process started" is known. macOS and Windows paths are compile-and-unit-test only. Update-available and download-finished notices are not done. Tray: not done.

## Phase 3 Bedrock 1: several game builds, per-instance data
- `koko bedrock-import --label NAME` keeps a build under bedrock/games/<id>; `bedrock-games [--json]`, `bedrock-use <instance> <build> [--isolated on|off]`, `bedrock-remove`.
- New Bedrock instances keep their own data (`-dd <instance>/minecraft`); older ones stay shared. Legacy bedrock/game shows as build `default`.
- Unit tested: slug, list/find, launch arguments, missing-build message. NOT tested: a real import or launch, there is no APK in the sandbox. The user must import their own APK.

## Phase 3 Bedrock 2 and 3: Java-like Bedrock instances, launch settings
- Bedrock 2: create, duplicate, rename, group, notes, shortcut run for real on a Bedrock instance; `instance list/set --json` now shows the Bedrock fields.
- Bedrock 3: `-ww/-wh`, `-df`, `-fes` (checked against `mcpelauncher-client --help`), GPU env, env map, wrapper. Unit tested only. Fullscreen, UI scale and FPS are NOT done: the client has no flags for them. See docs/bedrock.md.

## Phase 3 Bedrock 4: worlds
- New `koko-core::bedrock_worlds` and `koko bedrock-world ...`. Unit tested (roundtrip, hostile archive, failed import cleans up) and run through the CLI on a hand-made world. Not done: scheduled backups, GUI tab. Not tested: a world written by the real game.

## Phase 3 Bedrock 5 and 6: packs, controllers
- Packs: `koko-core::bedrock_packs`, `koko bedrock-pack ...`. Unit tested; CLI run with a hand-made .mcpack. Not tested with the real game.
- Controllers: `koko bedrock-controllers`. Parser unit tested; ran for real on the sandbox (no pad present). In-game mapping not checked.

## Phase 3 Bedrock 7: doctor
- `koko doctor` Bedrock checks (cpu, gl, glibc, libs, audio) with fixes. Ran for real in the sandbox. APK-vs-client version check NOT done.

## Phase 3 Bedrock 8: log capture and crash analyzer
- `spawn_logged` for CLI and GUI launches; shared viewer and analyzer; new Bedrock rules. Unit tested (stand-in client on unix). Rules not verified against real Bedrock crash logs.

## Phase 3 Bedrock 9: client update channel and pin
- `select_release` unit tested; `koko bedrock-update --check` with channel/pin ran against the real GitHub feed. Downgrade-by-pin install not run.

## Phase 3 Bedrock 10: arm64
- CI step added (ignored test run on Linux x86_64 and arm64). x86_64 run for real locally and passed. The arm64 result is pending the first CI run; a running game on arm64 is NOT tested.

## Phase 3 Java 1: runtime manager
- `koko java-runtime`, `koko-core::java_manager`, docs/java-runtimes.md. Real downloads of three vendors verified and run. Windows/macOS/arm64 not tested. GUI not done (CLI first).

## Java 2: JVM presets and final command line
- Preset table (8 presets), `koko jvm-preset list|apply`, `launch --print-command --json`, warnings for Java/RAM mismatch.
- Tested: unit tests for presets and warnings. Tested for real locally: `launch --print-command --json` on 1.20.4 with a signed-out profile. Not tested: ZGC/Shenandoah on real JVMs.
- GUI picker not done.

## Java 3: legacy loaders
- Legacy Fabric, Babric, LiteLoader, old Forge (1.7.10 verified to resolve); auto Java 8 via the vanilla javaVersion.
- Downloader no longer poisons itself after a failed batch (unit test). Hashless existing files are kept, not refetched.
- Tested: unit tests, real downloads and command build for each loader. Not tested: actually starting any of them. NeoForge snapshots not done.

## Java 4 (part): Log4Shell mitigation, logging config merge fix
- See docs/log4shell.md. Tested: unit tests, real command lines. Not started in-game.
- Not done yet: LWJGL arm64 native replacement for old versions, system GLFW/OpenAL option for Wayland.
- Java 4 (rest): `launch-options --system-glfw/--system-openal`. Done for Java 4: Log4Shell, system libs, legacy assets (existing). Not done: bundling newer LWJGL arm64 natives for old versions.

## Java 5: optimized profile
- `koko optimize`, `koko optimize-list`; see docs/optimize.md. Tested: unit tests, real Modrinth installs on Fabric 1.20.4. Not tested: in-game, GUI button not done.

## Bedrock options (user request)
- Full per-instance options in GUI and CLI; see docs/bedrock.md. Tested: unit tests, `launch --print-command --json` against a placeholder game folder (args and env match). Not tested: a real game start, whether the game honours the options.txt keys.

## Java 6 (part): modpack update diff and rollback (Modrinth)
- `koko pack-update`, `koko pack-rollback`; docs/modpacks.md. Tested: unit test, real run against a local two-version pack. Not done: CurseForge diff, FTB, Technic, ATLauncher imports, GUI.
- FTB import and update via modpacks.ch (`ftb:ID[:VER]`). Tested: unit tests, real import, update and rollback of SkyFactory Challenges. Not done: Technic, ATLauncher, CurseForge diff, GUI.

## Launcher-wide 1: first-run wizard
- GUI welcome page and `koko setup`; docs/first-run.md. Tested as listed there. ATLauncher import not done: its API answered with a Cloudflare challenge from this sandbox, so it could not be checked.

## Launcher-wide 3 (part): tasks bar with pause/cancel/retry for launches
- See docs/tasks.md. Engine pause gate tested; GUI run for real. Not done: multi-task list, other operations, CLI twin.
- GUI: JVM preset buttons and optimized-mods button in the Java options tab (docs/optimize.md).
- Launcher-wide 2 (part): settings search in Ctrl+K; docs/keyboard.md lists what is not done (screen reader, Tab order audit).
- Bedrock 13: koko bedrock-official (detect + launch official install, Windows). Unit tested only; GUI and worlds-tool linking not done.

## Phase 3 Bedrock 12 (part): Geyser+Floodgate template
- `koko local-server geyser <name>` installs Geyser-Spigot.jar and floodgate-spigot.jar into a Paper server's `plugins/`, sha256-verified against download.geysermc.org, then prints setup notes (UDP 19132, Floodgate prefix, online-mode stays on). TESTED FOR REAL: live downloads, bytes match published sha256 (Geyser 2.12.1 b1317, Floodgate 2.2.5 b141). Unit tested: JSON parsing and platform pick. Not tested: plugins loaded by a running server, or a real Bedrock join. Paper only (Floodgate has no Fabric build).
- BDS / PocketMine / Nukkit NOT done: BDS page is not machine-readable from the build machine; PocketMine needs a PHP runtime Koko does not ship (phar URL verified); Nukkit has no stable artifact (CI 502, no release jars). See docs/bedrock.md.

## Launcher-wide 4: diagnostics bundle
- `koko doctor --bundle` writes `<data>/doctor/koko-doctor-<time>.zip` with doctor.txt, system.txt, redacted settings.json and instances.txt. Settings keys containing token/secret/password/key/client_id/auth become `<redacted>`, proxy credentials are masked, the home path becomes `~` (reuses export::redact). Accounts, tokens and logs are never included; local only. Unit tested (redaction, proxy scrub, zip contents) and run for real on Linux. See docs/doctor.md.

## Phase 3 Java 7 (part): mod side flag and dependency check
- ModMeta now carries side (Fabric `environment`: client/server/both) plus depends and breaks. `koko mods list` shows `(client)`/`(server)` and --json gains `side`. New `koko mods deps <instance> [--json]`: missing required deps and declared conflicts among enabled mods (docs/mods.md). Unit tested with fixture jars; CLI run for real on a fixture instance (side flag, one conflict, one missing dep, JSON verified). Not done: dependency graph view, GUI bisect, Forge/NeoForge metadata for side/deps.

## GUI batch: live search, new-instance paths, launch visibility, logs, lag fix (tested)
- Bug fix: clicking an instance while the new-instance form was open did nothing (Pick never cleared `creating`). Fixed and verified in Xvfb: + then clicking demo returns to its play tab.
- New-instance view redesigned into three real paths: blank (existing form), modpack (live Modrinth search, install creates the instance), import (.mrpack, CurseForge zip, Prism/MultiMC folder via the same core code as `koko import`). Verified in Xvfb (screenshots /downloads/shots/g3, g5, g9).
- Browse search is live as you type (350 ms debounce, stale ticks dropped). Verified: "fabulously" results with icons, no Enter (g9).
- Modpack install runs through the launch task bar (progress, pause/resume, cancel). Verified end to end: Adrenaline pack installed from the GUI, instance created and selected (g11/g13). Mid-install bar not captured (pack too fast).
- Launch shows what it is doing: stage lines (signing in / account ready / checking files / all files ready, starting) go into the play-tab log immediately; "downloads finished, the game is starting" desktop notification when notifications are on. Not yet re-verified in a full GUI launch.
- Logs tab auto-refreshes every 2 s and shows a live tail panel while the game runs. Logs tab renders (g8); live panel not yet exercised with a running game.
- Mod jars are read off the UI thread (Msg::ModsLoaded), fixing the freeze when loading a big mods folder; mods tab shows "loading mods..." meanwhile. Verified: installed (5) appears after async load (g7).
- `koko mods add` takes several projects and pulls required libraries (verified live: fabric-api + placeholder-api for modmenu, dedupe on re-add).

## Installed mod icons (tested)
- koko-core `mods::read_icon` pulls the icon embedded in the jar: Fabric `icon` (string or size map, largest wins), Quilt `metadata.icon`, Forge/NeoForge `logoFile`. Unit tested (fabric string, size map, missing entry, missing field, forge logoFile) and verified against 29 real Adrenaline jars: 28 carried icons.
- GUI shows the real jar icon next to each installed mod; jars without an icon stay text-only (no fake placeholders). Verified in Xvfb (/downloads/shots/g14-mod-icons.png). Debugging note: earlier screenshots were of a stale binary; a full `cargo build` refresh fixed it.

## Stale log on instance switch (code fix, GUI verify pending)
- Switching instances kept showing the previous instance's log: the live launch buffer `self.log` is global and Pick never cleared it, and the log file list was only reloaded when entering the logs tab. Msg::Pick now clears the live buffer when the selection actually changes (a running game's log survives re-clicking its own instance) and always reloads the log file list for the newly selected instance.

## Log prettifier (unit tested, GUI wiring next)
- `koko_core::logs::prettify` turns Forge's raw log4j XML event dumps into readable lines: `<log4j:Event logger="a.b.C" timestamp="<epoch ms>" level="INFO">` + CDATA message becomes `[HH:MM:SS] [C/INFO] message` in local time (chrono clock feature added to koko-core). Multi-line CDATA messages keep their extra lines indented; anything not an event block passes through unchanged. Unit tested (single event, multi-line message, plain text passthrough). Not yet wired into the logs view; copy/selection/redesign also pending.

## Crash analyzer: module conflict rule (unit tested)
- His exact crash (java.lang.module.ResolutionException: Modules minecraft and _1._20._1 export package net.minecraft.data to module flerovium) is now recognized by both analyzers (koko-launch for the GUI play log, koko-core for the CLI). The GUI already pushes "title: advice" lines into the play log on game exit; the advice names the bogus jar ('_1._20._1'), the duplicated package, and the mod that tripped over it, and says to pull the wrongly downloaded/misnamed jar out of the mods folder. Unit tested with his verbatim line.

## Version-matched installs (live verified)
- Audited every install path for the user's rule "only install mods matching my version": browse search is faceted by the instance's MC version + loader, `mods add` resolves through plan_install with both filters, update checks pin loader+game_versions, required libraries inherit the same filters. No path grabs a cross-version file.
- Live-tested: `koko mods add demo connector` (Forge-only) fails honestly with "no fabric build of connector for Minecraft 1.21.4"; `koko mods add demo sodium-extra` installed the exact mc1.21.4 file and skipped the already-present sodium. Modpack installs get an explicit pack-version picker with the details-view work (pending).

## modpack details + version picker (gate-clean)
- Clicking a modpack's "details" now opens a details view everywhere (previously never opened from the new-instance modpack path): back button, pack header, live version list from Modrinth (up to 40, each with game versions + loaders + per-version install), body text below.
- install_pack(hit, Option<version_id>): picking a version installs that exact pack version; the plain install button still takes the latest. modrinth::version_by_id is now pub.
- GUI-verified in Xvfb (g16-detail.png, real Modrinth data for Fabulously Optimized).

## v0.3.1 shipped + follow-up batch (pushed f358499)
- v0.3.1 live, all CI green, tarball smoke tested.
- Details readme: real markdown via iced markdown widget, parsed once and cached (fixes reported scroll lag); links open in browser. GUI-verified (g17-md).
- Logs/play tabs: outer page scroll removed so log panels height(Fill): fills window, no clipped last line (g18). crash-reports/*.txt listed in logs view. Play-tab live log prettified like the logs tab.
- Flatpak: socket=x11 always (fallback-x11 hid X11 on Wayland, killing LWJGL2 with "Could not open X display connection"). Crash rules: X display + NoClassDefFoundError org/lwjgl, unit tested on his real lines.
- readme.rs reduced to the thousands() helper; plain-text renderer deleted.
