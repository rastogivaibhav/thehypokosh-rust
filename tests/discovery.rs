use std::collections::{BTreeMap, HashMap};

use chrono::Utc;
use thehypokosh_core::discovery::{
    AbstractionEngine, AnalogyEngine, CuriosityEscape, HypothesisEngine, NeedEngine,
};
use thehypokosh_core::model::{FactSource, ResonanceProfile, TemporalFact};
use thehypokosh_core::reasoning::{
    Fiber, FiberBundle, ReasoningPath, StabilityDimensions, StabilityResult, StabilityStatus,
};

fn profile(low: f64, mid: f64, high: f64) -> ResonanceProfile {
    ResonanceProfile {
        bands: BTreeMap::from([
            ("low".to_string(), low),
            ("mid".to_string(), mid),
            ("high".to_string(), high),
        ]),
    }
}

fn fact(id: &str, content: &str, profile: ResonanceProfile) -> TemporalFact {
    let now = Utc::now();
    TemporalFact {
        id: id.to_string(),
        content: content.to_string(),
        ingested_at: now,
        documented_at: now,
        valid_from: now,
        valid_until: None,
        confidence: 0.8,
        resonance_profile: profile,
        source: FactSource::User,
    }
}

#[test]
fn analogy_requires_distinct_facts_with_matching_resonance_shape() {
    let source = fact("source", "market feedback loop", profile(0.2, 0.6, 0.2));
    let target = fact("target", "immune response loop", profile(0.2, 0.58, 0.22));
    let unrelated = fact("unrelated", "tiny words only", profile(0.95, 0.05, 0.0));

    let candidate = AnalogyEngine::propose(&source, &target).expect("analogy should be proposed");
    assert_eq!(candidate.source_id, "source");
    assert_eq!(candidate.target_id, "target");
    assert!(candidate.score > 0.9);

    assert!(AnalogyEngine::propose(&source, &source).is_none());
    assert!(AnalogyEngine::propose(&source, &unrelated).is_none());
}

#[test]
fn abstraction_promotes_repeated_dominant_band_patterns() {
    let facts = vec![
        fact("a", "short case note", profile(0.7, 0.2, 0.1)),
        fact("b", "brief docket line", profile(0.65, 0.25, 0.1)),
        fact("c", "compact ruling", profile(0.72, 0.18, 0.1)),
    ];

    let abstraction =
        AbstractionEngine::propose("short-form legal signal", &facts).expect("abstraction");
    assert_eq!(abstraction.label, "short-form legal signal");
    assert_eq!(abstraction.source_facts.len(), 3);
    assert!(abstraction.compression_gain >= 0.6);

    assert!(AbstractionEngine::propose("too few facts", &facts[..2]).is_none());
}

#[test]
fn curiosity_and_needs_surface_false_coherence_risk() {
    let bundle = FiberBundle {
        fibers: HashMap::from([
            (
                "a".to_string(),
                Fiber {
                    fact: fact("a", "dominant answer", profile(0.3, 0.4, 0.3)),
                    paths: vec![ReasoningPath {
                        edges: Vec::new(),
                        origins: Vec::new(),
                        confidence_product: 1.0,
                        temporal_consistency: 1.0,
                    }],
                    degeneracy: 1,
                    max_confidence: 0.95,
                },
            ),
            (
                "b".to_string(),
                Fiber {
                    fact: fact("b", "nearby answer", profile(0.3, 0.4, 0.3)),
                    paths: vec![ReasoningPath {
                        edges: Vec::new(),
                        origins: Vec::new(),
                        confidence_product: 1.0,
                        temporal_consistency: 1.0,
                    }],
                    degeneracy: 1,
                    max_confidence: 0.90,
                },
            ),
        ]),
    };
    let stability = StabilityResult {
        score: 0.82,
        status: StabilityStatus::Stable,
        dimensions: StabilityDimensions {
            temporal_consistency: 1.0,
            contradiction_score: 0.0,
            path_diversity: 0.1,
            degeneracy: 0.0,
            pattern_lock_score: 0.8,
        },
        implicated_facts: Vec::new(),
    };

    let trigger = CuriosityEscape::should_escape(&bundle, &stability);
    assert!(trigger.is_some());

    let needs = NeedEngine::derive(&stability);
    assert_eq!(needs.len(), 2);
    assert!(needs[0].priority >= needs[1].priority);
}

#[test]
fn hypothesis_preserves_supporting_path_references() {
    let mut bundle = FiberBundle::default();
    bundle.fibers.insert(
        "target".to_string(),
        Fiber {
            fact: fact("target", "candidate explanation", profile(0.2, 0.6, 0.2)),
            paths: vec![ReasoningPath {
                edges: vec![thehypokosh_core::model::CausalEdge {
                    id: "edge-1".to_string(),
                    source_id: "source".to_string(),
                    target_id: "target".to_string(),
                    edge_type: thehypokosh_core::model::EdgeType::Infers,
                    origin: thehypokosh_core::model::EdgeOrigin::Observed,
                    confidence: 0.7,
                    valid_from: Utc::now(),
                    valid_until: None,
                    established_by: "test".to_string(),
                }],
                origins: vec![thehypokosh_core::model::EdgeOrigin::Observed],
                confidence_product: 0.7,
                temporal_consistency: 1.0,
            }],
            degeneracy: 1,
            max_confidence: 0.7,
        },
    );

    let hypothesis = HypothesisEngine::propose_from_bundle(
        "the source may explain the target",
        &bundle,
        "external validation",
    );

    assert_eq!(hypothesis.supporting_paths, vec!["edge-1"]);
    assert_eq!(hypothesis.unknowns, vec!["external validation"]);
    assert!(hypothesis.confidence < 0.5);
}
