use chrono::Utc;
use thehypokosh_core::model::{EdgeType, FactSource};
use thehypokosh_core::ReasoningEngine;

#[test]
fn ingest_and_query() {
    let root = tempfile::tempdir().unwrap();
    let mut engine = ReasoningEngine::open(root.path()).unwrap();
    let now = Utc::now();
    let a = engine
        .ingest(
            "apples fall toward earth".into(),
            now,
            now,
            None,
            0.9,
            FactSource::User,
        )
        .unwrap();
    let b = engine
        .ingest(
            "moon follows curved path".into(),
            now,
            now,
            None,
            0.8,
            FactSource::User,
        )
        .unwrap();
    engine
        .add_edge(a, b, EdgeType::StructurallySimilar, 0.6, "test".into())
        .unwrap();
    let result = engine.query("falling bodies and moon", now, 2);
    assert!(!result.bundle.fibers.is_empty());
}
