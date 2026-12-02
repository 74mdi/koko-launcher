# Performance budgets

- cold start under 300 ms
- idle memory under 120 MB

`scripts/bench.sh` measures CLI start time. The window needs a display, so measure it under a virtual one:

```
xvfb-run -a sh -c 'target/release/koko-launcher & p=$!; sleep 5; grep VmRSS /proc/$p/status; kill $p'
```

Status: not yet measured on a release build. The window uses the tiny-skia CPU renderer to keep idle memory low.
