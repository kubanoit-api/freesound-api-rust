#[allow(dead_code)]
mod support;

use freesound_api::{OAuth, Pkce};
use support::{header, ok, serve_full};

const TOKENS: &str = r#"{
  "access_token": "64c64660ceed813476b314f52136d9698e075622",
  "scope": "read write",
  "expires_in": 86399,
  "refresh_token": "0354489231f6a874331aer4927569297c7fea4d5"
}"#;

#[test]
fn pkce_challenge_follows_rfc_7636() {
    let pkce = Pkce::new("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk");
    assert_eq!(
        pkce.challenge,
        "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    );
}

#[test]
fn generated_verifier_is_valid() {
    let pkce = Pkce::generate().unwrap();
    assert_eq!(pkce.verifier.len(), 64);
    assert!(
        pkce.verifier
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-._~".contains(&byte))
    );
    assert_eq!(pkce, Pkce::new(pkce.verifier.clone()));
    assert_ne!(pkce.verifier, Pkce::generate().unwrap().verifier);
}

#[test]
fn authorization_url_carries_pkce() {
    let oauth = OAuth::new("ID", "SECRET").unwrap();
    let pkce = Pkce::new("verifier");
    assert_eq!(
        oauth.authorization_url(&pkce, false),
        format!(
            "https://freesound.org/apiv2/oauth2/authorize/?client_id=ID&response_type=code&code_challenge={}&code_challenge_method=S256",
            pkce.challenge
        )
    );
    assert!(
        oauth
            .authorization_url(&pkce, true)
            .starts_with("https://freesound.org/apiv2/oauth2/logout_and_authorize/?")
    );
}

#[tokio::test]
async fn exchange_code_posts_verifier_and_parses_tokens() {
    let (base_url, server) = serve_full(vec![ok(TOKENS)]).await;
    let oauth = OAuth::new("ID", "SECRET").unwrap().with_base_url(&base_url);
    let pkce = Pkce::new("verifier");
    let tokens = oauth.exchange_code("CODE", &pkce).await.unwrap();

    let requests = server.await.unwrap();
    assert!(
        requests[0]
            .head
            .starts_with("POST /apiv2/oauth2/access_token/ ")
    );
    assert_eq!(
        header(&requests[0].head, "content-type").unwrap(),
        "application/x-www-form-urlencoded"
    );
    assert_eq!(
        requests[0].body,
        "client_id=ID&client_secret=SECRET&grant_type=authorization_code&code=CODE&code_verifier=verifier"
    );
    assert_eq!(
        tokens.access_token,
        "64c64660ceed813476b314f52136d9698e075622"
    );
    assert_eq!(
        tokens.refresh_token.as_deref(),
        Some("0354489231f6a874331aer4927569297c7fea4d5")
    );
    assert_eq!(tokens.scope.as_deref(), Some("read write"));
    assert_eq!(tokens.expires_in, Some(86399));
    assert_eq!(tokens.token_type, None);
}

#[tokio::test]
async fn refresh_posts_refresh_token() {
    let (base_url, server) = serve_full(vec![ok(TOKENS)]).await;
    let oauth = OAuth::new("ID", "SECRET").unwrap().with_base_url(&base_url);
    oauth.refresh("REFRESH").await.unwrap();

    let requests = server.await.unwrap();
    assert_eq!(
        requests[0].body,
        "client_id=ID&client_secret=SECRET&grant_type=refresh_token&refresh_token=REFRESH"
    );
}

#[tokio::test]
async fn invalid_grant_is_reported_with_description() {
    let (base_url, server) = serve_full(vec![(
        "400 Bad Request",
        r#"{"error":"invalid_grant","error_description":"Invalid code"}"#.to_string(),
    )])
    .await;
    let oauth = OAuth::new("ID", "SECRET").unwrap().with_base_url(&base_url);
    let error = oauth
        .exchange_code("USED", &Pkce::new("verifier"))
        .await
        .unwrap_err();

    assert_eq!(error.status(), Some(400));
    assert_eq!(error.api_error().unwrap().detail_text(), "Invalid code");
    assert!(error.to_string().contains("400 Invalid code"));
    drop(server.await);
}

#[tokio::test]
async fn detail_shaped_oauth_error_is_kept() {
    let (base_url, server) = serve_full(vec![(
        "401 Unauthorized",
        r#"{"detail":"invalid_client"}"#.to_string(),
    )])
    .await;
    let oauth = OAuth::new("ID", "SECRET").unwrap().with_base_url(&base_url);
    let error = oauth.refresh("REFRESH").await.unwrap_err();

    assert!(error.is_unauthorized());
    assert_eq!(error.api_error().unwrap().detail_text(), "invalid_client");
    drop(server.await);
}
