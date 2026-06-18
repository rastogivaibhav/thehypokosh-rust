use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use super::FactId;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EdgeOrigin {
    Observed,
    Discovered,
    Inferred,
    Reinforced,
    Hypothetical,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EdgeType {
    Enables,
    Causes,
    Contradicts,
    Supersedes,
    Infers,
    Resembles,
    Inverts,
    MapsTo,
    RhymesWith,
    StructurallySimilar,
    ContrastsWith,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CausalEdge {
    pub id: String,
    pub source_id: FactId,
    pub target_id: FactId,
    pub edge_type: EdgeType,
    pub origin: EdgeOrigin,
    pub confidence: f64,
    pub valid_from: DateTime<Utc>,
    pub valid_until: Option<DateTime<Utc>>,
    pub established_by: String,
}

impl CausalEdge {
    pub fn is_valid_at(&self, t: DateTime<Utc>) -> bool {
        self.valid_from <= t && self.valid_until.map(|u| t < u).unwrap_or(true)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HyperEdge {
    pub id: String,
    pub source_ids: BTreeSet<FactId>,
    pub target_id: FactId,
    pub edge_type: EdgeType,
    pub origin: EdgeOrigin,
    pub confidence: f64,
    pub valid_from: DateTime<Utc>,
    pub valid_until: Option<DateTime<Utc>>,
}

impl EdgeOrigin {
    pub fn can_be_claimed_as_observed(&self) -> bool {
        matches!(self, EdgeOrigin::Observed | EdgeOrigin::Discovered)
    }
}
