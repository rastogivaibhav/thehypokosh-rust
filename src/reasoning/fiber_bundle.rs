use chrono::{DateTime, Utc};
use std::collections::{HashMap, VecDeque};

use crate::model::{CausalEdge, FactId, TemporalFact};
use crate::storage::CausalDAG;
use crate::retrieval::RetrievalCandidate;

#[derive(Debug, Clone)]
pub struct ReasoningPath {
    pub edges: Vec<CausalEdge>,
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
    pub fn build(dag: &CausalDAG, candidates: &[RetrievalCandidate], at: DateTime<Utc>, depth: usize) -> Self {
        let mut bundle = FiberBundle::default();
        for c in candidates {
            let paths = enumerate_paths(dag, &c.anchor_id, &c.fact.id, at, depth);
            let max_conf = paths.iter().map(|p| p.confidence_product).fold(c.fact.confidence, f64::max);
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
}

fn enumerate_paths(dag: &CausalDAG, from: &str, to: &str, at: DateTime<Utc>, max_depth: usize) -> Vec<ReasoningPath> {
    if from == to { return vec![ReasoningPath { edges: vec![], confidence_product: 1.0, temporal_consistency: 1.0 }]; }
    let mut out = Vec::new();
    let mut q = VecDeque::new();
    q.push_back((from.to_string(), Vec::<CausalEdge>::new()));
    while let Some((id, path)) = q.pop_front() {
        if path.len() >= max_depth { continue; }
        for e in dag.outgoing_valid_edges(&id, at) {
            if path.iter().any(|x| x.source_id == e.target_id) { continue; }
            let mut next = path.clone();
            next.push(e.clone());
            if e.target_id == to {
                let confidence_product = next.iter().map(|x| x.confidence).product();
                let temporal_consistency = next.iter().filter(|x| x.is_valid_at(at)).count() as f64 / next.len().max(1) as f64;
                out.push(ReasoningPath { edges: next, confidence_product, temporal_consistency });
            } else {
                q.push_back((e.target_id.clone(), next));
            }
        }
    }
    out
}
