use serde::{Deserialize, Serialize};

use crate::model::FactId;
use crate::reasoning::{FiberBundle, StabilityResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservationStep {
    pub fact_id: FactId,
    pub path_count: usize,
    pub max_confidence: f64,
    pub edge_types_seen: Vec<String>,
    pub edge_origins_seen: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservationTrace {
    pub query: String,
    pub facts_accessed: Vec<FactId>,
    pub steps: Vec<ObservationStep>,
    pub stability_score: f64,
    pub pattern_lock_score: f64,
    pub path_diversity: f64,
    pub contradiction_score: f64,
    pub temporal_consistency: f64,
}

pub struct SelfObserver;

impl SelfObserver {
    pub fn observe(
        query: &str,
        bundle: &FiberBundle,
        stability: &StabilityResult,
    ) -> ObservationTrace {
        let mut facts_accessed = Vec::new();
        let mut steps = Vec::new();
        for fiber in bundle.fibers.values() {
            facts_accessed.push(fiber.fact.id.clone());
            let mut edge_types = Vec::new();
            let mut edge_origins = Vec::new();
            for path in &fiber.paths {
                for edge in &path.edges {
                    edge_types.push(format!("{:?}", edge.edge_type));
                    edge_origins.push(format!("{:?}", edge.origin));
                }
            }
            edge_types.sort();
            edge_types.dedup();
            edge_origins.sort();
            edge_origins.dedup();
            steps.push(ObservationStep {
                fact_id: fiber.fact.id.clone(),
                path_count: fiber.paths.len(),
                max_confidence: fiber.max_confidence,
                edge_types_seen: edge_types,
                edge_origins_seen: edge_origins,
            });
        }
        facts_accessed.sort();
        facts_accessed.dedup();
        ObservationTrace {
            query: query.to_string(),
            facts_accessed,
            steps,
            stability_score: stability.score,
            pattern_lock_score: stability.dimensions.pattern_lock_score,
            path_diversity: stability.dimensions.path_diversity,
            contradiction_score: stability.dimensions.contradiction_score,
            temporal_consistency: stability.dimensions.temporal_consistency,
        }
    }
}
