# Optimized profile

`koko optimize INSTANCE [--dry-run] [--jvm-preset balanced] [--json]` installs the performance mods for the instance's loader
and Minecraft version from Modrinth (Fabric/Quilt: Sodium, Lithium, FerriteCore, ModernFix, ImmediatelyFast, EntityCulling,
Krypton, Dynamic FPS; Forge/NeoForge: Embeddium, FerriteCore, ModernFix, ImmediatelyFast, EntityCulling). Required dependencies
come along (Fabric API for Fabric). Mods with no build for that version are skipped with the reason; files already present are kept.
`koko optimize-list LOADER [--add SLUG] [--remove SLUG] [--reset]` edits the list (saved in `optimize.json` in the data folder).

Tested for real: Fabric 1.20.4 (all 8 mods plus Fabric API downloaded and listed), re-run says "have", old Forge 1.7.10 installed
two mods the list resolved to. Not tested: starting the game with these mods; Quilt, Forge 1.20+, NeoForge. No GUI button yet.
