# Mods

`koko mods list <instance>` prints each jar with its mod id, version and, when the jar declares one, its side: `(client)` or `(server)`. Fabric's `environment` field is the only metadata that declares a side today; `*` (both) and undeclared show nothing. Duplicate mod ids among enabled jars print a warning.

`koko mods deps <instance>` (`--json`) checks declared dependencies between enabled mods: a required mod id that is not installed (`missing`), and a mod another enabled mod says it cannot run with (`conflict`). Only Fabric metadata (`depends`, `breaks`) takes part; Forge/NeoForge/Quilt jars do not declare this in a way Koko reads yet, and `minecraft`, `java`, `fabricloader` and `quilt_loader` are always treated as provided. Disabled jars are skipped.

Tested: unit tests with fixture jars (side parsing, missing and conflict detection), plus a real CLI run against a fixture instance with two Fabric jars showing the side flag, one conflict and one missing dependency in text and JSON. Not done: dependency graph view, bisect in the GUI, Forge/NeoForge side and dependency metadata.
