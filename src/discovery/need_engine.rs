use serde::{Deserialize, Serialize};

use crate::reasoning::StabilityResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EpistemicNeedType {
    ResolveContradiction,
    SeekMissingExplanation,
    ImproveCompression,
    EscapePatternLock,
    TestHighValueUnknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpistemicNeed {
    pub need_type: EpistemicNeedType,
    pub priority: f64,
    pub reason: String,
}

pub struct NeedEngine;

impl NeedEngine {
    pub fn derive(stability: &StabilityResult) -> Vec<EpistemicNeed> {
        let mut needs = Vec::new();
        if stability.dimensions.contradiction_score > 0.1 {
            needs.push(EpistemicNeed {
                need_type: EpistemicNeedType::ResolveContradiction,
                priority: stability.dimensions.contradiction_score,
                reason: "active contradiction exists in reasoning bundle".into(),
            });
        }
        if stability.dimensions.pattern_lock_score > 0.5 {
            needs.push(EpistemicNeed {
                need_type: EpistemicNeedType::EscapePatternLock,
                priority: stability.dimensions.pattern_lock_score,
                reason: "reasoning is too coherent too early".into(),
            });
        }
        if stability.dimensions.degeneracy < 0.25 {
            needs.push(EpistemicNeed {
                need_type: EpistemicNeedType::SeekMissingExplanation,
                priority: 1.0 - stability.dimensions.degeneracy,
                reason: "few independent paths support the active answer".into(),
            });
        }
        needs.sort_by(|a, b| b.priority.total_cmp(&a.priority));
        needs
    }
}
