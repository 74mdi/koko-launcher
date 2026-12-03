# Decisions

## 001: Offline profiles are first-class (changed 2026-12-03)

The first spec asked for offline accounts, then the author dropped them, then on 2026-12-03 he reversed that: offline profiles must work on a fresh install with no Microsoft account and no network, next to Microsoft accounts. Microsoft sign-in stays optional and is what online-mode servers and Realms need. Still out of scope by his rule: Ely.by, authlib-injector and skin servers.

## 002: One CPU build host, CI as the compiler for the UI

The author's build host has one core and 1 GB of RAM. Library crates are built and tested there. The iced client is only compiled by CI, so UI code is **compile-only** until someone launches it.

## 003: Rust edition 2021, MSRV 1.89

Same as Kokofeed, so the toolchains match. Lints deny `unwrap`, `expect` and `panic` outside tests.
