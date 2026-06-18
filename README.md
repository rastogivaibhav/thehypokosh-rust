# TheHypoKosh Core

TheHypoKosh Core is a Rust library for temporal causal memory and
non-convergent reasoning. It preserves time, causality, provenance,
alternatives, instability signals, curiosity triggers, abstraction candidates,
hypotheses, and epistemic needs as first-class runtime objects.

It is not a document-centric RAG layer. The central unit is the valid
temporal-causal path bundle: a set of facts, causal links, provenance, and
alternative reasoning paths evaluated at a specific time.

## Doctrine

The system optimizes for:

- causal truth
- temporal validity
- preserved alternatives
- productive escape from false coherence
- analogy across domains
- abstraction creation
- hypothesis formation
- epistemic need tracking

## Current Capability Map

| Layer | Status |
|---|---|
| TemporalFact / CausalEdge / HyperEdge / EventLog / CausalDAG | Implemented |
| Resonance activation / causal retrieval | Deterministic baseline |
| FiberBundle multi-path preservation | Implemented |
| LyapunovCritic and pattern-lock detection | Implemented |
| CorrectiveEscape | Implemented |
| CuriosityEscape | Implemented trigger model |
| AnalogyEngine | Implemented candidate model |
| AbstractionEngine | Implemented candidate model |
| HypothesisEngine | Implemented candidate model |
| NeedEngine | Implemented epistemic need model |
| Recursive self-healing discovery loop | Implemented |

## Quick Start

```rust
use chrono::Utc;
use thehypokosh_core::model::{EdgeType, FactSource};
use thehypokosh_core::ReasoningEngine;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::temp_dir().join("thehypokosh-example");
    let mut engine = ReasoningEngine::open(&root)?;
    let now = Utc::now();

    let fact_a = engine.ingest(
        "apples fall toward earth".into(),
        now,
        now,
        None,
        0.9,
        FactSource::User,
    )?;
    let fact_b = engine.ingest(
        "moon follows curved path".into(),
        now,
        now,
        None,
        0.8,
        FactSource::User,
    )?;
    engine.add_edge(
        fact_a,
        fact_b,
        EdgeType::StructurallySimilar,
        0.6,
        "example".into(),
    )?;

    let result = engine.query("falling orbit", now, 2);
    println!("{}", result.answer.summary);
    Ok(())
}
```

## Distribution

Release packaging is documented in [docs/DISTRIBUTION.md](docs/DISTRIBUTION.md)
and implemented by [scripts/package-release.ps1](scripts/package-release.ps1).

The release gate is documented in [docs/GA_READINESS.md](docs/GA_READINESS.md)
and automated in GitHub Actions.

## Docker Memory Lab

The Docker memory lab provides a reproducible ingest/query/report harness for
practical usage testing:

```bash
docker compose run --rm memory-lab
```

It writes persisted memory to `memory/` and benchmark reports to `reports/`.
See [docs/DOCKER_MEMORY_LAB.md](docs/DOCKER_MEMORY_LAB.md).

## Benchmark Proof Stack

The proof stack is documented in [docs/BENCHMARK_PROOF_STACK.md](docs/BENCHMARK_PROOF_STACK.md)
and configured in [benchmarks/proof_stack.json](benchmarks/proof_stack.json).

## Release Discipline

- Format with `cargo fmt -- --check`.
- Lint with `cargo clippy --all-targets --all-features -- -D warnings`.
- Test with `cargo test --quiet`.
- Verify package metadata with `cargo publish --dry-run`.
- Build a verifiable zip bundle with `scripts/package-release.ps1`.
- Run dependency audits before promoting a release.

See [docs/RELEASE_POLICY.md](docs/RELEASE_POLICY.md) and
[SECURITY.md](SECURITY.md) for release and security expectations.
