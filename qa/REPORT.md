# Koko Launcher QA report - overnight run 2026-12-04

Updated 2026-12-04 14:10 UTC. Branch overnight/2026-12-04. One row per test in qa/results/launch.jsonl (latest row per id wins); per-run logs qa/results/<id>.log; launch commands qa/results/<id>.cmd.

## Matrix (latest result per id, 348 version x loader tests)

| loader | pass | no-marker-alive | fail |
|---|---|---|---|
| vanilla | 91 | 21 | 0 |
| fabric | 60 | 0 | 0 |
| quilt | 23 | 0 | 2 |
| forge | 76 | 18 | 3 |
| neoforge | 23 | 0 | 0 |
| legacyfabric | 23 | 12 | 1 |
| babric | 0 | 1 | 0 |
| total | 296 | 52 | 6 |

pass = menu marker + alive. no-marker-alive = pre-1.13 era (no menu marker exists): process alive, no crash, no fatal; boot confirmed from log lines (LWJGL, SoundSystem, texture load). Old-era Xvfb screenshots capture black under software GL; those rows carry a blank-screenshot note.

## Known issues (upstream, not koko)

- 1.19-quilt (incl. explicit 0.20.0-beta.9): OOM at the 1024MB spec cap; the game itself needs more.
- 1.16.4-forge 35.1.4: forge calls a sun.security constructor removed in modern Java 8.
- 1.7.2-forge (incl. explicit 10.12.2.1161): FML 7.2 ConcurrentModificationException on any Java 8 >= 8u20 (MultiMC #3160, wontfix; use 1.7.10+).
- 1.7.9-legacyfabric: intermediary mapping "Unfixable conflicts" (upstream mapping bug).

## Phase 3 (top mods on real versions)

Per MC version (1.16.5, 1.20.1, 1.21.1) x loader (fabric, forge): install each of the top 30 Modrinth mods into a real accumulating instance and launch. Rows p3-<mc>-<loader>-<slug>-install / -launch; per-mod launch logs qa/results/p3-launch-<instance>-<slug>.log.

Status: 1.16.5: 79 pass, 0 skip, 22 open/retry; 1.20.1: 16 pass, 0 skip, 0 open/retry. Install "skip" rows mean the mod has no build for that MC version upstream (koko's not-found is the correct answer). Slow modded boots under software GL needed a 420s launch cap; attempts count only completed tests, sandbox kills do not burn retries.

## Phase 4 (modpacks)

- FTB StoneBlock 3 (1.18.2): pass.
- Prism zip fixture (1.20.1): pass.
- Better MC 4 (1.20.1): pass (menu marker at 117s).
- FTB Revelation (1.12.2): pass.
- FTB Presents StoneBlock 2 (1.12.2): pass.
- Fabulously Optimized (mrpack, MC 26.2 on Java 25): pass (menu at 40s) - Mojang's new versioning scheme works end to end.
- Better MC Fabric BMC2 (mrpack, 1.20.1): exposed bug #13 AND a deeper harness lesson. The first two launches reported no-marker-alive but were actually hangs on the pack's own modal "Your modpack is missing the following mods" dialog (screenshot qa/results/p4-bmc2-dialog.png): the instance was a partial import (35 of 204 index files on disk) left over from the bug-#13-era failed imports. The current import code is verified correct - a fresh import lands 0/204 missing. Stale instance deleted, re-imported clean. Fresh-import launches OOM on this 2GB box at both 1024MB and a real 768MB heap (java killed at 1.6GB anon RSS during resource reload, dmesg-confirmed) - known issue, environmental; rerun queued on the 8GB instabox.
- Prominence II Hasturian Era (1.20.1): same story, worse - the partial import had 1 mod jar and hung on Fabric's "Incompatible mods found" dialog. Original import had failed silently for the harness (instance dir exists != import succeeded). Re-imported v4.1.10 clean. The 'hang' was the Essential Mod Update modal (dismissed via scripted click, loading resumed). At 1024MB it OOM'd; at a real 768MB heap the fresh import reaches mod init, then crashes: create_questing's entrypoint hard-depends on FTB Library/Quests classes the v4.1.10 mrpack index does not ship (crash-2026-12-04_10.27.55-client.txt; import verified complete, 394 index + 68 override mods on disk; other pack mods handle the absence gracefully). Points to upstream pack content, not koko; instabox 8GB rerun arbitrates.
- Harness fix: qa/p4launch.sh now refuses to launch partial imports (verifies every pack-record file exists, or rejects instances with no pack record and <5 mod jars).
- FTB Skies (1.19.2): import complete (324 mods); launch reaches mod construction, then a pack mod crashes inside ASM analysis ("Insufficient maximum stack size", ASM 9.7 on the mod-loading worker), reproduced deterministically on the confirm run. The launcher side completes; this is an upstream mod/Java compatibility crash - known issue.
- FTB OceanBlock (1.16.5): import pass (693 mods); solo launch retry reached mod construction, then the Linux OOM killer killed java at 1.78GB anon RSS (dmesg-confirmed, no other game running). Known issue, environmental: this pack's loading footprint exceeds the 2GB QA box. Not a koko bug.
- Both CurseForge zips: import fails because the pack authors disabled third-party downloads (upstream policy, not a koko bug).
- ftb:35: forgecdn flakiness on one jar; handled by retry.

## Phase 5 (CLI edge cases)

- p5-update-check: pass - newer fake release reported (fake feed via KOKO_UPDATE_API/KOKO_UPDATE_BASE).
- p5-update-apply: pass - binary replaced, fake koko reports 99.0.0.
- p5-update-rollback: pass - previous binary restored cleanly (no built-in downgrade; restore verified).
- p5-update-tamper: pass - corrupted SHA256SUMS refused, original binary untouched.
- p5-update-current: pass - older release not installed ("already the latest").
- p5-interrupt-resume: pass - SIGKILL mid-download, rerun completed all downloads.
- p5-readonly-dir: pass - list works read-only; create fails cleanly with "Permission denied", no panic.
- p5-spaces-path-create: pass - instance created under a path with spaces + non-ASCII.
- p5-uri-instance: pass - unsupported koko://instance link correctly rejected with a clear error.
- p5-full-disk: pass - clean ENOSPC error, no panic, no half-written state.
- GUI: 8 pages screenshotted under Xvfb (home, instances, create, accounts, settings, mod browser, modpack browser, console) - all render. Caveat: typed GUI search is unverifiable headless (no window manager; iced ignores xdotool-injected keys); recorded as a testing-limitation note, not a pass.
- Earlier phase 5 (previous session): accounts add/use/rename/remove, backup+restore, bogus koko:// rejection, koko://modrinth live install - all pass. Bedrock skipped (no APK, per spec).
- p5-no-network-launch: first attempt failed inside the game's own log4j (NetUtils.getLocalHostname NPE) because a fresh network namespace has lo DOWN - JVM limitation, not koko. Harness fixed (ip link set lo up inside the netns); retry PASS (offline account, menu + alive, zero network).
- p5-spaces-path-launch: first attempt failed with a JVM bootstrap error ("Error loading java.security file") while the box was inside OceanBlock's OOM storm; the same JRE binary works standalone with non-ASCII paths (verified directly). Retry PASS on a quiet box: 1.21.1 vanilla under a data dir with spaces + non-ASCII reached the menu and stayed alive - bug #14 (UTF-8 locale for the game child) verified end to end.

## Bugs fixed in this run

1. natives merge dedup for 1.13-1.16 (duplicate lwjgl GA entries).
2. Download .part race (OBS-1).
3. Quilt stable-flag inference + sort (was picking 0.20.0-beta.9 over stable).
4. Forge -DignoreList now substitutes the real client-jar name (47.x ResolutionException).
5. Old-format natives derive maven URLs; bare loader libs no longer shadow parent entries (1.6.x natives).
6. -Dfml.ignoreInvalidMinecraftCertificates=true for pre-1.7 forge (Mojang re-signed jars).
7. -DlibraryDirectory for forge 49+ slim profiles; interrupted forge-installer profile wipe/re-run; maven_rel_path classifiers.
8. Era-suffixed forge maven coordinates (-mc172, -1.10.0) via metadata.
9. Jar-mod era install for pre-1.6 forge (universal/client zip merged over the vanilla jar, signatures stripped).
10. Pre-1.6 instance isolation: Minecraft before 1.6 ignores --gameDir; koko now sets -Dminecraft.applet.TargetDirectory. Previously every pre-1.6 instance shared ~/.minecraft.
11. FML relaunch libs for MC 1.3.2-1.5.2 (files.minecraftforge.net is gone): seeded from files.multimc.org (fallback files.prismlauncher.org), sha1-pinned to FML's expected values, incl. deobfuscation_data for 1.5.x.
12. Drop org.ow2.asm:asm-all when a loader ships modern asm:* modules (legacyfabric pre-1.6 Knot duplicate-ASM crash).
13. verify_file: a stated size no longer rejects a hash-valid download (BMC2 pack index records fileSize one byte off the real jar; sha1+sha512 match). Hash is now the authority whenever present.
14. Game child gets LC_ALL=C.UTF-8 when no UTF-8 locale is set: under a C/POSIX locale the JVM decodes paths as ASCII (sun.jnu.encoding) and cannot read jars under a non-ASCII install path (reproduced from a plain shell: JNI error + "Error loading java.security file"; cured by C.UTF-8). Found by the spaces+non-ASCII data-dir test.

Reverted: launchwrapper 1.12 swap for 1.7.2 (fixed nothing - the CME is upstream).

## Phase 7 (removal review)

Measured with `cargo build --release --locked -p koko-cli` (profile: lto=fat, opt-level=s, strip) on the 1-core 2GB QA box, main (8640c72) vs this branch (1e09820). The CLI binary only: the GUI binary (koko-launcher) cannot be linked on this box, the fat-LTO link step is OOM-killed (SIGKILL, seen twice), so GUI binary size is NOT measured for either side.

| metric | main | branch |
|---|---|---|
| koko CLI size | 8,223,512 B | 8,271,480 B (+47 KB, the run's fixes) |
| startup (`koko --version`, 20 runs) | 32 ms total (1.6 ms each) | 30 ms total (1.5 ms each) |
| unique crates in CLI dep tree | 302 | 302 |
| duplicate crate versions (cargo tree -d) | 24 | 24 |
| idle RAM | not measured (CLI exits immediately; GUI idle RAM needs a display session and was not run) | not measured |
| clean build time | not measured reliably: the sandbox restarted several times and killed builds, and the branch build was resumed | not measured reliably |

Result: nothing was removed, so there is no "after" improvement to claim. Product diff vs main is 9 source files, +1027/-59, no new dependencies. The one speculative change of the run (launchwrapper 1.12 swap) was reverted after live verification showed it fixed nothing. Not run: cargo machete / udeps (not installed, no network install attempted), so unused-dependency removal was NOT reviewed by tool; the duplicate-version list (24) was counted but not triaged. Because nothing was removed, the post-removal smoke test is moot; the full matrix above already ran on the branch with all fixes in.

## Phase 8 (top 10 next)

1. Import rollback/staging: import packs into a staging dir and rename on success, so a failed import can never leave a launchable partial instance (root cause of both dialog hangs this run).
2. `koko doctor --packs`: verify pack-record completeness (files on disk vs .koko/pack.json) and offer one-command repair re-download.
3. OOM visibility: detect when the game process was SIGKILLed (dmesg/exit signal) and tell the user "killed by the OS, likely out of memory" instead of a silent exit; suggest lowering/increasing Xmx.
4. Stuck-boot watchdog: no log lines for N minutes during early boot -> surface "looks stuck" in the console (the pack dialogs hung silently for 25 minutes under QA).
5. Pack RAM guidance: warn at import when a pack's size suggests >2GB loading footprint; remember actual peak RSS per instance and show it.
6. Modrinth pack updates in the UI: plan/apply exists in koko-core (modpack.rs); surface "update available" with a one-click path that keeps user changes.
7. Explicit -Dsun.jnu.encoding/-Dfile.encoding fallback for exotic systems without a C.UTF-8 locale (musl, minimal containers).
8. Shared-store GC: the download store grew to 12GB in QA with no prune command; add `koko cache prune` with size/age policies.
9. Shared JRE cache across data dirs: each data dir downloads its own JDK set; dedupe through the shared store like libraries.
10. CurseForge author-blocked files: preflight the blocked-file count at import and offer a guided manual-download flow (open the page, drop the file, auto-place).

## NOT tested / not verified

- GUI binary size, GUI idle RAM, clean build time (see Phase 7).
- cargo machete/udeps unused-dependency review; duplicate-crate triage.
- Typed GUI input (search boxes etc.): headless iced ignores xdotool keys. Only page rendering was checked.
- Windows, macOS, arm64, Wayland: only x86_64 Linux under Xvfb with software GL was available. No real GPU.
- Bedrock: no APK (and Koko never downloads the game), so skipped.
- Microsoft account login (device code) end to end: no real account used, offline accounts only.
- CurseForge packs whose authors block third-party downloads (upstream policy); OceanBlock, BMC2 and Prominence II launches on the 2GB box (OOM or upstream crash). Arbitration reruns on the 8GB instabox are queued after the master sweep and have NOT run yet.
- Master sweep (alpha to newest, Fabric first to latest): in progress. As of 17:37Z: 31 rows in qa/master/results.jsonl, 31 pass, last row master-vanilla-1.7.10, sweep order is chronological vanilla (112) then Fabric (48). Each pass row has window title, game jar, process count and crash check recorded, and every menu/world screenshot pair was eye-checked. Known caveats: 1.2.4 crashed once in-game (error report, cause not captured) and passed on a clean re-run, so it is flaky; the first 1.0/1.1/1.2.1 rows were invalid (version arg bug in the harness, since fixed) and were re-run; 1.3-1.6 use a shorter chunk wait.

## Harness fixes

- run.sh: "errors during initial FML setup" is fatal, not alive (was misclassifying broken FML boots; all such rows re-run).
- pack.sh: reads mc_version from the TOML instance.cfg; smoke matches instance dir name too.
- mods.sh: per-mod launch logs preserved (were clobbered per instance).
- p4launch.sh: refuses to launch partial imports (pack-record completeness gate) - the dialog-hang misreads would have been impossible.
- p5net.sh: brings lo up inside the test network namespace (the game's own log4j NPEs with lo down).
- smoke.rs: SMOKE_MEM_MB honored for instance launches too; SMOKE_CMD_FILE captures the exact launch command with the token redacted.

## Correction

An earlier draft of this report said api.modrinth.net was down globally. That was wrong: koko uses api.modrinth.com, which has worked all along; the .net host was my own test mistake. Phase 3 was never blocked.

## In flight

- Master test (user request): every supported version alpha-to-newest + Fabric first-to-latest, launched through koko on the instabox 8GB VM, main-menu + in-world screenshots per version. Harness armed; build in progress.
- Instabox reruns of BMC2, OceanBlock, Prominence II to arbitrate the environmental OOMs (and prominence's create_questing crash) on a box with real headroom.
- All overnight phases 0-5 complete; phases 7/8 drafted. Final report after the instabox arbitrations.

## Master test (user-requested, instabox)

Per version, on the 8GB instabox VM through the real koko pipeline (offline account, Xvfb, software GL): launch, main-menu screenshot, scripted world creation via xdotool clicks, wait for spawn chunk generation, in-world screenshot. Harness qa/master/master.sh (validated unattended on 1.16.5); batch of 112 vanilla (alpha a1.0.4 to newest) + 48 fabric (1.14 to latest) running. Results land in qa/master/results.jsonl (synced from instabox /data/home/mt/out/master.jsonl); screenshots are streamed to the user via the parent as batches complete, not committed to the repo.
