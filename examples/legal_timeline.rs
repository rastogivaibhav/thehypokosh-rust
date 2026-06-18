use chrono::{TimeZone, Utc};
use thehypokosh_core::model::{EdgeType, FactSource};
use thehypokosh_core::ReasoningEngine;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::temp_dir().join("thehypokosh-legal-timeline-example");
    let mut engine = ReasoningEngine::open(&root)?;

    let filed = Utc.with_ymd_and_hms(2025, 1, 10, 0, 0, 0).unwrap();
    let heard = Utc.with_ymd_and_hms(2025, 2, 20, 0, 0, 0).unwrap();
    let decided = Utc.with_ymd_and_hms(2025, 3, 15, 0, 0, 0).unwrap();

    let petition = engine.ingest(
        "petition filed alleging delay in public benefits".into(),
        filed,
        filed,
        None,
        0.95,
        FactSource::Receipt,
    )?;
    let hearing = engine.ingest(
        "court heard arguments on administrative delay".into(),
        heard,
        heard,
        None,
        0.90,
        FactSource::Receipt,
    )?;
    let order = engine.ingest(
        "court ordered agency to decide benefits claim within four weeks".into(),
        decided,
        decided,
        None,
        0.92,
        FactSource::Receipt,
    )?;

    engine.add_edge(
        petition,
        hearing.clone(),
        EdgeType::Enables,
        0.85,
        "case chronology".into(),
    )?;
    engine.add_edge(
        hearing,
        order,
        EdgeType::Causes,
        0.80,
        "case chronology".into(),
    )?;

    let result = engine.query("administrative delay benefits order", decided, 3);
    println!("verdict: {:?}", result.answer.verdict);
    println!("summary: {}", result.answer.summary);
    println!("supporting facts: {:?}", result.answer.supporting_facts);

    Ok(())
}
