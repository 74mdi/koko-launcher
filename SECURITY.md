# Security

Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.

## Report a problem

Open a private security advisory on GitHub (Security tab of https://github.com/74mdi/koko-launcher, "Report a vulnerability"). Please do not post exploit details in a public issue. This is a one-person project, so expect a reply within about a week.

## What the launcher does

- Downloads game files only from official endpoints (Mojang, Fabric, Quilt, Forge, NeoForged, Modrinth, CurseForge, Adoptium) and checks SHA1, SHA256 or SHA512 where the source provides one.
- Rejects zip entries with `..` or absolute paths when unpacking packs and natives.
- Caps pack unpacking at 8 GiB.
- Signs in with Microsoft using the device code flow. No offline accounts.

## What it does not do yet

- Release builds are not code-signed and have no Sigstore signature or SBOM yet.
- No fuzzing, `cargo audit` gate or OS keychain storage is in place. Tokens are stored by the launcher's own account store.
- Plugins do not exist yet, so there is no sandbox to audit.
