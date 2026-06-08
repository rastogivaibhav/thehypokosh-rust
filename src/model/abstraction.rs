use serde::{Deserialize, Serialize};

use super::FactId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbstractionNode {
    pub id: FactId,
    pub label: String,
    pub pattern: String,
    pub source_facts: Vec<FactId>,
    pub compression_gain: f64,
    pub confidence: f64,
}
