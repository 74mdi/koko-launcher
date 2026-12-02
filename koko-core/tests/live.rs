#![allow(clippy::unwrap_used)]
//! Runs against the real Mojang and Fabric servers. `cargo test -p koko-core --test live -- --ignored`

use koko_core::install::Installer;
use koko_core::instance::{Loader, LoaderKind};
use koko_core::Layout;
use koko_download::Downloader;
use koko_meta::Env;

#[tokio::test]
#[ignore = "needs the network"]
async fn real_versions_parse_and_resolve() {
    let dir = tempfile::tempdir().unwrap();
    let inst = Installer::new(
        Layout::new(dir.path()),
        Downloader::new(8, "koko-launcher-test").unwrap(),
    );
    let m = inst.manifest().await.unwrap();
    println!(
        "manifest: {} versions, latest release {}",
        m.versions.len(),
        m.latest.release
    );
    assert!(m.versions.len() > 500);
    let env = Env::current();
    for id in [
        m.latest.release.as_str(),
        "1.21.4",
        "1.16.5",
        "1.12.2",
        "1.8.9",
        "1.7.10",
        "b1.7.3",
    ] {
        let v = inst.resolve(id, &Loader::default()).await.unwrap();
        let cp = v.classpath_files(&env).unwrap();
        let nat = v.natives_files(&env).unwrap();
        println!(
            "{id}: java {} main {:?} libs {} natives {} legacy_args {}",
            v.required_java(),
            v.main_class,
            cp.len(),
            nat.len(),
            v.minecraft_arguments.is_some()
        );
        assert!(v.main_class.is_some());
        assert!(v.downloads.client.is_some());
    }
    let fabric = inst
        .loader_versions(LoaderKind::Fabric, "1.21.4")
        .await
        .unwrap();
    println!("fabric loaders for 1.21.4: {}", fabric.len());
    let (ver, _) = fabric.iter().find(|(_, stable)| *stable).cloned().unwrap();
    let merged = inst
        .resolve(
            "1.21.4",
            &Loader {
                kind: LoaderKind::Fabric,
                version: ver,
            },
        )
        .await
        .unwrap();
    println!(
        "fabric merged main class {:?}, {} libs",
        merged.main_class,
        merged.libraries.len()
    );
    let quilt = inst
        .loader_versions(LoaderKind::Quilt, "1.21.4")
        .await
        .unwrap();
    println!("quilt loaders for 1.21.4: {}", quilt.len());
}

#[tokio::test]
#[ignore = "needs the network"]
async fn real_modrinth_search_and_dependencies() {
    use koko_core::modrinth::Modrinth;
    let m = Modrinth::new(
        Downloader::new(
            4,
            "koko-launcher-test (https://github.com/74mdi/koko-launcher)",
        )
        .unwrap(),
    );
    let r = m
        .search("sodium", "mod", Some("fabric"), Some("1.21.4"), 0, 5)
        .await
        .unwrap();
    println!(
        "search: {} total, first {:?}",
        r.total_hits,
        r.hits.first().map(|h| &h.title)
    );
    assert!(r.hits.iter().any(|h| h.slug == "sodium"));
    let plan = m
        .plan_install("iris", "fabric", "1.21.4", &Default::default())
        .await
        .unwrap();
    for p in &plan {
        println!("plan: {} dep={} {}", p.filename, p.is_dependency, p.url);
    }
    assert!(plan.iter().any(|p| p.is_dependency), "iris requires sodium");
    let sha1s: Vec<String> = plan.iter().map(|p| p.sha1.clone()).collect();
    let up = m.updates(&sha1s, "fabric", "1.21.4").await.unwrap();
    println!("updates for freshly planned files: {}", up.len());
}

#[tokio::test]
#[ignore = "needs the network"]
async fn real_server_ping() {
    let st = koko_core::servers::ping("mc.hypixel.net", std::time::Duration::from_secs(10))
        .await
        .unwrap();
    println!(
        "hypixel: {:?} {} {}/{} {}ms",
        st.motd, st.version, st.online, st.max, st.ping_ms
    );
    assert!(st.max > 0);
}

/// Pending: needs a CurseForge API key from the owner. Run with
/// `KOKO_CURSEFORGE_KEY=... cargo test -p koko-core --test live -- --ignored curseforge`.
#[tokio::test]
#[ignore = "needs a CurseForge API key (pending)"]
async fn curseforge_search_and_plan() {
    let key = std::env::var("KOKO_CURSEFORGE_KEY").unwrap();
    let dl = koko_download::Downloader::new(4, "koko-launcher-test").unwrap();
    let cf = koko_core::curseforge::CurseForge::new(dl, &key).unwrap();
    let hits = cf
        .search("jade", koko_core::LoaderKind::Fabric, Some("1.21.4"))
        .await
        .unwrap();
    assert!(!hits.is_empty());
    let plan = cf
        .plan_install(
            hits[0].id,
            koko_core::LoaderKind::Fabric,
            "1.21.4",
            &Default::default(),
        )
        .await
        .unwrap();
    assert!(!plan.is_empty());
}
