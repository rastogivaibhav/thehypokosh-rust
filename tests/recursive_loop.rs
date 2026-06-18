use chrono::Utc;
use tempfile::tempdir;
use thehypokosh_core::model::{EdgeType, FactSource};
use thehypokosh_core::self_loop::{RecursiveLoopConfig, SelfModel};
use thehypokosh_core::{ReasoningEngine, Result};

#[test]
fn recursive_loop_runs_and_updates_self_model() -> Result<()> {
    let dir = tempdir().unwrap();
    let mut engine = ReasoningEngine::open(dir.path())?;
    let now = Utc::now();
    let a = engine.ingest(
        "Apples fall toward earth".into(),
        now,
        now,
        None,
        0.80,
        FactSource::User,
    )?;
    let b = engine.ingest(
        "The moon stays in orbit".into(),
        now,
        now,
        None,
        0.75,
        FactSource::User,
    )?;
    engine.add_edge(a, b, EdgeType::Infers, 0.30, "test".into())?;

    let mut self_model = SelfModel::default();
    let result = engine.recursive_query(
        &mut self_model,
        "falling and orbit",
        now,
        2,
        RecursiveLoopConfig {
            max_iterations: 2,
            ..Default::default()
        },
    )?;
    assert!(!result.iterations.is_empty());
    assert!(result.self_model.version >= 1);
    Ok(())
}
