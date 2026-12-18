use super::Descriptors;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Previews {
    #[serde(rename = "preview-hq-mp3")]
    pub preview_hq_mp3: Option<String>,
    #[serde(rename = "preview-lq-mp3")]
    pub preview_lq_mp3: Option<String>,
    #[serde(rename = "preview-hq-ogg")]
    pub preview_hq_ogg: Option<String>,
    #[serde(rename = "preview-lq-ogg")]
    pub preview_lq_ogg: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Images {
    pub waveform_l: Option<String>,
    pub waveform_m: Option<String>,
    pub spectral_l: Option<String>,
    pub spectral_m: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sound {
    #[serde(default, deserialize_with = "super::lenient::opt_u64")]
    pub id: Option<u64>,
    pub url: Option<String>,
    pub name: Option<String>,
    pub tags: Option<Vec<String>>,
    pub description: Option<String>,
    pub category: Option<String>,
    pub subcategory: Option<String>,
    pub category_code: Option<String>,
    pub category_is_user_provided: Option<bool>,
    pub geotag: Option<String>,
    pub is_geotagged: Option<bool>,
    pub created: Option<String>,
    pub license: Option<String>,
    pub gen_ai_preference: Option<String>,
    #[serde(rename = "type")]
    pub file_type: Option<String>,
    #[serde(default, deserialize_with = "super::lenient::opt_u32")]
    pub channels: Option<u32>,
    #[serde(default, deserialize_with = "super::lenient::opt_u64")]
    pub filesize: Option<u64>,
    pub bitrate: Option<f64>,
    #[serde(default, deserialize_with = "super::lenient::opt_u32")]
    pub bitdepth: Option<u32>,
    pub duration: Option<f64>,
    #[serde(default, deserialize_with = "super::lenient::opt_u32")]
    pub samplerate: Option<u32>,
    pub username: Option<String>,
    pub md5: Option<String>,
    pub is_remix: Option<bool>,
    pub was_remixed: Option<bool>,
    pub is_explicit: Option<bool>,
    pub pack: Option<String>,
    pub pack_name: Option<String>,
    pub download: Option<String>,
    pub bookmark: Option<String>,
    pub previews: Option<Previews>,
    pub images: Option<Images>,
    #[serde(default, deserialize_with = "super::lenient::opt_u64")]
    pub num_downloads: Option<u64>,
    pub avg_rating: Option<f64>,
    #[serde(default, deserialize_with = "super::lenient::opt_u64")]
    pub num_ratings: Option<u64>,
    pub rate: Option<String>,
    pub comments: Option<String>,
    #[serde(default, deserialize_with = "super::lenient::opt_u64")]
    pub num_comments: Option<u64>,
    pub comment: Option<String>,
    pub similar_sounds: Option<String>,
    pub score: Option<f64>,
    pub distance_to_target: Option<f64>,
    #[serde(default, deserialize_with = "super::lenient::opt_u64")]
    pub n_from_same_pack: Option<u64>,
    pub more_from_same_pack: Option<String>,
    #[serde(flatten)]
    pub descriptors: Descriptors,
}
