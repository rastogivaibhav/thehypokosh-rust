use chrono::{TimeZone, Utc};
use thehypokosh_core::model::{EdgeType, FactSource};
use thehypokosh_core::ReasoningEngine;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::temp_dir().join("thehypokosh-contradiction-example");
    let mut engine = ReasoningEngine::open(&root)?;
    let observed_at = Utc.with_ymd_and_hms(2025, 6, 1, 0, 0, 0).unwrap();

    let first = engine.ingest(
        "contract clause requires delivery within 30 days".into(),
        observed_at,
        observed_at,
        None,
        0.90,
        FactSource::Receipt,
    )?;
    let second = engine.ingest(
        "later amendment allows delivery within 90 days".into(),
        observed_at,
        observed_at,
        None,
        0.88,
        FactSource::Receipt,
    )?;

    engine.add_edge(
        first,
        second,
        EdgeType::Contradicts,
        0.75,
        "contract review".into(),
    )?;

    let result = engine.query("delivery deadline", observed_at, 2);
    println!("verdict: {:?}", result.answer.verdict);
    println!("contradictions: {:?}", result.answer.contradictions);
    println!("epistemic needs: {}", result.epistemic_needs.len());

    Ok(())
}
