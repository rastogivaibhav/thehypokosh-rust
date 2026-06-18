use serde::{Deserialize, Serialize};

use super::{ObservationTrace, SelfModel};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum HealAction {
    RepairTemporalMetadata,
    InferMissingEdges,
    PreserveContradiction,
    WidenActivationWindow,
    ForceAlternativePaths,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DiscoveryAction {
    AskCounterfactual,
    SeekDisconfirmingEvidence,
    SeekAnalogy,
    SeekMissingSource,
    GenerateAbstractionCandidate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfDiagnosis {
    pub requires_heal: bool,
    pub requires_discovery: bool,
    pub pattern_locked: bool,
    pub curiosity_deficit: f64,
    pub self_repetition_score: f64,
    pub ignored_path_score: f64,
    pub heal_actions: Vec<HealAction>,
    pub discovery_actions: Vec<DiscoveryAction>,
    pub notes: Vec<String>,
}

pub struct SelfCritic;

impl SelfCritic {
    pub fn diagnose(trace: &ObservationTrace, model: &SelfModel) -> SelfDiagnosis {
        let pattern_locked = trace.pattern_lock_score > 0.55 || trace.path_diversity < 0.25;
        let curiosity_deficit = if trace.stability_score > 0.70 && trace.path_diversity < 0.40 {
            0.75
        } else {
            0.25
        };
        let self_repetition_score = model
            .biases
            .get("repeated_path_usage")
            .map(|b| b.score)
            .unwrap_or(0.0);
        let ignored_path_score = (1.0 - trace.path_diversity).clamp(0.0, 1.0);
        let mut heal_actions = Vec::new();
        let mut discovery_actions = Vec::new();
        let mut notes = Vec::new();

        if trace.temporal_consistency < 0.70 {
            heal_actions.push(HealAction::RepairTemporalMetadata);
            notes.push("Temporal consistency is weak; repair validity/documented-time metadata before trusting conclusions.".into());
        }
        if trace.contradiction_score > 0.10 {
            heal_actions.push(HealAction::PreserveContradiction);
            discovery_actions.push(DiscoveryAction::SeekDisconfirmingEvidence);
            notes.push("Active contradiction exists; preserve both sides and seek discriminating evidence.".into());
        }
        if trace.path_diversity < 0.35 {
            heal_actions.push(HealAction::InferMissingEdges);
            heal_actions.push(HealAction::ForceAlternativePaths);
            discovery_actions.push(DiscoveryAction::SeekAnalogy);
            notes.push(
                "Low path diversity suggests premature convergence; force alternatives.".into(),
            );
        }
        if pattern_locked {
            discovery_actions.push(DiscoveryAction::AskCounterfactual);
            discovery_actions.push(DiscoveryAction::SeekMissingSource);
            notes.push("Pattern lock detected; stable answers may be too obvious.".into());
        }
        if trace.steps.len() >= 3 && trace.stability_score > 0.60 {
            discovery_actions.push(DiscoveryAction::GenerateAbstractionCandidate);
        }

        heal_actions.sort_by_key(|a| format!("{:?}", a));
        heal_actions.dedup();
        discovery_actions.sort_by_key(|a| format!("{:?}", a));
        discovery_actions.dedup();

        SelfDiagnosis {
            requires_heal: !heal_actions.is_empty(),
            requires_discovery: !discovery_actions.is_empty() || curiosity_deficit > 0.50,
            pattern_locked,
            curiosity_deficit,
            self_repetition_score,
            ignored_path_score,
            heal_actions,
            discovery_actions,
            notes,
        }
    }
}
