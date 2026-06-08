# Corpus Rulebook and Product Brief

This document turns `judgments.csv` into a working set of rules and a clear product shape.

## What the corpus is telling us

`judgments.csv` is not a full-text reasoning corpus. It is a large legal metadata corpus with:

- 47,400 rows
- dates from 1902-02-09 to 2024-02-22
- repeated case numbers and repeated diary numbers
- many partial or missing fields
- provenance links in `temp_link`
- a smaller set of judge, language, and counsel fields

That means the system should not try to collapse everything into one answer. It should preserve source rows, group versions, and explain differences.

## Rulebook

### 1. Preserve raw evidence

The original row is always kept. Normalized views are allowed, but they never replace the raw record.

### 2. Keep provenance attached

Every derived claim must be traceable back to `temp_link`, `diary_no`, `case_no`, and the source row.

### 3. Treat duplicates as versions

Repeated `case_no`, repeated `diary_no`, or repeated party pairs are not discarded. They form a cluster of versions or repeats.

### 4. Separate raw and normalized forms

Cleaning names, dates, and identifiers is allowed only as a second view. Raw and normalized values stay side by side.

### 5. Let precedence depend on the question

- "What was raised first?" means earliest date in the cluster.
- "What is latest?" means latest dated record in the cluster.
- "What is authoritative?" depends on source quality, recency, and repetition.
- "What changed?" means compare versions over time.

### 6. Keep conflicts visible

If two records disagree, keep both and show the difference. Do not silently merge away conflict.

### 7. Allow missing fields

Blank bench, counsel, or language fields do not invalidate the row. The system must work with partial evidence.

### 8. Distinguish metadata from doctrine

This CSV can tell us who, what, when, and where. It cannot by itself prove the reasoning text inside the judgment. For interpretation, the linked PDF text must be read.

### 9. Do not invent certainty

If the corpus does not support a conclusion, the system says so instead of pretending.

### 10. Preserve earliest mention and later reinterpretation

For a topic, the system should keep first appearance, later restatements, and later reinterpretations as separate evidence.

## What the product is

The product is a **provenance-first corpus reasoning system**.

It is not just search.
It is not just a vector index.
It is not just a legal archive.

It is a system that:

- ingests source rows and documents
- preserves provenance and time
- groups repeated records into versioned clusters
- retrieves related records through causal and temporal structure
- compares different definitions or interpretations across documents
- explains the earliest appearance of a point
- keeps disagreements visible instead of flattening them

## What users do with it

Typical usage:

- find the first time a topic or claim appears in the corpus
- compare different definitions of the same term across many documents
- trace how a case or idea evolves over time
- inspect what evidence supports one interpretation versus another
- keep an auditable trail of how a conclusion was reached
- review repeated or conflicting records without losing any of them

## Who this is for

Best-fit users are people who work with evidence-heavy corpora:

- legal research teams
- litigation support
- compliance teams
- policy analysts
- knowledge management teams
- research ops teams
- due diligence and audit workflows

These users do not want a single smooth answer. They want traceable answers, timelines, and disagreement preserved.

## Product-market fit

The strongest fit is where the cost of a wrong or flattened answer is high.

This product fits when the user needs:

- provenance over fluency
- timeline over summary
- disagreement over collapse
- source-backed interpretation over generic search

That makes the best market wedge:

1. legal and policy corpora with repeated versions
2. enterprise knowledge bases with many overlapping documents
3. audit and compliance datasets where traceability matters
4. research environments where the same concept is defined differently across sources

## What the end state looks like

At the end, the system should behave like a memory-and-interpretation instrument:

- it knows what came first
- it knows what repeated
- it knows what changed
- it knows which document said what
- it knows which interpretations coexist
- it does not hide uncertainty

That is the product shape this corpus supports.

## Practical next step

The next milestone is not "answer everything."
It is:

1. ingest the corpus
2. preserve raw rows
3. build version clusters
4. compare interpretations across linked documents
5. expose earliest-mention and timeline queries

Once that works, the product is real enough to evaluate with users.
