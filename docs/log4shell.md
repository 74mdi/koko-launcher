# Log4Shell protection for old versions

Minecraft before 1.18.1 ships a vulnerable log4j (CVE-2021-44228). On every launch Koko checks the log4j-core version in the
resolved version json and, when it is older than 2.17.1:
- adds `-Dlog4j2.formatMsgNoLookups=true` (works from log4j 2.10; older gets `-Dlog4j.formatMsgNoLookups=true` too);
- for log4j before 2.10 (1.7 to 1.16 vanilla) downloads Mojang's fixed logging config
  (`log4j2_17-111.xml` or `log4j2_112-116.xml`, sha1 checked) and uses it instead of the stock config, which prints `%msg`
  without `{nolookups}`.
A failed download does not stop the launch; the flags still apply.

Also fixed: Forge profiles carry an empty `logging: {}` that hid Mojang's logging config; the vanilla one is now kept.

Status: unit tested (version compare, flag and config choice); command lines checked for real with Forge 1.7.10, 1.12.2, 1.16.5
and vanilla 1.20.4. The game was not started with the config. Not done: LWJGL arm64 replacement for old versions, system GLFW/Wayland option.

## System GLFW / OpenAL (Linux)
`koko launch-options NAME --system-glfw on --system-openal on` points LWJGL at the system `libglfw.so.3` / `libopenal.so.1`
(`-Dorg.lwjgl.glfw.libname`, `-Dorg.lwjgl.openal.libname`). This is the usual fix for Wayland and arm64 on old versions, whose
bundled GLFW has no Wayland or arm64 build. When the library is not found a note is printed and the bundled one is used.
Tested: unit test, real command line (OpenAL found here, GLFW not installed so the note showed). Not tested: running the game with it.
Legacy asset layouts (virtual and resources) were already handled by the installer.
