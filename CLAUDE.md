# CLAUDE.md

This repository is `thehypokosh-core`, a Rust reasoning substrate built around
temporal memory, causal links, instability detection, self-critique, and
recursive discovery.

## What this system is

This is not a normal RAG app and not a language model.

It is a provenance-first reasoning engine that:

- ingests temporal facts with source, confidence, and validity windows
- stores them in an event-sourced causal DAG
- retrieves related facts through resonance plus graph traversal
- preserves multiple reasoning paths instead of collapsing early
- scores stability, contradiction, degeneracy, and pattern lock
- triggers corrective escape and curiosity when answers become too closed
- keeps a persistent self-model of its own reasoning habits
- generates hypothesis, analogy, abstraction, and discovery candidates

## Core doctrine

Preserve:

- raw evidence
- provenance
- time
- alternative paths
- contradictions
- uncertainty

Do not:

- collapse everything into one answer too early
- treat the storage layer as the source of meaning
- silently discard competing interpretations
- replace the reasoning substrate with generic vector search

## Main data flow

1. `ReasoningEngine::ingest(...)` creates a `TemporalFact`.
2. The fact gets a `resonance_profile` from `retrieval::resonance`.
3. `CausalDAG` appends an event and persists it to `reasoning/events.jsonl`.
4. `CausalRetrieval` finds candidate anchors and traverses valid edges.
5. `FiberBundle::build(...)` preserves multiple reasoning paths per fact.
6. `LyapunovCritic` scores the bundle for stability and contradiction.
7. If needed, `CorrectiveEscape` broadens the bundle.
8. `NeedEngine` derives epistemic needs.
9. `CuriosityEscape` detects stable-but-boring or over-locked answers.
10. `RecursiveDiscoveryLoop` observes, critiques, heals, and updates `SelfModel`.

## Key modules

- `src/api/engine.rs`
  - public entry point
  - `ReasoningEngine`
  - `query(...)`, `ingest(...)`, `add_edge(...)`, `recursive_query(...)`

- `src/storage/`
  - event log and causal DAG
  - append-only reasoning history

- `src/retrieval/`
  - resonance profile and causal retrieval
  - current resonance is simple and deterministic, not learned

- `src/reasoning/`
  - fiber bundles
  - stability critic
  - corrective escape

- `src/self_loop/`
  - self-observation
  - self-critique
  - safe healing
  - discovery questions
  - recursive loop orchestration

- `src/discovery/`
  - analogy
  - abstraction
  - hypothesis
  - epistemic need
  - curiosity triggers

- `src/model/`
  - facts, edges, hypotheses, abstractions, trajectory types

- `src/evaluation/`
  - discovery scoring helpers

- `src/runtime/`
  - non-convergence guardrails

## Important implementation facts

- Facts are time-aware through `documented_at`, `valid_from`, and `valid_until`.
- The event log is the durable source of reasoning history.
- `resonance_profile` is currently a lightweight banded heuristic based on token length.
- `FiberBundle` is intentionally multi-path.
- `LyapunovCritic` is the stability gate, not a truth oracle.
- `SelfHealEngine` only applies safe, reversible actions in v0.1.
- `SelfModel` is an inspectable memory of the engine's own habits, not a personality.

## How to reason about the product

Treat this as a foundation for:

- provenance-aware enterprise memory
- legal / policy corpus reasoning
- timeline and precedence queries
- competing interpretation tracking
- source-backed answering with an LLM on top

Treat it as not yet:

- AGI
- a standalone LLM
- a full production legal research product
- a generic vector database replacement

## Working rules for future changes

- Prefer preserving evidence over compressing it.
- Prefer adding a new path over overwriting an old one.
- Keep raw and normalized forms side by side.
- If a change affects retrieval, check stability and recursive loop behavior too.
- If a change touches data shape, check event replay and query behavior.
- If a change touches any self-loop module, make sure it does not become destructive.

## Testing

Run the crate tests after changes that touch reasoning, storage, or retrieval.

Preferred command:

```bash
cargo test
```

If the local Windows shell does not have `cargo` on PATH, use the installed toolchain directly.

## Dataset note

The `llm-kosh-cart` corpus is useful for testing the system's provenance and versioning behavior.
It is mainly metadata and link-heavy judgment data, so it is good for:

- first-mention queries
- version clustering
- repeated record handling
- source-preserving ingestion

It is not enough by itself to prove deep legal interpretation, because the CSV is not full judgment text.

## Tone for edits

When modifying this codebase, keep the logic explicit and inspectable. This project
is trying to preserve memory and reasoning structure, not just produce fluent text.
