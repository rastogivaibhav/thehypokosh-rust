use chrono::{DateTime, Utc};

use super::{FiberBundle, StabilityResult, StabilityStatus};
use crate::retrieval::RetrievalCandidate;
use crate::storage::CausalDAG;

pub struct CorrectiveEscape;

impl CorrectiveEscape {
    pub fn escape(
        dag: &CausalDAG,
        mut bundle: FiberBundle,
        candidates: &[RetrievalCandidate],
        stability: &StabilityResult,
        at: DateTime<Utc>,
        depth: usize,
    ) -> FiberBundle {
        if stability.status == StabilityStatus::Stable {
            return bundle;
        }
        // v0.1: enrich bundle by including lower-ranked candidates that normal activation did not preserve.
        // Future: diagnosis-specific temporal window widening and low-confidence edge traversal.
        let extra: Vec<_> = candidates
            .iter()
            .skip(bundle.fibers.len())
            .take(5)
            .cloned()
            .collect();
        let enriched = FiberBundle::build(dag, &extra, at, depth);
        for (k, v) in enriched.fibers {
            bundle.fibers.entry(k).or_insert(v);
        }
        bundle
    }
}
