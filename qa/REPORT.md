# Koko Launcher QA report - overnight run 2026-12-04

Updated 2026-12-04 09:36 UTC. Branch overnight/2026-12-04. One row per test in qa/results/launch.jsonl (latest row per id wins); per-run logs qa/results/<id>.log; launch commands qa/results/<id>.cmd.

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

## Phase 3 (top mods on real versions) - running

Per MC version (1.16.5, 1.20.1, 1.21.1) x loader (fabric, forge): install each of the top 30 Modrinth mods into a real accumulating instance and launch. Rows p3-<mc>-<loader>-<slug>-install / -launch; per-mod launch logs qa/results/p3-launch-<instance>-<slug>.log.

Status: 1.16.5: 79 pass, 0 skip, 22 open/retry; 1.20.1: 16 pass, 0 skip, 0 open/retry. Install "skip" rows mean the mod has no build for that MC version upstream (koko's not-found is the correct answer). Slow modded boots under software GL needed a 420s launch cap; attempts count only completed tests, sandbox kills do not burn retries.

## Phase 4 (modpacks)

- FTB StoneBlock 3 (1.18.2): pass.
- Prism zip fixture (1.20.1): pass.
- Better MC 4 (1.20.1): pass (menu marker at 117s).
- FTB Revelation (1.12.2): pass.
- FTB Presents StoneBlock 2 (1.12.2): pass.
- Fabulously Optimized (mrpack, MC 26.2 on Java 25): pass (menu at 40s) - Mojang's new versioning scheme works end to end.
- Better MC Fabric BMC2 (mrpack, 1.20.1): import pass - exposed and proved koko bug #13. Launch: no-marker-alive at the 600s cap (still loading, no crash/fatal); a final 1500s attempt is running.
- Prominence II Hasturian Era (1.20.1): import pass; launch no-marker-alive at 423s (still loading); 1500s retry queued in the same lane.
- FTB Skies (1.19.2): import pass; launch reaches mod construction, then a pack mod crashes inside ASM analysis ("Insufficient maximum stack size", ASM 9.7 on the mod-loading worker). The launcher side completes; this is an upstream mod/Java compatibility crash, recorded as a known issue. One retry under the 1500s lane to confirm determinism.
- FTB OceanBlock (1.16.5): import pass; launch reached sound/asset loading, then the Linux OOM killer killed java at ~1.4GB RSS (dmesg-confirmed) while a second big pack was loading in parallel. Environmental (2GB QA box), not a koko bug. Solo retry queued; if it OOMs alone it becomes known issue "pack RAM exceeds QA box".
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
- Still queued: no-network launch, spaces-path launch.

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

Reverted: launchwrapper 1.12 swap for 1.7.2 (fixed nothing - the CME is upstream).

## Harness fixes

- run.sh: "errors during initial FML setup" is fatal, not alive (was misclassifying broken FML boots; all such rows re-run).
- pack.sh: reads mc_version from the TOML instance.cfg; smoke matches instance dir name too.
- mods.sh: per-mod launch logs preserved (were clobbered per instance).

## Correction

An earlier draft of this report said api.modrinth.net was down globally. That was wrong: koko uses api.modrinth.com, which has worked all along; the .net host was my own test mistake. Phase 3 was never blocked.

## In flight

- Phase 3 mods lanes (fabric + forge, 1.16.5 first).
- p5-full-disk, then GUI screens / no-network / spaces-path launch.
- Pack retries (OceanBlock with a longer cap) and 4 more packs.
- Phases 6-8 after that.
