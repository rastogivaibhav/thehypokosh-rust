# Recursive Self-Healing Discovery Loop

This layer turns TheHypoKosh from a temporal-causal reasoning engine into a recursive self-improving reasoning substrate.

It does **not** claim AGI. It implements the mechanism we discussed:

```text
self-observe
→ self-critique
→ self-heal
→ self-discover
→ escape current pattern
→ seek missing evidence
→ update self-model
→ repeat
```

## New modules

```text
src/self_loop/
  self_model.rs       persistent model of the engine's own reasoning habits
  self_observer.rs    converts query output into an ObservationTrace
  self_critic.rs      diagnoses pattern lock, ignored paths, temporal weakness
  self_heal.rs        applies safe, reversible repair proposals
  self_discovery.rs   generates counterfactual, analogy and missing-source questions
  recursive_loop.rs   orchestrates the recursive loop
```

## Design rule

The loop must not optimise for the nearest answer. It optimises for:

- temporal validity
- causal path preservation
- contradiction visibility
- escape from false coherence
- discovery questions
- self-model improvement

## Safe self-heal policy

v0.1 only applies safe repairs:

- add low-confidence `INFERS` edges
- preserve contradictions instead of collapsing them
- record temporal repair proposals without destructive mutation
- generate questions for external evidence before changing facts

## API

```rust
let mut self_model = SelfModel::default();
let result = engine.recursive_query(
    &mut self_model,
    "why is this answer stable but unsatisfying?",
    Utc::now(),
    3,
    RecursiveLoopConfig::default(),
)?;
```

## What this adds beyond the previous scaffold

Previous scaffold:

```text
query → retrieve → bundle → critic → escape → answer
```

New scaffold:

```text
query → answer → observe itself → diagnose → heal → discover → update self-model → answer again
```

This is the beginning of recursive self-improvement without pretending to be sentient or autonomous.
