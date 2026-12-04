# Overnight QA report (updated 03:45 UTC+1, branch overnight/2026-12-04)

Latest result per test id (qa/results/launch.jsonl):
- total ids: 206; pass/no-marker-alive: 199

- fabric: pass: 60
- forge: pass: 12, menu-but-not-alive: 1
- quilt: pass: 15, crash: 6
- vanilla: pass: 91, no-marker-alive: 21

## Bugs found and fixed this run

1. `98e63cc` natives dropped for 1.13-1.16 (merged_over deduped against merged libs, losing lwjgl natives duplicates). Live-validated; regression test in koko-meta.
2. `883864a` duplicate download jobs raced on .part files -> transient 'io: No such file or directory' install failures (OBS-1 solved). Dedup in koko-download + test.
3. `8d583be` Quilt meta has no stable flags and is unsorted -> default loader pick was 0.20.0-beta.9 (OOM at 512MB on 1.19.2). Koko now treats no-prerelease-tag builds as stable and sorts flag-less lists newest-first (0.24.0 for 1.19.2). Unit test added; Fabric untouched.

## Open / blocked

- Modrinth api.modrinth.net NXDOMAIN worldwide since ~00:15Z: Phase 3 (mods) and Modrinth modpack rows blocked; rechecking.
- 1.21.5-forge: menu-but-not-alive on first attempt, lane will retry (max 3).
- Quilt/forge lanes running; neoforge, legacyfabric, babric queued; Phase 4 packs harness ready (qa/pack.sh); Phase 5 CLI sweep done 68/68, GUI items pending.
