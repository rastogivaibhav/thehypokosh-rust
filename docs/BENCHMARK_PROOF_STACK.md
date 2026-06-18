# Benchmark Proof Stack

This repository uses a proof stack rather than a single benchmark. Each dataset
exercises a different claim:

- [TGB tkgl-smallpedia](https://tgb.complexdatalab.com/docs/tkg/) for temporal
  graph memory and time-bounded relation forecasting.
- [Time-Sensitive-QA](https://github.com/wenhuchen/Time-Sensitive-QA) for
  temporal question answering.
- [FEVEROUS](https://fever.ai/dataset/feverous.html) for evidence-backed
  contradiction handling and provenance.
- The bundled sample legal corpus for practical, executable smoke testing.

## Why this stack

The system is trying to prove a mix of abilities, not just one metric:

- it preserves temporal structure
- it answers queries at a specific time
- it exposes contradiction rather than hiding it
- it remains usable on a real domain corpus

## How it runs

The proof stack manifest lives at `benchmarks/proof_stack.json`.

Run the suite with:

```bash
cargo run --example proof_suite -- --manifest benchmarks/proof_stack.json --memory /memory --reports /reports
```

The runner executes any scenario whose `status` is `ready` and whose input files
exist locally. Scenarios marked `planned` stay in the report so the benchmark
stack remains explicit about what still needs to be mounted or downloaded.

## Current status

The bundled `legal-demo` scenario is ready to execute now.

The canonical benchmark ids for FEVEROUS, TimeQA, and tkgl-smallpedia are wired
to the full official local corpora so the suite can exercise the real dataset
shapes and volumes without a remote fetch.

Local sample scenarios for the same datasets remain in the manifest as lighter
smoke checks alongside the benchmark-grade runs.

## Report outputs

The suite writes:

- `reports/proof-stack-report.json`
- `reports/proof-stack-report.md`

Per-scenario outputs are also written under `reports/<scenario-id>/`.
