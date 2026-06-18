//! Recursive self-healing discovery loop.
//!
//! This module is intentionally not an agent loop. It is a self-improvement
//! substrate over the reasoning engine: observe a trajectory, diagnose failure
//! modes, repair memory, generate missing questions, trigger escape when the
//! system is too coherent, and update a persistent self-model.

pub mod recursive_loop;
pub mod self_critic;
pub mod self_discovery;
pub mod self_heal;
pub mod self_model;
pub mod self_observer;

pub use recursive_loop::{
    RecursiveDiscoveryLoop, RecursiveIteration, RecursiveLoopConfig, RecursiveLoopResult,
};
pub use self_critic::{DiscoveryAction, HealAction, SelfCritic, SelfDiagnosis};
pub use self_discovery::{DiscoveryQuestion, DiscoveryQuestionKind, SelfDiscoveryEngine};
pub use self_heal::{HealProposal, SelfHealEngine};
pub use self_model::{SelfBias, SelfCapability, SelfModel, SelfModelUpdate};
pub use self_observer::{ObservationStep, ObservationTrace, SelfObserver};
