use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{HealAction, ObservationTrace, SelfDiagnosis};
use crate::error::Result;
use crate::model::{CausalEdge, EdgeOrigin, EdgeType};
use crate::storage::CausalDAG;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealProposal {
    pub action: HealAction,
    pub description: String,
    pub applied: bool,
}

pub struct SelfHealEngine;

impl SelfHealEngine {
    /// Applies safe, reversible self-healing actions only.
    ///
    /// v0.1 deliberately avoids mutating existing facts destructively. It adds
    /// low-confidence INFERS edges or proposes metadata repairs for review.
    pub fn heal(
        dag: &mut CausalDAG,
        trace: &ObservationTrace,
        diagnosis: &SelfDiagnosis,
    ) -> Result<Vec<HealProposal>> {
        let mut proposals = Vec::new();
        for action in &diagnosis.heal_actions {
            match action {
                HealAction::InferMissingEdges | HealAction::ForceAlternativePaths => {
                    let mut applied = false;
                    for pair in trace.facts_accessed.windows(2) {
                        if pair.len() == 2 {
                            let now = Utc::now();
                            let edge = CausalEdge {
                                id: Uuid::new_v4().to_string(),
                                source_id: pair[0].clone(),
                                target_id: pair[1].clone(),
                                edge_type: EdgeType::Infers,
                                origin: EdgeOrigin::Hypothetical,
                                confidence: 0.25,
                                valid_from: now,
                                valid_until: None,
                                established_by: "self_heal.low_confidence_candidate".into(),
                            };
                            dag.add_edge(edge)?;
                            applied = true;
                        }
                    }
                    proposals.push(HealProposal { action: action.clone(), description: "Added low-confidence INFERS edges between accessed facts to create alternative traversable routes.".into(), applied });
                }
                HealAction::RepairTemporalMetadata => {
                    proposals.push(HealProposal { action: action.clone(), description: "Temporal metadata repair requires external evidence; proposal recorded, no destructive mutation applied.".into(), applied: false });
                }
                HealAction::PreserveContradiction => {
                    proposals.push(HealProposal { action: action.clone(), description: "Contradiction preserved by design; no collapse into a single truth path.".into(), applied: false });
                }
                HealAction::WidenActivationWindow => {
                    proposals.push(HealProposal { action: action.clone(), description: "Activation-window widening is executed at query time, not stored as memory mutation.".into(), applied: false });
                }
            }
        }
        Ok(proposals)
    }
}
