use serde::{Deserialize, Serialize};

use crate::reasoning::StabilityResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NonConvergencePolicy {
    pub preserve_minority_paths: bool,
    pub max_answer_confidence_without_escape: f64,
    pub minimum_path_diversity: f64,
    pub trigger_curiosity_on_stability: bool,
}

impl Default for NonConvergencePolicy {
    fn default() -> Self {
        Self {
            preserve_minority_paths: true,
            max_answer_confidence_without_escape: 0.92,
            minimum_path_diversity: 0.35,
            trigger_curiosity_on_stability: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ConvergenceVerdict {
    AllowAnswer,
    PreserveAlternatives,
    ForceCuriosityEscape,
    RequireExternalEvidence,
}

#[derive(Default)]
pub struct NonConvergenceGuard {
    pub policy: NonConvergencePolicy,
}

impl NonConvergenceGuard {
    pub fn evaluate(&self, stability: &StabilityResult, max_confidence: f64) -> ConvergenceVerdict {
        if stability.dimensions.contradiction_score > 0.20 {
            return ConvergenceVerdict::RequireExternalEvidence;
        }
        if self.policy.trigger_curiosity_on_stability
            && max_confidence > self.policy.max_answer_confidence_without_escape
            && stability.dimensions.path_diversity < self.policy.minimum_path_diversity
        {
            return ConvergenceVerdict::ForceCuriosityEscape;
        }
        if self.policy.preserve_minority_paths
            && stability.dimensions.path_diversity < self.policy.minimum_path_diversity
        {
            return ConvergenceVerdict::PreserveAlternatives;
        }
        ConvergenceVerdict::AllowAnswer
    }

    pub fn explain(&self, stability: &StabilityResult, max_confidence: f64) -> String {
        match self.evaluate(stability, max_confidence) {
            ConvergenceVerdict::AllowAnswer => "bundle is stable enough to answer".into(),
            ConvergenceVerdict::PreserveAlternatives => {
                "bundle is too narrow; preserve alternatives".into()
            }
            ConvergenceVerdict::ForceCuriosityEscape => {
                "high confidence with low diversity; force curiosity escape".into()
            }
            ConvergenceVerdict::RequireExternalEvidence => {
                "active contradiction requires external evidence".into()
            }
        }
    }
}
