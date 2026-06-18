use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::path::Path;

use super::{EventLog, ReasoningEvent};
use crate::error::{KoshError, Result};
use crate::model::{CausalEdge, EdgeType, FactId, HyperEdge, TemporalFact};

#[derive(Debug)]
pub struct CausalDAG {
    pub nodes: HashMap<FactId, TemporalFact>,
    pub edges: HashMap<FactId, Vec<CausalEdge>>,
    pub hyperedges: Vec<HyperEdge>,
    pub log: EventLog,
}

impl CausalDAG {
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let log = EventLog::new(root)?;
        let mut dag = Self {
            nodes: HashMap::new(),
            edges: HashMap::new(),
            hyperedges: Vec::new(),
            log,
        };
        for event in dag.log.replay()? {
            dag.apply(event)?;
        }
        Ok(dag)
    }

    pub fn add_fact(&mut self, fact: TemporalFact) -> Result<()> {
        let event = ReasoningEvent::FactAdded { fact };
        self.apply(event.clone())?;
        self.log.append(&event)
    }

    pub fn add_edge(&mut self, edge: CausalEdge) -> Result<()> {
        let event = ReasoningEvent::CausalEdgeAdded { edge };
        self.apply(event.clone())?;
        self.log.append(&event)
    }

    pub fn add_hyperedge(&mut self, edge: HyperEdge) -> Result<()> {
        let event = ReasoningEvent::HyperEdgeAdded { edge };
        self.apply(event.clone())?;
        self.log.append(&event)
    }

    pub fn supersede_fact(
        &mut self,
        old_id: FactId,
        new_id: FactId,
        superseded_at: DateTime<Utc>,
    ) -> Result<()> {
        let old_id_for_update = old_id.clone();
        let event = ReasoningEvent::FactSuperseded { old_id, new_id };
        self.apply(event.clone())?;
        self.log.append(&event)?;
        let event = ReasoningEvent::ValidityUpdated {
            fact_id: old_id_for_update,
            new_valid_until: Some(superseded_at),
        };
        self.apply(event.clone())?;
        self.log.append(&event)
    }

    pub fn apply(&mut self, event: ReasoningEvent) -> Result<()> {
        match event {
            ReasoningEvent::FactAdded { fact } => {
                self.nodes.insert(fact.id.clone(), fact);
            }
            ReasoningEvent::CausalEdgeAdded { edge } => {
                self.edges
                    .entry(edge.source_id.clone())
                    .or_default()
                    .push(edge);
            }
            ReasoningEvent::HyperEdgeAdded { edge } => self.hyperedges.push(edge),
            ReasoningEvent::FactSuperseded { old_id, new_id } => {
                if !self.nodes.contains_key(&old_id) || !self.nodes.contains_key(&new_id) {
                    return Err(KoshError::InvalidEvent(
                        "supersession references missing fact".into(),
                    ));
                }
            }
            ReasoningEvent::ValidityUpdated {
                fact_id,
                new_valid_until,
            } => {
                self.nodes
                    .get_mut(&fact_id)
                    .ok_or_else(|| KoshError::MissingFact(fact_id.clone()))?
                    .valid_until = new_valid_until;
            }
            ReasoningEvent::TrajectoryCompleted { .. } => {}
        }
        Ok(())
    }

    pub fn valid_facts_at(&self, t: DateTime<Utc>) -> Vec<&TemporalFact> {
        self.nodes.values().filter(|f| f.is_valid_at(t)).collect()
    }

    pub fn outgoing_valid_edges(&self, fact_id: &str, t: DateTime<Utc>) -> Vec<&CausalEdge> {
        self.edges
            .get(fact_id)
            .into_iter()
            .flatten()
            .filter(|e| e.is_valid_at(t))
            .collect()
    }

    pub fn contradictions_between(&self, a: &str, b: &str, t: DateTime<Utc>) -> bool {
        self.edges.values().flatten().any(|e| {
            e.edge_type == EdgeType::Contradicts
                && e.is_valid_at(t)
                && ((e.source_id == a && e.target_id == b)
                    || (e.source_id == b && e.target_id == a))
        })
    }
}
