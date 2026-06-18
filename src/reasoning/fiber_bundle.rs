use chrono::{DateTime, Utc};
use std::collections::{HashMap, VecDeque};

use crate::model::{CausalEdge, EdgeOrigin, FactId, TemporalFact};
use crate::retrieval::RetrievalCandidate;
use crate::storage::CausalDAG;

#[derive(Debug, Clone)]
pub struct ReasoningPath {
    pub edges: Vec<CausalEdge>,
    pub origins: Vec<EdgeOrigin>,
    pub confidence_product: f64,
    pub temporal_consistency: f64,
}

#[derive(Debug, Clone)]
pub struct Fiber {
    pub fact: TemporalFact,
    pub paths: Vec<ReasoningPath>,
    pub degeneracy: usize,
    pub max_confidence: f64,
}

#[derive(Debug, Clone, Default)]
pub struct FiberBundle {
    pub fibers: HashMap<FactId, Fiber>,
}

impl FiberBundle {
    pub fn build(
        dag: &CausalDAG,
        candidates: &[RetrievalCandidate],
        at: DateTime<Utc>,
        depth: usize,
    ) -> Self {
        let mut bundle = FiberBundle::default();
        for c in candidates {
            let paths = enumerate_paths(dag, &c.anchor_id, &c.fact.id, at, depth);
            let max_conf = paths
                .iter()
                .map(|p| p.confidence_product)
                .fold(c.fact.confidence, f64::max);
            let fiber = Fiber {
                fact: c.fact.clone(),
                degeneracy: paths.len(),
                max_confidence: max_conf,
                paths,
            };
            bundle.fibers.insert(c.fact.id.clone(), fiber);
        }
        bundle
    }

    pub fn path_count(&self) -> usize {
        self.fibers.values().map(|f| f.paths.len()).sum()
    }

    pub fn dominant_path_mass(&self) -> f64 {
        let total_paths = self.path_count().max(1) as f64;
        let max_paths = self
            .fibers
            .values()
            .map(|f| f.paths.len())
            .max()
            .unwrap_or(0) as f64;
        max_paths / total_paths
    }

    pub fn path_diversity(&self) -> f64 {
        let fiber_count = self.fibers.len().max(1) as f64;
        let avg_paths = self.path_count() as f64 / fiber_count;
        (avg_paths / 3.0).min(1.0)
    }

    pub fn contradiction_visibility(&self) -> f64 {
        let total = self
            .fibers
            .values()
            .map(|f| f.paths.len())
            .sum::<usize>()
            .max(1) as f64;
        let observed = self
            .fibers
            .values()
            .flat_map(|f| &f.paths)
            .filter(|p| p.origins.iter().any(|o| matches!(o, EdgeOrigin::Observed)))
            .count() as f64;
        observed / total
    }
}

fn enumerate_paths(
    dag: &CausalDAG,
    from: &str,
    to: &str,
    at: DateTime<Utc>,
    max_depth: usize,
) -> Vec<ReasoningPath> {
    if from == to {
        return vec![ReasoningPath {
            edges: vec![],
            origins: vec![],
            confidence_product: 1.0,
            temporal_consistency: 1.0,
        }];
    }
    let mut out = Vec::new();
    let mut q = VecDeque::new();
    q.push_back((from.to_string(), Vec::<CausalEdge>::new()));
    while let Some((id, path)) = q.pop_front() {
        if path.len() >= max_depth {
            continue;
        }
        for e in dag.outgoing_valid_edges(&id, at) {
            if path.iter().any(|x| x.source_id == e.target_id) {
                continue;
            }
            let mut next = path.clone();
            next.push(e.clone());
            if e.target_id == to {
                let confidence_product = next.iter().map(|x| x.confidence).product();
                let temporal_consistency = next.iter().filter(|x| x.is_valid_at(at)).count() as f64
                    / next.len().max(1) as f64;
                let origins = next.iter().map(|x| x.origin.clone()).collect();
                out.push(ReasoningPath {
                    edges: next,
                    origins,
                    confidence_product,
                    temporal_consistency,
                });
            } else {
                q.push_back((e.target_id.clone(), next));
            }
        }
    }
    out
}
