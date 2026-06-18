use crate::model::{AbstractionNode, TemporalFact};

pub struct AbstractionEngine;

impl AbstractionEngine {
    /// v0.1 pattern compression: create an abstraction if many facts share a dominant resonance band.
    pub fn propose(label: &str, facts: &[TemporalFact]) -> Option<AbstractionNode> {
        if facts.len() < 3 {
            return None;
        }
        let mut low = 0.0;
        let mut mid = 0.0;
        let mut high = 0.0;
        for f in facts {
            low += f
                .resonance_profile
                .bands
                .get("low")
                .copied()
                .unwrap_or_default();
            mid += f
                .resonance_profile
                .bands
                .get("mid")
                .copied()
                .unwrap_or_default();
            high += f
                .resonance_profile
                .bands
                .get("high")
                .copied()
                .unwrap_or_default();
        }
        let max = low.max(mid).max(high);
        let total = low + mid + high;
        let compression_gain = if total > 0.0 { max / total } else { 0.0 };
        if compression_gain < 0.45 {
            return None;
        }
        Some(AbstractionNode {
            id: uuid::Uuid::new_v4().to_string(),
            label: label.into(),
            pattern: format!(
                "dominant resonance band compression: {:.3}",
                compression_gain
            ),
            source_facts: facts.iter().map(|f| f.id.clone()).collect(),
            compression_gain,
            confidence: compression_gain,
        })
    }
}
