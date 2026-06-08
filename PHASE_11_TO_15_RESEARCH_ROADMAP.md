# Phase 11–15 Research Roadmap

The first ten phases create a non-convergent temporal-causal reasoning substrate. The next five phases move it from reasoning substrate toward discovery substrate.

## Phase 11 — Model Formation Engine

Goal: create and maintain internal models, not just facts and paths.

New concepts:

- `WorldModel`
- `ModelAssumption`
- `ModelPrediction`
- `ModelFailure`
- `ModelRevision`

A model is promoted when it compresses many facts, predicts future facts, survives contradiction checks, and produces useful hypotheses.

## Phase 12 — Experiment Engine

Goal: every hypothesis should know what evidence would weaken or strengthen it.

Capabilities:

- generate tests,
- request external data,
- simulate counterfactuals,
- score outcomes,
- update hypothesis status.

## Phase 13 — Structural Analogy Engine

Goal: move beyond semantic analogy.

The engine should compare graph motifs:

- A enables B while C blocks B,
- one hidden variable explains two observed effects,
- two domains share the same causal topology.

This is closer to Newton/Einstein/Ramanujan-style transfer.

## Phase 14 — Memory Rewriting Governance

Goal: allow the system to restructure memory without corrupting provenance.

Rules:

- raw facts are immutable,
- derived facts are versioned,
- abstractions can be deprecated,
- hypotheses can be retired,
- model revisions are auditable.

## Phase 15 — Epistemic Autonomy Loop

Goal: the system chooses what to investigate next.

Loop:

```text
need → hypothesis → experiment → evidence → model revision → new need
```

This is the point where TheHypoKosh stops being only a memory/reasoning engine and becomes a discovery engine.
