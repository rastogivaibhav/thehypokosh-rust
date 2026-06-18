# Architecture Report

## Scope

This report describes the current architecture as demonstrated by the local
proof run and verified repository artifacts.

## Verified Components

- `ReasoningEngine` owns the temporal-causal DAG and coordinates ingest,
  retrieval, stability evaluation, corrective escape, curiosity triggers,
  epistemic need derivation, and answer synthesis.
- `EventLog` persists events as JSONL under `reasoning/events.jsonl`.
- `CausalDAG` replays persisted events and exposes time-bounded facts and
  edges.
- `FiberBundle` preserves multiple reasoning paths instead of collapsing to a
  single path immediately.
- `LyapunovCritic` reports a stability score and status.
- `CorrectiveEscape` is triggered when the bundle is not stable.
- The memory lab runner ingests CSV input, TimeQA JSON/JSONL input, and the
  FEVEROUS JSONL input, then queries the engine at explicit timestamps and
  writes JSON and Markdown reports.
- The proof stack manifest executes the canonical benchmark ids against the
  full official local corpora, alongside local sample scenarios.

## Verified Runtime Behavior

From `proof-stack-report.json`:

- `legal-demo` executed successfully.
- `tkgl-smallpedia` executed successfully.
- `timeqa` executed successfully.
- `feverous` executed successfully.
- `feverous-local` executed successfully.
- `timeqa-local` executed successfully.
- `tkgl-smallpedia-local` executed successfully.
- The FEVEROUS benchmark ingested 7891 facts and 7890 edges.
- The TimeQA benchmark ingested 3087 facts and 3086 edges.
- The tkgl-smallpedia benchmark ingested 550376 facts and 550376 edges.
- Three legal-demo queries executed at `2025-03-15`, `2025-06-01`, and
  `2025-07-01`.
- Each legal-demo query returned `Tentative`.
- Each legal-demo query reported `Unstable` stability.
- Each legal-demo query reported `corrective_escape_triggered = true`.
- Each legal-demo query reported `epistemic_need_count = 2`.
- The canonical public datasets were executed from full local copies of the
  upstream corpora rather than through a remote network fetch.

## Operational Flow

1. Sample facts are read from `data/sample_memory.csv`.
2. Sample queries are read from `data/sample_queries.json`.
3. FEVEROUS, TimeQA, and tkgl-smallpedia full local corpora are ingested into
   their own local memory roots.
4. Query execution uses explicit timestamps and depth.
5. The run emits JSON and Markdown reports.
6. The proof-stack run records which scenarios executed.

## Packaging and Distribution

- The release bundle includes `benchmarks/`, `data/`, `docs/`, `examples/`,
  `src/`, and `tests/`.
- The packaging script emits a source archive plus checksums.
- The packaging script supports optional detached GPG signing.

## Validation Boundaries

What this architecture run proves:

- the core engine compiles and runs
- the local memory lab works end to end
- the FEVEROUS, TimeQA, and tkgl-smallpedia benchmark corpora execute end to
  end
- the proof stack is encoded as a reproducible manifest

What it does not prove:

- that the system beats any external baseline
- that the verified corpora represent every possible production workload

## Hallucination Check

This report only states behavior that was visible in the code, generated proof
report, or command output. Anything not directly observed was excluded.
