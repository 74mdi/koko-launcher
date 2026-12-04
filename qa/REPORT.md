# Overnight QA report (updated 04:22 UTC+1, branch overnight/2026-12-04)

Latest result per test id (qa/results/launch.jsonl):
- total ids: 226; pass/no-marker-alive: 207

- fabric: pass: 60
- forge: pass: 18, fatal: 10, fail: 1
- quilt: pass: 17, fail: 6, crash: 2
- vanilla: pass: 91, no-marker-alive: 21

## Bugs found and fixed this run

1. `98e63cc` natives dropped for 1.13-1.16 (merged_over deduped against merged libs, losing lwjgl natives duplicates). Live-validated; regression test in koko-meta.
2. `883864a` duplicate download jobs raced on .part files -> transient 'io: No such file or directory' install failures (OBS-1 solved). Dedup in koko-download + test.
3. `8d583be` Quilt meta has no stable flags and is unsorted -> default loader pick was 0.20.0-beta.9. Koko now treats no-prerelease-tag builds as stable and sorts flag-less lists newest-first. Unit test added; Fabric untouched.
4. forge client-jar name: forge's -DignoreList ends with ${version_name}.jar, but koko launched with the jar named after vanilla (1.20.1.jar), so SecureJarHandler module-ized it (_1._20._1) and it conflicted with forge's minecraft module (ResolutionException at startup, 1.20.1 forge 47.x). Koko now gives the client jar the version's own name via hard link, like the official launcher. Verified live: 1.20.1-forge-47.4.28 reaches the menu in 46s.

## Known issues / blocked

- 1.19-quilt: OutOfMemoryError at both 512MB and 1024MB caps (loader 0.30.2); 1.19.1+ pass at 1024MB, fabric/vanilla pass at 512MB. KNOWN ISSUE - loader/game memory hunger on 1.19 specifically, not a launcher bug.
- Modrinth api.modrinth.net NXDOMAIN worldwide since ~00:15Z: Phase 3 (mods) and Modrinth modpack rows blocked; rechecking.
- Several quilt 1024MB retries were interrupted by sandbox restarts (exited: None); markers cleared, will re-retry when a lane frees.
- 1.21.5-forge menu-but-not-alive, 1.20.3-forge fatal: lane retries pending; the client-jar fix likely covers forge 47-48 era fatals.
