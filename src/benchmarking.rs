use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Datelike, NaiveDate, TimeZone, Utc};
use csv::ReaderBuilder;
use csv::StringRecord;
use serde::{Deserialize, Serialize};
use serde_json::json;
use serde_json::Value;

use crate::model::{EdgeType, FactSource};
use crate::ReasoningEngine;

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
        Some("feverous-benchmark") => feverous_benchmark_command(&args[1..]),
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
    let adapter = opts.get("adapter").map(String::as_str);

    fs::create_dir_all(&memory)?;
    fs::create_dir_all(&reports)?;

    let ingest_summary = ingest_input(&input, &memory, adapter)?;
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

fn feverous_benchmark_command(args: &[String]) -> Result<(), Box<dyn Error>> {
    let opts = parse_options(args);
    let input = required_path(&opts, "input")?;
    let queries = required_path(&opts, "queries")?;
    let memory = required_path(&opts, "memory")?;
    let reports = required_path(&opts, "reports")?;

    fs::create_dir_all(&memory)?;
    fs::create_dir_all(&reports)?;

    let ingest_summary = ingest_feverous_jsonl(&input, &memory)?;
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

fn ingest_input(
    input: &Path,
    memory: &Path,
    adapter_hint: Option<&str>,
) -> Result<serde_json::Value, Box<dyn Error>> {
    if matches!(adapter_hint, Some("feverous-jsonl")) {
        return ingest_feverous_jsonl(input, memory);
    }
    if matches!(adapter_hint, Some("timeqa-json")) {
        return ingest_timeqa_json(input, memory);
    }
    if matches!(adapter_hint, Some("tkgl-smallpedia")) {
        return ingest_csv(input, memory);
    }
    match input.extension().and_then(|ext| ext.to_str()) {
        Some("json") | Some("jsonl") => {
            let text = fs::read_to_string(input)?;
            if looks_like_feverous_jsonl(&text) {
                ingest_feverous_jsonl_text(&text, input, memory)
            } else {
                ingest_timeqa_json_text(&text, input, memory)
            }
        }
        _ => ingest_csv(input, memory),
    }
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
    let ingest_summary = match scenario.adapter.as_str() {
        "feverous-jsonl" => ingest_feverous_jsonl(&input_path, &scenario_memory)?,
        "timeqa-json" => ingest_timeqa_json(&input_path, &scenario_memory)?,
        "tkgl-smallpedia-csv" | "tkgl-smallpedia" => ingest_csv(&input_path, &scenario_memory)?,
        _ => ingest_input(&input_path, &scenario_memory, Some(&scenario.adapter))?,
    };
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

pub fn ingest_csv(input: &Path, memory: &Path) -> Result<serde_json::Value, Box<dyn Error>> {
    let mut reader = ReaderBuilder::new().flexible(true).from_path(input)?;
    let headers = reader.headers()?.clone();
    if is_memory_lab_headers(&headers) {
        return ingest_memory_lab_csv(reader, memory);
    }
    if is_criteo_uplift_headers(&headers) {
        return ingest_criteo_uplift_csv(reader, &headers, memory);
    }
    if is_qa_benchmark_headers(&headers) {
        return ingest_qa_benchmark_csv(reader, &headers, memory);
    }
    if is_tkgl_smallpedia_path(input) || is_tkgl_smallpedia_headers(&headers) {
        return ingest_tkgl_smallpedia_csv(reader, &headers, memory);
    }
    Err(format!(
        "unsupported CSV schema in {}: expected memory lab, Criteo uplift, QA benchmark, or tkgl-smallpedia headers",
        input.display()
    )
    .into())
}

pub fn ingest_timeqa_json(
    input: &Path,
    memory: &Path,
) -> Result<serde_json::Value, Box<dyn Error>> {
    let text = fs::read_to_string(input)?;
    ingest_timeqa_json_text(&text, input, memory)
}

fn ingest_timeqa_json_text(
    text: &str,
    input: &Path,
    memory: &Path,
) -> Result<serde_json::Value, Box<dyn Error>> {
    let examples = parse_timeqa_examples(text, input)?;

    let mut engine = ReasoningEngine::open(memory)?;
    let mut facts = 0usize;
    let mut edges = 0usize;
    let mut previous_id: Option<String> = None;

    for example in examples {
        let content_variants = timeqa_example_contents(&example);
        for (q_idx, content) in content_variants.into_iter().enumerate() {
            let documented_at = Utc
                .with_ymd_and_hms(2025, 1, 1, 0, 0, 0)
                .single()
                .expect("static benchmark date should be valid");
            let ingested_id = engine.ingest(
                format!("timeqa_question_index={q_idx}; {content}"),
                documented_at,
                documented_at,
                None,
                0.8,
                FactSource::Receipt,
            )?;
            facts += 1;
            if let Some(prev) = previous_id.take() {
                engine.add_edge(
                    prev,
                    ingested_id.clone(),
                    EdgeType::StructurallySimilar,
                    0.55,
                    "timeqa-adapter".to_string(),
                )?;
                edges += 1;
            }
            previous_id = Some(ingested_id.clone());
        }
    }

    Ok(json!({
        "facts_ingested": facts,
        "edges_ingested": edges,
        "memory": memory.display().to_string(),
        "adapter": "timeqa-json",
    }))
}

pub fn ingest_feverous_jsonl(
    input: &Path,
    memory: &Path,
) -> Result<serde_json::Value, Box<dyn Error>> {
    let text = fs::read_to_string(input)?;
    ingest_feverous_jsonl_text(&text, input, memory)
}

fn ingest_feverous_jsonl_text(
    text: &str,
    input: &Path,
    memory: &Path,
) -> Result<serde_json::Value, Box<dyn Error>> {
    let examples = parse_feverous_examples(text, input)?;

    let mut engine = ReasoningEngine::open(memory)?;
    let mut facts = 0usize;
    let mut edges = 0usize;
    let mut previous_id: Option<String> = None;

    for example in examples {
        let content = feverous_example_content(&example);
        let documented_at = Utc
            .with_ymd_and_hms(2025, 1, 1, 0, 0, 0)
            .single()
            .expect("static benchmark date should be valid");
        let ingested_id = engine.ingest(
            content,
            documented_at,
            documented_at,
            None,
            0.8,
            FactSource::Receipt,
        )?;
        facts += 1;
        if let Some(prev) = previous_id.take() {
            engine.add_edge(
                prev,
                ingested_id.clone(),
                EdgeType::StructurallySimilar,
                0.5,
                "feverous-adapter".to_string(),
            )?;
            edges += 1;
        }
        previous_id = Some(ingested_id);
    }

    Ok(json!({
        "facts_ingested": facts,
        "edges_ingested": edges,
        "memory": memory.display().to_string(),
        "adapter": "feverous-jsonl",
    }))
}

fn timeqa_example_contents(example: &Value) -> Vec<String> {
    if let Some(question) = example.get("question").and_then(Value::as_str) {
        let context = example.get("context").and_then(Value::as_str).unwrap_or("");
        let targets = example
            .get("targets")
            .and_then(Value::as_array)
            .map(|targets| {
                targets
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(" | ")
            })
            .unwrap_or_else(|| "no-targets".into());
        let paragraphs = example
            .get("paragraphs")
            .and_then(Value::as_array)
            .map(|paragraphs| {
                paragraphs
                    .iter()
                    .filter_map(|para| {
                        let title = para.get("title").and_then(Value::as_str).unwrap_or("");
                        let text = para.get("text").and_then(Value::as_str).unwrap_or("");
                        if title.is_empty() && text.is_empty() {
                            None
                        } else {
                            Some(format!("{title}: {text}"))
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" | ")
            })
            .unwrap_or_else(|| "no-paragraphs".into());
        return vec![format!(
            "question={question}; context={context}; targets={targets}; paragraphs={paragraphs}"
        )];
    }

    let index = example
        .get("index")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let t = example
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let link = example
        .get("link")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let paragraphs = example
        .get("paras")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let questions = example
        .get("questions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    questions
        .iter()
        .enumerate()
        .map(|(q_idx, question)| {
            format!(
                "index={index}; type={t}; link={link}; question_index={q_idx}; paragraphs={}; answers={}",
                paragraphs
                    .iter()
                    .filter_map(|para| {
                        let title = para.get("title").and_then(Value::as_str).unwrap_or("");
                        let text = para.get("text").and_then(Value::as_str).unwrap_or("");
                        if title.is_empty() && text.is_empty() {
                            None
                        } else {
                            Some(format!("{title}: {text}"))
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" | "),
                timeqa_question_content(question)
            )
        })
        .collect()
}

fn parse_timeqa_examples(text: &str, input: &Path) -> Result<Vec<Value>, Box<dyn Error>> {
    let trimmed = text.trim_start();
    if trimmed.starts_with('[') {
        let root: Value = serde_json::from_str(text)?;
        return root
            .as_array()
            .cloned()
            .ok_or_else(|| format!("unsupported TimeQA JSON shape in {}", input.display()).into());
    }

    let mut examples = Vec::new();
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        examples.push(serde_json::from_str::<Value>(line)?);
    }
    if examples.is_empty() {
        return Err(format!("unsupported TimeQA JSON shape in {}", input.display()).into());
    }
    Ok(examples)
}

fn parse_feverous_examples(text: &str, input: &Path) -> Result<Vec<Value>, Box<dyn Error>> {
    let mut examples = Vec::new();
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let value: Value = serde_json::from_str(line)?;
        if value.get("claim").and_then(Value::as_str).is_some() {
            examples.push(value);
        }
    }
    if examples.is_empty() {
        return Err(format!("unsupported FEVEROUS JSONL shape in {}", input.display()).into());
    }
    Ok(examples)
}

fn feverous_example_content(example: &Value) -> String {
    let claim = example
        .get("claim")
        .and_then(Value::as_str)
        .unwrap_or("unknown-claim");
    let label = example
        .get("label")
        .and_then(Value::as_str)
        .unwrap_or("unknown-label");
    let challenge = example
        .get("challenge")
        .and_then(Value::as_str)
        .unwrap_or("unknown-challenge");
    let evidence_count = example
        .get("evidence")
        .and_then(Value::as_array)
        .map(|evidence| evidence.len())
        .unwrap_or(0);
    let evidence_preview = example
        .get("evidence")
        .and_then(Value::as_array)
        .and_then(|evidence| evidence.first())
        .and_then(|first| first.get("content"))
        .and_then(Value::as_array)
        .map(|content| {
            content
                .iter()
                .filter_map(Value::as_str)
                .take(4)
                .collect::<Vec<_>>()
                .join(" | ")
        })
        .unwrap_or_else(|| "no-evidence-preview".into());
    format!(
        "claim={claim}; label={label}; challenge={challenge}; evidence_count={evidence_count}; evidence_preview={evidence_preview}"
    )
}

fn ingest_memory_lab_csv(
    mut reader: csv::Reader<std::fs::File>,
    memory: &Path,
) -> Result<serde_json::Value, Box<dyn Error>> {
    let mut engine = ReasoningEngine::open(memory)?;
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

fn ingest_criteo_uplift_csv(
    mut reader: csv::Reader<std::fs::File>,
    headers: &StringRecord,
    memory: &Path,
) -> Result<serde_json::Value, Box<dyn Error>> {
    let mut engine = ReasoningEngine::open(memory)?;
    let mut facts = 0usize;
    let mut edges = 0usize;
    let mut previous_id: Option<String> = None;

    for record in reader.records() {
        let record = record?;
        let content = criteo_record_to_content(headers, &record);
        let documented_at = Utc
            .with_ymd_and_hms(2025, 1, 1, 0, 0, 0)
            .single()
            .expect("static benchmark date should be valid");
        let ingested_id = engine.ingest(
            content,
            documented_at,
            documented_at,
            None,
            0.8,
            FactSource::Receipt,
        )?;
        facts += 1;
        if let Some(prev) = previous_id.take() {
            engine.add_edge(
                prev,
                ingested_id.clone(),
                EdgeType::Infers,
                0.6,
                "criteo-uplift-adapter".to_string(),
            )?;
            edges += 1;
        }
        previous_id = Some(ingested_id.clone());
    }

    Ok(json!({
        "facts_ingested": facts,
        "edges_ingested": edges,
        "memory": memory.display().to_string(),
        "adapter": "criteo-uplift",
    }))
}

fn criteo_record_to_content(headers: &StringRecord, record: &StringRecord) -> String {
    headers
        .iter()
        .zip(record.iter())
        .map(|(header, value)| format!("{header}={value}"))
        .collect::<Vec<_>>()
        .join("; ")
}

fn ingest_qa_benchmark_csv(
    mut reader: csv::Reader<std::fs::File>,
    headers: &StringRecord,
    memory: &Path,
) -> Result<serde_json::Value, Box<dyn Error>> {
    let mut engine = ReasoningEngine::open(memory)?;
    let mut facts = 0usize;
    let mut edges = 0usize;
    let mut previous_id: Option<String> = None;

    for record in reader.records() {
        let record = record?;
        let content = qa_record_to_content(headers, &record);
        let documented_at = Utc
            .with_ymd_and_hms(2025, 1, 1, 0, 0, 0)
            .single()
            .expect("static benchmark date should be valid");
        let ingested_id = engine.ingest(
            content,
            documented_at,
            documented_at,
            None,
            0.8,
            FactSource::Receipt,
        )?;
        facts += 1;
        if let Some(prev) = previous_id.take() {
            engine.add_edge(
                prev,
                ingested_id.clone(),
                EdgeType::StructurallySimilar,
                0.55,
                "qa-benchmark-adapter".to_string(),
            )?;
            edges += 1;
        }
        previous_id = Some(ingested_id.clone());
    }

    Ok(json!({
        "facts_ingested": facts,
        "edges_ingested": edges,
        "memory": memory.display().to_string(),
        "adapter": "qa-benchmark",
    }))
}

fn qa_record_to_content(headers: &StringRecord, record: &StringRecord) -> String {
    headers
        .iter()
        .zip(record.iter())
        .map(|(header, value)| format!("{header}={value}"))
        .collect::<Vec<_>>()
        .join("; ")
}

fn ingest_tkgl_smallpedia_csv(
    mut reader: csv::Reader<std::fs::File>,
    headers: &StringRecord,
    memory: &Path,
) -> Result<serde_json::Value, Box<dyn Error>> {
    let mut engine = ReasoningEngine::open(memory)?;
    let mut nodes: HashMap<String, String> = HashMap::new();
    let mut facts = 0usize;
    let mut edges = 0usize;

    for record in reader.records() {
        let record = record?;
        let ts = csv_field(headers, &record, "ts").unwrap_or("unknown-ts");
        let head = csv_field(headers, &record, "head").unwrap_or("unknown-head");
        let tail = csv_field(headers, &record, "tail").unwrap_or("unknown-tail");
        let relation = csv_field(headers, &record, "relation_type").unwrap_or("unknown-rel");
        let head_id = ensure_tkg_node(&mut engine, &mut nodes, head, ts, "head")?;
        let tail_id = ensure_tkg_node(&mut engine, &mut nodes, tail, ts, "tail")?;

        engine.add_edge(
            head_id,
            tail_id,
            EdgeType::Infers,
            0.6,
            format!("tkgl-smallpedia:{relation}"),
        )?;
        facts += 1;
        edges += 1;
    }

    Ok(json!({
        "facts_ingested": facts,
        "edges_ingested": edges,
        "memory": memory.display().to_string(),
        "adapter": "tkgl-smallpedia",
    }))
}

fn ensure_tkg_node(
    engine: &mut ReasoningEngine,
    nodes: &mut HashMap<String, String>,
    entity: &str,
    ts: &str,
    role: &str,
) -> Result<String, Box<dyn Error>> {
    if let Some(existing) = nodes.get(entity) {
        return Ok(existing.clone());
    }

    let documented_at = Utc
        .with_ymd_and_hms(2025, 1, 1, 0, 0, 0)
        .single()
        .expect("static benchmark date should be valid");
    let content = format!("entity={entity}; observed_ts={ts}; role={role}");
    let fact_id = engine.ingest(
        content,
        documented_at,
        documented_at,
        None,
        0.8,
        FactSource::Receipt,
    )?;
    nodes.insert(entity.to_string(), fact_id.clone());
    Ok(fact_id)
}

fn csv_field<'a>(headers: &StringRecord, record: &'a StringRecord, name: &str) -> Option<&'a str> {
    headers
        .iter()
        .position(|header| header == name)
        .and_then(|idx| record.get(idx))
}

fn timeqa_question_content(question: &Value) -> String {
    let time_range = question
        .get(0)
        .and_then(Value::as_array)
        .map(|range| {
            range
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(" -> ")
        })
        .unwrap_or_else(|| "unknown-time".into());
    let answers = question
        .get(1)
        .and_then(Value::as_array)
        .map(|answers| {
            answers
                .iter()
                .filter_map(|answer| answer.get("answer").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join(" | ")
        })
        .unwrap_or_else(|| "no-answer".into());
    format!("time_range={time_range}; answers={answers}")
}

fn is_memory_lab_headers(headers: &StringRecord) -> bool {
    headers.iter().any(|h| h == "id")
        && headers.iter().any(|h| h == "content")
        && headers.iter().any(|h| h == "documented_at")
}

fn is_criteo_uplift_headers(headers: &StringRecord) -> bool {
    headers.iter().any(|h| h == "treatment")
        && headers.iter().any(|h| h == "conversion")
        && headers.iter().any(|h| h == "visit")
        && headers.iter().any(|h| h == "exposure")
}

fn is_qa_benchmark_headers(headers: &StringRecord) -> bool {
    headers.iter().any(|h| h == "example_id")
        && headers.iter().any(|h| h == "problem")
        && headers.iter().any(|h| h == "answer")
        && headers.iter().any(|h| h == "answer_type")
}

fn is_tkgl_smallpedia_headers(headers: &StringRecord) -> bool {
    headers.iter().any(|h| h == "head")
        && headers.iter().any(|h| h == "tail")
        && headers.iter().any(|h| h == "relation_type")
}

fn is_tkgl_smallpedia_path(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.contains("tkgl_smallpedia") || name.contains("tkgl-smallpedia"))
        .unwrap_or(false)
}

fn looks_like_feverous_jsonl(text: &str) -> bool {
    text.contains("\"claim\"") && text.contains("\"evidence\"")
}

pub fn query_report(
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

pub fn markdown_report(report: &serde_json::Value) -> String {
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

pub fn proof_stack_markdown(report: &ProofStackReport) -> String {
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
