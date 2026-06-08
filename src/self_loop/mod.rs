//! Recursive self-healing discovery loop.
//!
//! This module is intentionally not an agent loop. It is a self-improvement
//! substrate over the reasoning engine: observe a trajectory, diagnose failure
//! modes, repair memory, generate missing questions, trigger escape when the
//! system is too coherent, and update a persistent self-model.

pub mod self_model;
pub mod self_observer;
pub mod self_critic;
pub mod self_heal;
pub mod self_discovery;
pub mod recursive_loop;

pub use self_model::{SelfModel, SelfBias, SelfCapability, SelfModelUpdate};
pub use self_observer::{SelfObserver, ObservationTrace, ObservationStep};
pub use self_critic::{SelfCritic, SelfDiagnosis, HealAction, DiscoveryAction};
pub use self_heal::{SelfHealEngine, HealProposal};
pub use self_discovery::{SelfDiscoveryEngine, DiscoveryQuestion, DiscoveryQuestionKind};
pub use recursive_loop::{RecursiveDiscoveryLoop, RecursiveLoopConfig, RecursiveLoopResult, RecursiveIteration};
