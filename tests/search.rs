#[allow(dead_code)]
mod support;

use freesound_api::{ApiError, Client, Error, Page, SimilarTo, SimilaritySpace, Sort};
use std::time::Duration;
use support::{client, header, ok, request_line, serve, target, throttled};

const SEARCH_PAGE: &str = r#"{
  "count": 2,
  "next": "https://freesound.org/apiv2/search/?page=2",
  "previous": null,
  "results": [
    {
      "id": 1234,
      "name": "Piano note",
      "tags": ["piano", "note"],
      "license": "Attribution",
      "username": "testuser",
      "duration": 12.3,
      "previews": {
        "preview-hq-mp3": "https://cdn.freesound.org/previews/123/1234_1-hq.mp3",
        "preview-lq-mp3": "https://cdn.freesound.org/previews/123/1234_1-lq.mp3",
        "preview-hq-ogg": "https://cdn.freesound.org/previews/123/1234_1-hq.ogg",
        "preview-lq-ogg": "https://cdn.freesound.org/previews/123/1234_1-lq.ogg"
      },
      "score": 0.97
    },
    {
      "id": 5678,
      "name": "Thunder",
      "tags": ["thunder"],
      "license": "Creative Commons 0",
      "username": "other"
    }
  ]
}"#;

#[tokio::test]
async fn search_sends_token_and_query_params() {
    let (base_url, server) = serve(vec![ok(SEARCH_PAGE)]).await;
    let client = client(&base_url, "KEY");
    let page = client
        .search()
        .query("piano")
        .filter("duration:[10 TO 30]")
        .sort(Sort::DurationDesc)
        .fields(["id", "name", "duration", "previews"])
        .page_size(2)
        .send()
        .await
        .unwrap();

    let requests = server.await.unwrap();
    assert_eq!(
        request_line(&requests[0]),
        "GET /apiv2/search/?format=json&query=piano&filter=duration%3A%5B10+TO+30%5D&sort=duration_desc&fields=id%2Cname%2Cduration%2Cpreviews&page_size=2 HTTP/1.1"
    );
    assert_eq!(header(&requests[0], "authorization"), Some("Token KEY"));
    assert_eq!(header(&requests[0], "accept"), Some("application/json"));

    assert_eq!(page.count, 2);
    assert_eq!(page.results.len(), 2);
    assert_eq!(page.results[0].id, Some(1234));
    assert_eq!(
        page.results[0].tags,
        Some(vec!["piano".to_string(), "note".to_string()])
    );
    assert_eq!(page.results[0].duration, Some(12.3));
    assert_eq!(page.results[0].score, Some(0.97));
    assert_eq!(
        page.results[0]
            .previews
            .as_ref()
            .and_then(|previews| previews.preview_hq_mp3.clone()),
        Some("https://cdn.freesound.org/previews/123/1234_1-hq.mp3".to_string())
    );
    assert_eq!(page.results[1].previews, None);
    assert_eq!(page.results[1].score, None);
    assert_eq!(page.previous, None);
    assert!(!page.is_last());
}

#[tokio::test]
async fn empty_search_sends_only_format() {
    let (base_url, server) = serve(vec![ok(SEARCH_PAGE)]).await;
    let client = client(&base_url, "KEY");
    client.search().send().await.unwrap();

    let requests = server.await.unwrap();
    assert_eq!(target(&requests[0]), "/apiv2/search/?format=json");
}

#[tokio::test]
async fn empty_query_matches_all_sounds() {
    let (base_url, server) = serve(vec![ok(SEARCH_PAGE)]).await;
    let client = client(&base_url, "KEY");
    client.search().query("").send().await.unwrap();

    let requests = server.await.unwrap();
    assert_eq!(target(&requests[0]), "/apiv2/search/?format=json&query=");
}

#[tokio::test]
async fn similarity_search_params() {
    let (base_url, server) = serve(vec![ok(SEARCH_PAGE)]).await;
    let client = client(&base_url, "KEY");
    let search = client
        .search()
        .similar_to(SimilarTo::Vector(vec![1.5, 2.25, 3.0]))
        .similarity_space(SimilaritySpace::LaionClap)
        .group_by_pack()
        .page(3);
    assert_eq!(
        search.query_params(),
        vec![
            ("similar_to", "1.5,2.25,3".to_string()),
            ("similarity_space", "laion_clap".to_string()),
            ("group_by_pack", "1".to_string()),
            ("page", "3".to_string()),
        ]
    );
    search.send().await.unwrap();

    let requests = server.await.unwrap();
    assert_eq!(
        target(&requests[0]),
        "/apiv2/search/?format=json&similar_to=1.5%2C2.25%2C3&similarity_space=laion_clap&group_by_pack=1&page=3"
    );
}

#[test]
fn sort_target_and_sound_id_params() {
    let client = Client::new("KEY").unwrap();
    let search = client
        .search()
        .similar_to(SimilarTo::Sound(80408))
        .sort_target(&[("pitch", 220.0), ("pitch_var", 0.0)]);
    assert_eq!(
        search.query_params(),
        vec![
            ("sort", "pitch:220,pitch_var:0".to_string()),
            ("similar_to", "80408".to_string()),
        ]
    );
}

#[tokio::test]
async fn access_token_is_sent_as_bearer() {
    let (base_url, server) = serve(vec![ok(SEARCH_PAGE)]).await;
    let client = Client::with_access_token("ACCESS")
        .unwrap()
        .with_base_url(&base_url);
    client.search().send().await.unwrap();

    let requests = server.await.unwrap();
    assert_eq!(header(&requests[0], "authorization"), Some("Bearer ACCESS"));
}

#[tokio::test]
async fn throttled_request_is_retried() {
    let (base_url, server) = serve(vec![throttled(), ok(SEARCH_PAGE)]).await;
    let client = client(&base_url, "KEY");
    let page = client.search().query("piano").send().await.unwrap();

    assert_eq!(page.count, 2);
    assert_eq!(server.await.unwrap().len(), 2);
}

#[tokio::test]
async fn throttle_retries_can_be_disabled() {
    let (base_url, server) = serve(vec![throttled()]).await;
    let client = client(&base_url, "KEY").with_throttle_retries(0);
    let error = client.search().send().await.unwrap_err();

    assert!(error.is_rate_limited());
    assert_eq!(error.status(), Some(429));
    assert_eq!(
        error.api_error().unwrap().detail_text(),
        "Request was throttled. Expected available in 1 seconds."
    );
    assert_eq!(
        error.api_error().unwrap().retry_after(),
        Some(Duration::from_secs(1))
    );
    assert_eq!(server.await.unwrap().len(), 1);
}

#[tokio::test]
async fn unauthorized_error_carries_detail() {
    let (base_url, server) = serve(vec![(
        "401 Unauthorized",
        r#"{"detail":"Invalid token"}"#.to_string(),
    )])
    .await;
    let client = client(&base_url, "BAD");
    let error = client.search().send().await.unwrap_err();

    assert!(error.is_unauthorized());
    assert_eq!(
        error.api_error().map(ApiError::detail_text).as_deref(),
        Some("Invalid token")
    );
    assert!(error.to_string().contains("401 Invalid token"));
    assert_eq!(server.await.unwrap().len(), 1);
}

#[tokio::test]
async fn non_json_error_body_is_summarized() {
    let (base_url, server) = serve(vec![(
        "502 Bad Gateway",
        "<!doctype html><html><body>bad gateway</body></html>".to_string(),
    )])
    .await;
    let client = client(&base_url, "KEY");
    let error = client.search().send().await.unwrap_err();

    assert_eq!(error.status(), Some(502));
    assert_eq!(
        error.api_error().unwrap().detail_text(),
        "non-JSON response"
    );
    assert_eq!(server.await.unwrap().len(), 1);
}

#[tokio::test]
async fn plain_text_error_body_is_trimmed() {
    let (base_url, server) = serve(vec![(
        "503 Service Unavailable",
        format!("downstream unavailable {}", "x".repeat(500)),
    )])
    .await;
    let client = client(&base_url, "KEY");
    let error = client.search().send().await.unwrap_err();

    let detail = error.api_error().unwrap().detail_text();
    assert_eq!(detail.chars().count(), 200);
    assert!(detail.starts_with("downstream unavailable"));
    assert_eq!(server.await.unwrap().len(), 1);
}

#[tokio::test]
async fn next_page_follows_next_url() {
    let second =
        r#"{"count":2,"next":null,"previous":"https://example.org/previous","results":[]}"#;
    let (base_url, server) = serve(vec![ok(SEARCH_PAGE), ok(second)]).await;
    let client = client(&base_url, "KEY");
    let first = client.search().send().await.unwrap();

    let next = format!("{base_url}/apiv2/search/?format=json&query=piano&page=2");
    let second = Page {
        next: Some(next),
        ..first
    }
    .next_page(&client)
    .await
    .unwrap()
    .unwrap();

    let requests = server.await.unwrap();
    assert_eq!(
        target(&requests[1]),
        "/apiv2/search/?format=json&query=piano&page=2"
    );
    assert_eq!(header(&requests[1], "authorization"), Some("Token KEY"));
    assert!(second.is_last());
    assert!(second.next_page(&client).await.unwrap().is_none());
}

#[tokio::test]
async fn next_url_on_foreign_origin_is_rejected() {
    let (base_url, server) = serve(vec![ok(SEARCH_PAGE)]).await;
    let client = client(&base_url, "KEY");
    let page = client.search().send().await.unwrap();
    let page = Page {
        next: Some("http://elsewhere.example/apiv2/search/?page=2".to_string()),
        ..page
    };

    let error = page.next_page(&client).await.unwrap_err();
    assert!(matches!(error, Error::InvalidUrl(_)));
    assert_eq!(server.await.unwrap().len(), 1);
}

#[test]
fn retry_after_is_parsed_from_throttle_detail() {
    let error = ApiError::parse(
        429,
        br#"{"detail":"Request was throttled. Expected available in 47 seconds."}"#,
    )
    .unwrap();
    assert_eq!(error.retry_after(), Some(Duration::from_secs(47)));

    let error = ApiError::parse(
        400,
        br#"{"detail":{"license":["This field is required."]}}"#,
    )
    .unwrap();
    assert_eq!(error.retry_after(), None);
    assert_eq!(
        error.to_string(),
        r#"400 {"license":["This field is required."]}"#
    );

    assert!(ApiError::parse(404, b"nothing").is_none());
}
