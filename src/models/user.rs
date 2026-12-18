use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Avatar {
    pub small: Option<String>,
    pub medium: Option<String>,
    pub large: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub url: Option<String>,
    pub username: String,
    pub about: Option<String>,
    pub home_page: Option<String>,
    pub avatar: Option<Avatar>,
    pub date_joined: Option<String>,
    #[serde(default, deserialize_with = "super::lenient::opt_u64")]
    pub num_sounds: Option<u64>,
    pub sounds: Option<String>,
    #[serde(default, deserialize_with = "super::lenient::opt_u64")]
    pub num_packs: Option<u64>,
    pub packs: Option<String>,
    #[serde(default, deserialize_with = "super::lenient::opt_u64")]
    pub num_posts: Option<u64>,
    #[serde(default, deserialize_with = "super::lenient::opt_u64")]
    pub num_comments: Option<u64>,
    pub email: Option<String>,
    #[serde(default, deserialize_with = "super::lenient::opt_u64")]
    pub unique_id: Option<u64>,
}
