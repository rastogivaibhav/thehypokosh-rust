#![allow(dead_code)]

use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Datelike, NaiveDate, TimeZone, Utc};
use csv::ReaderBuilder;
use serde::{Deserialize, Serialize};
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

#[derive(Debug, Deserialize)]
pub struct ProofStackManifest {
    pub schema: String,
    pub claims: Vec<String>,
    pub datasets: Vec<ProofScenarioSpec>,
}

#[derive(Debug, Deserialize)]
pub struct ProofScenarioSpec {
    pub id: String,
    pub label: String,
    pub role: String,
    pub source_url: String,
    pub license: String,
    pub adapter: String,
    pub status: String,
    pub input: Option<String>,
    pub queries: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ProofScenarioResult {
    pub id: String,
    pub label: String,
    pub status: String,
    pub reason: String,
    pub executed: bool,
    pub ingest: Option<serde_json::Value>,
    pub queries: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct ProofStackReport {
    pub schema: String,
    pub claims: Vec<String>,
    pub scenarios: Vec<ProofScenarioResult>,
}

pub fn run_memory_lab(args: &[String]) -> Result<(), Box<dyn Error>> {
    match args.first().map(String::as_str) {
        Some("ingest") => ingest_command(&args[1..]),
        Some("query") => query_command(&args[1..]),
        Some("benchmark") => benchmark_command(&args[1..]),
        _ => {
            print_memory_lab_help();
            Ok(())
        }
    }
}

pub fn run_proof_stack(args: &[String]) -> Result<(), Box<dyn Error>> {
    let opts = parse_options(args);
    let manifest_path = required_path(&opts, "manifest")?;
    let memory = required_path(&opts, "memory")?;
    let reports = required_path(&opts, "reports")?;
    fs::create_dir_all(&memory)?;
    fs::create_dir_all(&reports)?;

    let manifest_root = manifest_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let manifest: ProofStackManifest = serde_json::from_str(&fs::read_to_string(&manifest_path)?)?;

    let mut scenarios = Vec::new();
    for scenario in &manifest.datasets {
        scenarios.push(run_proof_stack_scenario(
            scenario,
            &manifest_root,
            &memory,
            &reports,
        )?);
    }

    let report = ProofStackReport {
        schema: "thehypokosh.proof_stack.report.v1".into(),
        claims: manifest.claims,
        scenarios,
    };

    let json_path = reports.join("proof-stack-report.json");
    let md_path = reports.join("proof-stack-report.md");
    fs::write(&json_path, serde_json::to_string_pretty(&report)?)?;
    fs::write(&md_path, proof_stack_markdown(&report))?;
    println!("wrote {}", json_path.display());
    println!("wrote {}", md_path.display());
    Ok(())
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

fn run_proof_stack_scenario(
    scenario: &ProofScenarioSpec,
    manifest_root: &Path,
    memory: &Path,
    reports: &Path,
) -> Result<ProofScenarioResult, Box<dyn Error>> {
    let input_path = scenario
        .input
        .as_ref()
        .map(|p| resolve_relative_path(manifest_root, p))
        .filter(|p| p.exists());
    let queries_path = scenario
        .queries
        .as_ref()
        .map(|p| resolve_relative_path(manifest_root, p))
        .filter(|p| p.exists());

    if scenario.status != "ready" || input_path.is_none() || queries_path.is_none() {
        return Ok(ProofScenarioResult {
            id: scenario.id.clone(),
            label: scenario.label.clone(),
            status: "skipped".into(),
            reason: scenario
                .notes
                .clone()
                .unwrap_or_else(|| "external dataset not mounted locally".into()),
            executed: false,
            ingest: None,
            queries: None,
        });
    }

    let scenario_memory = memory.join(&scenario.id);
    let scenario_reports = reports.join(&scenario.id);
    fs::create_dir_all(&scenario_memory)?;
    fs::create_dir_all(&scenario_reports)?;

    let input_path = input_path.unwrap();
    let queries_path = queries_path.unwrap();
    let ingest_summary = ingest_csv(&input_path, &scenario_memory)?;
    let query_specs: Vec<QuerySpec> = serde_json::from_str(&fs::read_to_string(queries_path)?)?;
    let engine = ReasoningEngine::open(&scenario_memory)?;
    let query_reports: Vec<_> = query_specs
        .iter()
        .map(|spec| {
            let at = parse_time(&spec.at).expect("proof stack date should parse");
            query_report(&engine, &spec.query, at, spec.depth.unwrap_or(3))
        })
        .collect();

    let report = json!({
        "schema": "thehypokosh.proof_stack.scenario.v1",
        "scenario": scenario.id,
        "ingest": ingest_summary,
        "queries": query_reports,
    });
    let json_path = scenario_reports.join("scenario-report.json");
    let md_path = scenario_reports.join("scenario-report.md");
    fs::write(&json_path, serde_json::to_string_pretty(&report)?)?;
    fs::write(&md_path, markdown_report(&report))?;

    Ok(ProofScenarioResult {
        id: scenario.id.clone(),
        label: scenario.label.clone(),
        status: "executed".into(),
        reason: format!("adapter {} produced local report", scenario.adapter),
        executed: true,
        ingest: Some(report["ingest"].clone()),
        queries: Some(report["queries"].clone()),
    })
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
    let mut out = String::from("# TheHypoKosh Benchmark Report\n\n");
    if let Some(scenarios) = report["scenarios"].as_array() {
        out.push_str("## Scenarios\n\n");
        for scenario in scenarios {
            out.push_str(&format!(
                "- `{}`: status `{}` - {}\n",
                scenario["id"].as_str().unwrap_or(""),
                scenario["status"].as_str().unwrap_or(""),
                scenario["reason"].as_str().unwrap_or("")
            ));
        }
    } else {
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
    }
    out
}

fn proof_stack_markdown(report: &ProofStackReport) -> String {
    let mut out = String::from("# TheHypoKosh Proof Stack Report\n\n");
    out.push_str("## Claims\n\n");
    for claim in &report.claims {
        out.push_str(&format!("- {}\n", claim));
    }
    out.push_str("\n## Scenarios\n\n");
    for scenario in &report.scenarios {
        out.push_str(&format!(
            "- `{}`: status `{}` - {}\n",
            scenario.id, scenario.status, scenario.reason
        ));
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

fn resolve_relative_path(manifest_root: &Path, rel: &str) -> PathBuf {
    let candidate = manifest_root.join(rel);
    if candidate.exists() {
        return candidate;
    }
    manifest_root
        .parent()
        .map(|parent| parent.join(rel))
        .unwrap_or(candidate)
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

fn print_memory_lab_help() {
    eprintln!(
        "usage:
  memory_lab ingest --input data/sample_memory.csv --memory /memory
  memory_lab query --memory /memory --query \"delivery deadline\" --at 2025-06-01 --depth 3
  memory_lab benchmark --input data/sample_memory.csv --queries data/sample_queries.json --memory /memory --reports /reports
  proof_suite --manifest benchmarks/proof_stack.json --memory /memory --reports /reports"
    );
}
