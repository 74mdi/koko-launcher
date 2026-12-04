# Improvement brainstorm

Written at the end of the 2026-12-04 overnight QA run. Every item comes from something seen during testing (see qa/REPORT.md for evidence). Nothing below is implemented unless marked done. Ranked by impact, effort in brackets: S under half a day, M a day or two, L longer.

## High impact

1. **Staged pack imports** [M]. Import into a staging dir and rename on success, so a failed import never leaves a launchable partial instance. Root cause of both modal-dialog hangs (BMC2, Prominence II) in the QA run.
2. **`koko doctor --packs`** [S]. Compare files on disk with the pack record (`.koko/pack.json`) and offer a one-command repair re-download.
3. **OOM visibility** [S]. When the game child dies by SIGKILL, say "killed by the OS, likely out of memory" and suggest an Xmx change. Today it is a silent exit (seen on OceanBlock and BMC2).
4. **Stuck-boot watchdog** [S]. No log output for N minutes during early boot: show "looks stuck" in the console. Pack dialogs hung silently for 25 minutes.
5. **Pack RAM guidance** [M]. Warn at import when the pack's mod count suggests a large loading footprint. Record peak RSS per instance and show it.

## Medium impact

6. **Pack updates in the UI** [M]. Plan/apply exists in koko-core (`modpack.rs`); surface "update available" with a path that keeps user changes.
7. **Encoding fallback** [S]. Add an explicit `-Dsun.jnu.encoding` / `-Dfile.encoding` fallback for systems with no C.UTF-8 locale (musl, minimal containers). Bug #14 covers the common case only.
8. **`koko cache prune`** [S]. The shared download store reached about 12GB in QA with no way to trim it. Add size and age policies.
9. **Shared JRE cache** [M]. Each data dir downloads its own JDK set; dedupe through the shared store like libraries.
10. **CurseForge blocked files** [M]. Preflight the blocked-file count at import and offer a guided manual-download flow (open the page, drop the file, auto-place).

## Smaller things noticed

- Pre-1.13 versions log no "menu reached" marker, so "did it boot" needs heuristics. A koko-side launch-state signal (e.g. a tiny Java agent or window-title probe) would make status honest for old versions. [L]
- Old LWJGL2 versions ignore `--gameDir` (fixed for isolation in bug #10). Show in the instance page which directory such an instance really uses. [S]
- Error text for upstream-broken combos (1.7.2 Forge, 1.16.4 Forge 35.1.4, 1.7.9 LegacyFabric) could point at the known-issue explanation instead of a raw crash. The compatibility docs already list them. [S]
- Console view: add a "copy last crash report path" action. [S]
- A one-line "why was this version/loader unavailable" explanation in the create dialog. [S]

## Not planned

- Anything touching Bedrock game downloads, third-party skin servers or auth injection (standing project rules).
