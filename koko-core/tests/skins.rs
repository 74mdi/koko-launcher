#![allow(clippy::unwrap_used)]
mod support;

use koko_core::skins::{SkinApi, Variant};
use koko_download::Downloader;

fn api(base: &str) -> SkinApi {
    let mut a = SkinApi::new(Downloader::new(1, "koko-test").unwrap());
    a.base = format!("{base}/minecraft/profile");
    a
}

fn png64() -> Vec<u8> {
    let mut v = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13];
    v.extend_from_slice(b"IHDR");
    v.extend_from_slice(&64u32.to_be_bytes());
    v.extend_from_slice(&64u32.to_be_bytes());
    v
}

#[tokio::test]
async fn reads_the_profile_and_changes_skin_and_cape() {
    let s = support::start().await;
    s.put(
        "/minecraft/profile",
        r#"{"id":"1","name":"Notch","skins":[{"id":"s","state":"ACTIVE","variant":"CLASSIC","url":"u"}],"capes":[{"id":"c1","state":"INACTIVE","alias":"Cape"}]}"#,
    );
    s.put("/minecraft/profile/skins", "{}");
    s.put("/minecraft/profile/capes/active", "{}");
    let a = api(&s.base);
    let p = a.profile("tok").await.unwrap();
    assert_eq!(p.name, "Notch");
    assert!(p.active_cape().is_none());
    a.set_skin_png("tok", Variant::Slim, &png64())
        .await
        .unwrap();
    a.set_cape("tok", "c1").await.unwrap();
    a.hide_cape("tok").await.unwrap();
    let hits = s.hits.lock().unwrap().clone();
    assert!(hits.contains(&"/minecraft/profile/skins".to_string()));
    assert_eq!(
        hits.iter()
            .filter(|h| *h == "/minecraft/profile/capes/active")
            .count(),
        2
    );
}

#[tokio::test]
async fn a_bad_png_never_reaches_the_server() {
    let s = support::start().await;
    s.put("/minecraft/profile/skins", "{}");
    let e = api(&s.base)
        .set_skin_png("tok", Variant::Classic, b"not a png at all, sorry")
        .await;
    assert!(e.is_err());
    assert!(s.hits.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_refused_token_says_to_sign_in_again() {
    let s = support::start().await; // 404 for everything
    let e = api(&s.base).profile("tok").await.unwrap_err().to_string();
    assert!(e.contains("http 404"), "{e}");
}
