# Bedrock on Linux

Koko runs Bedrock only through the headless `mcpelauncher-client` (no Qt window). Koko never downloads the game: you import your own APK.

## Game builds (several versions side by side)
- `koko bedrock-import a.apk [b.apk] --label "release 1.21.0"` extracts into `bedrock/games/<id>/game`.
- `koko bedrock-games [--json]`, `koko bedrock-remove <id>`.
- `koko bedrock-use <instance> <id> [--isolated on|off]` picks the build for an instance.
- Without `--label`, the old single `bedrock/game` folder is used and shows up as build `default`.
- New Bedrock instances keep worlds and settings in `<instance>/minecraft` (client flag `-dd`). Older instances keep sharing the mcpelauncher folder until you turn isolation on.

## Instances behave like Java ones
Create (`koko create NAME --bedrock`), duplicate, rename, group, notes, icon, playtime, desktop shortcut and `koko launch` all use the same instance commands.

## Launch settings
`koko instance set <id>`: `--width/--height` (`-ww/-wh`), `--bedrock-no-audio on` (`-df`), `--bedrock-gles on` (`-fes`), `--bedrock-gpu offload|nvidia` (PRIME / NVIDIA offload env), `--env KEY=VALUE`, `--wrapper "gamemoderun"`.
Fullscreen, UI scale and frame rate are not client flags, so Koko does not claim to set them: change them in the game's own settings.

## Verified
Unit tested: build listing, slug, launch arguments, env, wrapper order, missing-build message. Duplicate, rename, group, notes and shortcut were run for real on a Bedrock instance. Not tested: importing a real APK or starting the game, because no APK is available to Koko's build machine.
