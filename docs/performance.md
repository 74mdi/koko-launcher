# Performance budgets

- cold start under 300 ms
- idle memory under 120 MB

`scripts/bench.sh` measures CLI start time. The window needs a display, so measure it under a virtual one:

```
xvfb-run -a sh -c 'target/release/koko-launcher & p=$!; sleep 5; grep VmRSS /proc/$p/status; kill $p'
```

Status: not yet measured on a release build. The window uses the tiny-skia CPU renderer to keep idle memory low.

## Measured (release build, Xvfb, software renderer)

Build: `cargo build --release -p koko-client` (fat LTO, opt-level s), 12.5 MB binary. Host: 1 vCPU Linux sandbox, Xvfb, tiny-skia renderer, one demo instance. Script: the loop in `scripts/bench.sh` style, 3 runs.

| metric | budget | measured |
| --- | --- | --- |
| window mapped (process start to X window exists) | cold start < 300 ms | 19 to 21 ms |
| RSS 8 s after start, idle | < 120 MB | 22.3 to 22.8 MB |

Caveats: "window mapped" is when the X window appears, not the first painted frame, so it understates real cold start. Not measured on Windows or macOS, a real GPU, or with a large instance list. Treat these as a lower bound until a first-paint measurement is added.
