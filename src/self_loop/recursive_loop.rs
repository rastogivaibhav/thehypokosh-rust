use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{
    DiscoveryQuestion, HealProposal, ObservationTrace, SelfCritic, SelfDiscoveryEngine,
    SelfHealEngine, SelfModel, SelfObserver,
};
use crate::api::engine::{QueryResult, ReasoningEngine};
use crate::error::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecursiveLoopConfig {
    pub max_iterations: usize,
    pub stop_when_stability_above: f64,
    pub stop_when_discovery_gain_below: f64,
    pub allow_safe_self_heal: bool,
}

impl Default for RecursiveLoopConfig {
    fn default() -> Self {
        Self {
            max_iterations: 5,
            stop_when_stability_above: 0.80,
            stop_when_discovery_gain_below: 0.05,
            allow_safe_self_heal: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecursiveIteration {
    pub iteration: usize,
    pub trace: ObservationTrace,
    pub diagnosis_notes: Vec<String>,
    pub heal_proposals: Vec<HealProposal>,
    pub discovery_questions: Vec<DiscoveryQuestion>,
    pub stability_after_iteration: f64,
}

#[derive(Debug, Clone)]
pub struct RecursiveLoopResult {
    pub final_query_result: QueryResult,
    pub self_model: SelfModel,
    pub iterations: Vec<RecursiveIteration>,
}

pub struct RecursiveDiscoveryLoop;

impl RecursiveDiscoveryLoop {
    pub fn run(
        engine: &mut ReasoningEngine,
        self_model: &mut SelfModel,
        query: &str,
        at: DateTime<Utc>,
        depth: usize,
        config: RecursiveLoopConfig,
    ) -> Result<RecursiveLoopResult> {
        let mut iterations = Vec::new();
        let mut last_score = 0.0;
        let mut final_result = engine.query(query, at, depth);

        for iteration in 0..config.max_iterations {
            let trace = SelfObserver::observe(query, &final_result.bundle, &final_result.stability);
            let diagnosis = SelfCritic::diagnose(&trace, self_model);

            if diagnosis.pattern_locked {
                self_model.register_bias(
                    "pattern_lock",
                    0.10,
                    "Reasoning became too coherent too early.",
                );
                self_model.record_failure("pattern_lock");
            }
            if diagnosis.ignored_path_score > 0.60 {
                self_model.register_bias(
                    "ignored_paths",
                    0.08,
                    "Reasoning ignored too many alternative paths.",
                );
            }
            if trace.temporal_consistency > 0.80 {
                self_model.improve_capability(
                    "temporal_reasoning",
                    0.03,
                    "Temporal consistency improved in recursive loop.",
                );
            }

            let heal_proposals = if config.allow_safe_self_heal && diagnosis.requires_heal {
                SelfHealEngine::heal(&mut engine.dag, &trace, &diagnosis)?
            } else {
                Vec::new()
            };

            let discovery_questions = if diagnosis.requires_discovery {
                SelfDiscoveryEngine::generate_questions(&trace, &diagnosis)
            } else {
                Vec::new()
            };

            // Re-run after safe healing. In later versions, discovery questions can
            // trigger tool calls/external evidence ingestion before this rerun.
            final_result = engine.query(query, at, depth);
            let score_gain = (final_result.stability.score - last_score).abs();
            last_score = final_result.stability.score;

            iterations.push(RecursiveIteration {
                iteration,
                trace,
                diagnosis_notes: diagnosis.notes.clone(),
                heal_proposals,
                discovery_questions,
                stability_after_iteration: final_result.stability.score,
            });

            if final_result.stability.score >= config.stop_when_stability_above
                && score_gain < config.stop_when_discovery_gain_below
                && !diagnosis.pattern_locked
            {
                break;
            }
        }

        Ok(RecursiveLoopResult {
            final_query_result: final_result,
            self_model: self_model.clone(),
            iterations,
        })
    }
}
