# Overnight QA report (updated 05:48 UTC+1, branch overnight/2026-12-04)

Latest result per test id (qa/results/launch.jsonl):
- total ids: 292; pass/no-marker-alive: 273

- fabric: pass: 60
- forge: pass: 74, fail: 13, no-marker-alive: 5, fatal: 3
- quilt: pass: 22, fail: 2, crash: 1
- vanilla: pass: 91, no-marker-alive: 21

## Bugs found and fixed this run (all gated, pushed, live-verified)

1. `98e63cc` natives dropped for 1.13-1.16 (merge deduped lwjgl natives away).
2. `883864a` duplicate download jobs raced on .part files (OBS-1 solved).
3. `8d583be` Quilt meta has no stable flags and is unsorted; default pick was 0.20.0-beta.9.
4. forge -DignoreList: substitute the real client-jar name so SecureJarHandler skips it (forge 47.x ResolutionException).
5. old-format natives: 1.6-era forge versionInfo natives derive maven URLs; bare loader libs no longer shadow downloadable parent entries.
6. pre-1.7 forge gets -Dfml.ignoreInvalidMinecraftCertificates=true (FML 1.6 cert mismatch with today's Mojang jar).
7. forge 49+ slim profiles get -DlibraryDirectory; interrupted forge installers (profile without generated jars) are wiped and re-run.
8. era-suffixed forge maven coordinates (-mc172, -1.10.0) resolve via maven metadata when the plain installer URL 404s (1.7.2, 1.10).

## Known issues (upstream, not koko)

- 1.19-quilt: OOM even at 1024MB (loader 0.30.2); 1.19.1+ pass at 1024MB.
- 1.16.4-forge 35.1.4: sun.security constructor removed in modern Java 8.
- 1.7.2-forge: FML 7.2 CMEs on any Java 8 >= 8u20 (MultiMC #3160; use 1.7.10+).
- Modrinth api.modrinth.net NXDOMAIN worldwide since ~00:15Z: Phase 3 blocked; rechecking.

## Remaining work

- Pre-1.6 forge (1.1, 1.2.x, 1.3.2, 1.4.x, 1.5.1): jar-mod era, no installer jar exists. Plan in qa/STATE.md (merge universal/client zip over the vanilla jar, strip signatures).
- neoforge, legacyfabric, babric matrices queued; Phase 4 packs; Phase 5 GUI items; phases 6-8.
