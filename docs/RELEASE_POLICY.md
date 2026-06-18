# Release Policy

## Versioning

The crate follows semantic versioning.

While the crate remains `0.x`, public APIs may still change, but every release
must document notable breaking changes. Once the crate reaches `1.0.0`,
breaking public API changes require a major version bump.

## MSRV

The minimum supported Rust version is `1.96`, as declared by `Cargo.toml`.
Changing MSRV requires a release-note entry.

## Release Checklist

1. Ensure the working tree is clean.
2. Run `cargo fmt -- --check`.
3. Run `cargo clippy --all-targets --all-features -- -D warnings`.
4. Run `cargo test --quiet`.
5. Run `cargo publish --dry-run`.
6. Run `cargo audit`.
7. Run `cargo deny check`.
8. Run `scripts/package-release.ps1`.
9. Inspect `dist/artifacts/*.zip` and the generated checksum file.
10. Tag the release only after all gates pass.

## Artifact Integrity

Release bundles contain:

- source files
- tests
- docs
- `Cargo.toml`
- `Cargo.lock`
- `LICENSE`
- `package-manifest.json`
- `checksums.sha256`

The zip archive also has a separate `.zip.sha256` checksum.

## Release Notes

Release notes must include:

- version
- date
- compatibility notes
- important behavior changes
- verification commands used
- known unresolved risks
