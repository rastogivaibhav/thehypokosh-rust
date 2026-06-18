# GA Readiness

This project is moving from development-release quality toward general
availability as a Rust library. GA means the crate is fit for external users who
expect repeatable builds, documented APIs, enforced quality gates, and a clear
release/security process.

## Current Status

Current status: GA release candidate.

The core library builds, tests, formats, lints, packages, and produces a
verifiable source bundle. The remaining GA work is mainly around longer-term
compatibility guarantees, expanded coverage, and operational release discipline.

## GA Gates

- MSRV check with Rust `1.96.0`: `cargo check --all-targets --all-features --locked`
- active toolchain format check: `cargo fmt -- --check`
- active toolchain lint check: `cargo clippy --all-targets --all-features -- -D warnings`
- full test suite: `cargo test --quiet`
- crate metadata verification: `cargo publish --dry-run`
- source bundle generation: `scripts/package-release.ps1`
- signed release bundle generation for promoted releases: `scripts/package-release.ps1 -Sign -GpgKeyId <key-id>`
- dependency audit with `cargo audit`
- dependency policy check with `cargo deny`
- public API docs build cleanly
- release artifact contains manifest and checksums
- promoted release artifact contains detached GPG signatures

## GA Controls

- MSRV is enforced in CI using a dedicated Rust `1.96.0` job.
- Discovery-layer regression tests cover analogy, abstraction, curiosity,
  epistemic needs, and hypothesis path provenance.
- Public examples cover temporal legal review and contradiction review.
- Release packaging supports detached GPG signatures for the archive and archive
  checksum.
- The crate is versioned as `1.0.0`; breaking public API changes now require a
  major version bump.

## Promotion Rule

A release can be marked GA only when all GA gates pass in CI on the release tag,
the release artifact is signed, and release notes include the verification
commands used.
