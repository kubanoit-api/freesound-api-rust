use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limit {
    #[serde(default, deserialize_with = "super::lenient::u64")]
    pub num: u64,
    pub limit: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrentUsage {
    pub burst: Limit,
    pub sustained: Limit,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    pub current: CurrentUsage,
    pub historic: Vec<(String, u64)>,
}
