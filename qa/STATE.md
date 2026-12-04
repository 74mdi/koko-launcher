# QA run state (resume point)
- SANDBOX RESTARTS KILL THE LANES. First action every wake: `pgrep -fc "sh qa/batch.sh"` must be 2; if not, `rm -f /tmp/.X77-lock /tmp/.X78-lock` and relaunch both:
  setsid nohup sh qa/batch.sh qa/results/phase1.list > qa/results/batch.log 2>&1 &
  setsid nohup env QA_DISPLAY=78 sh qa/batch.sh qa/results/phase2-fabric.list > qa/results/batch-fabric.log 2>&1 &
- Branch: overnight/2026-12-04 (never push to main)
- Now: PHASE 1 VANILLA COMPLETE (103/103). FABRIC COMPLETE (60/60). Lanes: quilt (phase2-quilt.list) on :78, phase1b (alpha/beta/snapshots) on :77. When phase1b finishes, start forge on :77: setsid nohup sh qa/batch.sh qa/results/phase2-forge.list > qa/results/batch-forge.log 2>&1 &  | when quilt finishes, start neoforge on :78, then legacyfabric, then babric
- Results: qa/results/launch.jsonl (append), logs qa/results/<id>.log, shots qa/results/<id>.png
- Pre-1.13 no-marker-alive rows are terminal (batch.sh skips them; no marker exists to wait for)
- Next: when phase1.list exhausts, re-run batch.sh on phase1.list (retries non-passes, max 3),
  then phase1b.list, then phase2-*.list (OLDEST/RECOMMENDED resolution implemented in smoke.rs)
- Old-era classification: no marker + alive + no crash/fatal => no-marker-alive (screenshot checked non-blank)
- Modrinth: api.modrinth.net is NXDOMAIN globally since ~00:15Z (confirmed via Cloudflare+Google DoH; modrinth.net itself resolves) - a Modrinth-side incident, not the sandbox. Phases needing Modrinth (3 mods, part of 4 modpacks) wait; Technic/CurseForge modpack tests unaffected. Re-check each wake.
- Harness (early-stop verified: 1.14.2-fabric marker 147s dur 158s): early-stop 10s after menu marker (log line 'game still alive'), 180s marker cap, 75s pre-1.13 cap, crash scan scoped to own instance (atomic replaces)
- Data dir /tmp/qa-data, Xvfb :77 managed by run.sh
- Commit gate: fmt, clippy -D warnings --locked, tests, gen.py --check
- 02:43Z: bug fix 8d583be quilt loader pick (stable inference + sort). 1.19.2-quilt row will retry in lane (needs lane binary rebuilt: check run.sh builds; else relaunch quilt lane). Check push landed.
- 02:58Z: quilt lane paused; oom-retry.sh running 7 OOM ids serially at 1024MB on :78 (prerelease pins stripped). After it finishes: relaunch quilt lane on :78. forge lane on :77 unaffected. SMOKE_MEM_MB override added (512 default).
- 03:21Z: bug fix forge client-jar name (hard link versions/<id>/<id>.jar) - VERIFIED live 1.20.1-forge passes. quilt 1.19 = KNOWN ISSUE (OOM at 1024). oom-retry markers fixed (interrupted runs re-retry). Next: forge lane exhausts -> relaunch forge retry pass (client-jar fix should clear 1.20.1/1.20.3 fatals), then quilt oom-retry pass for 1.19.2-1.20.1 at 1024MB, then neoforge lane on :78.
- 03:40Z: forge lane near end (1.11.2 passed, legacy profiles working). 1.16.4-forge 35.1.4 = upstream KNOWN ISSUE (forge calls sun.security ctor removed in modern Java 8; not koko). 1.19/1.18.2 forge fatals were pre-fix rows; retry pass next. After forge list exhausts: (1) relaunch forge retry pass on :77, (2) quilt oom-retry pass at 1024MB on :78 (1.19.2-1.20.1), (3) then neoforge lane.
- 04:06Z: bug fixes landed+verified: (a) old-format natives (1.6-era forge versionInfo) now derive maven URLs + bare loader libs no longer shadow parent's downloadable entries -> lwjgl natives present on 1.6.x-forge; (b) -DignoreList substitutes the REAL client jar name (vanilla id) so modern forge SecureJarHandler skips the client jar (1.20.1-forge pass 44s); (c) pre-1.7 forge gets -Dfml.ignoreInvalidMinecraftCertificates=true (Mojang's current jar signature != FML 1.6's hardcoded cert) -> 1.6.4-forge no-marker-alive. Jar-rename approach reverted (broke 1.6 FML). Next: forge retry pass (clears 1.18.2/1.19/1.20.3/1.21.5 + 1.6.1/1.6.2), quilt oom-retry, neoforge lane.
- 04:40Z: 1.7.2-forge = KNOWN ISSUE (upstream): FML 7.2 CMEs on any Java 8 >= 8u20 (MultiMC #3160, wontfix; use 1.7.10+). launchwrapper 1.12 swap REVERTED (fixed nothing, risked 1.7.10 regression). Forge maven-era suffix fix (04f9ed7) KEPT - 1.7.2/1.10 installers download now. Watch 1.10-forge retry result.
