# Docker Memory Lab

The Docker memory lab is a reproducible harness for feeding data into
TheHypoKosh Core, querying the persisted memory, and writing benchmark reports.

It is not a production service. It is a practical test rig for repeatable
ingest/query experiments.

## Layout

- `/workspace/data` contains input datasets and query specs.
- `/memory` stores the persisted temporal-causal event log.
- `/reports` receives JSON and Markdown benchmark reports.

The memory event log is written to:

```text
/memory/reasoning/events.jsonl
```

## Run With Docker Compose

```bash
docker compose run --rm memory-lab
```

Compose uses an ephemeral `/memory` tmpfs so repeated runs start clean and stay
repeatable. This is equivalent to running the lab benchmark with:

```bash
memory_lab benchmark \
  --input data/sample_memory.csv \
  --queries data/sample_queries.json \
  --memory /memory \
  --reports /reports
```

Reports are written to:

```text
reports/memory-lab-report.json
reports/memory-lab-report.md
```

## Run With Docker

```bash
docker build -t thehypokosh-memory-lab:local .
docker run --rm \
  -v "$PWD/data:/workspace/data:ro" \
  -v "$PWD/memory:/memory" \
  -v "$PWD/reports:/reports" \
  thehypokosh-memory-lab:local
```

This manual form keeps `/memory` on the host, which is useful when you want to
inspect persisted state between runs. Clear `memory/` first if you want a clean
reproducible benchmark.

## Commands

### Ingest

```bash
cargo run --example memory_lab -- ingest \
  --input data/sample_memory.csv \
  --memory memory
```

### Query

```bash
cargo run --example memory_lab -- query \
  --memory memory \
  --query "delivery deadline" \
  --at 2025-06-01 \
  --depth 2
```

### Benchmark

```bash
cargo run --example memory_lab -- benchmark \
  --input data/sample_memory.csv \
  --queries data/sample_queries.json \
  --memory memory \
  --reports reports
```

### FEVEROUS sample

```bash
cargo run --example memory_lab -- feverous-benchmark \
  --input tests/fixtures/feverous_sample.jsonl \
  --queries tests/fixtures/feverous_queries.json \
  --memory memory \
  --reports reports
```

## Input CSV Schema

`data/sample_memory.csv` uses these columns:

- `id`: row-local alias used by later edges.
- `content`: fact text.
- `documented_at`: RFC3339 timestamp or `YYYY-MM-DD`.
- `valid_from`: RFC3339 timestamp or `YYYY-MM-DD`.
- `valid_until`: optional RFC3339 timestamp or `YYYY-MM-DD`.
- `confidence`: optional fact confidence.
- `source`: `Receipt`, `Agent`, `User`, `Inference`, `Abstraction`, or `Hypothesis`.
- `edge_from`: optional earlier row alias to connect from.
- `edge_type`: optional causal edge type.
- `edge_confidence`: optional edge confidence.

## Query Spec Schema

`data/sample_queries.json` is an array of:

```json
{
  "query": "delivery deadline",
  "at": "2025-06-01",
  "depth": 2
}
```

## What This Proves

The lab proves that the library can ingest deterministic data, persist memory,
replay it from disk, run time-aware queries, preserve provenance-oriented
metrics, and emit reproducible reports.

It does not prove external benchmark superiority. External claims still require
larger datasets, baseline systems, and statistically defensible evaluation
protocols.
