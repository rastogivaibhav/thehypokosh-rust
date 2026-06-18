# TheHypoKosh Core — Rust Roadmap Scaffold

This is a Rust-first scaffold for the non-convergent reasoning architecture.
It is **not another RAG system**. It is a temporal causal memory substrate with
multi-path reasoning, instability detection, escape, curiosity, analogy,
abstraction, hypothesis, and epistemic need layers.

## Doctrine

The system must not optimise for the nearest answer. It must optimise for:

- causal truth
- temporal validity
- preserved alternatives
- productive escape
- analogy across domains
- abstraction creation
- hypothesis formation
- epistemic hunger

## Phase Map

| Phase | Layer | Status in scaffold |
|---|---|---|
| 1 | TemporalFact / CausalEdge / HyperEdge / EventLog / CausalDAG | Implemented skeleton |
| 2 | Resonance activation / causal retrieval | Implemented v0.1 |
| 3 | FiberBundle multi-path preservation | Implemented v0.1 |
| 4 | LyapunovCritic + pattern lock | Implemented v0.1 |
| 5 | CorrectiveEscape | Implemented v0.1 |
| 6 | CuriosityEscape | Implemented trigger model |
| 7 | AnalogyEngine | Implemented candidate model |
| 8 | AbstractionEngine | Implemented candidate model |
| 9 | HypothesisEngine | Implemented candidate model |
| 10 | NeedEngine | Implemented epistemic need model |

## Important Design Rule

Do not collapse this into ordinary vector search, ordinary RAG, or a generic
agent framework. The central unit is not the document. The central unit is the
valid temporal-causal path bundle.

## Suggested workspace layout

```text
thehypokosh-core/       Rust kernel
thehypokosh-py/         PyO3 bindings later
thehypokosh-mcp/        MCP server wrapper later
thehypokosh-cli/        Rust CLI later
thehypokosh-cartridge/  portable memory cartridge spec later
```

## Next build tasks

1. Install Rust locally and run `cargo test`.
2. Replace v0.1 resonance with real DCT/FFT banding.
3. Add snapshot serialization and recovery.
4. Add MCP tool wrapper: `reasoning_query`, `reasoning_ingest`, `reasoning_critique`, `reasoning_explore`.
5. Add property tests for temporal validity and contradiction handling.
6. Add benchmark suite for graph size: 1k, 10k, 100k facts.
7. Add abstraction promotion rules: candidate abstraction → tested abstraction → reusable reasoning primitive.


## 2026-06-07 Enhancement Pack

Added after AGI suitability review:

- `AGI_SUITABILITY_ASSESSMENT.md` — honest assessment of what this is and is not.
- `PHASE_11_TO_15_RESEARCH_ROADMAP.md` — model formation, experiments, structural analogy, memory governance, epistemic autonomy.
- `review/DEMIS_HASSABIS_REVIEW_NOTE.md` — a review note the author can send manually.
- `runtime/non_convergence.rs` — guardrail against premature certainty and answer collapse.
- `evaluation/discovery_score.rs` — early scoring model for novelty/support/abstraction potential.

The system should remain disciplined around the core doctrine: preserve temporal truth, preserve alternatives, escape false coherence, and build better models of reality instead of merely finding nearest answers.

## Recursive Self-Healing Discovery Loop

This version includes `src/self_loop/`, which adds a recursive improvement layer:

```text
self-observe → self-critique → self-heal → self-discover → update self-model → repeat
```

Use `ReasoningEngine::recursive_query(...)` for non-convergent reasoning. It returns the final query result, the updated `SelfModel`, and iteration-by-iteration traces showing diagnosis notes, heal proposals, and discovery questions.

See `docs/RECURSIVE_SELF_HEALING_DISCOVERY_LOOP.md`.

## Distribution

The release packaging workflow is documented in `docs/DISTRIBUTION.md` and
implemented by `scripts/package-release.ps1`.
