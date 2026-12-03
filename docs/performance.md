# Performance budgets and how to measure them

Budgets that must never regress (from the project brief):

| budget | limit |
| --- | --- |
| cold start to first window | < 300 ms |
| idle RSS (UI) | < 120 MB |
| idle RSS (CLI) | < 40 MB |
| game start when cached | < 2 s |
| release artifact | < 25 MB compressed |

## Measured 2026-12-03

Debug build on a Linux x86_64 sandbox (Xvfb for the UI). Debug numbers are the
unfavorable case; release builds start at least as fast.

| measurement | result | budget |
| --- | --- | --- |
| `koko --version` wall time | 1-5 ms | n/a |
| `koko list` wall time | ~1 ms | n/a |
| `koko list` peak RSS (wait4 ru_maxrss) | 6.0 MB | < 40 MB ok |
| UI idle RSS after 10 s (/proc VmRSS) | ~51 MB | < 120 MB ok |
| UI window visible after start | ~12 ms | < 300 ms ok |
| v0.1.2 tarball size | see SHA256SUMS/release page | < 25 MB ok |
| game start when cached | not measured (needs a real game launch) | < 2 s |

## How to measure

CLI time: `S=$(date +%s%N); ./koko list; E=$(date +%s%N); echo $(( (E-S)/1000000 )) ms`

CLI peak RSS (no /usr/bin/time needed):

```sh
python3 - <<'EOF'
import os
pid = os.fork()
if pid == 0:
    os.execv("./koko", ["./koko", "list"])
_, status, ru = os.wait4(pid, 0)
print("%.1f MB" % (ru.ru_maxrss / 1024))
EOF
```

UI idle RSS: start the app, wait a few seconds, `grep VmRSS /proc/<pid>/status`.

Window-visible time: launch, poll `xdotool search --pid <pid> --name Koko` until
a window appears.

Game start time: launch an installed instance with everything already
downloaded and time until the game window appears. Not automated; needs a real
Minecraft install.

## What the code does for the budgets

- The CLI does no network work unless the subcommand needs it, so `list`,
  `doctor` (local checks), `mods list` and friends start in milliseconds.
- The UI loads instance metadata from small local files at boot and starts the
  version-manifest fetch after the first frame as a task.
- Console output is capped (`LOG_LIMIT` lines); long logs are read from disk
  in bounded tails, not loaded whole.
- Thumbnails are decoded once and cached in memory at display size.
- Downloads verify against the manifest hashes, so unchanged files are not
  re-downloaded; completed files are not re-hashed on later launches.

## Not done yet

- criterion benchmarks and a CI regression gate (> 20% vs last release).
- Measured game-start time on real hardware.
- RSS/time numbers on Windows and macOS.
