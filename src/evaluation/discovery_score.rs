use serde::{Deserialize, Serialize};

use crate::reasoning::FiberBundle;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryScore {
    pub novelty: f64,
    pub support: f64,
    pub contradiction_awareness: f64,
    pub abstraction_potential: f64,
    pub total: f64,
}

pub struct DiscoveryEvaluator;

impl DiscoveryEvaluator {
    pub fn score(bundle: &FiberBundle) -> DiscoveryScore {
        let fibers: Vec<_> = bundle.fibers.values().collect();
        let n = fibers.len().max(1) as f64;
        let path_count = fibers.iter().map(|f| f.paths.len()).sum::<usize>() as f64;
        let avg_degeneracy = fibers.iter().map(|f| f.degeneracy as f64).sum::<f64>() / n;
        let max_conf = fibers.iter().map(|f| f.max_confidence).fold(0.0, f64::max);
        let hypothetical_mass = fibers
            .iter()
            .flat_map(|f| f.paths.iter())
            .filter(|p| {
                p.origins
                    .iter()
                    .any(|o| matches!(o, crate::model::EdgeOrigin::Hypothetical))
            })
            .count() as f64;

        let novelty = ((1.0 - max_conf) + (hypothetical_mass / (path_count.max(1.0)))).min(1.0);
        let support = (avg_degeneracy / 3.0).min(1.0);
        let contradiction_awareness = if path_count > 1.0 { 0.6 } else { 0.2 };
        let abstraction_potential = ((path_count / n) / 4.0).min(1.0);
        let total = 0.30 * novelty
            + 0.30 * support
            + 0.20 * contradiction_awareness
            + 0.20 * abstraction_potential;

        DiscoveryScore {
            novelty,
            support,
            contradiction_awareness,
            abstraction_potential,
            total,
        }
    }
}
