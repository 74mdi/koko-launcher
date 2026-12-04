# QA run state (resume from here)

branch: overnight/2026-12-04 (never main)
data dir: /tmp/qa-data (shared cache; smoke test instances named smoke, smoke-2, ...)
harness: qa/run.sh one launch; qa/batch.sh <list-file> runs a resumable list
  (skips ids that PASSED in qa/results/launch.jsonl, max 3 attempts per id,
  then logs KNOWN ISSUE in qa/results/batch.log)

## done
- [x] branch, spec (qa/SPEC.md), qa/PLAN.md, qa/markers.toml
- [x] harness qa/run.sh + qa/batch.sh; smoke.rs extended (SMOKE_SECS, SMOKE_LOADER_VERSION)
- [x] harness self-check PASSED: 1.7.10 (java 8, marker 10s), 1.16.5 (java 8, marker 26s,
      after one transient prepare io panic not reproduced on retry), 1.21.4 (java 21, marker 22s)

## in progress
- [ ] Phase 1 vanilla sweep: qa/results/phase1.list (103 releases, oldest first),
      running under setsid via qa/batch.sh; watch qa/results/launch.jsonl

## next
- [ ] Phase 1b: oldest alpha (a1.x), oldest beta (b1.0?), ~5 snapshots spread + latest (26w14a)
- [ ] Phase 2 loaders: fabric/quilt/forge/neoforge support matrices from metadata
- [ ] Phase 3 mods, Phase 4 modpacks, Phase 5 rest, Phase 6 fixes, Phase 7 removals, Phase 8 brainstorm
- [ ] rewrite qa/REPORT.md every 30 min

## known issues / observations
- OBS-1 (transient, not reproduced): smoke prepare for 1.16.5 panicked once with
  io ENOENT immediately after the 1.7.10 run finished; retry passed. Suspect a race
  reading freshly written shared cache files. Watch for repeats in the sweep.
- smoke deadline prints "still running after Ns, stopping" repeatedly in some logs
  and the game sometimes exits 143 on stop; classification unaffected but worth a look.
