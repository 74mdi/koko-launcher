#![allow(clippy::unwrap_used)]
mod support;

use koko_core::modrinth::Modrinth;
use koko_download::Downloader;

fn client(base: &str) -> Modrinth {
    let mut m = Modrinth::new(Downloader::new(1, "koko-test").unwrap());
    m.base = base.to_string();
    m
}

#[tokio::test]
async fn identify_returns_only_the_hashes_modrinth_knows() {
    let s = support::start().await;
    s.put(
        "/version_files",
        r#"{"aa11":{"id":"v1","project_id":"p1","version_number":"1.2.3","version_type":"release","name":"x","game_versions":["1.21.4"],"loaders":["fabric"],"files":[{"filename":"a.jar","primary":true,"url":"https://cdn.modrinth.com/a.jar","hashes":{"sha1":"aa11","sha512":"bb"},"size":9}],"dependencies":[]}}"#,
    );
    let got = client(&s.base)
        .identify(&["aa11".to_string(), "ff00".to_string()])
        .await
        .unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got["aa11"].version_number, "1.2.3");
    assert!(!got.contains_key("ff00"));
}

#[tokio::test]
async fn identify_reports_a_server_error_instead_of_saying_nothing_matched() {
    let s = support::start().await; // nothing registered: 404
    let e = client(&s.base).identify(&["aa11".to_string()]).await;
    assert!(e.is_err());
}

#[tokio::test]
async fn identify_with_no_hashes_makes_no_request() {
    let s = support::start().await;
    let got = client(&s.base).identify(&[]).await.unwrap();
    assert!(got.is_empty());
    assert!(s.hits.lock().unwrap().is_empty());
}
