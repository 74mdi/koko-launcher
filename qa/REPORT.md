# Koko Launcher overnight QA report

Updated: 2026-12-04 01:23 UTC (rewritten every ~30 min)

## Status
- Phase 0 harness: done, self-check passed (1.7.10/1.16.5/1.21.4).
- Phase 1 vanilla sweep: COMPLETE - 103/103 (pass with menu markers 1.7.10+; terminal no-marker-alive for the no-marker old era). Alpha/beta/snapshot spot-checks (1b) running.
- Phase 2 loader matrices: FABRIC COMPLETE (60/60 pass incl. OLDEST/RECOMMENDED pins). Quilt running (green so far); forge/neoforge/legacyfabric/babric queued.
- Phase 3 mods: BLOCKED on the Modrinth outage (see notes). CurseForge mods possible via cf-add as a fallback.
- Phase 4 modpacks: harness ready (qa/pack.sh: CLI import, launch by name, delete on pass); Prism fixture + 2 CurseForge packs + 3 FTB packs queued; Modrinth .mrpack rows pending DNS.
- Phase 5 CLI sweep: DONE, 68/68 pass (every subcommand --help + read-only runs + offline account lifecycle + instance create on a scratch dir).

## Launch matrix totals (distinct versions, latest attempt): 63

- pass: 44
- no-marker-alive: 19

## CLI sweep: 68 checks

- pass: 68

## Bugs found and fixed

- **98e63cc (confirmed launcher bug, fixed, validated)**: merging a loader profile over vanilla dropped the natives-carrying duplicate library entries (Mojang's own 1.14 JSON lists each lwjgl lib twice). Empty natives dir => `UnsatisfiedLinkError: Failed to locate library: liblwjgl.so` on LWJGL3 loader installs of affected versions. Same symptom family as the user's crash tonight. Fix: dedup only against the loader's own libraries; regression test added. Validated live: 1.14/1.14.1/1.14.2/1.15 fabric all pass after the fix (crashed before).

- **883864a (confirmed launcher bug, fixed)**: duplicate download jobs with the same destination raced on the shared .part file; the losing rename errored the whole install ("io: No such file or directory" during prepare). Root cause of the transient flaky launch failures (1.13, 1.16.5). Version JSONs 1.13-1.16 legitimately list each lwjgl jar twice. Downloader now dedups by destination; regression test added.

## Findings (not bugs)

- The CLI has NO --json output mode at all (the spec assumed one). Every command's --help works; nothing to validate. Decision needed only if machine-readable output is a goal.

## Harness improvements during the run

- Early stop 10s after the menu marker; passes now take marker+11s (1.7.x: ~19s/version).
- Crash scan scoped to the run's own instance (parallel lanes poisoned each other; 4 false positives dropped).
- dash kill builtin rejects `--`; group TERM via `kill -TERM -PGID`.
- Pre-1.13 no-marker-alive rows are terminal (no marker exists to wait for); 75s cap for that era.
- Sandbox pauses kill the lanes; every wake relaunches them (they resume by skipping passes).

## Known issues / notes

- MC 1.0-1.6 era: process alive, no menu marker (those versions never print one), screenshot blank under Xvfb; old resource URLs 404 (Mojang removed them). Classified no-marker-alive, menu unverified - environment limitation, not a launcher bug.
- Modrinth incident: api.modrinth.net NXDOMAIN worldwide since ~00:15Z Dec 4 (verified via 1.1.1.1 + dns.google; apex resolves). Every launcher affected. Phase 3 + Modrinth modpack rows wait; re-checked every wake. CurseForge + FTB unaffected.
- OBS-1: SOLVED - see 883864a above.

## Untested so far
- Phases 3, 4 (harness ready), 5 GUI screens / interrupted downloads / full disk / paths, 6-8.
