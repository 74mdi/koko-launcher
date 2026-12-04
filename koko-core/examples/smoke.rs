#![allow(clippy::unwrap_used)]
//! Installs a version for real and starts it with a fake account, to prove the command line is right.
//! `cargo run -p koko-core --example smoke -- <mc-version> [data-dir]`
//! The fake token means the game cannot join servers, and with no display it stops at window creation.

use koko_core::install::Installer;
use koko_core::instance::{Instance, InstanceConfig, Loader};
use koko_core::{launcher, Layout};
use koko_download::Downloader;
use koko_launch::{Account, Event};
use std::sync::Arc;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let mut args = std::env::args().skip(1);
    let ver = args.next().unwrap_or_else(|| "1.21.4".into());
    let root = args.next().unwrap_or_else(|| "/tmp/koko-smoke".into());
    let layout = Layout::new(&root);
    let dl = Downloader::new(12, "koko-launcher-smoke").unwrap();
    let installer = Installer::new(layout.clone(), dl);
    // SMOKE_LOADER=fabric|quilt|forge|neoforge picks the newest stable build of that loader.
    let loader = match std::env::var("SMOKE_LOADER").ok().as_deref() {
        Some(name) => {
            let kind = match name {
                "fabric" => koko_core::LoaderKind::Fabric,
                "quilt" => koko_core::LoaderKind::Quilt,
                "forge" => koko_core::LoaderKind::Forge,
                "neoforge" => koko_core::LoaderKind::Neoforge,
                "legacyfabric" => koko_core::LoaderKind::LegacyFabric,
                "babric" => koko_core::LoaderKind::Babric,
                other => panic!("unknown loader {other}"),
            };
            // SMOKE_LOADER_VERSION pins an exact loader build; otherwise the
            // newest stable one is used.
            let version = match std::env::var("SMOKE_LOADER_VERSION").ok().as_deref() {
                // OLDEST = oldest stable build for this MC version,
                // RECOMMENDED = newest stable (Forge marks its promoted build stable).
                Some(pin) if pin == "OLDEST" || pin == "RECOMMENDED" => {
                    let v = installer.loader_versions(kind, &ver).await.unwrap();
                    let pick = if pin == "OLDEST" {
                        v.iter().rev().find(|(_, st)| *st).or_else(|| v.last())
                    } else {
                        v.iter().find(|(_, st)| *st).or_else(|| v.first())
                    };
                    pick.expect("no loader builds for this version").0.clone()
                }
                Some(pin) if !pin.is_empty() => pin.to_string(),
                _ => {
                    let v = installer.loader_versions(kind, &ver).await.unwrap();
                    v.iter().find(|(_, st)| *st).unwrap_or(&v[0]).0.clone()
                }
            };
            eprintln!("loader {name} {version}");
            Loader { kind, version }
        }
        None => Loader::default(),
    };
    let inst = if let Ok(name) = std::env::var("SMOKE_INSTANCE") {
        // Launch an existing instance by name (e.g. an imported modpack), with
        // its own MC version and loader. Memory is still capped for the QA box.
        let i = Instance::list(&layout.instances())
            .into_iter()
            .flatten()
            .find(|i| {
                i.config.name == name
                    || i.dir.file_name().and_then(|n| n.to_str()) == Some(name.as_str())
            })
            .unwrap_or_else(|| panic!("no instance named {name}"));
        let mut i = i;
        // SMOKE_MEM_MB overrides the cap here too (big packs get a last
        // memory-tuned solo retry before they become environmental KNOWN ISSUES).
        let mem: u32 = std::env::var("SMOKE_MEM_MB")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1024);
        i.config.max_mem_mb = Some(mem);
        i
    } else {
        let mut cfg = InstanceConfig::new("smoke", &ver, loader);
        // 512MB default keeps two parallel lanes inside the QA box's 2GB;
        // SMOKE_MEM_MB raises the cap for serial retries of OOM failures.
        let mem: u32 = std::env::var("SMOKE_MEM_MB")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(512);
        cfg.max_mem_mb = Some(mem);
        let mut i = match Instance::list(&layout.instances())
            .into_iter()
            .flatten()
            .find(|i| i.config.mc_version == ver && i.config.loader.kind == cfg.loader.kind)
        {
            Some(i) => i,
            None => Instance::create(&layout.instances(), cfg).unwrap(),
        };
        // The override applies to reused instances too: a sweep-created
        // 512MB instance must not pin a later 1024MB retry.
        i.config.max_mem_mb = Some(mem);
        i
    };
    let account = Account {
        name: "Smoke".into(),
        uuid: "00000000-0000-0000-0000-000000000000".into(),
        access_token: "fake-token".into(),
        xuid: "0".into(),
        client_id: "x".into(),
    };
    let last = Arc::new(std::sync::Mutex::new(0usize));
    let l2 = last.clone();
    let cb: koko_download::OnProgress = Arc::new(move |p| {
        let mut l = l2.lock().unwrap();
        if p.files_done / 200 != *l {
            *l = p.files_done / 200;
            eprintln!("downloaded {}/{} files", p.files_done, p.files_total);
        }
    });
    let ready = launcher::prepare(&layout, &installer, &inst, account, None, Some(cb))
        .await
        .unwrap();
    eprintln!(
        "java: {} ({})",
        ready.java.path.display(),
        ready.java.version
    );
    let full_cmd = ready.command.display_redacted("fake-token");
    if let Ok(p) = std::env::var("SMOKE_CMD_FILE") {
        let _ = std::fs::write(p, &full_cmd);
    }
    eprintln!("{}", full_cmd.chars().take(400).collect::<String>());
    let (tx, mut rx) = mpsc::unbounded_channel();
    let p = koko_launch::spawn(&ready.command, &ready.env, tx).unwrap();
    let mut log = String::new();
    let secs: u64 = std::env::var("SMOKE_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(40);
    let deadline = tokio::time::sleep(std::time::Duration::from_secs(secs));
    tokio::pin!(deadline);
    loop {
        tokio::select! {
            e = rx.recv() => match e {
                Some(Event::Line { text, .. }) => { println!("{text}"); log.push_str(&text); log.push('\n'); }
                Some(Event::Exited { code }) => { println!("exited: {code:?}"); break; }
                None => break,
            },
            _ = &mut deadline => {
                println!("still running after {secs}s, stopping");
                p.stop(std::time::Duration::from_secs(5)).await;
                break;
            }
        }
    }
    for h in koko_launch::analyze(&log) {
        println!("crash hint: {} - {}", h.title, h.advice);
    }
}
