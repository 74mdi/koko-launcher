# Overnight QA plan (2026-12-04)

Spec: qa/SPEC.md (the user's verbatim assignment). Branch overnight/2026-12-04, never main.

## Pass/fail definition (per SPEC Phase 0.3)
A launch PASSES when ALL hold:
- stage=menu: the captured game output matches a menu marker in qa/markers.toml
  (texture atlas stitched / sound engine at menu / resource reload),
- alive: the game process is still running at the deadline (SMOKE_SECS=60,
  so >=20s alive after a typical marker time),
- no crash report file appears in the instance's crash-reports/ during the run,
- no fatal pattern ("Exception in thread \"main\"", JVM fatal error) in the log.
Anything else: fail | crash | fatal | menu-but-not-alive, with the log kept.
Every result is one JSON line in qa/results/launch.jsonl (and other jsonl files
for non-launch tests). One screenshot per pass (checked non-blank when taken).

## Harness
qa/run.sh <mc> [loader] [loader-version]: real pipeline via the koko-core smoke
example (install -> prepare -> spawn), fake offline account, Xvfb :77,
LIBGL_ALWAYS_SOFTWARE=1, shared data dir /tmp/qa-data (assets/libraries/java
cached across tests). Extended smoke.rs: SMOKE_SECS deadline env,
SMOKE_LOADER_VERSION pin. Harness self-check: 3 known-good versions
(1.7.10 legacy java 8, 1.16.5, 1.21.4 java 21) must pass before any result counts.

## Test matrix
- Phase 1 vanilla: every release `koko versions` lists (103 as of today),
  oldest->newest, plus oldest alpha/beta offered, a few snapshots, latest snapshot.
  Record java picked, time to marker, cache size.
- Phase 2 loaders (fabric, quilt, forge, neoforge + legacy fabric if offered):
  per supported mc version: newest stable loader; popular mc versions also oldest
  + recommended. Unsupported combos must be hidden or explained, not crash.
- Phase 3 mods: top 30 Modrinth mods per loader (open license) x 3 mc versions;
  dependency install through the launcher; update/disable/enable/remove;
  deliberately broken mod + bisect; conflicting mods; missing dependency message.
- Phase 4 modpacks: >=10 packs (mrpack small/medium/large, Prism export,
  CurseForge only if key present), import, hashes, overrides, launch,
  export/re-import round trip, pack update keeping user files, big-pack memory.
- Phase 5 rest: CLI end-to-end with --json validity, GUI screens via Xvfb,
  offline accounts incl. no-network launch, self-update/rollback on fake release,
  koko:// links, world backup/restore, java download, Bedrock skipped (no APK),
  interrupted download resume, full disk, spaces/non-ASCII path, read-only dir.

## Risks brainstormed (from SPEC + codebase reading)
- Old versions: 1.5.2-era logs no texture marker (compat.md), dead S3 resource
  URL; legacy argument syntax pre-1.6; alpha/beta need different jars.
- Java auto-selection wrong per era (8/16/17/21) esp. 1.17 (16) and 1.20.5+ (21).
- Natives: arm64 vs x64 mixups; LWJGL2 X11-only vs Wayland (Flatpak bug just
  fixed); llvmpipe GL version too low for 1.17+ (needs 3.2+; mesa llvmpipe ok).
- Loader/mc version gaps: forge on 1.20.5+, neoforge on old versions, quilt gaps;
  loader metadata endpoints change shape.
- Mod dependency loops; mods declaring wrong game versions; mixin conflicts.
- Big modpacks: memory (-Xmx1G cap per SPEC vs pack needs), disk, long downloads;
  interrupted download leaves partial state; hash mismatch handling.
- Long paths / spaces / non-ASCII in paths (arg quoting, native extraction).
- Full disk: partial writes, no atomicity.
- Update/rollback: sha check, restore on failure; rate limits from GitHub API.
- Network politeness: metadata cached; 2 retries with backoff.
- Wayland vs X11 for the GUI itself; sandbox has no GPU (env limit, not a bug).

## Service politeness
Downloader already sends a product User-Agent (koko-launcher-smoke for the
harness). Metadata cached in /tmp/qa-data/meta where the core caches it.
Serial launches by default; at most 2 in parallel; 2 retries on network errors.

## Budget reality note
~8h wall clock across agent runs. Per-version cost is download-dominated for the
first run of each era (assets shared after). The vanilla sweep runs serially;
if time runs short the sweep prioritizes era boundaries (oldest, last-of-era,
newest) over strict completeness and the report says exactly what was skipped.
