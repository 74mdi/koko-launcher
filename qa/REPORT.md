# Koko Launcher QA report - overnight run 2026-12-04

Updated 2026-12-04 05:42 UTC. Branch overnight/2026-12-04. One row per version x loader in qa/results/launch.jsonl; per-run logs qa/results/<id>.log; launch commands qa/results/<id>.cmd.

## Matrix (latest result per id)

| loader | pass | no-marker-alive | other |
|---|---|---|---|
| vanilla | 91 | 21 | 0 |
| fabric | 60 | 0 | 0 |
| quilt | 22 | 0 | 3 |
| forge | 74 | 15 | 8 |
| neoforge | 13 | 0 | 1 |
| total ids | 260 | 36 | 308 tested |

pass = menu marker + alive. no-marker-alive = pre-1.13 era (no menu marker exists): process alive, no crash, no fatal; old-era log lines confirm boot (LWJGL, SoundSystem, texture load). Old-era Xvfb screenshots capture black (software GL), so aliveness is judged from logs; rows carry a blank-screenshot note.

## Known issues (upstream, not koko)

- 1.19-quilt: OOM at 1024MB (game needs more than the spec memory cap).
- 1.16.4-forge 35.1.4: forge calls a sun.security constructor removed in modern Java 8.
- 1.7.2-forge: FML 7.2 ConcurrentModificationException on any Java 8 >= 8u20 (MultiMC #3160, wontfix; use 1.7.10+).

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

Reverted: launchwrapper 1.12 swap for 1.7.2 (fixed nothing - the CME is upstream).

## Harness fixes

- run.sh: "errors during initial FML setup" is fatal, not alive (was misclassifying broken FML boots as good runs; all such rows re-run).

## Blocked

- Phase 3 (mods) and Modrinth modpack rows: api.modrinth.net NXDOMAIN globally since ~00:15 UTC (Modrinth-side incident; CurseForge/FTB APIs fine). Rechecked hourly.

## In flight

- forge FML-era re-runs (1.3.2, 1.4.2-1.4.7, 1.5.1 with the new fixes; 1.5.2 already alive).
- neoforge matrix (13 pass so far, running).
- Stale plain-id rows to retry after lanes free: 1.20.3-forge, 1.21.1-forge (explicit-version rows 49.0.2/52.1.20 already pass).
