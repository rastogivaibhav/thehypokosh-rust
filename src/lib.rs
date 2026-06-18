//! TheHypoKosh Core
//!
//! A Rust-first temporal causal memory and non-convergent reasoning substrate.
//! The design intentionally avoids normal RAG convergence: it preserves time,
//! causality, alternatives, instability, curiosity, analogy, abstraction,
//! hypotheses, and epistemic need.

pub mod api;
pub mod discovery;
pub mod error;
pub mod evaluation;
pub mod model;
pub mod reasoning;
pub mod retrieval;
pub mod runtime;
pub mod self_loop;
pub mod storage;

pub use api::engine::{QueryResult, ReasoningEngine};
pub use error::{KoshError, Result};
