use std::env;
use std::error::Error;
use std::path::PathBuf;

use chrono::{DateTime, NaiveDate, Utc};
use csv::ReaderBuilder;
use serde::Deserialize;
use tempfile::tempdir;
use thehypokosh_core::model::{EdgeType, FactSource};
use thehypokosh_core::ReasoningEngine;

const DEFAULT_CART_DIR: &str = r"C:\Users\vrast\OneDrive\Apps\Documents\llm-kosh-cart";

#[derive(Debug, Deserialize)]
struct JudgmentRow {
    diary_no: String,
    #[serde(rename = "Judgement_type")]
    judgement_type: String,
    case_no: String,
    pet: String,
    res: String,
    pet_adv: String,
    res_adv: String,
    bench: String,
    judgement_by: String,
    judgment_dates: String,
    temp_link: String,
    language: String,
}

fn cart_dir() -> PathBuf {
    env::var("LLM_KOSH_CART_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_CART_DIR))
}

fn parse_judgment_date(raw: &str) -> DateTime<Utc> {
    if let Ok(date) = NaiveDate::parse_from_str(raw.trim(), "%d-%m-%Y") {
        return DateTime::<Utc>::from_naive_utc_and_offset(
            date.and_hms_opt(0, 0, 0).expect("midnight is valid"),
            Utc,
        );
    }
    Utc::now()
}

fn judgment_to_fact(row: &JudgmentRow) -> String {
    format!(
        "Case {} | Type {} | Petitioner {} | Petitioner counsel {} | Respondent {} | Respondent counsel {} | Bench {} | Judge {} | Diary {} | Link {} | Language {}",
        row.case_no,
        row.judgement_type,
        row.pet,
        row.pet_adv,
        row.res,
        row.res_adv,
        row.bench,
        row.judgement_by,
        row.diary_no,
        row.temp_link,
        row.language
    )
}

#[test]
fn llm_kosh_cart_ingests_and_queries() -> Result<(), Box<dyn Error>> {
    let cart_path = cart_dir();
    let csv_path = cart_path.join("judgments.csv");
    assert!(csv_path.exists(), "missing dataset: {}", csv_path.display());

    let root = tempdir()?;
    let mut engine = ReasoningEngine::open(root.path())?;
    let mut reader = ReaderBuilder::new().flexible(true).from_path(&csv_path)?;

    let mut ingested: Vec<String> = Vec::new();
    for row in reader.deserialize::<JudgmentRow>().take(12) {
        let row = row?;
        let documented_at = parse_judgment_date(&row.judgment_dates);
        let fact_content = judgment_to_fact(&row);
        let fact_id = engine.ingest(
            fact_content,
            documented_at,
            documented_at,
            None,
            0.95,
            FactSource::Receipt,
        )?;

        if let Some(prev_id) = ingested.last() {
            engine.add_edge(
                prev_id.clone(),
                fact_id.clone(),
                EdgeType::StructurallySimilar,
                0.5,
                "dataset-sequence".into(),
            )?;
        }

        ingested.push(fact_id);
    }

    assert!(
        ingested.len() >= 2,
        "expected at least two ingested judgments"
    );

    let first_fact = engine
        .dag
        .nodes
        .values()
        .find(|fact| fact.content.contains("MA-000083 - 2021"))
        .expect("expected first judgment to be ingested")
        .content
        .clone();

    let query_result = engine.query(&first_fact, Utc::now(), 3);
    assert!(
        !query_result.bundle.fibers.is_empty(),
        "dataset query should return fibers"
    );
    assert!(
        query_result
            .bundle
            .fibers
            .values()
            .any(|fiber| fiber.fact.content.contains("MA-000083 - 2021")),
        "query should recover the seed judgment"
    );
    assert!(
        query_result.bundle.fibers.len() >= 2,
        "expected chained dataset facts to produce more than one fiber"
    );

    Ok(())
}
