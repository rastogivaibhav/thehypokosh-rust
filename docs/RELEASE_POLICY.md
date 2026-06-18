# Release Policy

## Versioning

The crate follows semantic versioning.

The crate is GA-versioned at `1.0.0`. Breaking public API changes require a
major version bump. Non-breaking feature additions require a minor version bump,
and compatible fixes require a patch version bump.

## MSRV

The minimum supported Rust version is `1.96`, as declared by `Cargo.toml`.
Changing MSRV requires a release-note entry.

## Release Checklist

1. Ensure the working tree is clean.
2. Run `cargo +1.96.0 check --all-targets --all-features --locked`.
3. Run `cargo fmt -- --check`.
4. Run `cargo clippy --all-targets --all-features -- -D warnings`.
5. Run `cargo test --quiet`.
6. Run `cargo publish --dry-run`.
7. Run `cargo audit`.
8. Run `cargo deny check`.
9. Run `scripts/package-release.ps1 -Sign -GpgKeyId <key-id>`.
10. Inspect `dist/artifacts/*.zip`, `.zip.sha256`, `.zip.asc`, and
    `.zip.sha256.asc`.
11. Tag the release only after all gates pass.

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

The zip archive also has a separate `.zip.sha256` checksum. Promoted releases
must include detached GPG signatures for both the zip archive and archive
checksum.

## Signing

Use a release GPG key controlled by the project owner:

```powershell
$env:THEHYPOKOSH_GPG_KEY_ID = '<key-id>'
scripts/package-release.ps1 -Sign
```

The packaging script fails closed when signing is requested but `gpg` or the key
id is unavailable.

## Release Notes

Release notes must include:

- version
- date
- compatibility notes
- important behavior changes
- verification commands used
- known unresolved risks
