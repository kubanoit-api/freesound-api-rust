use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pack {
    pub id: Option<u64>,
    pub url: Option<String>,
    pub description: Option<String>,
    pub created: Option<String>,
    pub name: Option<String>,
    pub username: Option<String>,
    pub num_sounds: Option<u64>,
    pub sounds: Option<String>,
    pub num_downloads: Option<u64>,
}
