# Koko Launcher overnight QA report

Updated: 2026-12-04 00:17 UTC (rewritten every ~30 min)

## Status
- Phase 0 harness: done, self-check passed (1.7.10/1.16.5/1.21.4).
- Phase 1 vanilla sweep: RUNNING (lane 1, display :77).
- Phase 2 loader matrices: RUNNING - fabric lane started in parallel (display :78).

## Launch results so far

- 1.7.10-vanilla: **pass** (stage menu, marker 10s, alive yes, crash no, fatal no)
- 1.16.5-vanilla: **fail** (stage none, marker Nones, alive no, crash no, fatal no)
- 1.21.4-vanilla: **pass** (stage menu, marker 22s, alive yes, crash no, fatal no)
- 1.16.5-vanilla: **pass** (stage menu, marker 26s, alive yes, crash no, fatal no)
- 1.0-vanilla: **fail** (stage none, marker Nones, alive yes, crash no, fatal no)
- 1.1-vanilla: **fail** (stage none, marker Nones, alive yes, crash no, fatal no)
- 1.2.1-vanilla: **no-marker-alive** (stage none, marker Nones, alive yes, crash no, fatal no) NOTE: blank-screenshot

## Totals

- pass: 3
- fail: 3
- no-marker-alive: 1

## Bugs found and fixed

- **98e63cc (confirmed launcher bug, fixed)**: merging a loader profile over vanilla dropped the natives-carrying duplicate library entries (1.14 ships lwjgl twice in Mojang's own JSON). Result: empty natives dir, crash `UnsatisfiedLinkError: Failed to locate library: liblwjgl.so` on every LWJGL3 loader install of affected versions (seen on fabric 1.14). Fix dedups only against the loader's libraries; regression test added. Affects all loaders on versions with duplicate library entries; vanilla unaffected. Failed matrix rows are being retried with the fix.

## Known issues / notes

- MC 1.0-1.2.1 era: process alive, no menu marker in log, screenshot blank under Xvfb; old-era resource URLs 404 (Mojang removed them). Classified no-marker-alive, menu unverified - environment limitation, not proven launcher bug.
- Modrinth incident: api.modrinth.net returns NXDOMAIN worldwide since ~00:15Z Dec 4 (verified via 1.1.1.1 and dns.google; apex modrinth.net resolves fine). Not a sandbox or launcher problem - every launcher is affected right now. Phase 3 (mods) and Modrinth modpack tests wait for DNS to return; re-checked every wake. Technic + CurseForge paths unaffected.
- Transient io panic during 1.16.5 prepare (once, not reproduced) - OBS-1, watching.

## Untested so far
- Phases 3-8 (mods, modpacks, accounts, UI, performance, cleanup).
- Old-era vanilla rows pending retry pass with the final classifier.
