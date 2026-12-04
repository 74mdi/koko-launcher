# Overnight QA report (updated 05:22 UTC+1, branch overnight/2026-12-04)

Latest result per test id (qa/results/launch.jsonl):
- total ids: 289; pass/no-marker-alive: 259

- fabric: pass: 60
- forge: pass: 67, fail: 19, fatal: 4, no-marker-alive: 2
- quilt: pass: 18, fail: 6, crash: 1
- vanilla: pass: 91, no-marker-alive: 21

## Bugs found and fixed this run (all gated, pushed, live-verified)

1. `98e63cc` natives dropped for 1.13-1.16 (merge deduped lwjgl natives away).
2. `883864a` duplicate download jobs raced on .part files (OBS-1 solved).
3. `8d583be` Quilt meta has no stable flags and is unsorted; default pick was 0.20.0-beta.9. Koko infers stable from no-prerelease-tag and sorts flag-less lists.
4. forge -DignoreList: koko substitutes the real client-jar name (vanilla id) so SecureJarHandler skips the client jar; fixes ResolutionException on forge 47.x (1.20.1). (A jar-rename first attempt was reverted: 1.6-era FML wants <mc>.jar.)
5. old-format natives: 1.6-era forge versionInfo has natives maps without downloads; koko now derives the maven classifier URL, and bare loader libs no longer shadow the parent's downloadable entries. Fixes missing lwjgl natives on 1.6.x-forge.
6. pre-1.7 forge gets -Dfml.ignoreInvalidMinecraftCertificates=true: FML 1.6's hardcoded cert no longer matches the jar Mojang serves today.
7. forge 49+ slim profiles: koko passes -DlibraryDirectory (fmlloader's relative default only works from the official launcher's cwd); interrupted forge installers (profile without generated jars) are detected and re-run.

## Known issues (not koko bugs)

- 1.19-quilt: OOM even at 1024MB (loader 0.30.2); 1.19.1+ pass at 1024MB, fabric/vanilla pass at 512MB.
- 1.16.4-forge 35.1.4: calls a sun.security constructor removed in modern Java 8 builds (upstream).
- Modrinth api.modrinth.net NXDOMAIN worldwide since ~00:15Z: Phase 3 mods + Modrinth packs blocked; rechecking.
