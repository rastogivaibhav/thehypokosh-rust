use serde::{Deserialize, Serialize};

use super::FactId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrajectoryStep {
    pub facts_accessed: Vec<FactId>,
    pub path_taken: Vec<String>,
    pub critic_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrajectoryState {
    pub session_id: String,
    pub steps: Vec<TrajectoryStep>,
    pub stability: f64,
    pub escape_count: u32,
}
