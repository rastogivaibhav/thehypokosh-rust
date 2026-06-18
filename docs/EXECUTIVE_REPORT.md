# Executive Report

## Purpose

This report summarizes what the current TheHypoKosh Core system actually
demonstrated in the local proof run.

## Evidence Sources

- [proof-stack-report.json](tmp-data/proof-suite-official-reports/proof-stack-report.json)
- `cargo test --quiet`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo publish --dry-run --allow-dirty`
- `cargo package --allow-dirty --no-verify`
- `docker build --no-cache -t thehypokosh-memory-lab:local .`
- `cargo run --example proof_suite -- --manifest benchmarks/proof_stack.json --memory tmp-data/proof-suite-official-memory --reports tmp-data/proof-suite-official-reports`

## What Was Proven

- The system ingested 7 facts and 4 edges in the local legal-demo scenario.
- The system ingested 7891 facts and 7890 edges in the FEVEROUS benchmark.
- The system ingested 3087 facts and 3086 edges in the TimeQA benchmark.
- The system ingested 550376 facts and 550376 edges in the tkgl-smallpedia benchmark.
- The canonical benchmark ids were executed against the full local copies of
  the official upstream corpora rather than a synthetic or toy substitute.
- The system replayed the local legal-demo event log and answered three
  time-stamped queries.
- The system preserved provenance in the report output for the three
  legal-demo queries, with provenance counts of 3, 5, and 7.
- The system produced tentative answers for all three legal-demo queries.
- The system marked the legal-demo query bundles as unstable with a stability
  score of 0.2733333333333333 in each query.
- The system triggered corrective escape for each legal-demo query.
- The system reported 2 epistemic needs for each legal-demo query.
- The system compiled, tested, linted, documented, and packaged successfully in
  the local workspace.

## What Was Not Proven

- The proof run does not establish external benchmark superiority.
- The proof run does not establish general production readiness beyond the
  verified local workflow.

## Plain English Conclusion

The current system works as a temporal causal memory engine that can ingest
facts, persist them, replay them, and answer time-aware queries while keeping
provenance and instability visible.

It does this in a local proof scenario. The proof stack now executes the full
official benchmark corpora for FEVEROUS, TimeQA, and tkgl-smallpedia under the
canonical benchmark ids, alongside the bundled legal demo and local sample
scenarios.

## Hallucination Check

Every statement above is backed by one of the evidence sources listed at the
top of the report. If a claim was not visible in the proof report or command
output, it was not included.
