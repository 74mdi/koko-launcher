# Progress

Honest status. Items are marked **tested**, **compile-only** or **untested**.

## Scope note

Koko Launcher signs in with a Microsoft account only (device code flow). Offline and "cracked" accounts are not part of this project, see decision 001.

## Phase 0: repo, CI, licence

- [x] Public repo, MIT licence, `NOTICE.md` with the Prism Launcher attribution.
- [ ] CI.

## Phase 1: metadata, downloads, launch

- [x] `koko-meta`: Mojang manifest, version JSON (modern arguments and legacy `minecraftArguments`), rules, natives, loader-profile merge. 11 unit tests (**tested**, against hand-written fixtures, not yet against live Mojang JSON).
