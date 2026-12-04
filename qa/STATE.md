# QA run state (resume point)
- Branch: overnight/2026-12-04 (never push to main)
- Now: Phase 1 vanilla sweep RUNNING (setsid sh qa/batch.sh qa/results/phase1.list)
- Results: qa/results/launch.jsonl (append), logs qa/results/<id>.log, shots qa/results/<id>.png
- Next: when phase1.list exhausts, re-run batch.sh on phase1.list (retries non-passes, max 3),
  then phase1b.list, then phase2-*.list (OLDEST/RECOMMENDED resolution implemented in smoke.rs)
- Old-era classification: no marker + alive + no crash/fatal => no-marker-alive (screenshot checked non-blank)
- Modrinth DNS from sandbox flaky at 00:15Z; phase3 mod lists still to build (api.modrinth.net /v2/search)
- Data dir /tmp/qa-data, Xvfb :77 managed by run.sh
- Commit gate: fmt, clippy -D warnings --locked, tests, gen.py --check
