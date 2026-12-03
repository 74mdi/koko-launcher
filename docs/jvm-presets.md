# JVM presets and the final command line

`koko jvm-preset list [--json]` shows presets: vanilla, low-memory, balanced, performance, modded, aikar, zgc, shenandoah.
`koko jvm-preset apply <instance> <preset>` replaces the instance's JVM arguments and prints warnings
(preset too new for the instance's Java, heap above 75% of RAM, heap over 16 GB on G1).

`koko launch <instance> --print-command [--json]` prepares everything like a real launch (downloads what is missing),
then prints the final command line, environment and warnings instead of starting the game. The access token is hidden.
It uses a placeholder account, so it works signed out.

Status: unit tested (preset table, warnings) and built; `--print-command` run for real locally (Temurin 17 download, warnings shown); not run in CI.
