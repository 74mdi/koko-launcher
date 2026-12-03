# Mods

`koko mods list <instance>` prints each jar with its mod id, version and, when the jar declares one, its side: `(client)` or `(server)`. Fabric's `environment` field is the only metadata that declares a side today; `*` (both) and undeclared show nothing. Duplicate mod ids among enabled jars print a warning.

`koko mods deps <instance>` (`--json`) checks declared dependencies between enabled mods: a required mod id that is not installed (`missing`), and a mod another enabled mod says it cannot run with (`conflict`). Only Fabric metadata (`depends`, `breaks`) takes part; Forge/NeoForge/Quilt jars do not declare this in a way Koko reads yet, and `minecraft`, `java`, `fabricloader` and `quilt_loader` are always treated as provided. Disabled jars are skipped.

Tested: unit tests with fixture jars (side parsing, missing and conflict detection), plus a real CLI run against a fixture instance with two Fabric jars showing the side flag, one conflict and one missing dependency in text and JSON. Not done: dependency graph view, bisect in the GUI, Forge/NeoForge side and dependency metadata.

## Multi install, live search, icons

`koko mods add <instance> <project...>` installs several mods at once. Required libraries come from each version's declared Modrinth dependencies and are downloaded with it; a file already in the folder is reported as "already there" instead of downloaded again. Tested live against Modrinth: `mods add demo sodium lithium` then `mods add demo modmenu sodium` pulled fabric-api and placeholder-api as required libraries and skipped the existing sodium jar.

In the GUI the browse search (mods, modpacks, shaders) searches as you type after a 350 ms debounce; Enter is not needed. Tested live: typed "fabulously" in the new-instance modpack path and results with icons appeared without Enter.

Installed mods load off the UI thread now; a big mods folder no longer freezes the window (a "loading mods..." label shows meanwhile). Not done: icons inside the installed list, select mode for bulk actions.
Installed mods now show the icon embedded in each jar (Fabric `icon`, Quilt `metadata.icon`, Forge/NeoForge `logoFile`). A jar with no icon stays text-only; koko never invents one. Tested live: 28 of the 29 Adrenaline pack jars render their real icon.

## Version matching (rule)

Installs only ever fetch a file built for the instance's own Minecraft version and loader. Browse results are faceted by the instance, `mods add` resolves through the version list filtered by both, updates are checked against the same pair, and required libraries inherit the same filter. When a project has no build for the instance, koko says so instead of grabbing a newer or older one: `error: not found: no fabric build of connector for Minecraft 1.21.4` (live-tested). Modpack installs let you pick the pack version explicitly (each pack version carries its own game version).
