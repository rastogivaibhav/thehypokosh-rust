use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::FiberBundle;
use crate::model::FactId;
use crate::storage::CausalDAG;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum StabilityStatus {
    Stable,
    Marginal,
    Unstable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StabilityDimensions {
    pub temporal_consistency: f64,
    pub contradiction_score: f64,
    pub path_diversity: f64,
    pub degeneracy: f64,
    pub pattern_lock_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StabilityResult {
    pub score: f64,
    pub status: StabilityStatus,
    pub dimensions: StabilityDimensions,
    pub implicated_facts: Vec<FactId>,
}

#[derive(Debug, Clone)]
pub struct LyapunovWeights {
    pub temporal: f64,
    pub path_diversity: f64,
    pub degeneracy: f64,
    pub contradiction: f64,
    pub pattern_lock: f64,
}

impl Default for LyapunovWeights {
    fn default() -> Self {
        Self {
            temporal: 0.30,
            path_diversity: 0.22,
            degeneracy: 0.22,
            contradiction: 0.16,
            pattern_lock: 0.10,
        }
    }
}

#[derive(Default)]
pub struct LyapunovCritic {
    pub weights: LyapunovWeights,
}

impl LyapunovCritic {
    pub fn evaluate(
        &self,
        dag: &CausalDAG,
        bundle: &FiberBundle,
        at: DateTime<Utc>,
    ) -> StabilityResult {
        let fibers: Vec<_> = bundle.fibers.values().collect();
        let n = fibers.len().max(1) as f64;
        let temporal = fibers
            .iter()
            .flat_map(|f| &f.paths)
            .map(|p| p.temporal_consistency)
            .sum::<f64>()
            / fibers.iter().map(|f| f.paths.len()).sum::<usize>().max(1) as f64;
        let degeneracy = fibers.iter().filter(|f| f.degeneracy >= 2).count() as f64 / n;
        let path_diversity = bundle.path_diversity();
        let ids: Vec<_> = fibers.iter().map(|f| f.fact.id.clone()).collect();
        let mut contradictions = 0.0;
        let mut implicated = Vec::new();
        for i in 0..ids.len() {
            for j in i + 1..ids.len() {
                if dag.contradictions_between(&ids[i], &ids[j], at) {
                    contradictions += 1.0;
                    implicated.push(ids[i].clone());
                    implicated.push(ids[j].clone());
                }
            }
        }
        let possible_pairs = ((ids.len() * ids.len().saturating_sub(1)) / 2).max(1) as f64;
        let contradiction_score = contradictions / possible_pairs;
        let dominant_paths = fibers
            .iter()
            .filter(|f| f.degeneracy <= 1 && f.max_confidence > 0.7)
            .count() as f64
            / n;
        // High when one path dominates and alternatives are absent.
        let pattern_lock_score = dominant_paths;

        let d = StabilityDimensions {
            temporal_consistency: temporal,
            contradiction_score,
            path_diversity,
            degeneracy,
            pattern_lock_score,
        };
        let score = self.weights.temporal * d.temporal_consistency
            + self.weights.path_diversity * d.path_diversity
            + self.weights.degeneracy * d.degeneracy
            - self.weights.contradiction * d.contradiction_score
            - self.weights.pattern_lock * d.pattern_lock_score;
        let status = if score >= 0.70 {
            StabilityStatus::Stable
        } else if score >= 0.40 {
            StabilityStatus::Marginal
        } else {
            StabilityStatus::Unstable
        };
        implicated.sort();
        implicated.dedup();
        StabilityResult {
            score,
            status,
            dimensions: d,
            implicated_facts: implicated,
        }
    }
}
