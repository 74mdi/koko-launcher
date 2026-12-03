# Java runtime manager

`koko java-runtime list|install|remove|use` (`list --json`).

- `install temurin|zulu|graalvm MAJOR` downloads into `java/<vendor>-<major>`. Every archive is checked against the vendor's SHA-256 and is refused without one. Temurin and Zulu are JREs; GraalVM is a full JDK from Oracle and exists for Java 17 and newer only.
- `list` shows disk use per runtime and which instances use it; "unused" ones are safe to remove. `remove` refuses a runtime an instance points at unless `--force`.
- `use <instance> <id>` sets the instance's Java; `use <instance> auto` goes back to automatic choice.
- The older `koko java` still lists every Java Koko can find.

Tested for real on Linux x86_64: Zulu 17, GraalVM 21 and Temurin 17 downloaded, checksum verified, started, listed and removed. This found two problems that are fixed: Azul's list answer has no checksum (Koko reads the package page) and its size field is slightly wrong (Koko trusts the SHA-256 only). Unit tested: listing, in-use refusal. Not tested: `use` through the CLI with a real instance, Windows and macOS downloads, Zulu/GraalVM on arm64.
