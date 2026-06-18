//! TheHypoKosh Core.
//!
//! A Rust-first temporal causal memory and non-convergent reasoning substrate.
//! The design intentionally avoids normal RAG convergence: it preserves time,
//! causality, alternatives, instability, curiosity, analogy, abstraction,
//! hypotheses, and epistemic need.
//!
//! The primary entry point is [`ReasoningEngine`]. Consumers open an engine
//! against a local storage directory, ingest temporal facts, connect facts with
//! causal edges, and query for a [`QueryResult`] that keeps supporting facts,
//! alternatives, provenance, and instability signals visible.
//!
//! # Example
//!
//! ```rust
//! use chrono::Utc;
//! use thehypokosh_core::model::{EdgeType, FactSource};
//! use thehypokosh_core::ReasoningEngine;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let root = std::env::temp_dir().join("thehypokosh-doc-example");
//! let mut engine = ReasoningEngine::open(&root)?;
//! let now = Utc::now();
//!
//! let a = engine.ingest(
//!     "apples fall toward earth".into(),
//!     now,
//!     now,
//!     None,
//!     0.9,
//!     FactSource::User,
//! )?;
//! let b = engine.ingest(
//!     "moon follows curved path".into(),
//!     now,
//!     now,
//!     None,
//!     0.8,
//!     FactSource::User,
//! )?;
//! engine.add_edge(a, b, EdgeType::StructurallySimilar, 0.6, "docs".into())?;
//!
//! let result = engine.query("falling orbit", now, 2);
//! assert!(!result.bundle.fibers.is_empty());
//! # Ok(())
//! # }
//! ```

pub mod api;
pub mod benchmarking;
pub mod discovery;
pub mod error;
pub mod evaluation;
pub mod model;
pub mod reasoning;
pub mod retrieval;
pub mod runtime;
pub mod self_loop;
pub mod storage;

pub fn run_memory_lab(args: &[String]) -> std::result::Result<(), Box<dyn std::error::Error>> {
    benchmarking::run_memory_lab(args)
}

pub fn run_proof_stack(args: &[String]) -> std::result::Result<(), Box<dyn std::error::Error>> {
    benchmarking::run_proof_stack(args)
}

pub use api::engine::{QueryResult, ReasoningEngine};
pub use error::{KoshError, Result};
