# QA run state (resume from here)

branch: overnight/2026-12-04 (never main)
data dir: /tmp/qa-data (shared cache; test instance named "smoke")
harness: qa/run.sh <mc> [loader] [loader-version]; results in qa/results/launch.jsonl

## done
- [x] branch created, spec saved (qa/SPEC.md)
- [x] harness qa/run.sh + markers.toml written; smoke.rs extended (SMOKE_SECS, SMOKE_LOADER_VERSION)
- [x] qa/PLAN.md (matrix, pass/fail, risks)

## next
- [ ] harness self-check: run 1.7.10, 1.16.5, 1.21.4 vanilla; all must pass
- [ ] Phase 1: vanilla sweep oldest->newest (103 releases listed today)
- [ ] Phase 2 loaders, Phase 3 mods, Phase 4 modpacks, Phase 5 rest
- [ ] Phase 6 fixes, Phase 7 removals, Phase 8 brainstorm, final REPORT.md

## known issues
(none yet)
