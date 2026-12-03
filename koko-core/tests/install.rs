#![allow(clippy::unwrap_used)]
mod support;

use koko_core::install::{Endpoints, Installer};
use koko_core::instance::{Loader, LoaderKind};
use koko_core::Layout;
use koko_download::Downloader;
use sha1::{Digest, Sha1};

fn sha1(b: &[u8]) -> String {
    hex::encode(Sha1::digest(b))
}

#[tokio::test]
async fn installs_a_modern_version_with_fabric() {
    let srv = support::start().await;
    let b = srv.base.clone();
    let client = b"client-jar".to_vec();
    let lib = b"lib-jar".to_vec();
    let asset = b"sound".to_vec();
    let index = format!(
        r#"{{"objects":{{"minecraft/sounds/a.ogg":{{"hash":"{}","size":{}}}}}}}"#,
        sha1(&asset),
        asset.len()
    );
    let vjson = format!(
        r#"{{"id":"1.21.4","mainClass":"net.minecraft.client.main.Main","assets":"19","type":"release",
        "assetIndex":{{"id":"19","sha1":"{}","size":{},"url":"{b}/index19.json"}},
        "downloads":{{"client":{{"sha1":"{}","size":{},"url":"{b}/client.jar"}}}},
        "libraries":[{{"name":"org.x:lib:1","downloads":{{"artifact":{{"path":"org/x/lib/1/lib-1.jar","sha1":"{}","size":{},"url":"{b}/lib.jar"}}}}}}]}}"#,
        sha1(index.as_bytes()),
        index.len(),
        sha1(&client),
        client.len(),
        sha1(&lib),
        lib.len()
    );
    let manifest = format!(
        r#"{{"latest":{{"release":"1.21.4","snapshot":"1.21.4"}},"versions":[{{"id":"1.21.4","type":"release","url":"{b}/v1214.json","sha1":"{}","releaseTime":"2024-12-03T00:00:00+00:00"}}]}}"#,
        sha1(vjson.as_bytes())
    );
    srv.put("/manifest.json", manifest);
    srv.put("/v1214.json", vjson);
    srv.put("/client.jar", client);
    srv.put("/lib.jar", lib);
    srv.put("/index19.json", index);
    srv.put(
        &format!("/res/{}/{}", &sha1(&asset)[..2], sha1(&asset)),
        asset,
    );
    srv.put("/fabric/versions/loader/1.21.4", r#"[{"loader":{"version":"0.16.9","stable":true}},{"loader":{"version":"0.17.0-beta","stable":false}}]"#);
    srv.put(
        "/fabric/versions/loader/1.21.4/0.16.9/profile/json",
        r#"{"id":"fabric-loader-0.16.9-1.21.4","inheritsFrom":"1.21.4","mainClass":"net.fabricmc.loader.impl.launch.knot.KnotClient",
            "libraries":[{"name":"net.fabricmc:fabric-loader:0.16.9","url":"http://127.0.0.1:1/"}]}"#,
    );

    let dir = tempfile::tempdir().unwrap();
    let mut inst = Installer::new(
        Layout::new(dir.path()),
        Downloader::new(4, "koko-test").unwrap(),
    );
    inst.endpoints = Endpoints {
        manifest: format!("{b}/manifest.json"),
        resources: format!("{b}/res"),
        fabric_meta: format!("{b}/fabric"),
        quilt_meta: format!("{b}/quilt"),
        legacy_fabric_meta: format!("{b}/legacy"),
        babric_meta: format!("{b}/babric"),
    };

    let versions = inst
        .loader_versions(LoaderKind::Fabric, "1.21.4")
        .await
        .unwrap();
    assert_eq!(
        versions,
        vec![
            ("0.16.9".to_string(), true),
            ("0.17.0-beta".to_string(), false)
        ]
    );

    // The fabric library lives on a dead port, so install the vanilla part only and check the merge.
    let merged = inst
        .resolve(
            "1.21.4",
            &Loader {
                kind: LoaderKind::Fabric,
                version: "0.16.9".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(
        merged.main_class.as_deref(),
        Some("net.fabricmc.loader.impl.launch.knot.KnotClient")
    );
    assert_eq!(
        merged.libraries[0].name,
        "net.fabricmc:fabric-loader:0.16.9"
    );
    assert!(dir
        .path()
        .join("versions/fabric-loader-0.16.9-1.21.4/fabric-loader-0.16.9-1.21.4.json")
        .exists());

    let vanilla = inst.resolve("1.21.4", &Loader::default()).await.unwrap();
    let game = dir.path().join("game");
    let prepared = inst.install(vanilla, "1.21.4", &game, None).await.unwrap();
    assert_eq!(prepared.classpath.len(), 2);
    assert!(prepared.classpath.iter().all(|p| p.is_file()));
    assert!(prepared.legacy_assets_dir.is_none());
    let obj = dir.path().join(format!(
        "assets/objects/{}/{}",
        &sha1(b"sound")[..2],
        sha1(b"sound")
    ));
    assert_eq!(std::fs::read(obj).unwrap(), b"sound");

    // Second install downloads nothing new.
    let before = srv.hits.lock().unwrap().len();
    let v2 = inst.resolve("1.21.4", &Loader::default()).await.unwrap();
    inst.install(v2, "1.21.4", &game, None).await.unwrap();
    let after: Vec<String> = srv.hits.lock().unwrap()[before..].to_vec();
    assert!(
        after
            .iter()
            .all(|p| p == "/manifest.json" || p == "/v1214.json" || p == "/index19.json"),
        "unexpected refetch: {after:?}"
    );
}

#[tokio::test]
async fn offline_resolve_uses_the_cached_version_json() {
    let srv = support::start().await;
    let b = srv.base.clone();
    let vjson = r#"{"id":"1.12.2","mainClass":"m","assets":"1.12","libraries":[]}"#;
    srv.put("/manifest.json", format!(r#"{{"latest":{{"release":"1.12.2","snapshot":"1.12.2"}},"versions":[{{"id":"1.12.2","type":"release","url":"{b}/v.json","sha1":"{}","releaseTime":"x"}}]}}"#, sha1(vjson.as_bytes())));
    srv.put("/v.json", vjson);
    let dir = tempfile::tempdir().unwrap();
    let mut inst = Installer::new(
        Layout::new(dir.path()),
        Downloader::new(1, "koko-test").unwrap().with_attempts(1),
    );
    inst.endpoints.manifest = format!("{b}/manifest.json");
    inst.resolve("1.12.2", &Loader::default()).await.unwrap();
    // Server goes away: point at a closed port.
    inst.endpoints.manifest = "http://127.0.0.1:1/manifest.json".into();
    let v = inst.resolve("1.12.2", &Loader::default()).await.unwrap();
    assert_eq!(v.id, "1.12.2");
    assert!(inst.cached_manifest().is_some());
}
