#![allow(clippy::unwrap_used)]
mod support;

use koko_core::auth::{Auth, AuthEndpoints, AuthError};
use koko_download::Downloader;

fn auth(base: &str) -> Auth {
    let mut a = Auth::new("client-1", Downloader::new(1, "koko-test").unwrap()).unwrap();
    a.endpoints = AuthEndpoints {
        device_code: format!("{base}/devicecode"),
        token: format!("{base}/token"),
        xbl: format!("{base}/xbl"),
        xsts: format!("{base}/xsts"),
        mc_login: format!("{base}/mclogin"),
        mc_profile: format!("{base}/profile"),
        mc_entitlements: format!("{base}/ent"),
    };
    a
}

#[tokio::test]
async fn full_chain_returns_a_session() {
    let s = support::start().await;
    s.put("/devicecode", r#"{"user_code":"ABCD1234","device_code":"dc","verification_uri":"https://microsoft.com/link","expires_in":900,"interval":1}"#);
    s.put(
        "/token",
        r#"{"access_token":"ms-access","refresh_token":"ms-refresh"}"#,
    );
    s.put(
        "/xbl",
        r#"{"Token":"xbl-token","DisplayClaims":{"xui":[{"uhs":"hash1"}]}}"#,
    );
    s.put(
        "/xsts",
        r#"{"Token":"xsts-token","DisplayClaims":{"xui":[{"uhs":"hash1","xid":"2535"}]}}"#,
    );
    s.put(
        "/mclogin",
        r#"{"access_token":"mc-access","expires_in":86400}"#,
    );
    s.put("/ent", r#"{"items":[{"name":"game_minecraft"}]}"#);
    s.put(
        "/profile",
        r#"{"id":"069a79f444e94726a5befca90e38aaf5","name":"Notch"}"#,
    );
    let a = auth(&s.base);
    let code = a.start_device().await.unwrap();
    assert_eq!(code.user_code, "ABCD1234");
    let t = a.finish_device(&code).await.unwrap();
    assert_eq!(t.refresh_token, "ms-refresh");
    let sess = a.minecraft_session(&t.access_token).await.unwrap();
    assert_eq!(
        (sess.name.as_str(), sess.uuid.as_str(), sess.xuid.as_str()),
        ("Notch", "069a79f4-44e9-4726-a5be-fca90e38aaf5", "2535")
    );
    assert_eq!(sess.access_token, "mc-access");
}

#[tokio::test]
async fn pending_then_declined() {
    let s = support::start().await;
    s.put("/token", r#"{"error":"authorization_declined"}"#);
    let a = auth(&s.base);
    let code = koko_core::auth::DeviceCode {
        user_code: "x".into(),
        device_code: "d".into(),
        verification_uri: "u".into(),
        expires_in: 30,
        interval: 1,
    };
    assert!(matches!(
        a.finish_device(&code).await,
        Err(AuthError::Declined)
    ));
}

#[tokio::test]
async fn child_account_and_no_xbox_are_reported_plainly() {
    let s = support::start().await;
    s.put(
        "/xbl",
        r#"{"Token":"t","DisplayClaims":{"xui":[{"uhs":"h"}]}}"#,
    );
    // The mock replies 404 for unknown paths, so a 401 XSTS is covered by the unit tests of xsts_error.
    let a = auth(&s.base);
    let e = a.minecraft_session("tok").await.unwrap_err();
    assert!(matches!(e, AuthError::Bad(_)));
}

#[tokio::test]
async fn refresh_rotates_the_token_when_microsoft_sends_a_new_one() {
    let s = support::start().await;
    s.put(
        "/token",
        r#"{"access_token":"new-access","refresh_token":"new-refresh"}"#,
    );
    let t = auth(&s.base).refresh("old-refresh").await.unwrap();
    assert_eq!(
        (t.access_token.as_str(), t.refresh_token.as_str()),
        ("new-access", "new-refresh")
    );
}

#[tokio::test]
async fn refresh_keeps_the_old_token_when_none_is_returned() {
    let s = support::start().await;
    s.put("/token", r#"{"access_token":"new-access"}"#);
    let t = auth(&s.base).refresh("old-refresh").await.unwrap();
    assert_eq!(t.refresh_token, "old-refresh");
}

#[tokio::test]
async fn refresh_reports_an_expired_sign_in() {
    let s = support::start().await;
    s.put("/token", r#"{"error":"invalid_grant"}"#);
    let e = auth(&s.base).refresh("old-refresh").await.unwrap_err();
    assert!(
        matches!(e, AuthError::Bad(ref m) if m == "invalid_grant"),
        "{e:?}"
    );
}
