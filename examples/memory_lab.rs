use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Datelike, NaiveDate, TimeZone, Utc};
use csv::ReaderBuilder;
use serde::Deserialize;
use serde_json::json;
use thehypokosh_core::model::{EdgeType, FactSource};
use thehypokosh_core::ReasoningEngine;

#[derive(Debug, Deserialize)]
struct FactRow {
    id: String,
    content: String,
    documented_at: String,
    valid_from: String,
    valid_until: Option<String>,
    confidence: Option<f64>,
    source: Option<String>,
    edge_from: Option<String>,
    edge_type: Option<String>,
    edge_confidence: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct QuerySpec {
    query: String,
    at: String,
    depth: Option<usize>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("ingest") => ingest_command(&args[2..]),
        Some("query") => query_command(&args[2..]),
        Some("benchmark") => benchmark_command(&args[2..]),
        _ => {
            print_help();
            Ok(())
        }
    }
}

fn ingest_command(args: &[String]) -> Result<(), Box<dyn Error>> {
    let opts = parse_options(args);
    let input = required_path(&opts, "input")?;
    let memory = required_path(&opts, "memory")?;
    let summary = ingest_csv(&input, &memory)?;
    println!("{}", serde_json::to_string_pretty(&summary)?);
    Ok(())
}

fn query_command(args: &[String]) -> Result<(), Box<dyn Error>> {
    let opts = parse_options(args);
    let memory = required_path(&opts, "memory")?;
    let query = required_value(&opts, "query")?;
    let at = parse_time(required_value(&opts, "at")?)?;
    let depth = opts
        .get("depth")
        .map(|v| v.parse())
        .transpose()?
        .unwrap_or(3);

    let engine = ReasoningEngine::open(memory)?;
    let report = query_report(&engine, query, at, depth);
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

fn benchmark_command(args: &[String]) -> Result<(), Box<dyn Error>> {
    let opts = parse_options(args);
    let input = required_path(&opts, "input")?;
    let queries = required_path(&opts, "queries")?;
    let memory = required_path(&opts, "memory")?;
    let reports = required_path(&opts, "reports")?;

    fs::create_dir_all(&memory)?;
    fs::create_dir_all(&reports)?;

    let ingest_summary = ingest_csv(&input, &memory)?;
    let query_specs: Vec<QuerySpec> = serde_json::from_str(&fs::read_to_string(queries)?)?;
    let engine = ReasoningEngine::open(&memory)?;
    let query_reports: Vec<_> = query_specs
        .iter()
        .map(|spec| {
            let at = parse_time(&spec.at).expect("sample query date should parse");
            query_report(&engine, &spec.query, at, spec.depth.unwrap_or(3))
        })
        .collect();

    let report = json!({
        "schema": "thehypokosh.memory_lab.v1",
        "ingest": ingest_summary,
        "queries": query_reports,
    });
    let json_path = reports.join("memory-lab-report.json");
    let md_path = reports.join("memory-lab-report.md");
    fs::write(&json_path, serde_json::to_string_pretty(&report)?)?;
    fs::write(&md_path, markdown_report(&report))?;

    println!("wrote {}", json_path.display());
    println!("wrote {}", md_path.display());
    Ok(())
}

fn ingest_csv(input: &Path, memory: &Path) -> Result<serde_json::Value, Box<dyn Error>> {
    let mut engine = ReasoningEngine::open(memory)?;
    let mut reader = ReaderBuilder::new().flexible(true).from_path(input)?;
    let mut aliases = HashMap::new();
    let mut facts = 0usize;
    let mut edges = 0usize;

    for row in reader.deserialize::<FactRow>() {
        let row = row?;
        let fact_id = engine.ingest(
            row.content,
            parse_time(&row.documented_at)?,
            parse_time(&row.valid_from)?,
            row.valid_until.as_deref().map(parse_time).transpose()?,
            row.confidence.unwrap_or(0.8),
            parse_source(row.source.as_deref().unwrap_or("User")),
        )?;
        aliases.insert(row.id.clone(), fact_id.clone());
        facts += 1;

        if let Some(edge_from) = row.edge_from {
            let source_id = aliases
                .get(&edge_from)
                .ok_or_else(|| format!("edge_from references unknown row id: {edge_from}"))?
                .clone();
            engine.add_edge(
                source_id,
                fact_id,
                parse_edge_type(row.edge_type.as_deref().unwrap_or("Infers")),
                row.edge_confidence.unwrap_or(0.7),
                "memory-lab-ingest".to_string(),
            )?;
            edges += 1;
        }
    }

    Ok(json!({
        "facts_ingested": facts,
        "edges_ingested": edges,
        "memory": memory.display().to_string(),
    }))
}

fn query_report(
    engine: &ReasoningEngine,
    query: &str,
    at: DateTime<Utc>,
    depth: usize,
) -> serde_json::Value {
    let started = std::time::Instant::now();
    let result = engine.query(query, at, depth);
    let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;

    json!({
        "query": query,
        "at": at.to_rfc3339(),
        "depth": depth,
        "elapsed_ms": elapsed_ms,
        "verdict": format!("{:?}", result.answer.verdict),
        "summary": result.answer.summary,
        "stability_score": result.stability.score,
        "stability_status": format!("{:?}", result.stability.status),
        "fiber_count": result.bundle.fibers.len(),
        "path_count": result.bundle.path_count(),
        "corrective_escape_triggered": result.corrective_escape_triggered,
        "curiosity_trigger": result.curiosity_trigger.map(|t| format!("{t:?}")),
        "epistemic_need_count": result.epistemic_needs.len(),
        "contradictions": result.answer.contradictions,
        "supporting_fact_count": result.answer.supporting_facts.len(),
        "provenance_count": result.answer.provenance.len(),
    })
}

fn markdown_report(report: &serde_json::Value) -> String {
    let mut out = String::from("# TheHypoKosh Memory Lab Report\n\n");
    out.push_str("## Ingest\n\n");
    out.push_str(&format!(
        "- facts ingested: {}\n- edges ingested: {}\n\n",
        report["ingest"]["facts_ingested"], report["ingest"]["edges_ingested"]
    ));
    out.push_str("## Queries\n\n");
    if let Some(queries) = report["queries"].as_array() {
        for query in queries {
            out.push_str(&format!(
                "- `{}`: verdict `{}`, stability `{}` ({}) with {} fibers and {} paths\n",
                query["query"].as_str().unwrap_or(""),
                query["verdict"].as_str().unwrap_or(""),
                query["stability_status"].as_str().unwrap_or(""),
                query["stability_score"],
                query["fiber_count"],
                query["path_count"]
            ));
        }
    }
    out
}

fn parse_options(args: &[String]) -> HashMap<String, String> {
    let mut opts = HashMap::new();
    let mut i = 0usize;
    while i < args.len() {
        if let Some(key) = args[i].strip_prefix("--") {
            if let Some(value) = args.get(i + 1) {
                opts.insert(key.to_string(), value.clone());
                i += 2;
                continue;
            }
        }
        i += 1;
    }
    opts
}

fn required_value<'a>(
    opts: &'a HashMap<String, String>,
    key: &str,
) -> Result<&'a str, Box<dyn Error>> {
    opts.get(key)
        .map(String::as_str)
        .ok_or_else(|| format!("missing --{key}").into())
}

fn required_path(opts: &HashMap<String, String>, key: &str) -> Result<PathBuf, Box<dyn Error>> {
    Ok(PathBuf::from(required_value(opts, key)?))
}

fn parse_time(raw: &str) -> Result<DateTime<Utc>, Box<dyn Error>> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return Ok(dt.with_timezone(&Utc));
    }
    let date = NaiveDate::parse_from_str(raw, "%Y-%m-%d")?;
    Ok(Utc
        .with_ymd_and_hms(date.year(), date.month(), date.day(), 0, 0, 0)
        .unwrap())
}

fn parse_source(raw: &str) -> FactSource {
    match raw {
        "Receipt" => FactSource::Receipt,
        "Agent" => FactSource::Agent,
        "Inference" => FactSource::Inference,
        "Abstraction" => FactSource::Abstraction,
        "Hypothesis" => FactSource::Hypothesis,
        _ => FactSource::User,
    }
}

fn parse_edge_type(raw: &str) -> EdgeType {
    match raw {
        "Enables" => EdgeType::Enables,
        "Causes" => EdgeType::Causes,
        "Contradicts" => EdgeType::Contradicts,
        "Supersedes" => EdgeType::Supersedes,
        "Resembles" => EdgeType::Resembles,
        "Inverts" => EdgeType::Inverts,
        "MapsTo" => EdgeType::MapsTo,
        "RhymesWith" => EdgeType::RhymesWith,
        "StructurallySimilar" => EdgeType::StructurallySimilar,
        "ContrastsWith" => EdgeType::ContrastsWith,
        _ => EdgeType::Infers,
    }
}

fn print_help() {
    eprintln!(
        "usage:
  memory_lab ingest --input data/sample_memory.csv --memory /memory
  memory_lab query --memory /memory --query \"delivery deadline\" --at 2025-06-01 --depth 3
  memory_lab benchmark --input data/sample_memory.csv --queries data/sample_queries.json --memory /memory --reports /reports"
    );
}
