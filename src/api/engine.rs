use chrono::{DateTime, Utc};
use std::path::Path;
use uuid::Uuid;

use crate::discovery::{CuriosityEscape, CuriosityTrigger, EpistemicNeed, NeedEngine};
use crate::error::Result;
use crate::model::{CausalEdge, EdgeOrigin, EdgeType, FactId, FactSource, TemporalFact};
use crate::reasoning::{CorrectiveEscape, FiberBundle, LyapunovCritic, StabilityResult};
use crate::retrieval::{resonance_profile, CausalRetrieval};
use crate::runtime::NonConvergenceGuard;
use crate::self_loop::{
    RecursiveDiscoveryLoop, RecursiveLoopConfig, RecursiveLoopResult, SelfModel,
};
use crate::storage::CausalDAG;

#[derive(Debug, Clone)]
pub struct QueryResult {
    pub bundle: FiberBundle,
    pub stability: StabilityResult,
    pub corrective_escape_triggered: bool,
    pub non_convergence_decision: String,
    pub curiosity_trigger: Option<CuriosityTrigger>,
    pub epistemic_needs: Vec<EpistemicNeed>,
    pub answer: ReasonedAnswer,
}

#[derive(Debug, Clone)]
pub struct ReasonedAnswer {
    pub verdict: AnswerVerdict,
    pub summary: String,
    pub provenance: Vec<String>,
    pub contradictions: Vec<String>,
    pub supporting_facts: Vec<FactId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnswerVerdict {
    Supported,
    Tentative,
    InsufficientEvidence,
}

pub struct ReasoningEngine {
    pub dag: CausalDAG,
    retriever: CausalRetrieval,
    critic: LyapunovCritic,
    guard: NonConvergenceGuard,
}

impl ReasoningEngine {
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        Ok(Self {
            dag: CausalDAG::open(root)?,
            retriever: CausalRetrieval::default(),
            critic: LyapunovCritic::default(),
            guard: NonConvergenceGuard::default(),
        })
    }

    pub fn ingest(
        &mut self,
        content: String,
        documented_at: DateTime<Utc>,
        valid_from: DateTime<Utc>,
        valid_until: Option<DateTime<Utc>>,
        confidence: f64,
        source: FactSource,
    ) -> Result<String> {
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

    pub fn add_edge(
        &mut self,
        source_id: String,
        target_id: String,
        edge_type: EdgeType,
        confidence: f64,
        established_by: String,
    ) -> Result<String> {
        let now = Utc::now();
        let edge = CausalEdge {
            id: Uuid::new_v4().to_string(),
            source_id,
            target_id,
            edge_type,
            origin: EdgeOrigin::Observed,
            confidence,
            valid_from: now,
            valid_until: None,
            established_by,
        };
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
    pub fn recursive_query(
        &mut self,
        self_model: &mut SelfModel,
        query: &str,
        at: DateTime<Utc>,
        depth: usize,
        config: RecursiveLoopConfig,
    ) -> Result<RecursiveLoopResult> {
        RecursiveDiscoveryLoop::run(self, self_model, query, at, depth, config)
    }

    pub fn query(&self, query: &str, at: DateTime<Utc>, depth: usize) -> QueryResult {
        let candidates = self.retriever.retrieve(&self.dag, query, at, depth);
        let mut bundle = FiberBundle::build(&self.dag, &candidates, at, depth);
        let mut stability = self.critic.evaluate(&self.dag, &bundle, at);
        let corrective_escape_triggered =
            !matches!(stability.status, crate::reasoning::StabilityStatus::Stable);
        if corrective_escape_triggered {
            bundle =
                CorrectiveEscape::escape(&self.dag, bundle, &candidates, &stability, at, depth);
            stability = self.critic.evaluate(&self.dag, &bundle, at);
        }
        let max_confidence = bundle
            .fibers
            .values()
            .map(|f| f.max_confidence)
            .fold(0.0, f64::max);
        let non_convergence_decision = self.guard.explain(&stability, max_confidence);
        let curiosity_trigger = CuriosityEscape::should_escape(&bundle, &stability);
        let epistemic_needs = NeedEngine::derive(&stability);
        let answer = self.synthesize_answer(query, &bundle, &stability, &non_convergence_decision);
        QueryResult {
            bundle,
            stability,
            corrective_escape_triggered,
            non_convergence_decision,
            curiosity_trigger,
            epistemic_needs,
            answer,
        }
    }

    fn synthesize_answer(
        &self,
        query: &str,
        bundle: &FiberBundle,
        stability: &StabilityResult,
        decision: &str,
    ) -> ReasonedAnswer {
        let supporting_facts: Vec<FactId> =
            bundle.fibers.values().map(|f| f.fact.id.clone()).collect();
        let mut provenance = Vec::new();
        let mut contradictions = Vec::new();

        for fiber in bundle.fibers.values() {
            provenance.push(format!("{}:{:?}", fiber.fact.id, fiber.fact.source));
            if fiber
                .paths
                .iter()
                .any(|p| p.origins.iter().any(|o| !o.can_be_claimed_as_observed()))
            {
                provenance.push(format!("{}:non_observed_path", fiber.fact.id));
            }
        }
        if stability.dimensions.contradiction_score > 0.0 {
            contradictions.push("contradictory evidence remains visible in the bundle".into());
        }

        let verdict = if stability.dimensions.contradiction_score > 0.20
            || stability.dimensions.path_diversity < 0.20
        {
            AnswerVerdict::InsufficientEvidence
        } else if stability.score >= 0.70 && !decision.contains("escape") {
            AnswerVerdict::Supported
        } else {
            AnswerVerdict::Tentative
        };

        let summary = match verdict {
            AnswerVerdict::Supported => format!(
                "Supported answer for '{}' with preserved provenance and time-aware memory.",
                query
            ),
            AnswerVerdict::Tentative => format!(
                "Tentative answer for '{}' because the bundle is not fully converged.",
                query
            ),
            AnswerVerdict::InsufficientEvidence => format!(
                "Insufficient evidence to answer '{}' without hiding alternatives.",
                query
            ),
        };

        ReasonedAnswer {
            verdict,
            summary,
            provenance,
            contradictions,
            supporting_facts,
        }
    }
}
