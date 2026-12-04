# QA run state (resume point)
- SANDBOX RESTARTS KILL THE LANES. First action every wake: `pgrep -fc "sh qa/batch.sh"` must be 2; if not, `rm -f /tmp/.X77-lock /tmp/.X78-lock` and relaunch both:
  setsid nohup sh qa/batch.sh qa/results/phase1.list > qa/results/batch.log 2>&1 &
  setsid nohup env QA_DISPLAY=78 sh qa/batch.sh qa/results/phase2-fabric.list > qa/results/batch-fabric.log 2>&1 &
- Branch: overnight/2026-12-04 (never push to main)
- Now: Phase 1 vanilla at ~1.19.x; fabric lane at 1.21.8 (list nearly done). When a fabric BATCH_DONE appears in qa/results/batch-fabric.log, start the quilt lane on :78: setsid nohup env QA_DISPLAY=78 sh qa/batch.sh qa/results/phase2-quilt.list > qa/results/batch-quilt.log 2>&1 &
- Results: qa/results/launch.jsonl (append), logs qa/results/<id>.log, shots qa/results/<id>.png
- Pre-1.13 no-marker-alive rows are terminal (batch.sh skips them; no marker exists to wait for)
- Next: when phase1.list exhausts, re-run batch.sh on phase1.list (retries non-passes, max 3),
  then phase1b.list, then phase2-*.list (OLDEST/RECOMMENDED resolution implemented in smoke.rs)
- Old-era classification: no marker + alive + no crash/fatal => no-marker-alive (screenshot checked non-blank)
- Modrinth: api.modrinth.net is NXDOMAIN globally since ~00:15Z (confirmed via Cloudflare+Google DoH; modrinth.net itself resolves) - a Modrinth-side incident, not the sandbox. Phases needing Modrinth (3 mods, part of 4 modpacks) wait; Technic/CurseForge modpack tests unaffected. Re-check each wake.
- Harness (early-stop verified: 1.14.2-fabric marker 147s dur 158s): early-stop 10s after menu marker (log line 'game still alive'), 180s marker cap, 75s pre-1.13 cap, crash scan scoped to own instance (atomic replaces)
- Data dir /tmp/qa-data, Xvfb :77 managed by run.sh
- Commit gate: fmt, clippy -D warnings --locked, tests, gen.py --check
