use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A persistent model of the engine's own reasoning habits.
///
/// This is not sentience and not a personality. It is a compact, inspectable
/// record of systematic failure modes: overused paths, brittle assumptions,
/// source bias, temporal weakness, analogy deficit, and pattern-lock tendency.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfModel {
    pub version: u64,
    pub confidence: f64,
    pub biases: BTreeMap<String, SelfBias>,
    pub capabilities: BTreeMap<String, SelfCapability>,
    pub recurring_failures: BTreeMap<String, u64>,
    pub last_updates: Vec<SelfModelUpdate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfBias {
    pub name: String,
    pub score: f64,
    pub evidence_count: u64,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfCapability {
    pub name: String,
    pub score: f64,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfModelUpdate {
    pub reason: String,
    pub delta: f64,
    pub affected_key: String,
}

impl Default for SelfModel {
    fn default() -> Self {
        let mut capabilities = BTreeMap::new();
        capabilities.insert(
            "temporal_reasoning".into(),
            SelfCapability {
                name: "temporal_reasoning".into(),
                score: 0.50,
                description: "Ability to preserve documented/valid/ingested time distinctions."
                    .into(),
            },
        );
        capabilities.insert(
            "path_diversity".into(),
            SelfCapability {
                name: "path_diversity".into(),
                score: 0.50,
                description:
                    "Ability to preserve multiple reasoning routes instead of collapsing early."
                        .into(),
            },
        );
        capabilities.insert(
            "analogy".into(),
            SelfCapability {
                name: "analogy".into(),
                score: 0.35,
                description: "Ability to seek structurally similar but non-obvious memories."
                    .into(),
            },
        );
        capabilities.insert(
            "self_repair".into(),
            SelfCapability {
                name: "self_repair".into(),
                score: 0.35,
                description: "Ability to propose memory repairs from observed failures.".into(),
            },
        );
        Self {
            version: 1,
            confidence: 0.40,
            biases: BTreeMap::new(),
            capabilities,
            recurring_failures: BTreeMap::new(),
            last_updates: Vec::new(),
        }
    }
}

impl SelfModel {
    pub fn register_bias(&mut self, key: &str, delta: f64, description: &str) {
        let b = self.biases.entry(key.to_string()).or_insert(SelfBias {
            name: key.to_string(),
            score: 0.0,
            evidence_count: 0,
            description: description.to_string(),
        });
        b.score = (b.score + delta).clamp(0.0, 1.0);
        b.evidence_count += 1;
        self.last_updates.push(SelfModelUpdate {
            reason: description.to_string(),
            delta,
            affected_key: key.to_string(),
        });
        self.version += 1;
    }

    pub fn improve_capability(&mut self, key: &str, delta: f64, reason: &str) {
        let c = self
            .capabilities
            .entry(key.to_string())
            .or_insert(SelfCapability {
                name: key.to_string(),
                score: 0.0,
                description: reason.to_string(),
            });
        c.score = (c.score + delta).clamp(0.0, 1.0);
        self.last_updates.push(SelfModelUpdate {
            reason: reason.to_string(),
            delta,
            affected_key: key.to_string(),
        });
        self.version += 1;
    }

    pub fn record_failure(&mut self, key: &str) {
        *self.recurring_failures.entry(key.to_string()).or_insert(0) += 1;
        self.version += 1;
    }
}
