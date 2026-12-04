# Koko Launcher overnight QA report

Updated: 2026-12-04 00:44 UTC (rewritten every ~30 min)

## Status
- Phase 0 harness: done, self-check passed (1.7.10/1.16.5/1.21.4).
- Phase 1 vanilla sweep: RUNNING (lane 1, display :77), retry pass for old-era rows in progress.
- Phase 2 loader matrices: RUNNING - fabric lane (display :78).

## Totals so far (40 runs)

- pass: 8
- fail: 4
- no-marker-alive: 22
- crash: 6

## Bugs found and fixed

- **98e63cc (confirmed launcher bug, fixed, validated)**: merging a loader profile over vanilla dropped the natives-carrying duplicate library entries (Mojang's own 1.14 JSON lists each lwjgl lib twice: jar entry, then the entry with the natives classifiers). Empty natives dir => crash `UnsatisfiedLinkError: Failed to locate library: liblwjgl.so` on every LWJGL3 loader install of affected versions. Same symptom family as the user's crash tonight. Vanilla unaffected. Fix: dedup only against the loader's own libraries; regression test koko-meta/tests/merge_regression.rs (both directions). Validated live: 1.14, 1.14.1, 1.14.2 fabric all pass after the fix (all crashed before).

## Harness improvements during the run

- Early stop 10s after the menu marker (modern versions need 150s+ to reach it under llvmpipe; passes now take marker+11s instead of the full cap).
- Crash scan scoped to the run's own instance (parallel lanes poisoned each other; 4 false-positive vanilla 'crash' rows dropped).
- dash kill builtin rejects `--`; group TERM via `kill -TERM -PGID`.
- Pre-1.13 versions cap at 75s (they never print a marker).

## Known issues / notes

- MC 1.0-1.5 era: process alive, no menu marker in log (those versions never print one), screenshot blank under Xvfb; old resource URLs 404 (Mojang removed them). Classified no-marker-alive, menu unverified - environment limitation, not a launcher bug.
- Modrinth incident: api.modrinth.net NXDOMAIN worldwide since ~00:15Z Dec 4 (verified via 1.1.1.1 + dns.google; apex resolves). Every launcher affected. Phase 3 (mods) + Modrinth modpack tests wait; re-checked each wake. Technic/CurseForge unaffected.
- Transient io panic during 1.16.5 prepare (once, not reproduced) - OBS-1, watching.

## Untested so far
- Phases 3-8 (mods, modpacks, accounts, UI, performance, cleanup).
