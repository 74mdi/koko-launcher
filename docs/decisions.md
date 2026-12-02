# Decisions

## 001: No offline accounts

The first spec asked for offline (no login) accounts as the headline feature. The author dropped that before work started, so Microsoft sign-in is the only way to get an account. Launch needs a real Minecraft profile and token. Instances, mods, Java and the rest work without signing in, only Play needs an account.

## 002: One CPU build host, CI as the compiler for the UI

The author's build host has one core and 1 GB of RAM. Library crates are built and tested there. The iced client is only compiled by CI, so UI code is **compile-only** until someone launches it.

## 003: Rust edition 2021, MSRV 1.89

Same as Kokofeed, so the toolchains match. Lints deny `unwrap`, `expect` and `panic` outside tests.
