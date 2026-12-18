use super::Descriptors;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Analysis {
    #[serde(flatten)]
    pub descriptors: Descriptors,
    pub sim_laion_clap: Option<Vec<f64>>,
    pub sim_freesound_classic: Option<Vec<f64>>,
}
