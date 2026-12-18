#[allow(dead_code)]
mod support;

use freesound_api::Client;
use support::{client, header, ok, serve, target};

const USER: &str = r#"{
  "url": "https://freesound.org/people/reinsamba/",
  "username": "reinsamba",
  "about": "I record sounds",
  "home_page": "https://example.org/",
  "avatar": {
    "small": "https://cdn.freesound.org/displays/1/small.jpg",
    "medium": "https://cdn.freesound.org/displays/1/medium.jpg",
    "large": "https://cdn.freesound.org/displays/1/large.jpg"
  },
  "date_joined": "2008-08-07T17:39:00.123456+01:00",
  "num_sounds": "128",
  "sounds": "https://freesound.org/apiv2/users/reinsamba/sounds/",
  "num_packs": 4.0,
  "packs": "https://freesound.org/apiv2/users/reinsamba/packs/",
  "num_posts": 12,
  "num_comments": 300
}"#;

const ME: &str = r#"{
  "url": "https://freesound.org/people/me/",
  "username": "me",
  "about": null,
  "home_page": null,
  "avatar": {"small": null, "medium": null, "large": null},
  "date_joined": "2020-01-01T00:00:00",
  "num_sounds": 0,
  "sounds": "https://freesound.org/apiv2/users/me/sounds/",
  "num_packs": 0,
  "packs": "https://freesound.org/apiv2/users/me/packs/",
  "num_posts": 0,
  "num_comments": 0,
  "email": "me@example.org",
  "unique_id": "123456"
}"#;

const PACK: &str = r#"{
  "id": 9678,
  "url": "https://freesound.org/people/reinsamba/packs/9678/",
  "description": "Field recordings",
  "created": "2010-03-18T15:47:15.543",
  "name": "Field recordings",
  "username": "reinsamba",
  "num_sounds": 10,
  "sounds": "https://freesound.org/apiv2/packs/9678/sounds/",
  "num_downloads": 234
}"#;

fn pack_page() -> String {
    format!(r#"{{"count":1,"next":null,"previous":null,"results":[{PACK}]}}"#)
}

const SOUND_PAGE: &str = r#"{"count":1,"next":null,"previous":null,"results":[{"id":91011,"name":"Bird","tags":["bird"],"username":"reinsamba","license":"Attribution"}]}"#;

const USAGE: &str = r#"{
  "current": {
    "burst": {"limit": "60/minute", "num": 3},
    "sustained": {"limit": "2000/day", "num": "120"}
  },
  "historic": [["2026-12-18", 0], ["2026-12-17", 40]]
}"#;

#[tokio::test]
async fn user_instance() {
    let (base_url, server) = serve(vec![ok(USER)]).await;
    let client = client(&base_url, "KEY");
    let user = client.user("reinsamba").await.unwrap();

    let requests = server.await.unwrap();
    assert_eq!(target(&requests[0]), "/apiv2/users/reinsamba/?format=json");
    assert_eq!(user.username, "reinsamba");
    assert_eq!(user.num_sounds, Some(128));
    assert_eq!(
        user.avatar.unwrap().medium.as_deref(),
        Some("https://cdn.freesound.org/displays/1/medium.jpg")
    );
    assert_eq!(user.email, None);
}

#[tokio::test]
async fn user_sounds_and_packs() {
    let pack_page = pack_page();
    let (base_url, server) = serve(vec![ok(SOUND_PAGE), ok(&pack_page)]).await;
    let client = client(&base_url, "KEY");
    let sounds = client
        .user_sounds("Jovica")
        .fields(["id", "bitdepth"])
        .page(2)
        .send()
        .await
        .unwrap();
    let packs = client
        .user_packs("reinsamba")
        .page_size(5)
        .send()
        .await
        .unwrap();

    let requests = server.await.unwrap();
    assert_eq!(
        target(&requests[0]),
        "/apiv2/users/Jovica/sounds/?format=json&fields=id%2Cbitdepth&page=2"
    );
    assert_eq!(
        target(&requests[1]),
        "/apiv2/users/reinsamba/packs/?format=json&page_size=5"
    );
    assert_eq!(sounds.results[0].id, Some(91011));
    assert_eq!(packs.count, 1);
    assert_eq!(packs.results[0].name.as_deref(), Some("Field recordings"));
    assert_eq!(packs.results[0].num_downloads, Some(234));
}

#[tokio::test]
async fn pack_instance_and_sounds() {
    let (base_url, server) = serve(vec![ok(PACK), ok(SOUND_PAGE)]).await;
    let client = client(&base_url, "KEY");
    let pack = client.pack(9678).await.unwrap();
    let sounds = client
        .pack_sounds(9678)
        .fields(["id", "name"])
        .send()
        .await
        .unwrap();

    let requests = server.await.unwrap();
    assert_eq!(target(&requests[0]), "/apiv2/packs/9678/?format=json");
    assert_eq!(
        target(&requests[1]),
        "/apiv2/packs/9678/sounds/?format=json&fields=id%2Cname"
    );
    assert_eq!(pack.id, Some(9678));
    assert_eq!(pack.num_sounds, Some(10));
    assert_eq!(sounds.count, 1);
}

#[tokio::test]
async fn me_requires_oauth_and_exposes_email_and_unique_id() {
    let (base_url, server) = serve(vec![ok(ME)]).await;
    let client = Client::with_access_token("ACCESS")
        .unwrap()
        .with_base_url(format!("{base_url}/apiv2"));
    let me = client.me().await.unwrap();

    let requests = server.await.unwrap();
    assert_eq!(target(&requests[0]), "/apiv2/me/?format=json");
    assert_eq!(header(&requests[0], "authorization"), Some("Bearer ACCESS"));
    assert_eq!(me.username, "me");
    assert_eq!(me.email.as_deref(), Some("me@example.org"));
    assert_eq!(me.unique_id.as_deref(), Some("123456"));
    assert_eq!(me.avatar.unwrap().small, None);
}

#[tokio::test]
async fn usage_reports_limits_and_history() {
    let (base_url, server) = serve(vec![ok(USAGE)]).await;
    let client = client(&base_url, "KEY");
    let usage = client.usage().await.unwrap();

    let requests = server.await.unwrap();
    assert_eq!(target(&requests[0]), "/apiv2/usage/?format=json");
    assert_eq!(usage.current.burst.num, 3);
    assert_eq!(usage.current.burst.limit, "60/minute");
    assert_eq!(usage.current.sustained.limit, "2000/day");
    assert_eq!(usage.current.sustained.num, 120);
    assert_eq!(
        usage.historic,
        vec![
            ("2026-12-18".to_string(), 0),
            ("2026-12-17".to_string(), 40)
        ]
    );
}

#[tokio::test]
async fn download_from_api_origin_is_authorized() {
    let (base_url, server) = serve(vec![("200 OK", "AUDIOBYTES".to_string())]).await;
    let client = client(&base_url, "KEY");
    let bytes = client
        .download(&format!("{base_url}/apiv2/sounds/1234/download/"))
        .await
        .unwrap();

    let requests = server.await.unwrap();
    assert_eq!(target(&requests[0]), "/apiv2/sounds/1234/download/");
    assert_eq!(header(&requests[0], "authorization"), Some("Token KEY"));
    assert_eq!(bytes, b"AUDIOBYTES");
}

#[tokio::test]
async fn download_from_cdn_is_anonymous_and_streams_to_writer() {
    let (cdn_url, cdn) = serve(vec![("200 OK", "OGGDATA".to_string())]).await;
    let (base_url, api) = serve(vec![]).await;
    let client = client(&base_url, "KEY");

    let mut writer = Vec::new();
    let written = client
        .download_to(
            &format!("{cdn_url}/previews/123/1234_1-hq.ogg"),
            &mut writer,
        )
        .await
        .unwrap();

    assert_eq!(written, 7);
    assert_eq!(writer, b"OGGDATA");
    let requests = cdn.await.unwrap();
    assert_eq!(header(&requests[0], "authorization"), None);
    drop(api.await);
}

#[tokio::test]
async fn download_failure_is_an_api_error() {
    let (base_url, server) = serve(vec![(
        "404 Not Found",
        r#"{"detail":"Not found."}"#.to_string(),
    )])
    .await;
    let client = client(&base_url, "KEY");
    let error = client
        .download(&format!("{base_url}/apiv2/sounds/1/download/"))
        .await
        .unwrap_err();

    assert!(error.is_not_found());
    assert_eq!(server.await.unwrap().len(), 1);
}

#[tokio::test]
async fn download_rejects_invalid_url() {
    let client = Client::new("KEY").unwrap();
    let error = client.download("not a url").await.unwrap_err();
    assert!(matches!(error, freesound_api::Error::InvalidUrl(_)));
}
