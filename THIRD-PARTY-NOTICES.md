# Third-party notices

Koko Launcher itself is MIT-licensed (see LICENSE). The Linux packages
(tarball, deb, rpm, AppImage) also ship one third-party component as its
own separate program:

## mcpelauncher

- Project: mcpelauncher by the minecraft-linux authors
- License: GNU General Public License v3.0 (GPLv3)
- Source code: https://github.com/minecraft-linux/mcpelauncher-manifest
- Build shipped: the project's official AppImage build `v1.1.1-802` from
  https://github.com/minecraft-linux/appimage-builder/releases, extracted
  (so it runs without FUSE). Its binaries are unmodified; Koko only deletes
  the parts it never runs (the Qt window `mcpelauncher-ui-qt`, `msa-ui-qt`,
  the web engine and the Qt libraries) and keeps `mcpelauncher-client`,
  `mcpelauncher-client32`, `mcpelauncher-extract` and `msa-daemon`.

Koko does not contain, link against or modify mcpelauncher's code. Koko
only starts the headless `mcpelauncher-client` as a separate program when
you press play on a Bedrock instance, and runs `mcpelauncher-extract` once
on the Minecraft: Bedrock APK you supply from your own purchase. Koko does
not download the game and cannot do Google Play or Xbox Live sign-in.

The full GPLv3 text is at https://www.gnu.org/licenses/gpl-3.0.txt and in
the source repository linked above. Corresponding source for the shipped
build is the `v1.1.1-802` tag of the appimage-builder repository and the
mcpelauncher-manifest revision it packages, both linked above.
