# Progress

Honest status. Items are marked **tested**, **compile-only** or **untested**.

## Scope note

Koko Launcher signs in with a Microsoft account only (device code flow). Offline and "cracked" accounts are not part of this project, see decision 001.

## Phase 0: repo, CI, licence

- [x] Public repo, MIT licence, `NOTICE.md` with the Prism Launcher attribution.
- [ ] CI.

## Phase 1: metadata, downloads, launch

- [x] `koko-meta`: Mojang manifest, version JSON (modern arguments and legacy `minecraftArguments`), rules, natives, loader-profile merge. 11 unit tests (**tested**, against hand-written fixtures, not yet against live Mojang JSON).
- [x] `koko-download`: parallel queue, `.part` resume with Range, retries with backoff, SHA1/SHA256/SHA512 check, mirror fallback, cancel token, progress callback. 7 tests against a local HTTP server (**tested**, no live CDN run yet).
- [x] `koko-launch`: command line builder (modern and legacy arguments, memory, resolution, quick-join, log4j config, token redaction), natives extraction with exclude list and zip-slip guard, process runner with streamed output, SIGTERM then kill after a grace period, crash hints (out of memory, wrong Java with the needed version, mod dependencies, duplicate mods, graphics driver, shader, JVM crash). 15 tests (**tested**, the process tests use `sh`, so they run on unix only). The game itself has never been started by this code.
