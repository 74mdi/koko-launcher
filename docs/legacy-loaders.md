# Legacy loaders and old Forge

`koko create NAME --mc VERSION --loader legacy-fabric|babric|liteloader|forge`

- **Legacy Fabric** (MC 1.3 to 1.13) and **Babric** (Beta 1.7.3): same Fabric meta flow, other meta servers
  (meta.legacyfabric.net, meta.babric.glass-launcher.net).
- **LiteLoader** (1.5.2 to 1.12.2): version list from dl.liteloader.com, jar from the project's snapshot maven,
  started through launchwrapper with the LiteLoader tweaker.
- **Old Forge** (1.7.x to 1.11): installer URLs with the doubled MC suffix are tried; these installers cannot run
  headless, so Koko reads `install_profile.json` itself and takes the Forge jar from inside the installer.
- Java is picked per version (Java 8 for all of the above) and a managed Temurin is downloaded if none fits.
- Downloader fix found on the way: a failed batch no longer cancels every later download on the same downloader.

Status: command lines built for real (print-command) for Legacy Fabric 1.8.9, Babric b1.7.3, LiteLoader 1.12.2,
Forge 1.7.10 / 1.12.2 / 1.16.5. None of these were started: the sandbox has no display. NeoForge snapshots: not done.
Modrinth mod search for these loaders uses the `fabric` / `liteloader` filter (not verified per project).
