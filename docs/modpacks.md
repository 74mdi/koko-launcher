# Modpack updates

`koko import PACK.mrpack` records which files the pack installed (`.koko/pack.json`, SHA-1 per file).

```
koko pack-update INSTANCE NEW.mrpack            # dry run: the diff
koko pack-update INSTANCE NEW.mrpack --apply    # update, with a backup first
koko pack-rollback INSTANCE [--id ID] [--list]  # undo
```
Add `--json` to `pack-update` and `pack-rollback` for machine output.

Rules: files you did not touch are added, updated or removed with the pack. Files you changed, disabled or deleted are kept and listed with the reason. Files the pack never owned (your own mods) are never touched. A failed update restores the backup automatically.

FTB packs: `koko import ftb:PACKID[:VERSIONID]` and `koko pack-update INSTANCE ftb:PACKID[:VERSIONID]` use the public modpacks.ch API. Files without a download URL are listed, not installed.

Status: Modrinth `.mrpack` import, diff, update and rollback are done and were run for real with a local two-version pack (add, update, remove, your edit kept, your own mod kept, disabled mod kept, rollback) plus a unit test. FTB was run for real: SkyFactory Challenges 1.1.0 imported (433 files), updated to 1.1.1 with a diff (adds, updates, removes, own file kept), then rolled back; a first run found and fixed a bug where an update with no pack zip failed. CurseForge import exists but has no update diff yet. Technic (its API needs a key) and ATLauncher imports are not done. Nothing was started in a game. Instances imported before this version have no record and cannot be diffed.
