use chrono::{DateTime, Utc};
use std::collections::{HashSet, VecDeque};

use super::{resonance_profile, resonance_strength};
use crate::model::{FactId, TemporalFact};
use crate::storage::CausalDAG;

#[derive(Debug, Clone)]
pub struct RetrievalCandidate {
    pub fact: TemporalFact,
    pub causal_distance: usize,
    pub score: f64,
    pub anchor_id: FactId,
}

#[derive(Debug, Clone)]
pub struct CausalRetrievalConfig {
    pub anchor_limit: usize,
    pub min_anchor_score: f64,
}

impl Default for CausalRetrievalConfig {
    fn default() -> Self {
        Self {
            anchor_limit: 8,
            min_anchor_score: 0.03,
        }
    }
}

#[derive(Default)]
pub struct CausalRetrieval {
    pub config: CausalRetrievalConfig,
}

impl CausalRetrieval {
    pub fn retrieve(
        &self,
        dag: &CausalDAG,
        query: &str,
        at: DateTime<Utc>,
        depth: usize,
    ) -> Vec<RetrievalCandidate> {
        let q = resonance_profile(query);
        let mut anchors: Vec<_> = dag
            .valid_facts_at(at)
            .into_iter()
            .map(|f| (f, resonance_strength(&q, &f.resonance_profile)))
            .filter(|(_, s)| *s >= self.config.min_anchor_score)
            .collect();
        anchors.sort_by(|a, b| b.1.total_cmp(&a.1));
        anchors.truncate(self.config.anchor_limit);

        let mut out = Vec::new();
        let mut seen: HashSet<(FactId, FactId)> = HashSet::new();
        for (anchor, anchor_score) in anchors {
            let mut queue = VecDeque::new();
            queue.push_back((anchor.id.clone(), 0usize));
            while let Some((id, dist)) = queue.pop_front() {
                if !seen.insert((anchor.id.clone(), id.clone())) {
                    continue;
                }
                if let Some(fact) = dag.nodes.get(&id) {
                    let temporal_consistency = if fact.is_valid_at(at) { 1.0 } else { 0.0 };
                    let distance_score = 1.0 / ((dist + 1) as f64);
                    out.push(RetrievalCandidate {
                        fact: fact.clone(),
                        causal_distance: dist,
                        score: anchor_score + distance_score + temporal_consistency,
                        anchor_id: anchor.id.clone(),
                    });
                }
                if dist < depth {
                    for edge in dag.outgoing_valid_edges(&id, at) {
                        queue.push_back((edge.target_id.clone(), dist + 1));
                    }
                }
            }
        }
        out.sort_by(|a, b| b.score.total_cmp(&a.score));
        out
    }
}
