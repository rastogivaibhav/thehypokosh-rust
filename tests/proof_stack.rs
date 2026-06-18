use std::fs;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct ProofStackManifest {
    claims: Vec<String>,
    datasets: Vec<Dataset>,
}

#[derive(Debug, Deserialize)]
struct Dataset {
    id: String,
    status: String,
    input: Option<String>,
    queries: Option<String>,
}

#[test]
fn proof_stack_manifest_includes_public_dataset_stack() {
    let text = fs::read_to_string("benchmarks/proof_stack.json").unwrap();
    let manifest: ProofStackManifest = serde_json::from_str(&text).unwrap();

    assert!(manifest
        .claims
        .iter()
        .any(|claim| claim.contains("preserves temporal memory")));
    assert!(manifest
        .datasets
        .iter()
        .any(|dataset| dataset.id == "tkgl-smallpedia"));
    assert!(manifest
        .datasets
        .iter()
        .any(|dataset| dataset.id == "timeqa"));
    assert!(manifest
        .datasets
        .iter()
        .any(|dataset| dataset.id == "feverous"));
    assert!(manifest
        .datasets
        .iter()
        .any(|dataset| dataset.id == "legal-demo"));
    assert!(manifest
        .datasets
        .iter()
        .any(|dataset| dataset.id == "feverous-local"));
    assert!(manifest
        .datasets
        .iter()
        .any(|dataset| dataset.id == "timeqa-local"));
    assert!(manifest
        .datasets
        .iter()
        .any(|dataset| dataset.id == "tkgl-smallpedia-local"));

    let legal_demo = manifest
        .datasets
        .iter()
        .find(|dataset| dataset.id == "legal-demo")
        .unwrap();
    assert_eq!(legal_demo.status, "ready");
    assert_eq!(legal_demo.input.as_deref(), Some("data/sample_memory.csv"));
    assert_eq!(
        legal_demo.queries.as_deref(),
        Some("data/sample_queries.json")
    );

    let feverous = manifest
        .datasets
        .iter()
        .find(|dataset| dataset.id == "feverous")
        .unwrap();
    assert_eq!(feverous.status, "ready");
    assert_eq!(
        feverous.input.as_deref(),
        Some("tmp-data/feverous-src/feverous_dev_challenges.jsonl")
    );
    assert_eq!(
        feverous.queries.as_deref(),
        Some("tests/fixtures/feverous_queries.json")
    );

    let timeqa = manifest
        .datasets
        .iter()
        .find(|dataset| dataset.id == "timeqa")
        .unwrap();
    assert_eq!(timeqa.status, "ready");
    assert_eq!(
        timeqa.input.as_deref(),
        Some("tmp-data/timeqa-src/dataset/dev.hard.json")
    );
    assert_eq!(
        timeqa.queries.as_deref(),
        Some("tests/fixtures/timeqa_queries.json")
    );

    let tkgl = manifest
        .datasets
        .iter()
        .find(|dataset| dataset.id == "tkgl-smallpedia")
        .unwrap();
    assert_eq!(tkgl.status, "ready");
    assert_eq!(
        tkgl.input.as_deref(),
        Some("tmp-data/tkgl-smallpedia-official/tkgl-smallpedia_edgelist.csv")
    );
    assert_eq!(
        tkgl.queries.as_deref(),
        Some("tests/fixtures/tkgl_smallpedia_queries.json")
    );

    let feverous_local = manifest
        .datasets
        .iter()
        .find(|dataset| dataset.id == "feverous-local")
        .unwrap();
    assert_eq!(feverous_local.status, "ready");
    assert_eq!(
        feverous_local.input.as_deref(),
        Some("tests/fixtures/feverous_sample.jsonl")
    );
    assert_eq!(
        feverous_local.queries.as_deref(),
        Some("tests/fixtures/feverous_queries.json")
    );

    let timeqa_local = manifest
        .datasets
        .iter()
        .find(|dataset| dataset.id == "timeqa-local")
        .unwrap();
    assert_eq!(timeqa_local.status, "ready");
    assert_eq!(
        timeqa_local.input.as_deref(),
        Some("tests/fixtures/timeqa_sample.jsonl")
    );
    assert_eq!(
        timeqa_local.queries.as_deref(),
        Some("tests/fixtures/timeqa_queries.json")
    );

    let tkgl_local = manifest
        .datasets
        .iter()
        .find(|dataset| dataset.id == "tkgl-smallpedia-local")
        .unwrap();
    assert_eq!(tkgl_local.status, "ready");
    assert_eq!(
        tkgl_local.input.as_deref(),
        Some("tests/fixtures/tkgl_smallpedia_sample.csv")
    );
    assert_eq!(
        tkgl_local.queries.as_deref(),
        Some("tests/fixtures/tkgl_smallpedia_queries.json")
    );
}
