use serde::{Deserialize, Serialize};

use super::{DiscoveryAction, ObservationTrace, SelfDiagnosis};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DiscoveryQuestionKind {
    Counterfactual,
    DisconfirmingEvidence,
    Analogy,
    MissingSource,
    Abstraction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryQuestion {
    pub kind: DiscoveryQuestionKind,
    pub question: String,
    pub reason: String,
}

pub struct SelfDiscoveryEngine;

impl SelfDiscoveryEngine {
    pub fn generate_questions(
        trace: &ObservationTrace,
        diagnosis: &SelfDiagnosis,
    ) -> Vec<DiscoveryQuestion> {
        let mut questions = Vec::new();
        for action in &diagnosis.discovery_actions {
            match action {
                DiscoveryAction::AskCounterfactual => questions.push(DiscoveryQuestion { kind: DiscoveryQuestionKind::Counterfactual, question: format!("What would make the current answer to '{}' wrong even if it appears stable?", trace.query), reason: "Counterfactual pressure breaks comfortable coherence.".into() }),
                DiscoveryAction::SeekDisconfirmingEvidence => questions.push(DiscoveryQuestion { kind: DiscoveryQuestionKind::DisconfirmingEvidence, question: format!("Which facts contradict or weaken the dominant path for '{}' ?", trace.query), reason: "Discovery requires actively seeking evidence against the favoured route.".into() }),
                DiscoveryAction::SeekAnalogy => questions.push(DiscoveryQuestion { kind: DiscoveryQuestionKind::Analogy, question: format!("Which unrelated domain has the same structure as the current reasoning path for '{}' ?", trace.query), reason: "Analogy creates new paths without requiring semantic similarity.".into() }),
                DiscoveryAction::SeekMissingSource => questions.push(DiscoveryQuestion { kind: DiscoveryQuestionKind::MissingSource, question: format!("What external source or forgotten memory would most change the answer to '{}' ?", trace.query), reason: "Missing evidence should be named before retrieval repeats itself.".into() }),
                DiscoveryAction::GenerateAbstractionCandidate => questions.push(DiscoveryQuestion { kind: DiscoveryQuestionKind::Abstraction, question: format!("What reusable principle compresses the accessed facts for '{}' ?", trace.query), reason: "Abstraction turns repeated facts into a new reasoning primitive.".into() }),
            }
        }
        questions
    }
}
