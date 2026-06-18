use crate::reasoning::{FiberBundle, StabilityResult, StabilityStatus};

#[derive(Debug, Clone)]
pub enum CuriosityTrigger {
    StableButLowNovelty,
    HighConfidenceLowDiversity,
    RepeatedPathUsage,
    CrossDomainResonanceSpike,
}

pub struct CuriosityEscape;

impl CuriosityEscape {
    pub fn should_escape(
        bundle: &FiberBundle,
        stability: &StabilityResult,
    ) -> Option<CuriosityTrigger> {
        let n = bundle.fibers.len().max(1) as f64;
        let low_diversity = bundle.fibers.values().filter(|f| f.degeneracy <= 1).count() as f64 / n;
        if stability.status == StabilityStatus::Stable && low_diversity > 0.75 {
            return Some(CuriosityTrigger::HighConfidenceLowDiversity);
        }
        if stability.status == StabilityStatus::Stable
            && stability.dimensions.pattern_lock_score > 0.60
        {
            return Some(CuriosityTrigger::StableButLowNovelty);
        }
        None
    }
}
