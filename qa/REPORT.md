# Overnight QA report (running draft, updated 01:15 UTC)

Branch overnight/2026-12-04. Harness: qa/run.sh (Xvfb, llvmpipe, fake offline account,
real install+launch pipeline). Pass = menu-stage marker + alive at 60s deadline +
no crash report + no fatal line. One jsonl line per launch in qa/results/launch.jsonl.

## Phase 0 (done)
Plan, harness, markers written. Harness verified on 3 known-good versions:
1.7.10 pass (java 8, 10s to marker), 1.16.5 pass (java 8, 26s), 1.21.4 pass (java 21, 22s).
Java auto-selection correct on all three eras.

## Phase 1 (running)
Full vanilla release sweep (103 versions, oldest first) in progress.
First data point: 1.7.10/1.16.5/1.21.4 all pass (see self-check).

## Bugs found
None confirmed yet. One transient prepare panic (OBS-1 in STATE.md), not reproduced.
