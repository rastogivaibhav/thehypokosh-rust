use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Barrier;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::Utc;
use thehypokosh_core::benchmarking::{run_memory_lab, run_proof_stack};
use thehypokosh_core::ReasoningEngine;

fn unique_dir(name: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after unix epoch")
        .as_nanos();
    std::env::temp_dir().join(format!("thehypokosh-{name}-{nonce}"))
}

fn run_lab(args: &[String]) {
    run_memory_lab(args).expect("memory lab command should succeed");
}

fn read_report(path: &Path) -> serde_json::Value {
    let text = fs::read_to_string(path).expect("report should be written");
    serde_json::from_str(&text).expect("report should be valid json")
}

fn run_archive_benchmark(root_name: &str, input: &str, queries: &str) -> serde_json::Value {
    let root = unique_dir(root_name);
    let memory = root.join("memory");
    let reports = root.join("reports");
    fs::create_dir_all(&root).unwrap();

    run_lab(&[
        "benchmark".to_string(),
        "--input".to_string(),
        input.to_string(),
        "--queries".to_string(),
        queries.to_string(),
        "--memory".to_string(),
        memory.to_string_lossy().into_owned(),
        "--reports".to_string(),
        reports.to_string_lossy().into_owned(),
    ]);

    read_report(&reports.join("memory-lab-report.json"))
}

fn write_text(path: &Path, text: &str) {
    fs::write(path, text).expect("test fixture should be written");
}

fn write_generated_chain_csv(path: &Path, rows: usize) {
    let mut csv = String::from(
        "id,content,documented_at,valid_from,valid_until,confidence,source,edge_from,edge_type,edge_confidence\n",
    );
    for i in 0..rows {
        let id = format!("row_{i:04}");
        let edge_from = if i == 0 {
            String::new()
        } else {
            format!("row_{:04}", i - 1)
        };
        csv.push_str(&format!(
            "{id},generated fact {i},2025-01-{:02},2025-01-{:02},,0.9,User,{edge_from},Infers,0.7\n",
            (i % 28) + 1,
            (i % 28) + 1
        ));
    }
    write_text(path, &csv);
}

#[test]
fn sample_benchmark_writes_expected_report() {
    let report = run_archive_benchmark(
        "sample-benchmark",
        "data/sample_memory.csv",
        "data/sample_queries.json",
    );
    assert_eq!(report["schema"], "thehypokosh.memory_lab.v1");
    assert_eq!(report["ingest"]["facts_ingested"], 7);
    assert_eq!(report["ingest"]["edges_ingested"], 4);

    let queries = report["queries"]
        .as_array()
        .expect("queries should be an array");
    assert_eq!(queries.len(), 3);
    let expected_fibers = [3, 5, 7];
    for (query, expected_fiber_count) in queries.iter().zip(expected_fibers) {
        assert_eq!(query["verdict"], "Tentative");
        assert_eq!(query["stability_status"], "Unstable");
        assert_eq!(query["corrective_escape_triggered"], true);
        assert_eq!(query["fiber_count"], expected_fiber_count);
        assert_eq!(query["path_count"], expected_fiber_count);
        assert_eq!(query["provenance_count"], expected_fiber_count);
    }
}

#[test]
fn archive_9_benchmark_stays_consistent() {
    let report = run_archive_benchmark(
        "archive-9",
        "tmp-data/archive-tests/archive9_memory.csv",
        "tmp-data/archive-tests/archive9_queries.json",
    );

    assert_eq!(report["schema"], "thehypokosh.memory_lab.v1");
    assert_eq!(report["ingest"]["facts_ingested"], 102);
    assert_eq!(report["ingest"]["edges_ingested"], 0);
    assert_eq!(report["queries"].as_array().unwrap().len(), 3);
    assert!(report["queries"]
        .as_array()
        .unwrap()
        .iter()
        .all(|query| query["fiber_count"].as_u64().unwrap() > 0));
}

#[test]
fn archive_12_benchmark_is_executable() {
    let root = unique_dir("archive-12");
    let input = "tmp-data/archive12-smoke/archive12_task1_sample.csv";
    let queries = root.join("queries.json");
    fs::create_dir_all(&root).unwrap();
    write_text(
        &queries,
        r#"[
          {"query":"student 0.000000000000000000e+00","at":"2025-01-02","depth":3},
          {"query":"bot_action 1.300000000000000000e+01","at":"2025-01-03","depth":3},
          {"query":"top_topics 15,33,31","at":"2025-01-04","depth":3}
        ]"#,
    );

    let report = run_archive_benchmark("archive-12", input, queries.to_string_lossy().as_ref());

    assert_eq!(report["schema"], "thehypokosh.memory_lab.v1");
    assert_eq!(report["ingest"]["facts_ingested"], 2000);
    assert_eq!(report["ingest"]["edges_ingested"], 1999);
    assert_eq!(report["queries"].as_array().unwrap().len(), 3);
    assert!(report["queries"]
        .as_array()
        .unwrap()
        .iter()
        .all(|query| query["fiber_count"].as_u64().unwrap() > 0));
}

#[test]
fn archive_16_benchmark_stays_consistent() {
    let report = run_archive_benchmark(
        "archive-16",
        "tmp-data/archive-tests/archive16_memory.csv",
        "tmp-data/archive-tests/archive16_queries.json",
    );

    assert_eq!(report["schema"], "thehypokosh.memory_lab.v1");
    assert_eq!(report["ingest"]["facts_ingested"], 1253);
    assert_eq!(report["ingest"]["edges_ingested"], 1252);
    assert_eq!(report["queries"].as_array().unwrap().len(), 3);
    assert!(report["queries"]
        .as_array()
        .unwrap()
        .iter()
        .all(|query| query["fiber_count"].as_u64().unwrap() > 0));
}

#[test]
fn criteo_uplift_csv_is_supported_by_benchmark_runner() {
    let root = unique_dir("criteo-uplift");
    let memory = root.join("memory");
    let reports = root.join("reports");
    fs::create_dir_all(&root).unwrap();

    run_lab(&[
        "benchmark".to_string(),
        "--input".to_string(),
        "tests/fixtures/criteo_uplift_sample.csv".to_string(),
        "--queries".to_string(),
        "tests/fixtures/criteo_uplift_queries.json".to_string(),
        "--memory".to_string(),
        memory.to_string_lossy().into_owned(),
        "--reports".to_string(),
        reports.to_string_lossy().into_owned(),
    ]);

    let report = read_report(&reports.join("memory-lab-report.json"));
    assert_eq!(report["schema"], "thehypokosh.memory_lab.v1");
    assert_eq!(report["ingest"]["facts_ingested"], 5);
    assert_eq!(report["ingest"]["edges_ingested"], 4);
    assert_eq!(report["queries"].as_array().unwrap().len(), 3);
    assert!(report["queries"]
        .as_array()
        .unwrap()
        .iter()
        .all(|query| query["fiber_count"].as_u64().unwrap() > 0));
}

#[test]
fn dsqa_benchmark_csv_is_supported_by_benchmark_runner() {
    let root = unique_dir("dsqa");
    let memory = root.join("memory");
    let reports = root.join("reports");
    fs::create_dir_all(&root).unwrap();

    run_lab(&[
        "benchmark".to_string(),
        "--input".to_string(),
        "tests/fixtures/dsqa_sample.csv".to_string(),
        "--queries".to_string(),
        "tests/fixtures/dsqa_queries.json".to_string(),
        "--memory".to_string(),
        memory.to_string_lossy().into_owned(),
        "--reports".to_string(),
        reports.to_string_lossy().into_owned(),
    ]);

    let report = read_report(&reports.join("memory-lab-report.json"));
    assert_eq!(report["schema"], "thehypokosh.memory_lab.v1");
    assert_eq!(report["ingest"]["facts_ingested"], 5);
    assert_eq!(report["ingest"]["edges_ingested"], 4);
    assert_eq!(report["queries"].as_array().unwrap().len(), 3);
    assert!(report["queries"]
        .as_array()
        .unwrap()
        .iter()
        .all(|query| query["fiber_count"].as_u64().unwrap() > 0));
}

#[test]
fn timeqa_json_is_supported_by_benchmark_runner() {
    let root = unique_dir("timeqa");
    let memory = root.join("memory");
    let reports = root.join("reports");
    fs::create_dir_all(&root).unwrap();

    run_lab(&[
        "benchmark".to_string(),
        "--input".to_string(),
        "tests/fixtures/timeqa_sample.jsonl".to_string(),
        "--queries".to_string(),
        "tests/fixtures/timeqa_queries.json".to_string(),
        "--memory".to_string(),
        memory.to_string_lossy().into_owned(),
        "--reports".to_string(),
        reports.to_string_lossy().into_owned(),
    ]);

    let report = read_report(&reports.join("memory-lab-report.json"));
    assert_eq!(report["schema"], "thehypokosh.memory_lab.v1");
    assert_eq!(report["ingest"]["facts_ingested"], 2);
    assert_eq!(report["ingest"]["edges_ingested"], 1);
    assert_eq!(report["queries"].as_array().unwrap().len(), 2);
    assert!(report["queries"]
        .as_array()
        .unwrap()
        .iter()
        .all(|query| query["fiber_count"].as_u64().unwrap() > 0));
}

#[test]
fn tkgl_smallpedia_csv_is_supported_by_benchmark_runner() {
    let root = unique_dir("tkgl-smallpedia");
    let memory = root.join("memory");
    let reports = root.join("reports");
    fs::create_dir_all(&root).unwrap();

    run_lab(&[
        "benchmark".to_string(),
        "--input".to_string(),
        "tests/fixtures/tkgl_smallpedia_sample.csv".to_string(),
        "--queries".to_string(),
        "tests/fixtures/tkgl_smallpedia_queries.json".to_string(),
        "--memory".to_string(),
        memory.to_string_lossy().into_owned(),
        "--reports".to_string(),
        reports.to_string_lossy().into_owned(),
    ]);

    let report = read_report(&reports.join("memory-lab-report.json"));
    assert_eq!(report["schema"], "thehypokosh.memory_lab.v1");
    assert_eq!(report["ingest"]["facts_ingested"], 5);
    assert_eq!(report["ingest"]["edges_ingested"], 5);
    assert_eq!(report["queries"].as_array().unwrap().len(), 3);
    assert!(report["queries"]
        .as_array()
        .unwrap()
        .iter()
        .all(|query| query["fiber_count"].as_u64().unwrap() > 0));
}

#[test]
fn feverous_jsonl_is_supported_by_benchmark_runner() {
    let root = unique_dir("feverous");
    let memory = root.join("memory");
    let reports = root.join("reports");
    fs::create_dir_all(&root).unwrap();

    run_lab(&[
        "feverous-benchmark".to_string(),
        "--input".to_string(),
        "tests/fixtures/feverous_sample.jsonl".to_string(),
        "--queries".to_string(),
        "tests/fixtures/feverous_queries.json".to_string(),
        "--memory".to_string(),
        memory.to_string_lossy().into_owned(),
        "--reports".to_string(),
        reports.to_string_lossy().into_owned(),
    ]);

    let report = read_report(&reports.join("memory-lab-report.json"));
    assert_eq!(report["schema"], "thehypokosh.memory_lab.v1");
    assert_eq!(report["ingest"]["facts_ingested"], 3);
    assert_eq!(report["ingest"]["edges_ingested"], 2);
    assert_eq!(report["queries"].as_array().unwrap().len(), 3);
    assert!(report["queries"]
        .as_array()
        .unwrap()
        .iter()
        .all(|query| query["fiber_count"].as_u64().unwrap() > 0));
}

#[test]
fn ingest_then_reopen_persists_memory() {
    let root = unique_dir("restart");
    let memory = root.join("memory");
    fs::create_dir_all(&root).unwrap();

    run_lab(&[
        "ingest".to_string(),
        "--input".to_string(),
        "data/sample_memory.csv".to_string(),
        "--memory".to_string(),
        memory.to_string_lossy().into_owned(),
    ]);

    let engine = ReasoningEngine::open(&memory).expect("memory should reopen");
    let result = engine.query("delivery deadline", Utc::now(), 2);
    assert!(!result.bundle.fibers.is_empty());
    assert_eq!(format!("{:?}", result.stability.status), "Unstable");
}

#[test]
fn ingest_rejects_unknown_edge_source() {
    let root = unique_dir("bad-edge");
    let memory = root.join("memory");
    let input = root.join("bad.csv");
    fs::create_dir_all(&root).unwrap();
    write_text(
        &input,
        "id,content,documented_at,valid_from,valid_until,confidence,source,edge_from,edge_type,edge_confidence\n\
         first,seed fact,2025-01-01,2025-01-01,,0.9,User,,,\n\
         second,broken edge,2025-01-02,2025-01-02,,0.8,User,missing,Causes,0.5\n",
    );

    let result = run_memory_lab(&[
        "ingest".to_string(),
        "--input".to_string(),
        input.to_string_lossy().into_owned(),
        "--memory".to_string(),
        memory.to_string_lossy().into_owned(),
    ]);

    assert!(result.is_err(), "unknown edge source should fail ingestion");
}

#[test]
fn ingest_rejects_invalid_timestamp() {
    let root = unique_dir("bad-time");
    let memory = root.join("memory");
    let input = root.join("bad-time.csv");
    fs::create_dir_all(&root).unwrap();
    write_text(
        &input,
        "id,content,documented_at,valid_from,valid_until,confidence,source,edge_from,edge_type,edge_confidence\n\
         first,invalid time,not-a-date,2025-01-01,,0.9,User,,,\n",
    );

    let result = run_memory_lab(&[
        "ingest".to_string(),
        "--input".to_string(),
        input.to_string_lossy().into_owned(),
        "--memory".to_string(),
        memory.to_string_lossy().into_owned(),
    ]);

    assert!(result.is_err(), "invalid timestamps should fail ingestion");
}

#[test]
fn large_generated_benchmark_stays_repeatable() {
    let root = unique_dir("generated-load");
    let memory = root.join("memory");
    let reports = root.join("reports");
    let input = root.join("generated.csv");
    let queries = root.join("queries.json");
    fs::create_dir_all(&root).unwrap();
    write_generated_chain_csv(&input, 512);
    write_text(
        &queries,
        r#"[
          {"query":"generated fact 1","at":"2025-01-10","depth":3},
          {"query":"generated fact 200","at":"2025-01-10","depth":3},
          {"query":"generated fact 511","at":"2025-01-10","depth":3}
        ]"#,
    );

    run_lab(&[
        "benchmark".to_string(),
        "--input".to_string(),
        input.to_string_lossy().into_owned(),
        "--queries".to_string(),
        queries.to_string_lossy().into_owned(),
        "--memory".to_string(),
        memory.to_string_lossy().into_owned(),
        "--reports".to_string(),
        reports.to_string_lossy().into_owned(),
    ]);

    let report = read_report(&reports.join("memory-lab-report.json"));
    assert_eq!(report["ingest"]["facts_ingested"], 512);
    assert_eq!(report["ingest"]["edges_ingested"], 511);
    assert_eq!(report["queries"].as_array().unwrap().len(), 3);
}

#[test]
fn proof_stack_executes_local_dataset_and_skips_external_ones() {
    let root = unique_dir("proof-stack");
    let memory = root.join("memory");
    let reports = root.join("reports");
    fs::create_dir_all(&root).unwrap();

    run_proof_stack(&[
        "--manifest".to_string(),
        "benchmarks/proof_stack.json".to_string(),
        "--memory".to_string(),
        memory.to_string_lossy().into_owned(),
        "--reports".to_string(),
        reports.to_string_lossy().into_owned(),
    ])
    .expect("proof stack should run");

    let report = read_report(&reports.join("proof-stack-report.json"));
    let scenarios = report["scenarios"].as_array().expect("scenarios array");
    assert_eq!(report["schema"], "thehypokosh.proof_stack.report.v1");
    assert!(scenarios
        .iter()
        .any(|scenario| scenario["id"] == "legal-demo" && scenario["status"] == "executed"));
    assert!(scenarios
        .iter()
        .any(|scenario| scenario["id"] == "feverous" && scenario["status"] == "executed"));
    assert!(scenarios
        .iter()
        .any(|scenario| scenario["id"] == "timeqa" && scenario["status"] == "executed"));
    assert!(scenarios
        .iter()
        .any(|scenario| scenario["id"] == "tkgl-smallpedia" && scenario["status"] == "executed"));
    assert!(scenarios
        .iter()
        .any(|scenario| scenario["id"] == "feverous-local" && scenario["status"] == "executed"));
    assert!(scenarios
        .iter()
        .any(|scenario| scenario["id"] == "timeqa-local" && scenario["status"] == "executed"));
    assert!(scenarios.iter().any(|scenario| {
        scenario["id"] == "tkgl-smallpedia-local" && scenario["status"] == "executed"
    }));
}

#[test]
fn repeated_restart_cycles_keep_query_results_stable() {
    let root = unique_dir("restart-cycles");
    let memory = root.join("memory");
    fs::create_dir_all(&root).unwrap();

    run_lab(&[
        "ingest".to_string(),
        "--input".to_string(),
        "data/sample_memory.csv".to_string(),
        "--memory".to_string(),
        memory.to_string_lossy().into_owned(),
    ]);

    for _ in 0..3 {
        let engine = ReasoningEngine::open(&memory).expect("memory should reopen");
        let result = engine.query("delivery deadline", Utc::now(), 2);
        assert!(!result.bundle.fibers.is_empty());
        assert_eq!(
            result.stability.status,
            thehypokosh_core::reasoning::lyapunov_critic::StabilityStatus::Unstable
        );
    }
}

#[test]
fn concurrent_reopens_and_queries_complete_successfully() {
    let root = unique_dir("concurrent-queries");
    let memory = root.join("memory");
    fs::create_dir_all(&root).unwrap();

    run_lab(&[
        "ingest".to_string(),
        "--input".to_string(),
        "tmp-data/stress/stress.csv".to_string(),
        "--memory".to_string(),
        memory.to_string_lossy().into_owned(),
    ]);

    let handles: Vec<_> = (0..8)
        .map(|i| {
            let memory = memory.clone();
            thread::spawn(move || {
                let engine = ReasoningEngine::open(&memory).expect("memory should reopen");
                let query = format!("stress fact {}", i * 700);
                let result = engine.query(&query, Utc::now(), 3);
                assert!(!result.bundle.fibers.is_empty());
                assert_eq!(format!("{:?}", result.stability.status), "Unstable");
            })
        })
        .collect();

    for handle in handles {
        handle.join().expect("query thread should complete");
    }
}

#[test]
fn corrupted_event_log_fails_to_open() {
    let root = unique_dir("corrupt-log");
    let reasoning = root.join("reasoning");
    fs::create_dir_all(&reasoning).unwrap();
    write_text(&reasoning.join("events.jsonl"), "{not-json}\n");

    let opened = ReasoningEngine::open(&root);
    assert!(
        opened.is_err(),
        "corrupted event logs should fail loudly on open"
    );
}

#[test]
fn truncated_tail_event_log_replays_prefix() {
    let root = unique_dir("truncated-tail");
    fs::create_dir_all(&root).unwrap();

    {
        let mut engine = ReasoningEngine::open(&root).expect("memory should open");
        engine
            .ingest(
                "durable prefix fact".into(),
                Utc::now(),
                Utc::now(),
                None,
                0.9,
                thehypokosh_core::model::FactSource::User,
            )
            .expect("first ingest should succeed");
    }

    let events = root.join("reasoning").join("events.jsonl");
    let mut text = fs::read_to_string(&events).expect("event log should exist");
    text.push_str("{\"type\":\"FactAdded\",\"fact\":{\"id\":\"truncated\"");
    write_text(&events, &text);

    let engine = ReasoningEngine::open(&root).expect("prefix of truncated log should open");
    assert_eq!(engine.dag.nodes.len(), 1);
    assert!(engine
        .dag
        .nodes
        .values()
        .any(|fact| fact.content == "durable prefix fact"));
}

#[test]
fn stale_lock_file_is_recovered_on_ingest() {
    let root = unique_dir("stale-lock");
    let reasoning = root.join("reasoning");
    fs::create_dir_all(&reasoning).unwrap();
    write_text(&reasoning.join("events.jsonl.lock"), "0\n");

    run_lab(&[
        "ingest".to_string(),
        "--input".to_string(),
        "data/sample_memory.csv".to_string(),
        "--memory".to_string(),
        root.to_string_lossy().into_owned(),
    ]);

    assert!(
        !reasoning.join("events.jsonl.lock").exists(),
        "stale lock should be recovered and removed"
    );

    let engine = ReasoningEngine::open(&root).expect("memory should reopen after stale lock");
    let result = engine.query("delivery deadline", Utc::now(), 2);
    assert!(!result.bundle.fibers.is_empty());
}

#[test]
fn concurrent_writers_preserve_all_facts_on_reopen() {
    let root = unique_dir("concurrent-writes");
    fs::create_dir_all(&root).unwrap();
    let barrier = std::sync::Arc::new(Barrier::new(8));

    let handles: Vec<_> = (0..8)
        .map(|i| {
            let root = root.clone();
            let barrier = barrier.clone();
            thread::spawn(move || {
                barrier.wait();
                let mut engine = ReasoningEngine::open(&root).expect("engine should open");
                engine
                    .ingest(
                        format!("concurrent fact {i}"),
                        Utc::now(),
                        Utc::now(),
                        None,
                        0.9,
                        thehypokosh_core::model::FactSource::User,
                    )
                    .expect("concurrent ingest should succeed");
            })
        })
        .collect();

    for handle in handles {
        handle.join().expect("writer thread should complete");
    }

    let engine = ReasoningEngine::open(&root).expect("engine should reopen after writes");
    assert_eq!(
        engine.dag.nodes.len(),
        8,
        "all concurrent writes should be present after replay"
    );
}
