# GA Readiness

This project is moving from development-release quality toward general
availability as a Rust library. GA means the crate is fit for external users who
expect repeatable builds, documented APIs, enforced quality gates, and a clear
release/security process.

## Current Status

Current status: candidate for pre-GA distribution.

The core library builds, tests, formats, lints, packages, and produces a
verifiable source bundle. The remaining GA work is mainly around longer-term
compatibility guarantees, expanded coverage, and operational release discipline.

## GA Gates

- `cargo fmt -- --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --quiet`
- `cargo publish --dry-run`
- `scripts/package-release.ps1`
- dependency audit with `cargo audit`
- dependency policy check with `cargo deny`
- public API docs build cleanly
- release artifact contains manifest and checksums

## Known Remaining Gaps

- MSRV is documented in `Cargo.toml`; CI currently validates the active stable
  toolchain rather than a separate historical compiler matrix.
- Discovery-layer tests should be expanded beyond smoke coverage.
- Public API examples should grow with real consumer use cases.
- Release signing is not yet implemented; current integrity proof is SHA-256.
- The crate is still version `0.1.0`, so semver compatibility expectations are
  intentionally conservative.

## Promotion Rule

A release can be marked GA only when the GA gates pass in CI on the release tag
and the known gaps have either been closed or explicitly accepted in release
notes.
