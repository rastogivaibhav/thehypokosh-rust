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
}
