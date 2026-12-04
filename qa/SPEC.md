OVERNIGHT QA + FIX RUN: KOKO LAUNCHER (github.com/74mdi/koko-launcher)

You have about 8 hours and no human to ask. Work alone, keep going, never wait for input. Goal: find real bugs by testing everything the launcher claims to support, fix them, then remove what is unnecessary. By morning I want a branch of small verified commits and an honest report.

GROUND RULES
- Work on branch overnight/<date>. Never push to main. Small commits, each with a test or a recorded reproduction.
- Before every commit: cargo fmt, clippy, tests, and `python3 design/tools/gen.py --check`.
- Save progress to disk continuously: qa/results/*.jsonl (one line per test), qa/STATE.md (what is done, what is next), qa/REPORT.md (rewritten every 30 minutes). If you restart, resume from qa/STATE.md.
- Do not get stuck: max 3 fix attempts per failure, then log it as KNOWN ISSUE and move on.
- Be polite to the services: send a User-Agent, cache metadata, limit request rate, retry network errors twice with backoff. Use Mojang, Modrinth and loader metadata endpoints only. Use CurseForge only if an API key is present; otherwise mark it skipped.
- Keep disk and RAM under control: shared download cache, delete each test instance after it passes (keep logs and crash reports of failures only), at most 2 tests in parallel, -Xmx1G per test.
- Do not claim anything works unless a test proved it. Do not remove a feature that is documented in the README unless it is broken beyond repair, and then say so in the report.
- Use offline accounts for all tests, so no Microsoft login is needed.

PHASE 0: PLAN AND BRAINSTORM (45 min)
1. Read README, PROGRESS.md, docs/, all crate APIs, CI config.
2. Write qa/PLAN.md: the full test matrix, how a launch counts as pass or fail, and a brainstormed list of risks (old versions, native libraries, Java version mismatch, arm64, Wayland vs X11, long paths, missing assets, loader/Minecraft version gaps, mod dependency loops, big modpacks, interrupted downloads, full disk).
3. Build a headless harness (qa/run.sh or a Rust test binary): Xvfb + Mesa software rendering (llvmpipe), launch with `koko`, capture stdout/stderr and latest.log, kill after the check. Pass means: the game reaches the main menu stage (resource reload finished or the texture atlas is stitched), the process stays alive for 20 seconds with no crash report and no fatal error in the log. Learn the log markers for each era from a known-good run and store them in qa/markers.toml. Take one screenshot per pass and check it is not blank.
4. Check the harness itself on 3 known-good versions before trusting any result.

PHASE 1: VANILLA, VERSION BY VERSION (2h)
Test every release version from the oldest the launcher can list up to the newest, in order. Also test: oldest alpha and beta that the launcher offers, a few snapshots and the latest snapshot. For each: install, launch, check pass, record the Java version it picked, time to launch, and disk used. Verify the Java auto-selection is right for every version (8, 16, 17, 21).

PHASE 2: LOADERS, LOADER BY LOADER (2h)
For Fabric, Quilt, Forge and NeoForge (plus Legacy Fabric or any other loader the launcher offers): ask the metadata for every Minecraft version the loader supports. For each combination test the newest stable loader version, and for popular Minecraft versions also the oldest supported and the recommended one. Check install, launch pass, and that the loader really loaded (its marker in the log). Record every unsupported combination and check the launcher hides or explains it instead of failing.

PHASE 3: MODS (1h)
Use the Modrinth API to pick the 30 most downloaded mods per loader (open-license only) and test them on 3 Minecraft versions per loader (oldest common, a middle one, newest). For each: install with dependencies through the launcher, launch, pass check. Also test: update a mod, disable and enable a mod, remove a mod, a deliberately broken mod (check `koko` mod bisect finds it), two conflicting mods (check the message is clear), a mod with a missing dependency.

PHASE 4: MODPACKS (1h)
Import and launch at least 10 packs: the most downloaded Modrinth .mrpack packs (small, medium and large), a Prism export, and a CurseForge pack if a key exists. Check: import, dependency download, file hashes, overrides folder, launch pass, export again and re-import (round trip), and update a pack to a newer version without losing user files. Time and measure memory for the biggest pack.

PHASE 5: THE REST OF THE LAUNCHER (45 min)
Test the CLI end to end (every command, --json output valid), the GUI with Xvfb screenshots of every screen, offline accounts (create, switch, launch, no network at all), self-update and rollback on a fake release, koko:// links, world backup and restore, Java download, Bedrock launch only if an APK is present (otherwise mark skipped), interrupted downloads (kill the network mid-download, then resume), a full disk, a path with spaces and non-ASCII characters, and a read-only folder.

PHASE 6: FIX (1h 15m)
Sort every failure by cause: LAUNCHER BUG, UPSTREAM/MOD BUG, ENVIRONMENT (headless GL, network), TEST BUG. Fix launcher bugs in order of how many tests they affect. Each fix needs a regression test. Re-run the failed tests to confirm. For upstream bugs, make the launcher show a clear message and suggestion instead of crashing silently. Never hide a failure to make the report look good.

PHASE 7: REMOVE THE UNNECESSARY (30 min)
Measure first: binary size, startup time, idle RAM, build time, dependency count. Then remove: unused dependencies and features (cargo machete/udeps, cargo tree -d for duplicates), dead code and unused functions, duplicated logic, unused assets and icons, stale scripts, unused CI jobs, and docs that are wrong. Replace heavy crates with std or lighter ones only when the gain is measured. Measure again and put before and after numbers in the report. Re-run a quick smoke test (10 versions, 3 loaders, 2 packs) to prove nothing broke.

PHASE 8: BRAINSTORM IMPROVEMENTS (20 min)
Write docs/BRAINSTORM.md: ideas you noticed during testing (confusing messages, slow steps, missing features, better defaults), ranked by impact and effort. Implement only the safe, small ones. Leave the rest as a list.

FINAL REPORT (qa/REPORT.md, also summarised in the last commit message)
- Table: Minecraft version x loader with PASS / FAIL / SKIPPED / UNSUPPORTED, and the reason.
- Mods and modpacks tested, with results.
- Every bug found: cause, fix commit, or KNOWN ISSUE.
- What was removed and the before/after numbers.
- What was NOT tested and why (no API key, no APK, no real GPU, no arm64 machine, no Windows/macOS).
- The top 10 things I should do next.

If you finish early, go back through the KNOWN ISSUES and try again with a fresh approach, then repeat the vanilla sweep on any version you changed code for.
