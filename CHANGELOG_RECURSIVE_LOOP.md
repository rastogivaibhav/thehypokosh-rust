# Recursive Loop Change Log

Added a new `self_loop` module family:

- `SelfModel`: remembers the engine's own biases/capabilities/failure modes.
- `SelfObserver`: records what reasoning actually did.
- `SelfCritic`: diagnoses pattern-lock, ignored paths, temporal weakness and curiosity deficit.
- `SelfHealEngine`: safely repairs by adding low-confidence inferred routes and recording non-destructive repair proposals.
- `SelfDiscoveryEngine`: produces questions for counterfactuals, missing evidence, analogies and abstractions.
- `RecursiveDiscoveryLoop`: coordinates recursive self-heal/discovery iterations.
- `ReasoningEngine::recursive_query`: public API entry point.

Boundary: this is still research scaffold code. The environment did not include Cargo, so compile validation should be run locally with `cargo test`.
