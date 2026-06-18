use crate::model::{HypothesisNode, HypothesisStatus};
use crate::reasoning::FiberBundle;

pub struct HypothesisEngine;

impl HypothesisEngine {
    pub fn propose_from_bundle(claim: &str, bundle: &FiberBundle, unknown: &str) -> HypothesisNode {
        let supporting_paths = bundle
            .fibers
            .values()
            .flat_map(|f| f.paths.iter())
            .map(|p| {
                p.edges
                    .iter()
                    .map(|e| e.id.clone())
                    .collect::<Vec<_>>()
                    .join("->")
            })
            .filter(|s| !s.is_empty())
            .take(12)
            .collect();
        HypothesisNode {
            id: uuid::Uuid::new_v4().to_string(),
            claim: claim.into(),
            supporting_paths,
            contradicting_paths: Vec::new(),
            unknowns: vec![unknown.into()],
            test_needed: "define an external observation, experiment, or source that would weaken or promote this hypothesis".into(),
            confidence: 0.30,
            status: HypothesisStatus::Proposed,
        }
    }
}
