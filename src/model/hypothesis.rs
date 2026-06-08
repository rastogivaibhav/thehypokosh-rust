use serde::{Deserialize, Serialize};

use super::FactId;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum HypothesisStatus {
    Proposed,
    Tested,
    Weakened,
    Promoted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HypothesisNode {
    pub id: FactId,
    pub claim: String,
    pub supporting_paths: Vec<String>,
    pub contradicting_paths: Vec<String>,
    pub unknowns: Vec<String>,
    pub test_needed: String,
    pub confidence: f64,
    pub status: HypothesisStatus,
}
