use crate::model::{CausalEdge, EdgeOrigin, EdgeType, TemporalFact};

#[derive(Debug, Clone)]
pub struct AnalogyCandidate {
    pub source_id: String,
    pub target_id: String,
    pub edge_type: EdgeType,
    pub score: f64,
    pub rationale: String,
}

pub struct AnalogyEngine;

impl AnalogyEngine {
    /// v0.1: structural similarity based on resonance band shape, not semantic closeness.
    /// This deliberately creates bridge edges across domains.
    pub fn propose(a: &TemporalFact, b: &TemporalFact) -> Option<AnalogyCandidate> {
        if a.id == b.id {
            return None;
        }
        let diff: f64 = ["low", "mid", "high"]
            .iter()
            .map(|k| {
                (a.resonance_profile.bands.get(*k).unwrap_or(&0.0)
                    - b.resonance_profile.bands.get(*k).unwrap_or(&0.0))
                .abs()
            })
            .sum();
        let score = (1.0 - diff).clamp(0.0, 1.0);
        if score > 0.78 {
            Some(AnalogyCandidate {
                source_id: a.id.clone(),
                target_id: b.id.clone(),
                edge_type: EdgeType::StructurallySimilar,
                score,
                rationale: "similar resonance shape; candidate cross-domain analogy".into(),
            })
        } else {
            None
        }
    }

    pub fn to_edge(
        candidate: AnalogyCandidate,
        established_by: String,
        now: chrono::DateTime<chrono::Utc>,
    ) -> CausalEdge {
        CausalEdge {
            id: uuid::Uuid::new_v4().to_string(),
            source_id: candidate.source_id,
            target_id: candidate.target_id,
            edge_type: candidate.edge_type,
            origin: EdgeOrigin::Discovered,
            confidence: candidate.score,
            valid_from: now,
            valid_until: None,
            established_by,
        }
    }
}
