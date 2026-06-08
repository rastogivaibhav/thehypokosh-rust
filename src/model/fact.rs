use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type FactId = String;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FactSource {
    Receipt,
    Agent,
    User,
    Inference,
    Abstraction,
    Hypothesis,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalFact {
    pub id: FactId,
    pub content: String,
    pub ingested_at: DateTime<Utc>,
    pub documented_at: DateTime<Utc>,
    pub valid_from: DateTime<Utc>,
    pub valid_until: Option<DateTime<Utc>>,
    pub confidence: f64,
    pub resonance_profile: ResonanceProfile,
    pub source: FactSource,
}

impl TemporalFact {
    pub fn is_valid_at(&self, t: DateTime<Utc>) -> bool {
        self.valid_from <= t && self.valid_until.map(|u| t <= u).unwrap_or(true)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResonanceProfile {
    /// Low/mid/high frequency buckets; intentionally simple for v0.1.
    pub bands: BTreeMap<String, f64>,
}
