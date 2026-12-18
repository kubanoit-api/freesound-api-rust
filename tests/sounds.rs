#[allow(dead_code)]
mod support;

use freesound_api::{DESCRIPTOR_NAMES, Descriptors, SimilaritySpace};
use serde_json::Value;
use std::collections::BTreeSet;
use support::{client, header, ok, serve, target};

const SOUND: &str = r#"{
  "id": 1234,
  "url": "https://freesound.org/people/testuser/sounds/1234/",
  "name": "Piano note",
  "tags": ["piano", "note"],
  "description": "A single piano note",
  "category": "Instrument samples",
  "subcategory": "Piano / Keyboard instruments",
  "category_code": "ins-a",
  "category_is_user_provided": false,
  "geotag": null,
  "is_geotagged": false,
  "created": "2014-04-16T20:07:11.145",
  "license": "Attribution",
  "gen_ai_preference": "no-additional-preferences",
  "type": "wav",
  "channels": 2,
  "filesize": 2173634,
  "bitrate": 1411.2,
  "bitdepth": 16,
  "duration": 12.3,
  "samplerate": 44100.0,
  "username": "testuser",
  "md5": "0d4fbf1a3e2b5c6d7e8f9a0b1c2d3e4f",
  "is_remix": false,
  "was_remixed": true,
  "is_explicit": false,
  "pack": "https://freesound.org/apiv2/packs/9678/",
  "pack_name": "Field recordings",
  "download": "https://freesound.org/apiv2/sounds/1234/download/",
  "bookmark": "https://freesound.org/apiv2/sounds/1234/bookmark/",
  "previews": {
    "preview-hq-mp3": "https://cdn.freesound.org/previews/123/1234_1-hq.mp3",
    "preview-lq-mp3": "https://cdn.freesound.org/previews/123/1234_1-lq.mp3",
    "preview-hq-ogg": "https://cdn.freesound.org/previews/123/1234_1-hq.ogg",
    "preview-lq-ogg": "https://cdn.freesound.org/previews/123/1234_1-lq.ogg"
  },
  "images": {
    "waveform_l": "https://cdn.freesound.org/displays/123/1234_1_wave_L.png",
    "waveform_m": "https://cdn.freesound.org/displays/123/1234_1_wave_M.png",
    "spectral_l": "https://cdn.freesound.org/displays/123/1234_1_spec_L.jpg",
    "spectral_m": "https://cdn.freesound.org/displays/123/1234_1_spec_M.jpg"
  },
  "num_downloads": 10,
  "avg_rating": 4.5,
  "num_ratings": 2,
  "rate": "https://freesound.org/apiv2/sounds/1234/rate/",
  "comments": "https://freesound.org/apiv2/sounds/1234/comments/",
  "num_comments": 1,
  "comment": "https://freesound.org/apiv2/sounds/1234/comment/",
  "similar_sounds": "https://freesound.org/apiv2/sounds/1234/similar/"
}"#;

const ANALYSIS: &str = r#"{
  "beat_count": 4,
  "beat_times": [0.5, 1.0, 1.5, 2.0],
  "bpm": 120,
  "bpm_confidence": 0.87,
  "loopable": true,
  "loudness": -14.2,
  "note_name": "A4",
  "note_midi": 69,
  "pitch": 440.0,
  "pitch_min": 439.5,
  "pitch_max": 440.5,
  "chord_progression": ["A", "Bm"],
  "mfcc": [-1.5, 2.25, 3.0],
  "mfcc_var": [0.1, 0.2, 0.3],
  "tristimulus": [0.1, 0.2, 0.3],
  "zero_crossing_rate": 0.12,
  "sim_laion_clap": [0.01, -0.02, 0.03],
  "sim_freesound_classic": [1.0, 0.5]
}"#;

const SOUND_PAGE: &str = r#"{
  "count": 1,
  "next": null,
  "previous": null,
  "results": [
    {"id": 91011, "name": "Another piano", "tags": ["piano"], "username": "other", "license": "Creative Commons 0", "pitch": 441.5, "distance_to_target": 0.25}
  ]
}"#;

const COMMENTS: &str = r#"{
  "count": 1,
  "next": null,
  "previous": null,
  "results": [
    {"username": "listener", "comment": "Cool!", "created": "2014-03-15T14:06:48.022"}
  ]
}"#;

#[tokio::test]
async fn sound_instance_without_fields_returns_all_metadata() {
    let (base_url, server) = serve(vec![ok(SOUND)]).await;
    let client = client(&base_url, "KEY");
    let sound = client.sound(1234).send().await.unwrap();

    let requests = server.await.unwrap();
    assert_eq!(target(&requests[0]), "/apiv2/sounds/1234/?format=json");

    assert_eq!(sound.id, Some(1234));
    assert_eq!(sound.name.as_deref(), Some("Piano note"));
    assert_eq!(sound.file_type.as_deref(), Some("wav"));
    assert_eq!(sound.duration, Some(12.3));
    assert_eq!(sound.samplerate, Some(44100));
    assert_eq!(sound.pack_name.as_deref(), Some("Field recordings"));
    assert_eq!(sound.geotag, None);
    assert_eq!(sound.category_is_user_provided, Some(false));
    assert_eq!(sound.geotag, None);
    assert_eq!(
        sound
            .previews
            .as_ref()
            .and_then(|previews| previews.preview_lq_ogg.clone()),
        Some("https://cdn.freesound.org/previews/123/1234_1-lq.ogg".to_string())
    );
    assert_eq!(
        sound
            .images
            .as_ref()
            .and_then(|images| images.spectral_m.clone()),
        Some("https://cdn.freesound.org/displays/123/1234_1_spec_M.jpg".to_string())
    );
    assert_eq!(sound.descriptors.pitch, None);
}

#[tokio::test]
async fn sound_instance_with_fields_includes_descriptors() {
    let (base_url, server) = serve(vec![ok(SOUND)]).await;
    let client = client(&base_url, "KEY");
    let sound = client
        .sound(1234)
        .fields(["id", "name", "pitch", "bpm"])
        .send()
        .await
        .unwrap();

    let requests = server.await.unwrap();
    assert_eq!(
        target(&requests[0]),
        "/apiv2/sounds/1234/?format=json&fields=id%2Cname%2Cpitch%2Cbpm"
    );
    assert_eq!(sound.id, Some(1234));
    assert_eq!(sound.descriptors.pitch, None);

    let with_descriptor =
        SOUND.trim_end_matches('}').to_string() + r#", "pitch": 220.5, "loopable": true}"#;
    let sound: freesound_api::Sound = serde_json::from_str(&with_descriptor).unwrap();
    assert_eq!(sound.descriptors.pitch, Some(220.5));
    assert_eq!(sound.descriptors.loopable, Some(true));
    assert_eq!(sound.descriptors.bpm, None);
    assert_eq!(sound.id, Some(1234));
}

#[tokio::test]
async fn sound_analysis_returns_all_descriptors_and_vectors() {
    let (base_url, server) = serve(vec![ok(ANALYSIS)]).await;
    let client = client(&base_url, "KEY");
    let analysis = client.sound_analysis(1234).await.unwrap();

    let requests = server.await.unwrap();
    assert_eq!(
        target(&requests[0]),
        "/apiv2/sounds/1234/analysis/?format=json"
    );
    assert_eq!(header(&requests[0], "authorization"), Some("Token KEY"));

    assert_eq!(analysis.descriptors.beat_count, Some(4.0));
    assert_eq!(
        analysis.descriptors.beat_times,
        Some(vec![0.5, 1.0, 1.5, 2.0])
    );
    assert_eq!(analysis.descriptors.bpm, Some(120.0));
    assert_eq!(analysis.descriptors.loopable, Some(true));
    assert_eq!(analysis.descriptors.note_name.as_deref(), Some("A4"));
    assert_eq!(analysis.descriptors.mfcc, Some(vec![-1.5, 2.25, 3.0]));
    assert_eq!(
        analysis.descriptors.chord_progression,
        Some(vec!["A".to_string(), "Bm".to_string()])
    );
    assert_eq!(analysis.descriptors.warmth, None);
    assert_eq!(analysis.sim_laion_clap, Some(vec![0.01, -0.02, 0.03]));
    assert_eq!(analysis.sim_freesound_classic, Some(vec![1.0, 0.5]));
}

#[tokio::test]
async fn similar_sounds_builds_path_and_query() {
    let (base_url, server) = serve(vec![ok(SOUND_PAGE)]).await;
    let client = client(&base_url, "KEY");
    let page = client
        .similar_sounds(80408)
        .similarity_space(SimilaritySpace::FreesoundClassic)
        .fields(["name", "pitch"])
        .page(2)
        .page_size(5)
        .send()
        .await
        .unwrap();

    let requests = server.await.unwrap();
    assert_eq!(
        target(&requests[0]),
        "/apiv2/sounds/80408/similar/?format=json&similarity_space=freesound_classic&fields=name%2Cpitch&page=2&page_size=5"
    );
    assert_eq!(page.count, 1);
    assert_eq!(page.results[0].descriptors.pitch, Some(441.5));
    assert_eq!(page.results[0].distance_to_target, Some(0.25));
}

#[tokio::test]
async fn similar_sounds_without_options_sends_plain_path() {
    let (base_url, server) = serve(vec![ok(SOUND_PAGE)]).await;
    let client = client(&base_url, "KEY");
    client.similar_sounds(80408).send().await.unwrap();

    let requests = server.await.unwrap();
    assert_eq!(
        target(&requests[0]),
        "/apiv2/sounds/80408/similar/?format=json"
    );
}

#[tokio::test]
async fn sound_comments_are_paginated() {
    let (base_url, server) = serve(vec![ok(COMMENTS)]).await;
    let client = client(&base_url, "KEY");
    let page = client
        .sound_comments(14854)
        .page(2)
        .page_size(30)
        .send()
        .await
        .unwrap();

    let requests = server.await.unwrap();
    assert_eq!(
        target(&requests[0]),
        "/apiv2/sounds/14854/comments/?format=json&page=2&page_size=30"
    );
    assert_eq!(page.count, 1);
    assert_eq!(page.results[0].username, "listener");
    assert_eq!(page.results[0].comment, "Cool!");
    assert_eq!(page.results[0].created, "2014-03-15T14:06:48.022");
}

#[tokio::test]
async fn missing_sound_is_reported_as_not_found() {
    let (base_url, server) = serve(vec![(
        "404 Not Found",
        r#"{"detail":"Not found."}"#.to_string(),
    )])
    .await;
    let client = client(&base_url, "KEY");
    let error = client.sound(999999999).send().await.unwrap_err();

    assert!(error.is_not_found());
    assert_eq!(error.api_error().unwrap().detail_text(), "Not found.");
    assert_eq!(server.await.unwrap().len(), 1);
}

#[test]
fn descriptor_names_match_struct_fields() {
    let serialized = serde_json::to_value(Descriptors::default()).unwrap();
    let fields: BTreeSet<String> = serialized.as_object().unwrap().keys().cloned().collect();
    let names: BTreeSet<String> = DESCRIPTOR_NAMES
        .iter()
        .map(|name| name.to_string())
        .collect();
    assert_eq!(names.len(), 61);
    assert_eq!(fields, names);
}

#[test]
fn descriptors_accept_integer_or_float_numbers() {
    let descriptors: Descriptors =
        serde_json::from_str(r#"{"bpm":120,"beat_count":4.0,"note_midi":69.5}"#).unwrap();
    assert_eq!(descriptors.bpm, Some(120.0));
    assert_eq!(descriptors.beat_count, Some(4.0));
    assert_eq!(descriptors.note_midi, Some(69.5));

    let unknown: Descriptors = serde_json::from_str(r#"{"something_new":1}"#).unwrap();
    assert_eq!(unknown, Descriptors::default());

    let value: Value = serde_json::to_value(&descriptors).unwrap();
    assert_eq!(value["bpm"], 120.0);
    assert_eq!(value["warmth"], Value::Null);
}
