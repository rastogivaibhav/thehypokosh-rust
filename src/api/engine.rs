use chrono::{DateTime, Utc};
use std::path::Path;
use uuid::Uuid;

use crate::discovery::{CuriosityEscape, CuriosityTrigger, NeedEngine, EpistemicNeed};
use crate::error::Result;
use crate::model::{CausalEdge, EdgeType, FactSource, TemporalFact};
use crate::reasoning::{CorrectiveEscape, FiberBundle, LyapunovCritic, StabilityResult};
use crate::retrieval::{resonance_profile, CausalRetrieval};
use crate::storage::CausalDAG;
use crate::self_loop::{RecursiveDiscoveryLoop, RecursiveLoopConfig, RecursiveLoopResult, SelfModel};

#[derive(Debug, Clone)]
pub struct QueryResult {
    pub bundle: FiberBundle,
    pub stability: StabilityResult,
    pub corrective_escape_triggered: bool,
    pub curiosity_trigger: Option<CuriosityTrigger>,
    pub epistemic_needs: Vec<EpistemicNeed>,
}

pub struct ReasoningEngine {
    pub dag: CausalDAG,
    retriever: CausalRetrieval,
    critic: LyapunovCritic,
}

impl ReasoningEngine {
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        Ok(Self { dag: CausalDAG::open(root)?, retriever: CausalRetrieval::default(), critic: LyapunovCritic::default() })
    }

    pub fn ingest(&mut self, content: String, documented_at: DateTime<Utc>, valid_from: DateTime<Utc>, valid_until: Option<DateTime<Utc>>, confidence: f64, source: FactSource) -> Result<String> {
        let fact = TemporalFact {
            id: Uuid::new_v4().to_string(),
            resonance_profile: resonance_profile(&content),
            content,
            ingested_at: Utc::now(),
            documented_at,
            valid_from,
            valid_until,
            confidence,
            source,
        };
        let id = fact.id.clone();
        self.dag.add_fact(fact)?;
        Ok(id)
    }

    pub fn add_edge(&mut self, source_id: String, target_id: String, edge_type: EdgeType, confidence: f64, established_by: String) -> Result<String> {
        let now = Utc::now();
        let edge = CausalEdge { id: Uuid::new_v4().to_string(), source_id, target_id, edge_type, confidence, valid_from: now, valid_until: None, established_by };
        let id = edge.id.clone();
        self.dag.add_edge(edge)?;
        Ok(id)
    }

    /// Runs the recursive self-healing discovery loop over a query.
    ///
    /// This is the non-convergent mode: it answers, observes itself, diagnoses
    /// weak reasoning, applies safe self-heal proposals, generates discovery
    /// questions, updates the SelfModel, and repeats until the loop stabilizes
    /// or reaches the configured iteration cap.
    pub fn recursive_query(&mut self, self_model: &mut SelfModel, query: &str, at: DateTime<Utc>, depth: usize, config: RecursiveLoopConfig) -> Result<RecursiveLoopResult> {
        RecursiveDiscoveryLoop::run(self, self_model, query, at, depth, config)
    }

    pub fn query(&self, query: &str, at: DateTime<Utc>, depth: usize) -> QueryResult {
        let candidates = self.retriever.retrieve(&self.dag, query, at, depth);
        let mut bundle = FiberBundle::build(&self.dag, &candidates, at, depth);
        let mut stability = self.critic.evaluate(&self.dag, &bundle, at);
        let corrective_escape_triggered = !matches!(stability.status, crate::reasoning::StabilityStatus::Stable);
        if corrective_escape_triggered {
            bundle = CorrectiveEscape::escape(&self.dag, bundle, &candidates, &stability, at, depth);
            stability = self.critic.evaluate(&self.dag, &bundle, at);
        }
        let curiosity_trigger = CuriosityEscape::should_escape(&bundle, &stability);
        let epistemic_needs = NeedEngine::derive(&stability);
        QueryResult { bundle, stability, corrective_escape_triggered, curiosity_trigger, epistemic_needs }
    }
}
